use api::core::auth::{Nickname, SessionKey, Token};
use api::core::chat::Message;
use api::core::file::{FileId, SharedFile};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;

/// 클라이언트 → 서버 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    /// 토큰으로 인증 (최초 접속)
    Auth { token: Token },
    /// 세션 키로 재인증 (재접속)
    ReAuth { session_key: SessionKey },
    /// 채팅 메시지 전송
    Chat { content: String },
    /// 파일 공유 등록
    ShareFile {
        name: String,
        size: u64,
        path: PathBuf,
        /// P2P 파일 서버 주소
        peer_addr: SocketAddr,
    },
    /// 파일 목록 요청
    ListFiles,
    /// 파일 다운로드 피어로 등록
    JoinFilePeer { file_id: FileId },
    /// Heartbeat (연결 유지 확인)
    Heartbeat,
    /// 서버 상태 조회
    GetStatus,
    /// 멤버 목록 조회
    GetMembers,
    /// 서버 종료 (방장 전용)
    Shutdown,
}

/// 서버 상태 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerStatus {
    pub total_members: usize,
    pub connected_members: usize,
    pub shared_files: usize,
    pub uptime_secs: u64,
}

/// 멤버 정보 (간략)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub nickname: String,
    pub addr: String,
    pub connected: bool,
}

/// 서버 → 클라이언트 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    /// 인증 성공
    AuthSuccess {
        session_key: SessionKey,
        nickname: Nickname,
    },
    /// 인증 실패
    AuthFailed { reason: String },
    /// 채팅 메시지 (브로드캐스트)
    Chat(Message),
    /// 파일 목록 응답
    FileList(Vec<SharedFile>),
    /// 공지 메시지
    Notification(String),
    /// 에러 메시지
    Error(String),
    /// Heartbeat 응답
    Pong,
    /// 서버 상태 응답
    Status(ServerStatus),
    /// 멤버 목록 응답
    Members(Vec<MemberInfo>),
    /// 서버 종료 확인
    ShuttingDown,
}

/// WebSocket 연결 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    /// 연결됨, 인증 대기
    Unauthenticated,
    /// 인증 완료
    Authenticated,
}

/// WebSocket 연결 정보
pub struct Connection {
    pub addr: SocketAddr,
    pub state: ConnectionState,
    pub session_key: Option<SessionKey>,
}

impl Connection {
    pub fn new(addr: SocketAddr) -> Self {
        Self {
            addr,
            state: ConnectionState::Unauthenticated,
            session_key: None,
        }
    }

    pub fn authenticate(&mut self, session_key: SessionKey) {
        self.session_key = Some(session_key);
        self.state = ConnectionState::Authenticated;
    }

    pub fn is_authenticated(&self) -> bool {
        self.state == ConnectionState::Authenticated
    }
}
