//! `/health`のルーティング。

use crate::handler::health::health_check;
use axum::{Router, routing::get};
use registry::AppRegistry;

pub fn build_health_check_routers() -> Router<AppRegistry> {
    let routers = Router::new().route("/", get(health_check));
    Router::new().nest("/health", routers)
}
