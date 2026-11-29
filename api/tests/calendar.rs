//! ルーター全体にリクエストを送り、ステータスコードと表示を確かめる。

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use registry::AppRegistry;
use tower::ServiceExt;

/// `uri`にGETを送り、ステータスコードと本文を返す。
async fn get(uri: &str) -> (StatusCode, String) {
    let app = api::build_app(AppRegistry::new());
    let request = Request::get(uri)
        .body(Body::empty())
        .expect("URIは固定の文字列");
    let response = app
        .oneshot(request)
        .await
        .expect("Routerのエラー型はInfallible");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("本文はメモリ上にある");
    (status, String::from_utf8_lossy(&bytes).into_owned())
}

#[tokio::test]
async fn health_is_ok() {
    assert_eq!(get("/health").await.0, StatusCode::OK);
}

/// 閏月のある月を表示できる（2025年は閏六月）
#[tokio::test]
async fn shows_month_with_leap_month() {
    let (status, body) = get("/calendar/2025/7").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("閏6/1"), "閏6/1が表示されていない");
    assert!(body.contains(r#"href="/calendar/2025/6""#));
    assert!(body.contains(r#"href="/calendar/2025/8""#));
}

/// 年をまたぐ前月・翌月のリンク
#[tokio::test]
async fn links_cross_year() {
    let (_, body) = get("/calendar/2025/1").await;
    assert!(body.contains(r#"href="/calendar/2024/12""#));
    let (_, body) = get("/calendar/2025/12").await;
    assert!(body.contains(r#"href="/calendar/2026/1""#));
}

/// URLの形が誤っている（月が1〜12でない、年が範囲外、数字でない）と400
#[tokio::test]
async fn invalid_path_is_bad_request() {
    for uri in [
        "/calendar/2025/0",
        "/calendar/2025/13",
        "/calendar/1582/10",
        "/calendar/10000/1",
        "/calendar/2147483647/12",
        "/calendar/-2147483648/1",
        "/calendar/abc/1",
    ] {
        assert_eq!(get(uri).await.0, StatusCode::BAD_REQUEST, "{uri}");
    }
}

/// URLの形は正しいが、旧暦を計算できる範囲（DE440）の外なら404
#[tokio::test]
async fn year_outside_ephemeris_is_not_found() {
    for uri in ["/calendar/2700/1", "/calendar/9999/12"] {
        assert_eq!(get(uri).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
}
