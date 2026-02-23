use super::types::{GroupId, Token};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

/// .ryu 초대 파일 구조
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InviteFile {
    /// 로컬 IP/port (127.0.0.1)
    pub local_addr: SocketAddr,
    /// 사설 IP/port (192.168.x.x)
    pub private_addr: SocketAddr,
    /// 공인 IP/port (optional, 외부 조회 실패 시 None)
    pub public_addr: Option<SocketAddr>,
    /// 1회용 인증 토큰
    pub token: Token,
    /// 그룹 식별자
    pub group_id: GroupId,
}

impl InviteFile {
    /// 새 초대 파일 생성 (토큰 포함)
    pub fn new(
        local_addr: SocketAddr,
        private_addr: SocketAddr,
        public_addr: Option<SocketAddr>,
        token: Token,
        group_id: GroupId,
    ) -> Self {
        Self {
            local_addr,
            private_addr,
            public_addr,
            token,
            group_id,
        }
    }

    /// 바이너리로 직렬화 (암호화된 .ryu 파일 생성)
    pub fn to_bytes(&self) -> Result<Vec<u8>, bincode::Error> {
        bincode::serialize(self)
    }

    /// 바이너리에서 역직렬화
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, bincode::Error> {
        bincode::deserialize(bytes)
    }

    /// 접속 시도 시 적절한 주소 선택
    ///
    /// 우선순위: 로컬 → 사설 → 공인
    pub fn select_addr(&self) -> Vec<SocketAddr> {
        let mut addrs = vec![self.local_addr, self.private_addr];
        if let Some(public) = self.public_addr {
            addrs.push(public);
        }
        addrs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invite_file_serialization() {
        let local: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let private: SocketAddr = "192.168.0.10:8080".parse().unwrap();
        let public: SocketAddr = "203.0.113.45:8080".parse().unwrap();
        let token = Token::generate();
        let group_id = GroupId::generate();

        let invite = InviteFile::new(local, private, Some(public), token, group_id.clone());

        // 직렬화
        let bytes = invite.to_bytes().unwrap();
        assert!(!bytes.is_empty());

        // 역직렬화
        let deserialized = InviteFile::from_bytes(&bytes).unwrap();
        assert_eq!(deserialized.local_addr, local);
        assert_eq!(deserialized.private_addr, private);
        assert_eq!(deserialized.public_addr, Some(public));
        assert_eq!(deserialized.group_id, group_id);
    }

    #[test]
    fn test_invite_file_without_public_addr() {
        let local: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let private: SocketAddr = "192.168.0.10:8080".parse().unwrap();
        let token = Token::generate();
        let group_id = GroupId::generate();

        let invite = InviteFile::new(local, private, None, token, group_id);

        let bytes = invite.to_bytes().unwrap();
        let deserialized = InviteFile::from_bytes(&bytes).unwrap();

        assert_eq!(deserialized.public_addr, None);
    }

    #[test]
    fn test_select_addr() {
        let local: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let private: SocketAddr = "192.168.0.10:8080".parse().unwrap();
        let public: SocketAddr = "203.0.113.45:8080".parse().unwrap();
        let token = Token::generate();
        let group_id = GroupId::generate();

        let invite = InviteFile::new(local, private, Some(public), token, group_id);
        let addrs = invite.select_addr();

        assert_eq!(addrs.len(), 3);
        assert_eq!(addrs[0], local);
        assert_eq!(addrs[1], private);
        assert_eq!(addrs[2], public);
    }

    #[test]
    fn test_select_addr_without_public() {
        let local: SocketAddr = "127.0.0.1:8080".parse().unwrap();
        let private: SocketAddr = "192.168.0.10:8080".parse().unwrap();
        let token = Token::generate();
        let group_id = GroupId::generate();

        let invite = InviteFile::new(local, private, None, token, group_id);
        let addrs = invite.select_addr();

        assert_eq!(addrs.len(), 2);
        assert_eq!(addrs[0], local);
        assert_eq!(addrs[1], private);
    }
}
