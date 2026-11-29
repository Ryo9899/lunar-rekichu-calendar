use serde::Serialize;
use shared::error::{AppError, AppResult};
use std::ops::RangeInclusive;

/// カレンダーを表示できる年月。作るときに範囲を確かめるので、持っている値は常に正しい。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct YearMonth {
    year: i32,
    month: u8,
}

impl YearMonth {
    /// 表示できる年。
    ///
    /// 下限: 曜日と月の日数をグレゴリオ暦で計算しているので、改暦（1582-10-15）の翌年から。
    /// 上限: URLの年を4桁に収める。前月・翌月の計算もこの範囲ならあふれない。
    /// 旧暦の計算の範囲（DE440）はこれより狭く、外れた年はサービスが`NotFound`を返す。
    pub const YEARS: RangeInclusive<i32> = 1583..=9999;

    /// 年月を検証して作る。
    ///
    /// - returns: 月が1〜12でないか、年が[`Self::YEARS`]の外なら`Err(AppError::BadRequest)`。
    pub fn new(year: i32, month: u8) -> AppResult<Self> {
        if !(1..=12).contains(&month) {
            return Err(AppError::BadRequest(format!(
                "月は1〜12で指定してください: {month}"
            )));
        }
        if !Self::YEARS.contains(&year) {
            return Err(AppError::BadRequest(format!(
                "年は{}〜{}で指定してください: {year}",
                Self::YEARS.start(),
                Self::YEARS.end()
            )));
        }
        Ok(Self { year, month })
    }

    pub fn year(&self) -> i32 {
        self.year
    }

    pub fn month(&self) -> u8 {
        self.month
    }

    /// 前月を返す。表示できる範囲の外になるときは`None`。
    pub fn prev(&self) -> Option<Self> {
        let (year, month) = match self.month {
            1 => (self.year - 1, 12),
            m => (self.year, m - 1),
        };
        Self::new(year, month).ok()
    }

    /// 翌月を返す。表示できる範囲の外になるときは`None`。
    pub fn next(&self) -> Option<Self> {
        let (year, month) = match self.month {
            12 => (self.year + 1, 1),
            m => (self.year, m + 1),
        };
        Self::new(year, month).ok()
    }
}

/// カレンダー用
#[derive(Debug, Serialize)]
pub struct CalendarMonth {
    pub year: i32,
    pub month: u8,
    pub days: Vec<RekichuDate>,
}

/// 暦注を追加情報として持つ日付
#[derive(Debug, Serialize)]
pub struct RekichuDate {
    pub date: GregorianDate,
    pub lunar_date: LunarDate,
    pub weekday: Weekday,
    pub sekki: Option<&'static str>,
    pub rokuyou: &'static str,
    pub eto: &'static str,
    pub shuku: &'static str,
    pub holiday: Option<&'static str>,
}

/// 新暦（グレゴリオ暦）
#[derive(Debug, Serialize)]
pub struct GregorianDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// 旧暦
#[derive(Debug, Serialize)]
pub struct LunarDate {
    pub year: i32,
    pub month: u8,
    pub is_leap: bool,
    pub day: u8,
}

/// 曜日
#[derive(Debug, Serialize)]
pub struct Weekday(pub u8);

impl std::fmt::Display for Weekday {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self.0 {
            0 => "日",
            1 => "月",
            2 => "火",
            3 => "水",
            4 => "木",
            5 => "金",
            6 => "土",
            _ => "?",
        };
        write!(f, "{}", name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ym(year: i32, month: u8) -> YearMonth {
        YearMonth::new(year, month).unwrap()
    }

    #[test]
    fn new_rejects_invalid_month() {
        for month in [0, 13, 255] {
            assert!(matches!(
                YearMonth::new(2025, month),
                Err(AppError::BadRequest(_))
            ));
        }
    }

    #[test]
    fn new_rejects_year_out_of_range() {
        for year in [i32::MIN, 1582, 10000, i32::MAX] {
            assert!(matches!(
                YearMonth::new(year, 1),
                Err(AppError::BadRequest(_))
            ));
        }
        assert!(YearMonth::new(1583, 1).is_ok());
        assert!(YearMonth::new(9999, 12).is_ok());
    }

    #[test]
    fn prev_and_next_cross_year() {
        assert_eq!(ym(2025, 1).prev(), Some(ym(2024, 12)));
        assert_eq!(ym(2025, 12).next(), Some(ym(2026, 1)));
        assert_eq!(ym(2025, 7).prev(), Some(ym(2025, 6)));
        assert_eq!(ym(2025, 7).next(), Some(ym(2025, 8)));
    }

    /// 範囲の端では前月・翌月がない
    #[test]
    fn prev_and_next_stop_at_range_edges() {
        assert_eq!(ym(1583, 1).prev(), None);
        assert_eq!(ym(9999, 12).next(), None);
    }
}
