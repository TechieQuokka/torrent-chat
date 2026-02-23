// P2P file server (HTTP-based chunk serving)

use api::core::file::FileId;
use api::core::p2p::{calculate_total_chunks, ChunkResponse, FileChunk, CHUNK_SIZE};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info};

/// P2P 파일 서버 상태
#[derive(Clone)]
pub struct FileServerState {
    /// 파일 ID → 파일 경로 매핑
    files: Arc<RwLock<HashMap<String, PathBuf>>>,
}

impl FileServerState {
    /// 새 파일 서버 상태 생성
    pub fn new() -> Self {
        Self {
            files: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 파일 등록
    pub async fn register_file(&self, file_id: FileId, path: PathBuf) {
        let mut files = self.files.write().await;
        files.insert(file_id.as_str().to_string(), path);
    }

    /// 파일 조회
    pub async fn get_file_path(&self, file_id: &str) -> Option<PathBuf> {
        let files = self.files.read().await;
        files.get(file_id).cloned()
    }
}

/// 파일 청크 요청 핸들러
async fn get_chunk(
    State(state): State<FileServerState>,
    Path((file_id, chunk_index)): Path<(String, u32)>,
) -> impl IntoResponse {
    // 파일 경로 조회
    let file_path = match state.get_file_path(&file_id).await {
        Some(path) => path,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(ChunkResponse::FileNotFound),
            )
        }
    };

    // 파일 열기
    let mut file = match File::open(&file_path) {
        Ok(f) => f,
        Err(e) => {
            error!("Failed to open file {:?}: {}", file_path, e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChunkResponse::Error(format!("Failed to open file: {}", e))),
            );
        }
    };

    // 파일 크기 및 전체 청크 수 계산
    let file_size = match file.metadata() {
        Ok(meta) => meta.len(),
        Err(e) => {
            error!("Failed to get file metadata: {}", e);
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ChunkResponse::Error(format!(
                    "Failed to get file metadata: {}",
                    e
                ))),
            );
        }
    };

    let total_chunks = calculate_total_chunks(file_size);

    // 청크 인덱스 검증
    if chunk_index >= total_chunks {
        return (
            StatusCode::BAD_REQUEST,
            Json(ChunkResponse::InvalidChunkIndex),
        );
    }

    // 청크 위치로 이동
    let offset = (chunk_index as u64) * (CHUNK_SIZE as u64);
    if let Err(e) = file.seek(SeekFrom::Start(offset)) {
        error!("Failed to seek file: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChunkResponse::Error(format!("Failed to seek file: {}", e))),
        );
    }

    // 청크 크기 계산 (마지막 청크는 작을 수 있음)
    let chunk_size = if chunk_index == total_chunks - 1 {
        (file_size - offset) as usize
    } else {
        CHUNK_SIZE
    };

    // 청크 데이터 읽기
    let mut buffer = vec![0u8; chunk_size];
    if let Err(e) = file.read_exact(&mut buffer) {
        error!("Failed to read chunk: {}", e);
        return (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ChunkResponse::Error(format!("Failed to read chunk: {}", e))),
        );
    }

    // FileId 재생성
    let file_id_obj = FileId::from_str(&file_id);

    // 청크 응답 생성
    let chunk = FileChunk::new(file_id_obj, chunk_index, total_chunks, buffer);
    (StatusCode::OK, Json(ChunkResponse::Chunk(chunk)))
}

/// 파일 서버 관리자
pub struct FileServerManager {
    state: Arc<FileServerState>,
    server_running: Arc<tokio::sync::Mutex<bool>>,
    server_addr: SocketAddr,
}

impl FileServerManager {
    /// 새 파일 서버 관리자 생성
    pub fn new(port: u16) -> Self {
        let addr: SocketAddr = format!("0.0.0.0:{}", port).parse().unwrap();

        Self {
            state: Arc::new(FileServerState::new()),
            server_running: Arc::new(tokio::sync::Mutex::new(false)),
            server_addr: addr,
        }
    }

    /// 파일 서버 시작 (백그라운드)
    pub async fn start(&self) {
        let running = self.server_running.lock().await;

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

            let app = Router::new()
                .route("/chunk/{file_id}/{chunk_index}", get(get_chunk))
                .with_state((*state).clone());

            let listener = match tokio::net::TcpListener::bind(addr).await {
                Ok(l) => l,
                Err(e) => {
                    error!("Failed to bind to {}: {}", addr, e);
                    *running_flag.lock().await = false;
                    return;
                }
            };

            if let Err(e) = axum::serve(listener, app).await {
                error!("File server error: {}", e);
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

use std::sync::OnceLock;

/// 글로벌 파일 서버 관리자
static GLOBAL_FILE_SERVER: OnceLock<Arc<FileServerManager>> = OnceLock::new();

/// 글로벌 파일 서버 초기화
pub fn init_file_server(port: u16) -> Arc<FileServerManager> {
    GLOBAL_FILE_SERVER
        .get_or_init(|| Arc::new(FileServerManager::new(port)))
        .clone()
}
