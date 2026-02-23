// File chunk transfer types

use crate::core::file::FileId;
use serde::{Deserialize, Serialize};

/// 청크 크기 (256 KB)
pub const CHUNK_SIZE: usize = 256 * 1024;

/// 파일 청크 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkRequest {
    /// 파일 ID
    pub file_id: FileId,
    /// 청크 인덱스
    pub chunk_index: u32,
}

/// 파일 청크 응답
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChunkResponse {
    /// 청크 데이터
    Chunk(FileChunk),
    /// 파일을 찾을 수 없음
    FileNotFound,
    /// 청크 인덱스가 범위를 벗어남
    InvalidChunkIndex,
    /// 에러
    Error(String),
}

/// 파일 청크
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChunk {
    /// 파일 ID
    pub file_id: FileId,
    /// 청크 인덱스
    pub chunk_index: u32,
    /// 전체 청크 수
    pub total_chunks: u32,
    /// 청크 데이터
    pub data: Vec<u8>,
}

impl FileChunk {
    /// 새 파일 청크 생성
    pub fn new(file_id: FileId, chunk_index: u32, total_chunks: u32, data: Vec<u8>) -> Self {
        Self {
            file_id,
            chunk_index,
            total_chunks,
            data,
        }
    }

    /// 청크 크기
    pub fn size(&self) -> usize {
        self.data.len()
    }

    /// 마지막 청크 여부
    pub fn is_last(&self) -> bool {
        self.chunk_index == self.total_chunks - 1
    }
}

/// 파일을 청크로 분할
#[allow(dead_code)]
pub fn split_file_to_chunks(file_data: &[u8]) -> Vec<Vec<u8>> {
    file_data
        .chunks(CHUNK_SIZE)
        .map(|chunk| chunk.to_vec())
        .collect()
}

/// 청크들을 하나의 파일로 결합
#[allow(dead_code)]
pub fn merge_chunks_to_file(chunks: &[Vec<u8>]) -> Vec<u8> {
    chunks.iter().flatten().copied().collect()
}

/// 파일의 전체 청크 수 계산
pub fn calculate_total_chunks(file_size: u64) -> u32 {
    ((file_size as f64) / (CHUNK_SIZE as f64)).ceil() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_and_merge() {
        let original_data = vec![1u8; 1024 * 1024]; // 1 MB
        let chunks = split_file_to_chunks(&original_data);

        // 256 KB 청크로 분할되어야 함 (1 MB / 256 KB = 4 chunks)
        assert_eq!(chunks.len(), 4);

        // 다시 병합
        let merged_data = merge_chunks_to_file(&chunks);
        assert_eq!(merged_data, original_data);
    }

    #[test]
    fn test_calculate_total_chunks() {
        // 256 KB = 1 chunk
        assert_eq!(calculate_total_chunks(256 * 1024), 1);

        // 512 KB = 2 chunks
        assert_eq!(calculate_total_chunks(512 * 1024), 2);

        // 300 KB = 2 chunks (올림)
        assert_eq!(calculate_total_chunks(300 * 1024), 2);

        // 1 MB = 4 chunks
        assert_eq!(calculate_total_chunks(1024 * 1024), 4);
    }

    #[test]
    fn test_file_chunk() {
        let file_id = FileId::generate();
        let data = vec![1, 2, 3, 4, 5];
        let chunk = FileChunk::new(file_id.clone(), 0, 2, data.clone());

        assert_eq!(chunk.file_id, file_id);
        assert_eq!(chunk.chunk_index, 0);
        assert_eq!(chunk.total_chunks, 2);
        assert_eq!(chunk.size(), 5);
        assert_eq!(chunk.is_last(), false);

        let last_chunk = FileChunk::new(file_id, 1, 2, data);
        assert_eq!(last_chunk.is_last(), true);
    }
}
