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
        .expect("URIは固定の文字列です");
    let response = app
        .oneshot(request)
        .await
        .expect("Routerのエラー型はInfallibleです");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("本文はメモリ上にあります");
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
    assert!(body.contains("閏6/1"), "閏6/1が表示されていません");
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
        "/calendar/2649/1",
        "/calendar/10000/1",
        "/calendar/2147483647/12",
        "/calendar/-2147483648/1",
        "/calendar/abc/1",
    ] {
        assert_eq!(get(uri).await.0, StatusCode::BAD_REQUEST, "{uri}");
    }
}

/// 表示できる範囲の端（1583年1月と2648年12月）は表示でき、その外へのリンクは出さない。
/// 2648年12月が表示できなくなったら、rekichuの計算範囲が変わったので`YearMonth::YEARS`を見直す
#[tokio::test]
async fn range_edges_show_without_outer_links() {
    let (status, body) = get("/calendar/1583/1").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("前月"));
    assert!(body.contains(r#"href="/calendar/1583/2""#));

    let (status, body) = get("/calendar/2648/12").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!body.contains("次月"));
    assert!(body.contains(r#"href="/calendar/2648/11""#));
}

/// 1日の曜日の列。空白を除いた本文で、1日のセルに付く曜日のクラスを見る
#[tokio::test]
async fn first_day_is_in_its_weekday_column() {
    let first_day_cell = |body: &str| {
        let compact: String = body.split_whitespace().collect();
        let end = compact
            .find(r#"<spanclass="day-num">1</span>"#)
            .expect("1日のセルがありません");
        let start = compact[..end]
            .rfind("<td")
            .expect("1日のセルの開始タグがありません");
        compact[start..end].to_string()
    };
    // 2026-11-01は日曜日、1600-01-01（グレゴリオ暦）は土曜日、2026-12-01は火曜日
    assert!(first_day_cell(&get("/calendar/2026/11").await.1).contains("sun"));
    assert!(first_day_cell(&get("/calendar/1600/1").await.1).contains("sat"));
    let tuesday = first_day_cell(&get("/calendar/2026/12").await.1);
    assert!(!tuesday.contains("sun") && !tuesday.contains("sat"));
}
