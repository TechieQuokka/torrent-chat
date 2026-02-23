use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::net::SocketAddr;
use std::path::PathBuf;

/// 공유 파일 정보
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharedFile {
    /// 파일 ID (고유 식별자)
    pub id: FileId,
    /// 파일명
    pub name: String,
    /// 파일 크기 (바이트)
    pub size: u64,
    /// 파일 경로 (로컬)
    pub path: PathBuf,
    /// 현재 피어 목록
    pub peers: HashSet<SocketAddr>,
}

impl SharedFile {
    /// 새 공유 파일 생성
    pub fn new(name: impl Into<String>, size: u64, path: PathBuf, initial_peer: SocketAddr) -> Self {
        let mut peers = HashSet::new();
        peers.insert(initial_peer);

        Self {
            id: FileId::generate(),
            name: name.into(),
            size,
            path,
            peers,
        }
    }

    /// 피어 추가
    pub fn add_peer(&mut self, peer: SocketAddr) {
        self.peers.insert(peer);
    }

    /// 피어 제거
    pub fn remove_peer(&mut self, peer: &SocketAddr) {
        self.peers.remove(peer);
    }

    /// 피어 수 반환
    pub fn peer_count(&self) -> usize {
        self.peers.len()
    }

    /// 피어가 없는지 확인
    pub fn has_no_peers(&self) -> bool {
        self.peers.is_empty()
    }

    /// 파일 크기를 사람이 읽기 쉬운 형식으로 변환
    ///
    /// 예: 4200000000 → "4.2 GB"
    pub fn format_size(&self) -> String {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;

        if self.size >= GB {
            format!("{:.1} GB", self.size as f64 / GB as f64)
        } else if self.size >= MB {
            format!("{:.1} MB", self.size as f64 / MB as f64)
        } else if self.size >= KB {
            format!("{:.1} KB", self.size as f64 / KB as f64)
        } else {
            format!("{} B", self.size)
        }
    }
}

/// 파일 ID (고유 식별자)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FileId(String);

impl FileId {
    /// 새로운 랜덤 파일 ID 생성
    pub fn generate() -> Self {
        use rand::RngExt;
        let mut rng = rand::rng();
        let mut random_bytes = [0u8; 16];
        rng.fill(&mut random_bytes);
        Self(hex::encode(random_bytes))
    }

    /// 파일 ID 문자열 참조
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// 문자열에서 파일 ID 생성
    pub fn from_str(s: &str) -> Self {
        Self(s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_file_creation() {
        let peer: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let file = SharedFile::new("movie.mp4", 4_200_000_000, PathBuf::from("/data/movie.mp4"), peer);

        assert_eq!(file.name, "movie.mp4");
        assert_eq!(file.size, 4_200_000_000);
        assert_eq!(file.peer_count(), 1);
        assert!(file.peers.contains(&peer));
    }

    #[test]
    fn test_peer_management() {
        let peer1: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let peer2: SocketAddr = "127.0.0.1:8081".parse().unwrap();
        let peer3: SocketAddr = "127.0.0.1:8082".parse().unwrap();

        let mut file = SharedFile::new("test.zip", 1000, PathBuf::from("/test.zip"), peer1);

        assert_eq!(file.peer_count(), 1);

        file.add_peer(peer2);
        assert_eq!(file.peer_count(), 2);

        file.add_peer(peer3);
        assert_eq!(file.peer_count(), 3);

        file.remove_peer(&peer2);
        assert_eq!(file.peer_count(), 2);
        assert!(!file.peers.contains(&peer2));
    }

    #[test]
    fn test_has_no_peers() {
        let peer: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let mut file = SharedFile::new("file.txt", 100, PathBuf::from("/file.txt"), peer);

        assert!(!file.has_no_peers());

        file.remove_peer(&peer);
        assert!(file.has_no_peers());
    }

    #[test]
    fn test_format_size() {
        let peer: SocketAddr = "127.0.0.1:8080".parse().unwrap();

        let file1 = SharedFile::new("small.txt", 512, PathBuf::from("/small.txt"), peer);
        assert_eq!(file1.format_size(), "512 B");

        let file2 = SharedFile::new("medium.txt", 2_300_000, PathBuf::from("/medium.txt"), peer);
        assert!(file2.format_size().starts_with("2."));
        assert!(file2.format_size().ends_with("MB"));

        let file3 = SharedFile::new("large.mp4", 4_200_000_000, PathBuf::from("/large.mp4"), peer);
        assert!(file3.format_size().starts_with("3.") || file3.format_size().starts_with("4."));
        assert!(file3.format_size().ends_with("GB"));
    }

    #[test]
    fn test_file_id_generation() {
        let id1 = FileId::generate();
        let id2 = FileId::generate();

        assert_ne!(id1, id2);
        assert_eq!(id1.as_str().len(), 32); // 16바이트 = 32 hex chars
    }
}
