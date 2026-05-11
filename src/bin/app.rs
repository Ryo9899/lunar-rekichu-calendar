use anyhow::Result;
use api::route;
use axum::Router;
use registry::AppRegistry;
use std::net::{Ipv4Addr, SocketAddr};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    bootstrap().await
}

async fn bootstrap() -> Result<()> {
    let registry = AppRegistry::new();
    let app = Router::new()
        .merge(route::health::build_health_check_routers())
        .merge(route::calendar::build_calendar_routers())
        .with_state(registry);
    let addr = SocketAddr::new("0.0.0.0".parse::<Ipv4Addr>()?.into(), 8080);
    let listener = TcpListener::bind(&addr).await?;
    println!("connected: {addr:?}",);
    axum::serve(listener, app).await?;

    Ok(())
}
