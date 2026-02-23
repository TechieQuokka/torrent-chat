// libp2p swarm configuration

use libp2p::{
    identity, noise,
    swarm::{NetworkBehaviour, Swarm},
    tcp, yamux, PeerId, SwarmBuilder,
};
use std::error::Error;

use super::protocol::FileTransferProtocol;

/// P2P 노드 동작 정의
#[derive(NetworkBehaviour)]
pub struct P2PBehaviour {
    /// 파일 전송 프로토콜
    pub file_transfer: FileTransferProtocol,
}

/// P2P 노드 (libp2p swarm 래퍼)
pub struct P2PNode {
    /// libp2p Swarm
    pub swarm: Swarm<P2PBehaviour>,
    /// 로컬 Peer ID
    pub peer_id: PeerId,
}

impl P2PNode {
    /// 새 P2P 노드 생성
    pub fn new() -> Result<Self, Box<dyn Error>> {
        // 1. 키 쌍 생성 (Ed25519)
        let local_key = identity::Keypair::generate_ed25519();
        let peer_id = PeerId::from(local_key.public());

        // 2. NetworkBehaviour 구성
        let behaviour = P2PBehaviour {
            file_transfer: super::protocol::create_file_transfer_protocol(),
        };

        // 3. Swarm 생성 (libp2p 0.56 새 API)
        let swarm = SwarmBuilder::with_new_identity()
            .with_tokio()
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )?
            .with_behaviour(|_key| behaviour)?
            .build();

        Ok(Self { swarm, peer_id })
    }

    /// 특정 포트에서 리스닝 시작
    pub fn listen_on(&mut self, port: u16) -> Result<(), Box<dyn Error>> {
        use libp2p::Multiaddr;
        let addr: Multiaddr = format!("/ip4/0.0.0.0/tcp/{}", port).parse()?;
        self.swarm.listen_on(addr)?;
        Ok(())
    }

    /// 원격 피어에 연결
    pub fn dial(&mut self, peer_addr: &str) -> Result<(), Box<dyn Error>> {
        use libp2p::Multiaddr;
        let addr: Multiaddr = peer_addr.parse()?;
        self.swarm.dial(addr)?;
        Ok(())
    }

    /// 로컬 Peer ID 조회
    pub fn local_peer_id(&self) -> &PeerId {
        &self.peer_id
    }
}

impl Default for P2PNode {
    fn default() -> Self {
        Self::new().expect("Failed to create P2P node")
    }
}
