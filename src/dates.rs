use chrono::{Datelike, Days, Months, NaiveDate, Weekday};

const MONTHS_GENITIVE: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];

const MONTHS_NOMINATIVE: [&str; 12] = [
    "Январь",
    "Февраль",
    "Март",
    "Апрель",
    "Май",
    "Июнь",
    "Июль",
    "Август",
    "Сентябрь",
    "Октябрь",
    "Ноябрь",
    "Декабрь",
];

const MONTHS_SHORT: [&str; 12] = [
    "янв", "фев", "мар", "апр", "май", "июн", "июл", "авг", "сен", "окт", "ноя", "дек",
];

pub fn parse_iso(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

pub fn format_iso(d: NaiveDate) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

pub fn is_iso_date(value: &str) -> bool {
    value.len() == 10 && parse_iso(value).is_some()
}

pub fn shift_days(iso: &str, delta: i64) -> String {
    let Some(d) = parse_iso(iso) else {
        return iso.to_string();
    };
    let shifted = if delta >= 0 {
        d.checked_add_days(Days::new(delta as u64)).unwrap_or(d)
    } else {
        d.checked_sub_days(Days::new((-delta) as u64)).unwrap_or(d)
    };
    format_iso(shifted)
}

pub fn last_n_months_range(n: u32, today_iso: &str) -> (String, String) {
    let today = parse_iso(today_iso).unwrap_or_else(|| NaiveDate::from_ymd_opt(2026, 1, 1).unwrap());
    let start_of_month = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap_or(today);
    let from = if n > 1 {
        start_of_month
            .checked_sub_months(Months::new(n - 1))
            .unwrap_or(start_of_month)
    } else {
        start_of_month
    };
    (format_iso(from), format_iso(today))
}

pub fn range_iso(from: NaiveDate, to: NaiveDate) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = from;
    while cur <= to {
        out.push(format_iso(cur));
        let Some(next) = cur.succ_opt() else { break };
        cur = next;
    }
    out
}

pub fn month_days(year: i32, month: u32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(31);
    let mut cur = first;
    while cur.month() == month {
        out.push(cur);
        let Some(next) = cur.succ_opt() else { break };
        cur = next;
    }
    out
}

pub fn year_days(year: i32) -> Vec<NaiveDate> {
    let Some(first) = NaiveDate::from_ymd_opt(year, 1, 1) else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(366);
    let mut cur = first;
    while cur.year() == year {
        out.push(cur);
        let Some(next) = cur.succ_opt() else { break };
        cur = next;
    }
    out
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn monday_based_dow(d: NaiveDate) -> usize {
    d.weekday().num_days_from_monday() as usize
}

pub fn weekday_ru(d: NaiveDate) -> &'static str {
    match d.weekday() {
        Weekday::Mon => "Понедельник",
        Weekday::Tue => "Вторник",
        Weekday::Wed => "Среда",
        Weekday::Thu => "Четверг",
        Weekday::Fri => "Пятница",
        Weekday::Sat => "Суббота",
        Weekday::Sun => "Воскресенье",
    }
}

pub fn format_ru_full(iso: &str) -> String {
    let Some(d) = parse_iso(iso) else {
        return iso.to_string();
    };
    let m = MONTHS_GENITIVE[(d.month() - 1) as usize];
    format!("{} {} {}", d.day(), m, d.year())
}

pub fn format_ru_day_month(iso: &str) -> String {
    let Some(d) = parse_iso(iso) else {
        return iso.to_string();
    };
    let m = MONTHS_GENITIVE[(d.month() - 1) as usize];
    format!("{} {}", d.day(), m)
}

pub fn format_ru_short(iso: &str) -> String {
    let Some(d) = parse_iso(iso) else {
        return iso.to_string();
    };
    let m = MONTHS_SHORT[(d.month() - 1) as usize];
    format!("{} {}", d.day(), m)
}

pub fn format_dd_mm(iso: &str) -> String {
    let Some(d) = parse_iso(iso) else {
        return iso.to_string();
    };
    format!("{:02}.{:02}", d.day(), d.month())
}

pub fn format_month_year_ru(year: i32, month: u32) -> String {
    let idx = month.saturating_sub(1).min(11) as usize;
    format!("{} {}", MONTHS_NOMINATIVE[idx], year)
}

pub fn month_short_ru(month: u32) -> &'static str {
    MONTHS_SHORT[month.saturating_sub(1).min(11) as usize]
}

pub fn day_head_kicker(iso: &str, today: &str) -> String {
    if iso == today {
        return "Сегодня".to_string();
    }
    if iso == shift_days(today, -1) {
        return "Вчера".to_string();
    }
    parse_iso(iso)
        .map(|d| weekday_ru(d).to_string())
        .unwrap_or_else(|| iso.to_string())
}

pub fn day_scope_label(iso: &str, today: &str) -> String {
    if iso == today {
        "Сегодня".to_string()
    } else if iso == shift_days(today, -1) {
        "Вчера".to_string()
    } else {
        format_ru_day_month(iso)
    }
}

pub fn day_scope_badge(iso: &str, today: &str) -> String {
    if iso == today {
        "сегодня".to_string()
    } else {
        format_ru_short(iso)
    }
}

#[cfg(target_arch = "wasm32")]
pub fn iso_today() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

#[cfg(not(target_arch = "wasm32"))]
pub fn iso_today() -> String {
    "2026-12-29".to_string()
}

#[cfg(target_arch = "wasm32")]
pub fn now_iso_utc() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(|| "2026-01-01T00:00:00.000Z".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now_iso_utc() -> String {
    "2026-12-29T00:00:00.000Z".to_string()
}

#[cfg(target_arch = "wasm32")]
pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now_ms() -> f64 {
    0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_russian_dates_and_shifts() {
        assert_eq!(format_ru_full("2026-11-18"), "18 ноября 2026");
        assert_eq!(format_ru_short("2026-11-18"), "18 ноя");
        assert_eq!(shift_days("2026-03-01", -1), "2026-02-28");
        assert_eq!(day_head_kicker("2026-11-18", "2026-11-18"), "Сегодня");
        assert_eq!(day_head_kicker("2026-11-17", "2026-11-18"), "Вчера");
    }
}
