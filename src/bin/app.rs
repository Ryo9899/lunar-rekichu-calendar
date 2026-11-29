use anyhow::Result;
use registry::AppRegistry;
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    // Dockerのログなど端末でない出力先には、色の制御文字を出さない
    let is_terminal = std::io::IsTerminal::is_terminal(&std::io::stdout());
    tracing_subscriber::fmt().with_ansi(is_terminal).init();
    bootstrap().await
}

async fn bootstrap() -> Result<()> {
    let app = api::build_app(AppRegistry::new());
    let addr = SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), 8080);
    let listener = TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "待ち受けを開始しました");
    axum::serve(listener, app).await?;

    Ok(())
}
