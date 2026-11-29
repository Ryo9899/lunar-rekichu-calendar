use async_trait::async_trait;
use derive_new::new;
use kernel::model::calendar::{
    CalendarMonth, GregorianDate, LunarDate, RekichuDate, Weekday, YearMonth,
};
use kernel::service::calendar::CalendarReader;
use rekichu::lunar::LunarCalError;
use shared::error::{AppError, AppResult};
use std::collections::HashMap;

#[derive(new)]
pub struct RekichuCalendarReader;

/// rekichuの旧暦計算のエラーを、HTTPの意味に合わせて変換する。
///
/// DE440の範囲外は、URLの形は正しいがカレンダーがないので`NotFound`（404）にする。
/// それ以外（収束しないなど）はサーバー側の問題なので`InternalError`（500）にする。
fn lunar_error_to_app(e: LunarCalError) -> AppError {
    match e {
        LunarCalError::OutOfRange(_) => AppError::NotFound,
        e => AppError::InternalError(e.into()),
    }
}

#[async_trait]
impl CalendarReader for RekichuCalendarReader {
    async fn get_month(&self, year_month: YearMonth) -> AppResult<CalendarMonth> {
        let (year, month) = (year_month.year(), year_month.month());
        let days_range = days_in_month(year, month);
        let holidays = load_holidays();
        let mut days = Vec::with_capacity(days_range.into());
        for day in 1..=days_range {
            // 日付・曜日
            let date = GregorianDate { year, month, day };
            let weekday = Weekday(weekday(year, month, day));
            // 祝日
            let holiday = holidays.get(&(date.year, date.month, date.day)).copied();
            // 旧暦
            let date_for_lunar = rekichu::date::Date::from_ymd(year, month, day)
                .map_err(|e| AppError::InternalError(e.into()))?;
            let ld =
                rekichu::lunar::gregorian_to_lunar(&date_for_lunar).map_err(lunar_error_to_app)?;
            let lunar_date = LunarDate {
                year: ld.year(),
                month: ld.month().into(),
                is_leap: ld.is_leap(),
                day: ld.day(),
            };
            // 暦注
            let ann =
                rekichu::annotations::annotate(&date_for_lunar).map_err(lunar_error_to_app)?;

            // 構造体にして返却
            let rekichu_date = RekichuDate {
                date,
                lunar_date,
                weekday,
                sekki: ann.sekki.map(|s| s.name()),
                rokuyou: ann.rokuyou.name(),
                eto: ann.eto.name(),
                shuku: ann.shuku.name(),
                holiday,
            };
            days.push(rekichu_date);
        }
        let cal_month = CalendarMonth { year, month, days };
        Ok(cal_month)
    }
}

/// 月ごとの総日数算出
fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => unreachable!("YearMonthが月を1〜12に限っている"),
    }
}

/// 閏年判定
fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// 日曜を基準（0）とした曜日算出
fn weekday(y: i32, m: u8, d: u8) -> u8 {
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y = if m < 3 { y - 1 } else { y };
    ((y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d as i32).rem_euclid(7)) as u8
}

/// 祝日を読み込み
fn load_holidays() -> HashMap<(i32, u8, u8), &'static str> {
    // 相対パスからcsvを読み込み
    include_str!("../../../data/syukujitsu.csv")
        .lines()
        .skip(1) // ヘッダ行をスキップ
        .filter_map(|line| {
            let mut cols = line.splitn(2, ',');
            let date_str = cols.next()?; // "2026/5/3"
            let name = cols.next()?.trim(); // "憲法記念日"

            let mut parts = date_str.splitn(3, '/');
            let y: i32 = parts.next()?.parse().ok()?;
            let m: u8 = parts.next()?.parse().ok()?;
            let d: u8 = parts.next()?.parse().ok()?;

            Some(((y, m, d), name))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rekichu::lunar::OutOfRangeError;

    #[test]
    fn out_of_range_becomes_not_found() {
        let e = LunarCalError::OutOfRange(OutOfRangeError {
            jde: 0.0,
            t_start: 1.0,
            t_end: 2.0,
        });
        assert!(matches!(lunar_error_to_app(e), AppError::NotFound));
    }

    #[test]
    fn other_errors_become_internal_error() {
        let e = LunarCalError::NotConverged { jde: 0.0 };
        assert!(matches!(lunar_error_to_app(e), AppError::InternalError(_)));
    }
}
