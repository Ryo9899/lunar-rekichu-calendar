//! HTTPの層。ルーティングとハンドラー。

pub mod handler;
pub mod route;

use axum::Router;
use registry::AppRegistry;

/// アプリ全体のルーターを組み立てる。起動時とテストの両方で使う。
pub fn build_app(registry: AppRegistry) -> Router {
    Router::new()
        .merge(route::health::build_health_check_routers())
        .merge(route::calendar::build_calendar_routers())
        .with_state(registry)
}
