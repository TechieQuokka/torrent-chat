// P2P file server management

use api::core::file::FileId;
use api::core::p2p::FileServerState;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

/// 파일 서버 관리자 (싱글톤)
pub struct FileServerManager {
    state: Arc<FileServerState>,
    server_running: Arc<Mutex<bool>>,
    server_addr: SocketAddr,
}

impl FileServerManager {
    /// 새 파일 서버 관리자 생성
    pub fn new(port: u16) -> Self {
        let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();

        Self {
            state: Arc::new(FileServerState::new()),
            server_running: Arc::new(Mutex::new(false)),
            server_addr: addr,
        }
    }

    /// 파일 서버 시작 (백그라운드)
    pub async fn start(&self) {
        let mut running = self.server_running.lock().await;

        if *running {
            info!("File server already running");
            return;
        }

        let state = self.state.clone();
        let addr = self.server_addr;
        let running_flag = self.server_running.clone();

        // 백그라운드에서 파일 서버 실행
        tokio::spawn(async move {
            info!("Starting P2P file server on {}", addr);
            *running_flag.lock().await = true;

            if let Err(e) = api::core::p2p::start_file_server(addr, (*state).clone()).await {
                eprintln!("File server error: {}", e);
            }

            *running_flag.lock().await = false;
        });

        // 서버 시작 대기
        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
    }

    /// 파일 등록
    pub async fn register_file(&self, file_id: FileId, path: PathBuf) {
        self.state.register_file(file_id, path).await;
    }

    /// 서버 주소 반환
    pub fn addr(&self) -> SocketAddr {
        self.server_addr
    }
}

/// 글로벌 파일 서버 관리자
static mut GLOBAL_FILE_SERVER: Option<Arc<FileServerManager>> = None;

/// 글로벌 파일 서버 초기화
pub fn init_file_server(port: u16) -> Arc<FileServerManager> {
    unsafe {
        if GLOBAL_FILE_SERVER.is_none() {
            GLOBAL_FILE_SERVER = Some(Arc::new(FileServerManager::new(port)));
        }
        GLOBAL_FILE_SERVER.as_ref().unwrap().clone()
    }
}

/// 글로벌 파일 서버 가져오기
pub fn get_file_server() -> Option<Arc<FileServerManager>> {
    unsafe { GLOBAL_FILE_SERVER.as_ref().cloned() }
}
