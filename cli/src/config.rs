// Configuration management

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// 클라이언트 설정
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// 서버 WebSocket URL
    pub server_url: String,
    /// 세션 키 (재접속용)
    pub session_key: Option<String>,
}

impl Config {
    /// 기본 설정
    pub fn default() -> Self {
        Self {
            server_url: "ws://127.0.0.1:3000/ws".to_string(),
            session_key: None,
        }
    }

    /// 설정 파일 경로
    fn config_path() -> PathBuf {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        home.join(".torrent-chat.json")
    }

    /// 설정 로드
    pub fn load() -> Self {
        let path = Self::config_path();

        if !path.exists() {
            return Self::default();
        }

        match fs::read_to_string(&path) {
            Ok(content) => serde_json::from_str(&content).unwrap_or_else(|_| Self::default()),
            Err(_) => Self::default(),
        }
    }

    /// 설정 저장
    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        let content =
            serde_json::to_string_pretty(self).map_err(|e| format!("Serialization error: {}", e))?;

        fs::write(&path, content).map_err(|e| format!("Failed to write config: {}", e))?;

        Ok(())
    }

    /// 서버 URL 업데이트
    #[allow(dead_code)]
    pub fn set_server_url(&mut self, url: String) {
        self.server_url = url;
    }

    /// 세션 키 업데이트
    pub fn set_session_key(&mut self, key: Option<String>) {
        self.session_key = key;
    }
}
