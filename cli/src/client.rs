use api::core::auth::{Nickname, SessionKey, Token};
use api::core::chat::Message;
use api::core::file::{FileId, SharedFile};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
use tracing::{error, info};

/// 클라이언트 → 서버 메시지 (server/protocol.rs와 동일)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ClientMessage {
    Auth { token: Token },
    ReAuth { session_key: SessionKey },
    Chat { content: String },
    ShareFile {
        name: String,
        size: u64,
        path: PathBuf,
        peer_addr: SocketAddr,
    },
    ListFiles,
    JoinFilePeer { file_id: FileId },
    Heartbeat,
    GetStatus,
    GetMembers,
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

/// 멤버 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberInfo {
    pub nickname: String,
    pub addr: String,
    pub connected: bool,
}

/// 서버 → 클라이언트 메시지 (server/protocol.rs와 동일)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServerMessage {
    AuthSuccess {
        session_key: SessionKey,
        nickname: Nickname,
    },
    AuthFailed {
        reason: String,
    },
    Chat(Message),
    FileList(Vec<SharedFile>),
    Notification(String),
    Error(String),
    Pong,
    Status(ServerStatus),
    Members(Vec<MemberInfo>),
    ShuttingDown,
}

/// WebSocket 클라이언트
pub struct Client {
    url: String,
}

impl Client {
    /// 새 클라이언트 생성
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }

    /// 서버에 연결하고 메시지 전송
    pub async fn send_message(&self, msg: ClientMessage) -> Result<ServerMessage, String> {
        // WebSocket 연결
        let (ws_stream, _) = connect_async(&self.url)
            .await
            .map_err(|e| format!("Failed to connect: {}", e))?;

        let (mut write, mut read) = ws_stream.split();

        // 메시지 전송
        let json = serde_json::to_string(&msg).map_err(|e| format!("Serialization error: {}", e))?;
        write
            .send(WsMessage::Text(json.into()))
            .await
            .map_err(|e| format!("Failed to send: {}", e))?;

        // 응답 수신
        if let Some(response) = read.next().await {
            let msg = response.map_err(|e| format!("Failed to receive: {}", e))?;
            if let WsMessage::Text(text) = msg {
                let server_msg: ServerMessage = serde_json::from_str(&text)
                    .map_err(|e| format!("Deserialization error: {}", e))?;
                return Ok(server_msg);
            }
        }

        Err("No response from server".to_string())
    }

    /// 서버에 연결하고 메시지 수신 대기 (listen 용)
    pub async fn listen(&self) -> Result<(), String> {
        let (ws_stream, _) = connect_async(&self.url)
            .await
            .map_err(|e| format!("Failed to connect: {}", e))?;

        let (write, mut read) = ws_stream.split();

        info!("Listening for messages...");

        // Writer를 Arc<Mutex>로 감싸서 heartbeat 태스크와 공유
        let write = Arc::new(tokio::sync::Mutex::new(write));
        let write_clone = write.clone();

        // Heartbeat 전송 태스크 (4분마다 전송)
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(240)); // 4분 = 240초
            loop {
                ticker.tick().await;

                let heartbeat_msg = ClientMessage::Heartbeat;
                if let Ok(json) = serde_json::to_string(&heartbeat_msg) {
                    let mut writer = write_clone.lock().await;
                    if writer.send(WsMessage::Text(json.into())).await.is_err() {
                        break;
                    }
                    info!("Heartbeat sent");
                }
            }
        });

        // 메시지 수신 루프
        while let Some(msg) = read.next().await {
            match msg {
                Ok(WsMessage::Text(text)) => {
                    // 서버 메시지 파싱
                    match serde_json::from_str::<ServerMessage>(&text) {
                        Ok(server_msg) => {
                            // 메시지 출력
                            match server_msg {
                                ServerMessage::Chat(chat_msg) => {
                                    println!("{}", chat_msg.format());
                                }
                                ServerMessage::Notification(notif) => {
                                    println!("#Notification {}", notif);
                                }
                                ServerMessage::Error(err) => {
                                    error!("Error: {}", err);
                                }
                                ServerMessage::Pong => {
                                    // Heartbeat 응답 수신 (로그만 출력)
                                    info!("Heartbeat acknowledged");
                                }
                                _ => {
                                    info!("Received: {:?}", server_msg);
                                }
                            }
                        }
                        Err(e) => {
                            error!("Failed to parse message: {}", e);
                        }
                    }
                }
                Ok(WsMessage::Close(_)) => {
                    info!("Connection closed");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }
}
