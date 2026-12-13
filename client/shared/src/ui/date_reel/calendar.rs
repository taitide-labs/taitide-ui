//! Pure-Rust civil calendar math, ISO parsing, and polite formatting for [`super::GlassDateReel`].

use nsh_core::time::unix_ms;

/// Date and time value represented by [`super::GlassDateReel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateReelValue {
    /// Four-digit year (e.g. `2026`).
    pub year: i32,
    /// Month of year (`1..=12`).
    pub month: u8,
    /// Day of month (`1..=31`).
    pub day: u8,
    /// Hour in 24-hour clock (`0..=23`).
    pub hour: u8,
    /// Minute (`0..=59`).
    pub minute: u8,
}

impl Default for DateReelValue {
    fn default() -> Self {
        Self {
            year: 2026,
            month: 12,
            day: 14,
            hour: 9,
            minute: 0,
        }
    }
}

impl DateReelValue {
    /// Current clock date/time snapped to `minute_step` using NSH's deterministic engine clock.
    pub fn now_snapped(minute_step: u8) -> Self {
        let step = minute_step.max(1) as i64;
        let total_secs = (unix_ms() / 1000.0).floor() as i64;
        let mut mins_total = (total_secs + (step * 30)) / 60;
        mins_total = (mins_total / step) * step;
        from_unix_minutes(mins_total)
    }

    /// Returns a value one hour ahead of current engine clock, minute set to `00` (clamped at `23:00`).
    pub fn in_an_hour() -> Self {
        let mut now = Self::now_snapped(1);
        now.hour = (now.hour + 1).min(23);
        now.minute = 0;
        now
    }

    /// Returns a value `days` days from today at `(hour, minute)`.
    pub fn days_from_today_at(days: i32, hour: u8, minute: u8) -> Self {
        let base = Self::now_snapped(1).add_days(days);
        Self {
            year: base.year,
            month: base.month,
            day: base.day,
            hour: hour.min(23),
            minute: minute.min(59),
        }
    }

    /// Returns the next Monday (1..=7 days ahead) at `(hour, minute)`.
    pub fn next_monday_at(hour: u8, minute: u8) -> Self {
        let today = Self::now_snapped(1);
        let wd = weekday_index(today.year, today.month, today.day);
        let delta = ((8 - wd as i32) % 7).max(0);
        let offset = if delta == 0 { 7 } else { delta };
        Self::days_from_today_at(offset, hour, minute)
    }

    /// Shifts this calendar date by `days` days, preserving `hour` and `minute`.
    pub fn add_days(self, days: i32) -> Self {
        let z = days_from_civil(self.year, self.month as u32, self.day as u32) + days as i64;
        let (y, m, d) = civil_from_days(z);
        Self {
            year: y,
            month: m as u8,
            day: d as u8,
            hour: self.hour,
            minute: self.minute,
        }
    }

    /// Clamps day to valid days in `(year, month)`.
    pub fn normalized(mut self) -> Self {
        self.month = self.month.clamp(1, 12);
        let max_d = days_in_month(self.year, self.month);
        self.day = self.day.clamp(1, max_d);
        self.hour = self.hour.min(23);
        self.minute = self.minute.min(59);
        self
    }

    /// Parses `"YYYY-MM-DDTHH:MM"`, `"YYYY-MM-DD"`, or `"HH:MM"`.
    pub fn from_iso(iso: &str) -> Option<Self> {
        let trimmed = iso.trim();
        if let Some((d, t)) = trimmed.split_once('T') {
            let (year, month, day) = parse_date_part(d)?;
            let (hour, minute) = parse_time_part(t)?;
            return Some(
                Self {
                    year,
                    month,
                    day,
                    hour,
                    minute,
                }
                .normalized(),
            );
        }
        if trimmed.contains(':') {
            let (hour, minute) = parse_time_part(trimmed)?;
            return Some(Self {
                hour,
                minute,
                ..Self::default()
            });
        }
        let (year, month, day) = parse_date_part(trimmed)?;
        Some(
            Self {
                year,
                month,
                day,
                hour: 9,
                minute: 0,
            }
            .normalized(),
        )
    }

    /// Formats as `"YYYY-MM-DDTHH:MM"`, `"YYYY-MM-DD"`, or `"HH:MM"`.
    pub fn to_iso(self, mode: super::GlassDateReelMode) -> String {
        match mode {
            super::GlassDateReelMode::Datetime => format!(
                "{:04}-{:02}-{:02}T{:02}:{:02}",
                self.year, self.month, self.day, self.hour, self.minute
            ),
            super::GlassDateReelMode::Date => {
                format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
            }
            super::GlassDateReelMode::Time => format!("{:02}:{:02}", self.hour, self.minute),
        }
    }

    /// Formats a polite human-readable summary (e.g. `"Monday, December 14, 9:00 AM"`).
    pub fn format_polite(self, mode: super::GlassDateReelMode, hour_cycle_24: bool) -> String {
        let wd = weekday_name(weekday_index(self.year, self.month, self.day));
        let month_full = full_month_name(self.month);
        let time_str = if hour_cycle_24 {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            let h12 = match self.hour % 12 {
                0 => 12,
                h => h,
            };
            let period = if self.hour < 12 { "AM" } else { "PM" };
            format!("{h12}:{:02} {period}", self.minute)
        };
        match mode {
            super::GlassDateReelMode::Datetime => {
                format!("{wd}, {month_full} {}, {time_str}", self.day)
            }
            super::GlassDateReelMode::Date => {
                format!("{wd}, {month_full} {}, {}", self.day, self.year)
            }
            super::GlassDateReelMode::Time => time_str,
        }
    }
}

pub(super) fn short_month_name(month: u8) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "Jan",
    }
}

fn full_month_name(month: u8) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "January",
    }
}

fn weekday_name(idx: u8) -> &'static str {
    match idx {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        6 => "Saturday",
        _ => "Sunday",
    }
}

/// Returns `0 = Sunday .. 6 = Saturday`.
fn weekday_index(year: i32, month: u8, day: u8) -> u8 {
    let z = days_from_civil(year, month as u32, day as u32);
    (z + 4).rem_euclid(7) as u8
}

/// Returns the number of calendar days (`28..=31`) in Gregorian `(year, month)`.
pub fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if leap { 29 } else { 28 }
        }
        _ => 30,
    }
}

fn from_unix_minutes(mins_total: i64) -> DateReelValue {
    let days = mins_total.div_euclid(1440);
    let rem_mins = mins_total.rem_euclid(1440);
    let (year, month, day) = civil_from_days(days);
    DateReelValue {
        year,
        month: month as u8,
        day: day as u8,
        hour: (rem_mins / 60) as u8,
        minute: (rem_mins % 60) as u8,
    }
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let m = m as i64;
    let d = d as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

fn parse_date_part(s: &str) -> Option<(i32, u8, u8)> {
    let mut parts = s.split('-');
    let y: i32 = parts.next()?.parse().ok()?;
    let m: u8 = parts.next()?.parse().ok()?;
    let d: u8 = parts.next()?.parse().ok()?;
    Some((y, m, d))
}

fn parse_time_part(s: &str) -> Option<(u8, u8)> {
    let mut parts = s.split(':');
    let h: u8 = parts.next()?.parse().ok()?;
    let m: u8 = parts.next()?.parse().ok()?;
    Some((h, m))
}
