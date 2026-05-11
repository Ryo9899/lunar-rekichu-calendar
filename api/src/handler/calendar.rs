use askama::Template;
use axum::{
    extract::{Path, State},
    response::{Html, IntoResponse},
};
use registry::AppRegistry;

use kernel::model::calendar::CalendarMonth;
use shared::error::{AppError, AppResult};

#[derive(Template)]
#[template(path = "calendar.html")]
struct CalendarTemplate {
    calendar: CalendarMonth,
    prev_year: i32,
    prev_month: u8,
    next_year: i32,
    next_month: u8,
    first_weekday: usize,
    trailing_cells: usize,
}

pub async fn show_date_list(
    Path((year, month)): Path<(i32, u8)>,
    State(registry): State<AppRegistry>,
) -> AppResult<impl IntoResponse> {
    let result = registry.calendar_reader().get_month(year, month).await?;
    // 前月・翌月
    let (prev_year, prev_month) = match month {
        1 => (year - 1, 12u8),
        _ => (year, month - 1),
    };
    let (next_year, next_month) = match month {
        12 => (year + 1, 1u8),
        _ => (year, month + 1),
    };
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
        prev_year,
        prev_month,
        next_year,
        next_month,
        first_weekday,
        trailing_cells,
    }
    .render()
    .map_err(|e| AppError::InternalError(e.into()))?;
    Ok(Html(html))
}
