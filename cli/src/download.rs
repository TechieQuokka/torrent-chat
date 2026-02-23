// P2P file download client

use api::core::file::{FileId, SharedFile};
use api::core::p2p::{calculate_total_chunks, ChunkResponse};
use std::fs::{self, File};
use std::io::Write;
use std::net::SocketAddr;
use std::path::PathBuf;
use tracing::{error, info};

/// 파일 다운로드 (P2P)
pub async fn download_file_from_peers(
    file: &SharedFile,
    peers: &[SocketAddr],
    output_dir: PathBuf,
) -> Result<(), String> {
    // 출력 디렉토리 생성
    fs::create_dir_all(&output_dir)
        .map_err(|e| format!("Failed to create output directory: {}", e))?;

    let output_path = output_dir.join(&file.name);
    let total_chunks = calculate_total_chunks(file.size);

    info!(
        "Downloading {} ({} chunks) from {} peers",
        file.name,
        total_chunks,
        peers.len()
    );

    // 모든 청크 다운로드
    let mut all_chunks = Vec::new();

    for chunk_index in 0..total_chunks {
        let chunk_data = download_chunk(&file.id, chunk_index, peers).await?;
        all_chunks.push(chunk_data);

        // 진행률 표시
        let progress = ((chunk_index + 1) as f64 / total_chunks as f64) * 100.0;
        print!("\rProgress: {:.1}%", progress);
        std::io::stdout().flush().unwrap();
    }

    println!(); // 줄바꿈

    // 모든 청크를 파일로 병합
    let mut output_file = File::create(&output_path)
        .map_err(|e| format!("Failed to create output file: {}", e))?;

    for chunk_data in &all_chunks {
        output_file
            .write_all(chunk_data)
            .map_err(|e| format!("Failed to write chunk: {}", e))?;
    }

    info!("Download complete: {:?}", output_path);
    Ok(())
}

/// 단일 청크 다운로드 (여러 피어 시도)
async fn download_chunk(
    file_id: &FileId,
    chunk_index: u32,
    peers: &[SocketAddr],
) -> Result<Vec<u8>, String> {
    // 피어들을 순서대로 시도
    for peer in peers {
        match try_download_chunk_from_peer(file_id, chunk_index, *peer).await {
            Ok(data) => return Ok(data),
            Err(e) => {
                error!(
                    "Failed to download chunk {} from peer {}: {}",
                    chunk_index, peer, e
                );
                // 다음 피어 시도
                continue;
            }
        }
    }

    Err(format!(
        "Failed to download chunk {} from all peers",
        chunk_index
    ))
}

/// 특정 피어로부터 청크 다운로드
async fn try_download_chunk_from_peer(
    file_id: &FileId,
    chunk_index: u32,
    peer: SocketAddr,
) -> Result<Vec<u8>, String> {
    let url = format!("http://{}/chunk/{}/{}", peer, file_id.as_str(), chunk_index);

    let client = reqwest::Client::new();
    let response = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("HTTP request failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("HTTP error: {}", response.status()));
    }

    let chunk_response: ChunkResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse response: {}", e))?;

    match chunk_response {
        ChunkResponse::Chunk(chunk) => Ok(chunk.data),
        ChunkResponse::FileNotFound => Err("File not found".to_string()),
        ChunkResponse::InvalidChunkIndex => Err("Invalid chunk index".to_string()),
        ChunkResponse::Error(e) => Err(format!("Server error: {}", e)),
    }
}
