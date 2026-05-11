use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::calendar::CalendarMonth;

#[async_trait]
pub trait CalendarReader: Send + Sync {
    /// カレンダー取得
    async fn get_month(&self, year: i32, month: u8) -> AppResult<CalendarMonth>;
}
