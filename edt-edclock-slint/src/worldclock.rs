use chrono::{DateTime, FixedOffset, TimeZone, Timelike, Utc};

const TAIPEI_OFFSET_SECS: i32 = 8 * 3600;
const PUNE_OFFSET_SECS: i32 = 5 * 3600 + 30 * 60;

fn taipei_offset() -> FixedOffset {
    FixedOffset::east_opt(TAIPEI_OFFSET_SECS).unwrap()
}

fn pune_offset() -> FixedOffset {
    FixedOffset::east_opt(PUNE_OFFSET_SECS).unwrap()
}

/// 12-hour clock with no padded hour: `4:43 AM`, `12:00 PM`.
pub fn hour12_ampm(hour24: u32) -> (u32, &'static str) {
    match hour24 {
        0 => (12, "AM"),
        1..=11 => (hour24, "AM"),
        12 => (12, "PM"),
        _ => (hour24 - 12, "PM"),
    }
}

pub fn format_12h<Tz: TimeZone>(dt: &DateTime<Tz>) -> String {
    let (hour12, ampm) = hour12_ampm(dt.hour());
    format!("{hour12}:{:02} {ampm}", dt.minute())
}

pub fn format_line(city: &str, time: &str, tz: &str) -> String {
    format!("{city} {time} {tz}")
}

/// Taipei is UTC+8 year-round (CST). No DST.
pub fn taipei_line(now: DateTime<Utc>) -> String {
    let local = now.with_timezone(&taipei_offset());
    format_line("TAIPEI", &format_12h(&local), "CST")
}

/// Pune uses India Standard Time, UTC+5:30 (IST). No DST.
pub fn pune_line(now: DateTime<Utc>) -> String {
    let local = now.with_timezone(&pune_offset());
    format_line("PUNE", &format_12h(&local), "IST")
}

pub fn utc_line(now: DateTime<Utc>) -> String {
    format_line("UTC", &format_12h(&now), "UTC")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
    }

    #[test]
    fn hour12_ampm_edges() {
        assert_eq!(hour12_ampm(0), (12, "AM"));
        assert_eq!(hour12_ampm(4), (4, "AM"));
        assert_eq!(hour12_ampm(11), (11, "AM"));
        assert_eq!(hour12_ampm(12), (12, "PM"));
        assert_eq!(hour12_ampm(13), (1, "PM"));
        assert_eq!(hour12_ampm(23), (11, "PM"));
    }

    #[test]
    fn taipei_matches_example_format() {
        // 20:43 UTC -> 04:43 next day in Taipei.
        let now = utc(2026, 9, 11, 20, 43);
        assert_eq!(taipei_line(now), "TAIPEI 4:43 AM CST");
    }

    #[test]
    fn pune_is_five_and_a_half_hours_ahead() {
        let now = utc(2026, 9, 11, 20, 43);
        assert_eq!(pune_line(now), "PUNE 2:13 AM IST");
    }

    #[test]
    fn utc_line_uses_12_hour_clock() {
        let now = utc(2026, 9, 11, 20, 43);
        assert_eq!(utc_line(now), "UTC 8:43 PM UTC");
        let midnight = utc(2026, 9, 11, 0, 0);
        assert_eq!(utc_line(midnight), "UTC 12:00 AM UTC");
        let noon = utc(2026, 9, 11, 12, 5);
        assert_eq!(utc_line(noon), "UTC 12:05 PM UTC");
    }

    #[test]
    fn format_line_joins_city_time_zone() {
        assert_eq!(
            format_line("TAIPEI", "4:43 AM", "CST"),
            "TAIPEI 4:43 AM CST"
        );
    }
}
