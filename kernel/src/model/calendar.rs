use serde::Serialize;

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
