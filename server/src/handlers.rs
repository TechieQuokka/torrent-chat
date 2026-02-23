use crate::protocol::{ClientMessage, Connection, ServerMessage};
use crate::state::ServerState;
use api::core::auth::InviteFile;
use api::core::chat::Message;
use api::core::file::SharedFile;
use axum::extract::ws::{WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use futures_util::stream::StreamExt;
use futures_util::SinkExt;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::{error, info, warn};

/// 초대 파일 생성 요청
#[derive(Debug, Serialize, Deserialize)]
pub struct InviteRequest {
    pub local_addr: SocketAddr,
    pub private_addr: SocketAddr,
    pub public_addr: Option<SocketAddr>,
}

/// 초대 파일 생성 응답
#[derive(Debug, Serialize, Deserialize)]
pub struct InviteResponse {
    pub invite_data: Vec<u8>, // .ryu 파일 바이너리 데이터
    pub token: String,
}

/// HTTP 초대 파일 생성 핸들러
pub async fn create_invite(
    State(state): State<ServerState>,
    Json(req): Json<InviteRequest>,
) -> impl IntoResponse {
    // 토큰 발급
    match state.issue_token().await {
        Ok(token) => {
            // InviteFile 생성
            let group_id = state.group_id().await;
            let invite = InviteFile::new(
                req.local_addr,
                req.private_addr,
                req.public_addr,
                token.clone(),
                group_id,
            );

            // 바이너리 직렬화
            match invite.to_bytes() {
                Ok(bytes) => {
                    info!("Invite file created");
                    (
                        StatusCode::OK,
                        Json(InviteResponse {
                            invite_data: bytes,
                            token: token.as_str().to_string(),
                        }),
                    )
                }
                Err(e) => {
                    error!("Failed to serialize invite file: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(InviteResponse {
                            invite_data: vec![],
                            token: String::new(),
                        }),
                    )
                }
            }
        }
        Err(e) => {
            warn!("Failed to issue token: {}", e);
            (
                StatusCode::BAD_REQUEST,
                Json(InviteResponse {
                    invite_data: vec![],
                    token: String::new(),
                }),
            )
        }
    }
}

/// WebSocket 연결 핸들러
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<ServerState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
) -> Response {
    info!("New WebSocket connection from {}", addr);
    ws.on_upgrade(move |socket| handle_socket(socket, state, addr))
}

/// WebSocket 소켓 처리
async fn handle_socket(socket: WebSocket, state: ServerState, addr: SocketAddr) {
    let (sender, mut receiver) = socket.split();
    let mut conn = Connection::new(addr);

    // 브로드캐스트 채널 구독
    let mut broadcast_rx = state.subscribe();

    // sender를 Arc<Mutex>로 감싸서 공유
    let sender = Arc::new(tokio::sync::Mutex::new(sender));
    let sender_clone = sender.clone();

    // 브로드캐스트 메시지를 클라이언트로 전송하는 태스크
    let broadcast_task = tokio::spawn(async move {
        while let Ok(msg) = broadcast_rx.recv().await {
            let server_msg = crate::protocol::ServerMessage::Chat(msg);
            if let Ok(json) = serde_json::to_string(&server_msg) {
                let mut sender = sender_clone.lock().await;
                if sender
                    .send(axum::extract::ws::Message::Text(json.into()))
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
    });

    // 메시지 수신 루프
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(axum::extract::ws::Message::Text(text)) => {
                // JSON 파싱
                match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(client_msg) => {
                        // 메시지 처리
                        if let Some(response) = handle_client_message(
                            client_msg,
                            &mut conn,
                            &state,
                        )
                        .await
                        {
                            // 응답 전송
                            if let Ok(json) = serde_json::to_string(&response) {
                                let mut sender = sender.lock().await;
                                if let Err(e) = sender
                                    .send(axum::extract::ws::Message::Text(json.into()))
                                    .await
                                {
                                    error!("Failed to send message: {}", e);
                                    break;
                                }
                            }
                        }
                    }
                    Err(e) => {
                        warn!("Failed to parse message: {}", e);
                        let error_msg = ServerMessage::Error(format!("Invalid message: {}", e));
                        if let Ok(json) = serde_json::to_string(&error_msg) {
                            let mut sender = sender.lock().await;
                            let _ = sender.send(axum::extract::ws::Message::Text(json.into())).await;
                        }
                    }
                }
            }
            Ok(axum::extract::ws::Message::Close(_)) => {
                info!("Client {} closed connection", addr);
                break;
            }
            Err(e) => {
                error!("WebSocket error: {}", e);
                break;
            }
            _ => {}
        }
    }

    // 브로드캐스트 태스크 종료
    broadcast_task.abort();

    // 연결 종료 처리
    if conn.is_authenticated() {
        // 퇴장 공지 브로드캐스트
        let members = state.connected_members().await;
        if let Some(member) = members.iter().find(|m| m.addr == addr) {
            let leave_msg = Message::system(format!("{} 퇴장", member.nickname.as_str()));
            let _ = state.broadcast(leave_msg);
        }

        state.disconnect_member(&addr).await;
        info!("Client {} disconnected", addr);
    }
}

/// 클라이언트 메시지 처리
async fn handle_client_message(
    msg: ClientMessage,
    conn: &mut Connection,
    state: &ServerState,
) -> Option<ServerMessage> {
    match msg {
        // 토큰 인증
        ClientMessage::Auth { token } => {
            match state.authenticate_with_token(&token, conn.addr).await {
                Ok(member) => {
                    conn.authenticate(member.session_key.clone());
                    info!("Client {} authenticated as {}", conn.addr, member.nickname.as_str());

                    // 입장 공지 브로드캐스트
                    let join_msg = Message::system(format!("{} 입장", member.nickname.as_str()));
                    let _ = state.broadcast(join_msg);

                    Some(ServerMessage::AuthSuccess {
                        session_key: member.session_key.clone(),
                        nickname: member.nickname.clone(),
                    })
                }
                Err(e) => {
                    warn!("Authentication failed for {}: {}", conn.addr, e);
                    Some(ServerMessage::AuthFailed { reason: e })
                }
            }
        }

        // 세션 키 재인증
        ClientMessage::ReAuth { session_key } => {
            match state.authenticate_with_session(&session_key, conn.addr).await {
                Ok(member) => {
                    conn.authenticate(session_key);
                    info!("Client {} re-authenticated as {}", conn.addr, member.nickname.as_str());

                    // 재입장 공지 브로드캐스트
                    let rejoin_msg = Message::system(format!("{} 재입장", member.nickname.as_str()));
                    let _ = state.broadcast(rejoin_msg);

                    Some(ServerMessage::AuthSuccess {
                        session_key: member.session_key.clone(),
                        nickname: member.nickname.clone(),
                    })
                }
                Err(e) => {
                    warn!("Re-authentication failed for {}: {}", conn.addr, e);
                    Some(ServerMessage::AuthFailed { reason: e })
                }
            }
        }

        // 채팅 메시지 (인증 필요)
        ClientMessage::Chat { content } => {
            if !conn.is_authenticated() {
                return Some(ServerMessage::Error("Not authenticated".to_string()));
            }

            // 멤버 정보 조회 (닉네임 가져오기)
            let members = state.connected_members().await;
            let member = members.iter().find(|m| m.addr == conn.addr);

            if let Some(member) = member {
                // 채팅 메시지 생성
                let msg = Message::chat(member.nickname.clone(), content.clone());

                // 브로드캐스트
                if let Err(e) = state.broadcast(msg) {
                    error!("Failed to broadcast: {}", e);
                }

                info!("Chat from {}: {}", member.nickname.as_str(), content);
            }

            None
        }

        // 파일 공유 등록 (인증 필요)
        ClientMessage::ShareFile { name, size, path, peer_addr } => {
            if !conn.is_authenticated() {
                return Some(ServerMessage::Error("Not authenticated".to_string()));
            }

            let file = SharedFile::new(name.clone(), size, path.clone(), peer_addr);
            let formatted_size = file.format_size();
            state.add_shared_file(file).await;

            // 파일 공유 공지 브로드캐스트
            let notif_msg = Message::notification(format!("새 파일 공유됨: {} ({})", name, formatted_size));
            let _ = state.broadcast(notif_msg);

            info!("File shared by {} (peer: {}): {} ({} bytes)", conn.addr, peer_addr, name, size);
            Some(ServerMessage::Notification(format!("File shared: {}", name)))
        }

        // 파일 목록 조회 (인증 필요)
        ClientMessage::ListFiles => {
            if !conn.is_authenticated() {
                return Some(ServerMessage::Error("Not authenticated".to_string()));
            }

            let files = state.list_shared_files().await;
            Some(ServerMessage::FileList(files))
        }

        // 파일 피어 참여 (인증 필요)
        ClientMessage::JoinFilePeer { file_id } => {
            if !conn.is_authenticated() {
                return Some(ServerMessage::Error("Not authenticated".to_string()));
            }

            state.add_file_peer(&file_id, conn.addr).await;
            info!("Client {} joined as peer for file {:?}", conn.addr, file_id.as_str());
            None
        }

        // Heartbeat 처리 (인증 필요)
        ClientMessage::Heartbeat => {
            if !conn.is_authenticated() {
                return Some(ServerMessage::Error("Not authenticated".to_string()));
            }

            // Heartbeat 시간 업데이트
            state.update_member_heartbeat(&conn.addr).await;

            // Pong 응답
            Some(ServerMessage::Pong)
        }

        // 서버 상태 조회
        ClientMessage::GetStatus => {
            use crate::protocol::ServerStatus;

            let total = state.total_members().await;
            let connected = state.connected_members().await.len();
            let files = state.list_shared_files().await.len();
            let uptime = state.uptime_secs().await;

            Some(ServerMessage::Status(ServerStatus {
                total_members: total,
                connected_members: connected,
                shared_files: files,
                uptime_secs: uptime,
            }))
        }

        // 멤버 목록 조회
        ClientMessage::GetMembers => {
            use crate::protocol::MemberInfo;

            let members = state.all_members().await;
            let member_list: Vec<MemberInfo> = members
                .iter()
                .map(|m| MemberInfo {
                    nickname: m.nickname.as_str().to_string(),
                    addr: m.addr.to_string(),
                    connected: m.status == api::core::auth::MemberStatus::Connected,
                })
                .collect();

            Some(ServerMessage::Members(member_list))
        }

        // 서버 종료 (추후 권한 체크 필요)
        ClientMessage::Shutdown => {
            warn!("Shutdown request received from {}", conn.addr);

            // 종료 신호 전송
            if let Err(e) = state.trigger_shutdown() {
                error!("Failed to trigger shutdown: {}", e);
                return Some(ServerMessage::Error("Failed to shutdown".to_string()));
            }

            // 모든 클라이언트에게 종료 공지
            let shutdown_msg = api::core::chat::Message::system("Server is shutting down...".to_string());
            let _ = state.broadcast(shutdown_msg);

            Some(ServerMessage::ShuttingDown)
        }
    }
}
