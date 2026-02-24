use crate::client::{Client, ClientMessage, ServerMessage};
use crate::config::Config;
use api::core::auth::InviteFile;
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing::{error, info};

/// 8자리 랜덤 영숫자 해시 생성
fn generate_hash() -> String {
    use rand::RngExt;
    use rand::distr::Alphanumeric;

    rand::rng()
        .sample_iter(&Alphanumeric)
        .take(8)
        .map(char::from)
        .collect()
}

/// 초대 파일 생성 요청
#[derive(Debug, Serialize, Deserialize)]
struct InviteRequest {
    local_addr: SocketAddr,
    private_addr: SocketAddr,
    public_addr: Option<SocketAddr>,
}

/// 초대 파일 생성 응답
#[derive(Debug, Serialize, Deserialize)]
struct InviteResponse {
    invite_data: Vec<u8>,
    token: String,
}

/// join 명령어 - .ryu 파일로 접속
pub async fn join(file_path: PathBuf) -> Result<(), String> {
    info!("Reading invite file: {:?}", file_path);

    // .ryu 파일 읽기
    let bytes = fs::read(&file_path).map_err(|e| format!("Failed to read invite file: {}", e))?;

    // InviteFile 역직렬화
    let invite = InviteFile::from_bytes(&bytes)
        .map_err(|e| format!("Failed to parse invite file: {}", e))?;

    // 접속할 주소 선택
    let addrs = invite.select_addr();
    info!("Trying addresses: {:?}", addrs);

    // 첫 번째 주소로 연결 시도
    let addr = addrs
        .first()
        .ok_or("No valid address in invite file")?;

    let url = format!("ws://{}/ws", addr);
    let client = Client::new(url);

    // 인증 메시지 전송
    let auth_msg = ClientMessage::Auth {
        token: invite.token.clone(),
    };

    match client.send_message(auth_msg).await? {
        ServerMessage::AuthSuccess {
            session_key,
            nickname,
        } => {
            info!("Authentication successful!");
            println!("✓ Welcome! Your nickname: {}", nickname.as_str());
            println!("✓ Session key: {}", session_key.as_str());

            // 세션 키 자동 저장
            let mut config = Config::load();
            config.set_session_key(Some(session_key.as_str().to_string()));
            if let Err(e) = config.save() {
                error!("Failed to save session key: {}", e);
            } else {
                println!("✓ Session key saved for auto-reconnect");
            }

            Ok(())
        }
        ServerMessage::AuthFailed { reason } => Err(format!("Authentication failed: {}", reason)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// rejoin 명령어 - 세션 키로 재접속
pub async fn rejoin(session_key_str: String, server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);

    // 세션 키 파싱 (SessionKey는 내부적으로 String을 감싸고 있음)
    // 임시로 serde_json을 사용하여 직렬화/역직렬화
    let session_key: api::core::auth::SessionKey = serde_json::from_str(&format!("\"{}\"", session_key_str))
        .map_err(|e| format!("Invalid session key format: {}", e))?;

    let msg = ClientMessage::ReAuth { session_key };

    match client.send_message(msg).await? {
        ServerMessage::AuthSuccess {
            session_key,
            nickname,
        } => {
            println!("✓ Re-authenticated successfully!");
            println!("  Nickname: {}", nickname.as_str());
            println!("  Session key: {}", session_key.as_str());

            // 세션 키 자동 저장
            let mut config = Config::load();
            config.set_session_key(Some(session_key.as_str().to_string()));
            if let Err(e) = config.save() {
                error!("Failed to save session key: {}", e);
            } else {
                println!("✓ Session key saved");
            }

            Ok(())
        }
        ServerMessage::AuthFailed { reason } => Err(format!("Re-authentication failed: {}", reason)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// send 명령어 - 메시지 전송
pub async fn send(message: String, server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);

    // 먼저 인증 필요 (세션 키 필요)
    // TODO: 세션 키 저장 및 로드 로직 필요

    let msg = ClientMessage::Chat { content: message };

    match client.send_message(msg).await? {
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => {
            info!("Message sent: {:?}", other);
            Ok(())
        }
    }
}

/// listen 명령어 - 메시지 수신 대기
pub async fn listen(server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);

    // 연결하고 메시지 수신 대기
    client.listen().await
}

/// list 명령어 - 파일 목록 조회
pub async fn list_files(server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);

    let msg = ClientMessage::ListFiles;

    match client.send_message(msg).await? {
        ServerMessage::FileList(files) => {
            println!("\n공유 파일 목록");
            println!("─────────────────────────────────────");

            if files.is_empty() {
                println!("(공유된 파일이 없습니다)");
            } else {
                for (i, file) in files.iter().enumerate() {
                    println!(
                        "[{}] {}   {}   피어: {}",
                        i + 1,
                        file.name,
                        file.format_size(),
                        file.peer_count()
                    );
                }
            }

            println!("─────────────────────────────────────\n");
            Ok(())
        }
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// invite 명령어 - 초대 파일 생성
pub async fn create_invite(server_addr: SocketAddr) -> Result<(), String> {
    // HTTP 요청으로 초대 파일 생성
    let url = format!("http://{}/invite", server_addr);

    let req = InviteRequest {
        local_addr: "127.0.0.1:3000".parse().unwrap(),
        private_addr: server_addr,
        public_addr: None, // TODO: 공인 IP 조회
    };

    let client = reqwest::Client::new();
    let response = client
        .post(&url)
        .json(&req)
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    let invite_resp: InviteResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    // 파일로 저장 (8자리 랜덤 해시 사용)
    let filename = format!("invite-{}.ryu", generate_hash());
    fs::write(&filename, &invite_resp.invite_data)
        .map_err(|e| format!("Failed to write invite file: {}", e))?;

    println!("초대 파일 생성 완료: {}", filename);
    println!("멤버에게 이 파일을 전달하세요.");
    println!("※ 1회용입니다. 1명만 사용 가능합니다.");

    Ok(())
}

/// share 명령어 - 파일 공유
pub async fn share_file(file_path: PathBuf, server_url: String) -> Result<(), String> {
    use api::core::file::FileId;

    // P2P 파일 서버 초기화 및 시작
    let file_server = crate::file_server::init_file_server(4000);
    file_server.start().await;

    let client = Client::new(server_url);

    // 파일 정보 확인
    let metadata = fs::metadata(&file_path)
        .map_err(|e| format!("Failed to read file metadata: {}", e))?;

    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Invalid file name")?
        .to_string();

    // 파일 ID 생성 및 파일 서버에 등록
    let file_id = FileId::generate();
    file_server.register_file(file_id.clone(), file_path.clone()).await;

    let msg = ClientMessage::ShareFile {
        name: file_name.clone(),
        size: metadata.len(),
        path: file_path.clone(),
        peer_addr: file_server.addr(),
    };

    match client.send_message(msg).await? {
        ServerMessage::Notification(notif) => {
            println!("{}", notif);
            println!("P2P file server running on {}", file_server.addr());
            info!("File shared successfully: {}", file_name);
            Ok(())
        }
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// status 명령어 - 서버 상태 조회
pub async fn get_status(server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);
    let msg = ClientMessage::GetStatus;

    match client.send_message(msg).await? {
        ServerMessage::Status(status) => {
            println!("\n서버 상태");
            println!("─────────────────────────────────────");
            println!("  전체 멤버:     {}", status.total_members);
            println!("  접속 중:       {}", status.connected_members);
            println!("  공유 파일:     {}", status.shared_files);
            println!("  가동 시간:     {}초", status.uptime_secs);
            println!("─────────────────────────────────────\n");
            Ok(())
        }
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// members 명령어 - 멤버 목록 조회
pub async fn get_members(server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);
    let msg = ClientMessage::GetMembers;

    match client.send_message(msg).await? {
        ServerMessage::Members(members) => {
            println!("\n멤버 목록");
            println!("─────────────────────────────────────");

            if members.is_empty() {
                println!("(멤버가 없습니다)");
            } else {
                for (i, member) in members.iter().enumerate() {
                    let status = if member.connected { "접속" } else { "끊김" };
                    println!(
                        "[{}] {}  {}  ({})",
                        i + 1,
                        member.nickname,
                        status,
                        member.addr
                    );
                }
            }

            println!("─────────────────────────────────────\n");
            Ok(())
        }
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// stop 명령어 - 서버 종료
pub async fn stop_server(server_url: String) -> Result<(), String> {
    let client = Client::new(server_url);
    let msg = ClientMessage::Shutdown;

    match client.send_message(msg).await? {
        ServerMessage::ShuttingDown => {
            println!("✓ Server is shutting down...");
            Ok(())
        }
        ServerMessage::Error(err) => Err(format!("Server error: {}", err)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// download 명령어 - 파일 다운로드 (P2P)
pub async fn download_file(
    file_id: String,
    output_dir: PathBuf,
    server_url: String,
) -> Result<(), String> {
    // 파일 목록 조회
    let client = Client::new(server_url.clone());
    let msg = ClientMessage::ListFiles;

    let files = match client.send_message(msg).await? {
        ServerMessage::FileList(files) => files,
        ServerMessage::Error(err) => return Err(format!("Server error: {}", err)),
        other => return Err(format!("Unexpected response: {:?}", other)),
    };

    // 파일 ID로 파일 찾기
    let file = files
        .iter()
        .find(|f| f.id.as_str() == file_id)
        .ok_or_else(|| format!("File not found: {}", file_id))?;

    println!("Downloading: {}", file.name);
    println!("Size: {}", file.format_size());
    println!("Peers: {}", file.peer_count());

    // 피어 목록 추출
    let peers: Vec<std::net::SocketAddr> = file.peers.iter().copied().collect();

    if peers.is_empty() {
        return Err("No peers available for this file".to_string());
    }

    println!("Starting P2P download from {} peer(s)...\n", peers.len());

    // P2P 다운로드 실행
    crate::download::download_file_from_peers(file, &peers, output_dir.clone()).await?;

    println!("✓ Download complete: {:?}", output_dir.join(&file.name));
    Ok(())
}

/// share dir 명령어 - 디렉토리 공유
pub async fn share_directory(dir_path: PathBuf, server_url: String) -> Result<(), String> {
    use std::fs;

    // 디렉토리 확인
    let metadata = fs::metadata(&dir_path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    if !metadata.is_dir() {
        return Err("Path is not a directory".to_string());
    }

    // 디렉토리 내 모든 파일 찾기
    let entries = fs::read_dir(&dir_path)
        .map_err(|e| format!("Failed to read directory contents: {}", e))?;

    let mut shared_count = 0;
    let mut failed_count = 0;

    println!("Sharing files from directory: {:?}", dir_path);

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Failed to read entry: {}", e);
                failed_count += 1;
                continue;
            }
        };

        let path = entry.path();

        // 파일만 공유 (하위 디렉토리는 건너뛰기)
        if path.is_file() {
            match share_file(path.clone(), server_url.clone()).await {
                Ok(_) => {
                    shared_count += 1;
                }
                Err(e) => {
                    eprintln!("Failed to share {:?}: {}", path, e);
                    failed_count += 1;
                }
            }
        }
    }

    println!("\n✓ Shared {} files", shared_count);
    if failed_count > 0 {
        println!("⚠ Failed to share {} files", failed_count);
    }

    Ok(())
}
