use api::core::auth::{GroupId, Member, SessionKey, Token};
use api::core::chat::Message;
use api::core::file::SharedFile;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::SystemTime;
use tokio::sync::{broadcast, RwLock};

/// 서버 상태 (멀티스레드 안전)
#[derive(Clone)]
pub struct ServerState {
    inner: Arc<RwLock<ServerStateInner>>,
    /// 브로드캐스트 채널 (모든 클라이언트에게 메시지 전송)
    broadcast_tx: broadcast::Sender<Message>,
    /// 종료 신호 채널
    shutdown_tx: broadcast::Sender<()>,
}

/// 서버 내부 상태
struct ServerStateInner {
    /// 그룹 ID
    group_id: GroupId,
    /// 유효한 토큰 목록 (1회용)
    valid_tokens: HashMap<String, Token>,
    /// 세션 키 → 멤버 매핑
    sessions: HashMap<String, Member>,
    /// 주소 → 세션 키 매핑 (빠른 조회용)
    addr_to_session: HashMap<SocketAddr, String>,
    /// 공유 파일 목록
    shared_files: Vec<SharedFile>,
    /// 최대 멤버 수
    max_members: usize,
    /// 서버 시작 시간
    start_time: SystemTime,
}

impl ServerState {
    /// 새 서버 상태 생성
    pub fn new(group_id: GroupId, max_members: usize) -> Self {
        // 브로드캐스트 채널 생성 (버퍼 크기: 100)
        let (broadcast_tx, _) = broadcast::channel(100);
        // 종료 신호 채널 생성
        let (shutdown_tx, _) = broadcast::channel(1);

        Self {
            inner: Arc::new(RwLock::new(ServerStateInner {
                group_id,
                valid_tokens: HashMap::new(),
                sessions: HashMap::new(),
                addr_to_session: HashMap::new(),
                shared_files: Vec::new(),
                max_members,
                start_time: SystemTime::now(),
            })),
            broadcast_tx,
            shutdown_tx,
        }
    }

    /// 브로드캐스트 채널 구독
    pub fn subscribe(&self) -> broadcast::Receiver<Message> {
        self.broadcast_tx.subscribe()
    }

    /// 모든 클라이언트에게 메시지 브로드캐스트
    pub fn broadcast(&self, msg: Message) -> Result<(), String> {
        self.broadcast_tx
            .send(msg)
            .map(|_| ())
            .map_err(|e| format!("Broadcast failed: {}", e))
    }

    /// 새 토큰 발급 (초대 파일 생성용)
    pub async fn issue_token(&self) -> Result<Token, String> {
        let mut state = self.inner.write().await;

        // 최대 인원 확인
        if state.sessions.len() >= state.max_members {
            return Err("Maximum members reached".to_string());
        }

        let token = Token::generate();
        state.valid_tokens.insert(token.as_str().to_string(), token.clone());
        Ok(token)
    }

    /// 토큰으로 인증 (최초 접속)
    pub async fn authenticate_with_token(
        &self,
        token: &Token,
        addr: SocketAddr,
    ) -> Result<Member, String> {
        let mut state = self.inner.write().await;

        // 토큰 검증
        if !state.valid_tokens.contains_key(token.as_str()) {
            return Err("Invalid or expired token".to_string());
        }

        // 최대 인원 확인
        if state.sessions.len() >= state.max_members {
            return Err("Maximum members reached".to_string());
        }

        // 멤버 생성
        let member = Member::new(addr);

        // 세션 등록
        state.sessions.insert(
            member.session_key.as_str().to_string(),
            member.clone(),
        );
        state.addr_to_session.insert(addr, member.session_key.as_str().to_string());

        // 토큰 즉시 폐기 (1회용)
        state.valid_tokens.remove(token.as_str());

        Ok(member)
    }

    /// 세션 키로 재인증 (재접속)
    pub async fn authenticate_with_session(
        &self,
        session_key: &SessionKey,
        addr: SocketAddr,
    ) -> Result<Member, String> {
        let mut state = self.inner.write().await;

        let session_key_str = session_key.as_str().to_string();

        // 세션 키 검증
        let member = state
            .sessions
            .get_mut(&session_key_str)
            .ok_or("Invalid session key")?;

        // 재접속
        member.addr = addr;
        member.reconnect();

        let result = member.clone();

        // 주소 매핑 업데이트
        state.addr_to_session.insert(addr, session_key_str);

        Ok(result)
    }

    /// 멤버 연결 끊김 처리
    pub async fn disconnect_member(&self, addr: &SocketAddr) {
        let mut state = self.inner.write().await;

        if let Some(session_key) = state.addr_to_session.get(addr).cloned() {
            if let Some(member) = state.sessions.get_mut(&session_key) {
                member.disconnect();
            }
        }
    }

    /// 멤버 제거 (세션 키 소멸)
    #[allow(dead_code)]
    pub async fn remove_member(&self, addr: &SocketAddr) {
        let mut state = self.inner.write().await;

        if let Some(session_key) = state.addr_to_session.remove(addr) {
            state.sessions.remove(&session_key);

            // 해당 멤버가 공유 중인 파일의 피어에서 제거
            for file in &mut state.shared_files {
                file.remove_peer(addr);
            }

            // 피어가 없는 파일 제거
            state.shared_files.retain(|file| !file.has_no_peers());
        }
    }

    /// 현재 접속 중인 멤버 목록
    pub async fn connected_members(&self) -> Vec<Member> {
        let state = self.inner.read().await;
        state
            .sessions
            .values()
            .filter(|m| m.status == api::core::auth::MemberStatus::Connected)
            .cloned()
            .collect()
    }

    /// 전체 멤버 수 (연결 끊김 포함)
    pub async fn total_members(&self) -> usize {
        let state = self.inner.read().await;
        state.sessions.len()
    }

    /// 파일 공유 등록
    pub async fn add_shared_file(&self, file: SharedFile) {
        let mut state = self.inner.write().await;
        state.shared_files.push(file);
    }

    /// 파일 공유 목록 조회
    pub async fn list_shared_files(&self) -> Vec<SharedFile> {
        let state = self.inner.read().await;
        state.shared_files.clone()
    }

    /// 파일에 피어 추가
    pub async fn add_file_peer(&self, file_id: &api::core::file::FileId, peer: SocketAddr) {
        let mut state = self.inner.write().await;
        if let Some(file) = state.shared_files.iter_mut().find(|f| &f.id == file_id) {
            file.add_peer(peer);
        }
    }

    /// 그룹 ID 조회
    pub async fn group_id(&self) -> GroupId {
        let state = self.inner.read().await;
        state.group_id.clone()
    }

    /// 멤버의 Heartbeat 시간 업데이트
    pub async fn update_member_heartbeat(&self, addr: &SocketAddr) {
        let mut state = self.inner.write().await;
        if let Some(session_key) = state.addr_to_session.get(addr).cloned() {
            if let Some(member) = state.sessions.get_mut(&session_key) {
                member.update_heartbeat();
            }
        }
    }

    /// Heartbeat 타임아웃된 멤버 목록 조회
    pub async fn get_timeout_members(&self, timeout_secs: u64) -> Vec<SocketAddr> {
        let state = self.inner.read().await;
        state
            .sessions
            .values()
            .filter(|m| m.status == api::core::auth::MemberStatus::Connected)
            .filter(|m| m.is_heartbeat_timeout(timeout_secs))
            .map(|m| m.addr)
            .collect()
    }

    /// 전체 멤버 목록 (연결 끊김 포함)
    pub async fn all_members(&self) -> Vec<Member> {
        let state = self.inner.read().await;
        state.sessions.values().cloned().collect()
    }

    /// 서버 가동 시간 (초)
    pub async fn uptime_secs(&self) -> u64 {
        let state = self.inner.read().await;
        state
            .start_time
            .elapsed()
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    /// 종료 신호 구독
    pub fn subscribe_shutdown(&self) -> broadcast::Receiver<()> {
        self.shutdown_tx.subscribe()
    }

    /// 서버 종료 신호 전송
    pub fn trigger_shutdown(&self) -> Result<(), String> {
        self.shutdown_tx
            .send(())
            .map(|_| ())
            .map_err(|e| format!("Shutdown signal failed: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_token_authentication() {
        let state = ServerState::new(GroupId::generate(), 16);
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();

        // 토큰 발급
        let token = state.issue_token().await.unwrap();

        // 토큰으로 인증
        let member = state.authenticate_with_token(&token, addr).await.unwrap();
        assert_eq!(member.addr, addr);

        // 같은 토큰으로 재인증 시도 (실패해야 함)
        let result = state.authenticate_with_token(&token, addr).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_session_authentication() {
        let state = ServerState::new(GroupId::generate(), 16);
        let addr1: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let addr2: SocketAddr = "127.0.0.1:8081".parse().unwrap();

        // 토큰으로 최초 인증
        let token = state.issue_token().await.unwrap();
        let member = state.authenticate_with_token(&token, addr1).await.unwrap();

        // 연결 끊김
        state.disconnect_member(&addr1).await;

        // 세션 키로 재접속
        let reconnected = state
            .authenticate_with_session(&member.session_key, addr2)
            .await
            .unwrap();

        assert_eq!(reconnected.addr, addr2);
        assert_eq!(reconnected.session_key, member.session_key);
    }

    #[tokio::test]
    async fn test_max_members() {
        let state = ServerState::new(GroupId::generate(), 2);

        // 2명 추가
        let token1 = state.issue_token().await.unwrap();
        let token2 = state.issue_token().await.unwrap();

        let addr1: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let addr2: SocketAddr = "127.0.0.1:8081".parse().unwrap();

        state.authenticate_with_token(&token1, addr1).await.unwrap();
        state.authenticate_with_token(&token2, addr2).await.unwrap();

        // 3번째 토큰 발급 시도 (실패해야 함)
        let result = state.issue_token().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_member_management() {
        let state = ServerState::new(GroupId::generate(), 16);
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();

        let token = state.issue_token().await.unwrap();
        state.authenticate_with_token(&token, addr).await.unwrap();

        assert_eq!(state.total_members().await, 1);
        assert_eq!(state.connected_members().await.len(), 1);

        state.disconnect_member(&addr).await;
        assert_eq!(state.connected_members().await.len(), 0);

        state.remove_member(&addr).await;
        assert_eq!(state.total_members().await, 0);
    }

    #[tokio::test]
    async fn test_broadcast() {
        let state = ServerState::new(GroupId::generate(), 16);

        // 브로드캐스트 구독자 2명 생성
        let mut rx1 = state.subscribe();
        let mut rx2 = state.subscribe();

        // 메시지 브로드캐스트
        let msg = Message::system("Test broadcast message".to_string());
        state.broadcast(msg.clone()).unwrap();

        // 두 구독자 모두 메시지 수신 확인
        let received1 = rx1.try_recv().unwrap();
        let received2 = rx2.try_recv().unwrap();

        match received1.msg_type {
            api::core::chat::MessageType::System(content) => {
                assert_eq!(content, "Test broadcast message");
            }
            _ => panic!("Expected System message"),
        }

        match received2.msg_type {
            api::core::chat::MessageType::System(content) => {
                assert_eq!(content, "Test broadcast message");
            }
            _ => panic!("Expected System message"),
        }
    }

    #[tokio::test]
    async fn test_broadcast_with_multiple_messages() {
        let state = ServerState::new(GroupId::generate(), 16);

        let mut rx = state.subscribe();

        // 여러 메시지 브로드캐스트
        state.broadcast(Message::system("Message 1".to_string())).unwrap();
        state.broadcast(Message::system("Message 2".to_string())).unwrap();
        state.broadcast(Message::system("Message 3".to_string())).unwrap();

        // 순서대로 수신 확인
        let msg1 = rx.try_recv().unwrap();
        let msg2 = rx.try_recv().unwrap();
        let msg3 = rx.try_recv().unwrap();

        assert!(matches!(msg1.msg_type, api::core::chat::MessageType::System(ref s) if s == "Message 1"));
        assert!(matches!(msg2.msg_type, api::core::chat::MessageType::System(ref s) if s == "Message 2"));
        assert!(matches!(msg3.msg_type, api::core::chat::MessageType::System(ref s) if s == "Message 3"));
    }

    #[tokio::test]
    async fn test_heartbeat_update() {
        use std::time::Duration;
        use tokio::time::sleep;

        let state = ServerState::new(GroupId::generate(), 16);
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();

        // 멤버 생성
        let token = state.issue_token().await.unwrap();
        let member = state.authenticate_with_token(&token, addr).await.unwrap();

        // 초기 heartbeat 시간 저장
        let initial_time = member.last_heartbeat;

        // 잠시 대기
        sleep(Duration::from_millis(100)).await;

        // Heartbeat 업데이트
        state.update_member_heartbeat(&addr).await;

        // 업데이트된 시간 확인
        let members = state.connected_members().await;
        let updated_member = members.iter().find(|m| m.addr == addr).unwrap();

        assert!(updated_member.last_heartbeat > initial_time);
    }

    #[tokio::test]
    async fn test_heartbeat_timeout() {
        use std::time::{Duration, SystemTime};

        let state = ServerState::new(GroupId::generate(), 16);
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();

        // 멤버 생성
        let token = state.issue_token().await.unwrap();
        state.authenticate_with_token(&token, addr).await.unwrap();

        // last_heartbeat를 5분 전으로 설정 (직접 수정은 불가능하므로 타임아웃 체크만 테스트)
        // 실제로는 0초 타임아웃으로 테스트
        let timeout_members = state.get_timeout_members(0).await;

        // 방금 생성한 멤버는 타임아웃되지 않아야 함
        assert_eq!(timeout_members.len(), 0);

        // 300초(5분) 타임아웃으로 체크 - 역시 타임아웃 안 됨
        let timeout_members = state.get_timeout_members(300).await;
        assert_eq!(timeout_members.len(), 0);
    }
}
