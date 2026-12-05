//! kernelのトレイトとadapterの実装を結び付け、アプリ全体で共有する。

use adapter::service::calendar::RekichuCalendarReader;
use kernel::service::calendar::CalendarReader;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppRegistry {
    calendar_reader: Arc<dyn CalendarReader>,
}

impl Default for AppRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl AppRegistry {
    pub fn new() -> Self {
        Self {
            calendar_reader: Arc::new(RekichuCalendarReader::new()),
        }
    }

    pub fn calendar_reader(&self) -> Arc<dyn CalendarReader> {
        self.calendar_reader.clone()
    }
}
