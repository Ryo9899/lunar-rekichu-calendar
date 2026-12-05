//! Webアプリの起動。ルーターを組み立てて待ち受け、SIGTERMかCtrl+Cで処理中のリクエストを終えてから止まる。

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
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    tracing::info!("処理中のリクエストを終えて停止しました");

    Ok(())
}

/// SIGTERM（`docker stop`）かCtrl+Cを受けたら完了するFuture。
///
/// 完了すると、axumは新しい接続を受け付けるのをやめ、処理中のリクエストを終えてから止まる。
/// コンテナではアプリがPID 1になり、シグナルを処理しないとSIGTERMが無視されて、
/// `docker stop`は10秒待ってから強制終了してしまう。
async fn shutdown_signal() {
    // 受け取りの登録に失敗したシグナルは、待たずに無視する（もう片方で止められるように）
    let ctrl_c = async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = ?e, "Ctrl+Cを受け取れません");
            std::future::pending::<()>().await;
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{SignalKind, signal};
        match signal(SignalKind::terminate()) {
            Ok(mut sigterm) => {
                sigterm.recv().await;
            }
            Err(e) => {
                tracing::error!(error = ?e, "SIGTERMを受け取れません");
                std::future::pending::<()>().await;
            }
        }
    };
    // WindowsにはSIGTERMがないので、Ctrl+Cだけを待つ
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("停止の合図を受けました");
}
