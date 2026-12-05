//! `/calendar/{year}/{month}`のルーティング。

use crate::handler::calendar::show_date_list;
use axum::{Router, routing::get};
use registry::AppRegistry;

pub fn build_calendar_routers() -> Router<AppRegistry> {
    let routers = Router::new().route("/{year}/{month}", get(show_date_list));
    Router::new().nest("/calendar", routers)
}
