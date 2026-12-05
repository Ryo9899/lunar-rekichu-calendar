//! 1か月分のカレンダーのページ。

use askama::Template;
use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse},
};
use registry::AppRegistry;

use kernel::model::calendar::{CalendarMonth, YearMonth};
use shared::error::{AppError, AppResult};

#[derive(Template)]
#[template(path = "calendar.html")]
struct CalendarTemplate {
    calendar: CalendarMonth,
    /// 前月・翌月。表示できる範囲の外ならリンクを出さない
    prev: Option<YearMonth>,
    next: Option<YearMonth>,
    first_weekday: usize,
    trailing_cells: usize,
}

pub async fn show_date_list(
    Path((year, month)): Path<(i32, u8)>,
    State(registry): State<AppRegistry>,
) -> AppResult<impl IntoResponse> {
    let year_month = YearMonth::new(year, month)?;
    let result = registry.calendar_reader().get_month(year_month).await?;
    // 1日の曜日
    let first_weekday = result
        .days
        .first()
        .map(|d| d.weekday.0 as usize)
        .unwrap_or(0);
    // 最終週の残りセル数
    let total = first_weekday + result.days.len();
    let trailing_cells = if total % 7 == 0 { 0 } else { 7 - total % 7 };

    let html = CalendarTemplate {
        calendar: result,
        prev: year_month.prev(),
        next: year_month.next(),
        first_weekday,
        trailing_cells,
    }
    .render()
    .map_err(|e| AppError::InternalError(e.into()))?;
    Ok(Html(html))
}
