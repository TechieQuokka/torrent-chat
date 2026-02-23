use crate::core::auth::Nickname;
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

/// 메시지 타입
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageType {
    /// 일반 채팅 메시지 (닉네임 + 내용)
    Chat { nickname: Nickname, content: String },
    /// 공지 메시지 (#Notification)
    Notification(String),
    /// 시스템 메시지 (입장/퇴장 등)
    System(String),
}

/// 채팅 메시지
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// 메시지 타입
    pub msg_type: MessageType,
    /// 전송 시간
    pub timestamp: SystemTime,
}

impl Message {
    /// 채팅 메시지 생성
    pub fn chat(nickname: Nickname, content: impl Into<String>) -> Self {
        Self {
            msg_type: MessageType::Chat {
                nickname,
                content: content.into(),
            },
            timestamp: SystemTime::now(),
        }
    }

    /// 공지 메시지 생성
    pub fn notification(content: impl Into<String>) -> Self {
        Self {
            msg_type: MessageType::Notification(content.into()),
            timestamp: SystemTime::now(),
        }
    }

    /// 시스템 메시지 생성
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            msg_type: MessageType::System(content.into()),
            timestamp: SystemTime::now(),
        }
    }

    /// 메시지를 표시 형식으로 변환
    ///
    /// 예: "#Michael 안녕하세요", "#Notification 파일 공유됨", "#System 입장"
    pub fn format(&self) -> String {
        match &self.msg_type {
            MessageType::Chat { nickname, content } => {
                format!("{} {}", nickname.as_str(), content)
            }
            MessageType::Notification(content) => {
                format!("#Notification {}", content)
            }
            MessageType::System(content) => {
                format!("#System {}", content)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chat_message() {
        let nickname = Nickname::random();
        let msg = Message::chat(nickname.clone(), "안녕하세요!");

        match &msg.msg_type {
            MessageType::Chat { nickname: n, content } => {
                assert_eq!(n, &nickname);
                assert_eq!(content, "안녕하세요!");
            }
            _ => panic!("Expected Chat message"),
        }

        assert!(msg.format().contains("안녕하세요!"));
    }

    #[test]
    fn test_notification_message() {
        let msg = Message::notification("새 파일 공유됨");

        match &msg.msg_type {
            MessageType::Notification(content) => {
                assert_eq!(content, "새 파일 공유됨");
            }
            _ => panic!("Expected Notification message"),
        }

        assert_eq!(msg.format(), "#Notification 새 파일 공유됨");
    }

    #[test]
    fn test_system_message() {
        let msg = Message::system("멤버 입장");

        match &msg.msg_type {
            MessageType::System(content) => {
                assert_eq!(content, "멤버 입장");
            }
            _ => panic!("Expected System message"),
        }

        assert_eq!(msg.format(), "#System 멤버 입장");
    }

    #[test]
    fn test_message_format() {
        let nickname = Nickname::random();
        let chat = Message::chat(nickname.clone(), "테스트");
        let notification = Message::notification("공지");
        let system = Message::system("시스템");

        assert!(chat.format().starts_with('#'));
        assert!(chat.format().contains("테스트"));

        assert!(notification.format().starts_with("#Notification"));
        assert!(system.format().starts_with("#System"));
    }
}
