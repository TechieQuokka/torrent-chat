// File transfer protocol (placeholder)

use libp2p::swarm::dummy;

/// 파일 전송 프로토콜 (placeholder - 추후 완전 구현)
pub type FileTransferProtocol = dummy::Behaviour;

/// 파일 전송 프로토콜 생성
pub fn create_file_transfer_protocol() -> FileTransferProtocol {
    dummy::Behaviour
}
