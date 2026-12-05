//! 1か月分のカレンダーを取るトレイト。

use async_trait::async_trait;
use shared::error::AppResult;

use crate::model::calendar::{CalendarMonth, YearMonth};

#[async_trait]
pub trait CalendarReader: Send + Sync {
    /// カレンダー取得
    async fn get_month(&self, year_month: YearMonth) -> AppResult<CalendarMonth>;
}
