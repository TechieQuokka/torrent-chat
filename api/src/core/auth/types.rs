use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::SystemTime;

/// 1회용 인증 토큰
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Token(String);

impl Token {
    /// 새로운 랜덤 토큰 생성 (32바이트 hex)
    pub fn generate() -> Self {
        use rand::RngExt;
        let mut rng = rand::rng();
        let mut random_bytes = [0u8; 32];
        rng.fill(&mut random_bytes);
        Self(hex::encode(random_bytes))
    }

    /// 토큰 문자열 참조
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 재접속용 세션 키
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionKey(String);

impl SessionKey {
    /// 새로운 랜덤 세션 키 생성 (32바이트 hex)
    pub fn generate() -> Self {
        use rand::RngExt;
        let mut rng = rand::rng();
        let mut random_bytes = [0u8; 32];
        rng.fill(&mut random_bytes);
        Self(hex::encode(random_bytes))
    }

    /// 세션 키 문자열 참조
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 그룹 식별자
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupId(String);

impl GroupId {
    /// 새로운 랜덤 그룹 ID 생성 (16바이트 hex)
    pub fn generate() -> Self {
        use rand::RngExt;
        let mut rng = rand::rng();
        let mut random_bytes = [0u8; 16];
        rng.fill(&mut random_bytes);
        Self(hex::encode(random_bytes))
    }

    /// 그룹 ID 문자열 참조
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 닉네임 (#Michael, #James 등)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Nickname(String);

impl Nickname {
    /// 랜덤 영어 이름 할당
    pub fn random() -> Self {
        use rand::seq::IndexedRandom;
        const NAMES: &[&str] = &[
            "Michael", "James", "Sofia", "Anna", "David",
            "Emma", "Oliver", "Isabella", "Lucas", "Mia",
            "Ethan", "Charlotte", "Mason", "Amelia", "Logan",
            "Harper", "Alexander", "Evelyn",
        ];
        let mut rng = rand::rng();
        let name = NAMES.choose(&mut rng).unwrap();
        Self(format!("#{}", name))
    }

    /// 닉네임 문자열 참조
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 멤버 연결 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemberStatus {
    /// 연결됨
    Connected,
    /// 연결 끊김 (세션 키는 유지)
    Disconnected,
}

/// 멤버 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Member {
    /// 멤버 주소
    pub addr: SocketAddr,
    /// 닉네임
    pub nickname: Nickname,
    /// 세션 키 (재접속용)
    pub session_key: SessionKey,
    /// 접속 시간
    pub connected_at: SystemTime,
    /// 현재 상태
    pub status: MemberStatus,
    /// 마지막 Heartbeat 수신 시간
    pub last_heartbeat: SystemTime,
}

impl Member {
    /// 새 멤버 생성
    pub fn new(addr: SocketAddr) -> Self {
        let now = SystemTime::now();
        Self {
            addr,
            nickname: Nickname::random(),
            session_key: SessionKey::generate(),
            connected_at: now,
            status: MemberStatus::Connected,
            last_heartbeat: now,
        }
    }

    /// 연결 끊김 상태로 변경
    pub fn disconnect(&mut self) {
        self.status = MemberStatus::Disconnected;
    }

    /// 재접속 (상태를 Connected로 변경)
    pub fn reconnect(&mut self) {
        let now = SystemTime::now();
        self.status = MemberStatus::Connected;
        self.connected_at = now;
        self.last_heartbeat = now;
    }

    /// Heartbeat 시간 업데이트
    pub fn update_heartbeat(&mut self) {
        self.last_heartbeat = SystemTime::now();
    }

    /// Heartbeat 타임아웃 확인 (기본: 5분)
    pub fn is_heartbeat_timeout(&self, timeout_secs: u64) -> bool {
        if let Ok(elapsed) = self.last_heartbeat.elapsed() {
            elapsed.as_secs() > timeout_secs
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_token_generation() {
        let token1 = Token::generate();
        let token2 = Token::generate();
        assert_ne!(token1, token2); // 랜덤이므로 다름
        assert_eq!(token1.as_str().len(), 64); // 32바이트 = 64 hex chars
    }

    #[test]
    fn test_session_key_generation() {
        let key1 = SessionKey::generate();
        let key2 = SessionKey::generate();
        assert_ne!(key1, key2);
        assert_eq!(key1.as_str().len(), 64);
    }

    #[test]
    fn test_group_id_generation() {
        let id1 = GroupId::generate();
        let id2 = GroupId::generate();
        assert_ne!(id1, id2);
        assert_eq!(id1.as_str().len(), 32); // 16바이트 = 32 hex chars
    }

    #[test]
    fn test_nickname_random() {
        let nick = Nickname::random();
        assert!(nick.as_str().starts_with('#'));
    }

    #[test]
    fn test_member_creation() {
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let member = Member::new(addr);
        assert_eq!(member.addr, addr);
        assert_eq!(member.status, MemberStatus::Connected);
    }

    #[test]
    fn test_member_disconnect_reconnect() {
        let addr: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let mut member = Member::new(addr);

        member.disconnect();
        assert_eq!(member.status, MemberStatus::Disconnected);

        member.reconnect();
        assert_eq!(member.status, MemberStatus::Connected);
    }
}
