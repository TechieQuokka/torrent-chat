mod handlers;
mod protocol;
mod state;

use api::core::auth::GroupId;
use axum::routing::{get, post};
use axum::Router;
use state::ServerState;
use std::net::SocketAddr;
use tokio::time::{interval, Duration};
use tracing::{info, warn, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // 로깅 초기화
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    // 서버 상태 생성 (최대 16명)
    let group_id = GroupId::generate();
    let state = ServerState::new(group_id.clone(), 16);

    info!("Starting torrent-chat server");
    info!("Group ID: {}", group_id.as_str());

    // Heartbeat 타임아웃 체크 태스크 시작 (1분마다 체크, 5분 타임아웃)
    let heartbeat_state = state.clone();
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(60)); // 1분마다 체크
        loop {
            ticker.tick().await;

            // 타임아웃된 멤버 조회 (5분)
            let timeout_members = heartbeat_state.get_timeout_members(300).await;

            for addr in timeout_members {
                warn!("Heartbeat timeout for {}, disconnecting", addr);
                heartbeat_state.disconnect_member(&addr).await;
            }
        }
    });

    // 종료 신호 구독 (axum router에 state를 넘기기 전에)
    let mut shutdown_rx = state.subscribe_shutdown();

    // axum 라우터 설정
    let app = Router::new()
        .route("/ws", get(handlers::ws_handler))
        .route("/invite", post(handlers::create_invite))
        .with_state(state);

    // 서버 주소 (포트는 추후 CLI 파라미터로 받을 예정)
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    info!("Server listening on {}", addr);

    // 서버 시작 (ConnectInfo 지원)
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        // 종료 신호 대기
        let _ = shutdown_rx.recv().await;
        info!("Shutdown signal received, stopping server...");
    })
    .await
    .unwrap();

    info!("Server stopped gracefully");
}
