use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// torrent-chat CLI
#[derive(Parser, Debug)]
#[command(name = "torrent-chat")]
#[command(about = "P2P secure chat and file sharing", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// CLI 명령어
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 서버 시작 (방장)
    Host {
        /// 서버 포트 (기본값: 랜덤)
        #[arg(short, long)]
        port: Option<u16>,
    },

    /// 초대 파일 생성
    Invite,

    /// 방에 접속
    Join {
        /// 초대 파일 경로 (.ryu)
        #[arg(short, long)]
        file: PathBuf,
    },

    /// 재접속
    Rejoin {
        /// 세션 키
        #[arg(short, long)]
        session: String,
    },

    /// 메시지 전송
    Send {
        /// 메시지 내용
        message: String,
    },

    /// 메시지 수신 대기
    Listen,

    /// 파일 공유
    Share {
        /// 파일 경로
        #[arg(short, long, conflicts_with = "dir")]
        file: Option<PathBuf>,

        /// 폴더 경로
        #[arg(short, long, conflicts_with = "file")]
        dir: Option<PathBuf>,
    },

    /// 공유 파일 목록 조회
    List,

    /// 파일 다운로드
    Download {
        /// 파일 ID
        #[arg(short, long)]
        id: String,

        /// 저장 경로 (기본값: ./downloads/)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// 진척도 조회
    Status,

    /// 멤버 목록 조회
    Members,

    /// 서버 종료
    Stop,
}
