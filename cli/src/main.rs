mod cli;
mod client;
mod commands;
mod config;
mod download;
mod file_server;

use clap::Parser;
use cli::{Cli, Commands};
use tracing::Level;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // 로깅 초기화
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    // CLI 파싱
    let cli = Cli::parse();

    // 설정 로드
    let config = config::Config::load();

    // 명령어 처리
    let result = match cli.command {
        Commands::Host { port } => {
            println!("Starting server on port: {:?}", port.unwrap_or(0));
            println!("(Host command not fully implemented yet)");
            Ok(())
        }
        Commands::Invite => {
            let server_addr = config.server_url
                .trim_start_matches("ws://")
                .trim_end_matches("/ws")
                .parse()
                .unwrap_or_else(|_| "127.0.0.1:3000".parse().unwrap());
            commands::create_invite(server_addr).await
        }
        Commands::Join { file } => commands::join(file).await,
        Commands::Rejoin { session } => {
            commands::rejoin(session, config.server_url.clone()).await
        }
        Commands::Send { message } => {
            commands::send(message, config.server_url.clone()).await
        }
        Commands::Listen => {
            commands::listen(config.server_url.clone()).await
        }
        Commands::Share { file, dir } => {
            if let Some(f) = file {
                commands::share_file(f, config.server_url.clone()).await
            } else if let Some(d) = dir {
                commands::share_directory(d, config.server_url.clone()).await
            } else {
                Err("Either --file or --dir must be specified".to_string())
            }
        }
        Commands::List => commands::list_files(config.server_url.clone()).await,
        Commands::Download { id, output } => {
            let output_dir = output.unwrap_or_else(|| "./downloads".into());
            commands::download_file(id, output_dir, config.server_url.clone()).await
        }
        Commands::Status => {
            commands::get_status(config.server_url.clone()).await
        }
        Commands::Members => {
            commands::get_members(config.server_url.clone()).await
        }
        Commands::Stop => {
            commands::stop_server(config.server_url.clone()).await
        }
    };

    // 결과 처리
    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}
