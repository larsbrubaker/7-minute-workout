//! Calendar dates without a time zone, for the workout history and the calendar view.
//!
//! The browser shell reads the local date from JavaScript (`Platform::now`), so the core never
//! needs a clock or a time-zone database: it only does civil-date arithmetic (Howard Hinnant's
//! `days_from_civil` / `civil_from_days`), month lengths and weekdays. Dates serialize as
//! `"YYYY-MM-DD"` so the saved history stays readable.

use serde::{Deserialize, Serialize};

/// A proleptic-Gregorian calendar date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Date {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
    /// 1 to the month's length.
    pub day: u32,
}

/// Full month names, January first.
pub const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// One-letter weekday heads for the calendar, Sunday first.
pub const WEEKDAY_LETTERS: [&str; 7] = ["S", "M", "T", "W", "T", "F", "S"];

/// Short weekday names, Sunday first.
pub const WEEKDAY_SHORT: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];

/// Whether `year` is a leap year.
pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Days in `month` (1 to 12) of `year`; 0 for an invalid month.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

impl Date {
    /// The date, or `None` when the month or day is out of range.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Self> {
        if (1..=12).contains(&month) && day >= 1 && day <= days_in_month(year, month) {
            Some(Self { year, month, day })
        } else {
            None
        }
    }

    /// Days since 1970-01-01 (negative before it).
    pub fn days_since_epoch(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01.
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// The date `n` days later (earlier when negative).
    pub fn add_days(self, n: i64) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + n)
    }

    /// Whole days from `self` to `later` (negative when `later` is earlier).
    pub fn days_until(self, later: Date) -> i64 {
        later.days_since_epoch() - self.days_since_epoch()
    }

    /// Day of the week, 0 = Sunday … 6 = Saturday.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 was a Thursday (4).
        (self.days_since_epoch() + 4).rem_euclid(7) as u32
    }

    /// The first day of this date's month.
    pub fn first_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The Sunday that starts this date's week.
    pub fn start_of_week(self) -> Self {
        self.add_days(-i64::from(self.weekday()))
    }

    /// "Monday, November 30".
    pub fn long_label(self) -> String {
        const WEEKDAY_LONG: [&str; 7] = [
            "Sunday",
            "Monday",
            "Tuesday",
            "Wednesday",
            "Thursday",
            "Friday",
            "Saturday",
        ];
        format!(
            "{}, {} {}",
            WEEKDAY_LONG[self.weekday() as usize],
            MONTH_NAMES[(self.month - 1) as usize],
            self.day
        )
    }

    /// "Nov 30".
    pub fn short_label(self) -> String {
        format!(
            "{} {}",
            &MONTH_NAMES[(self.month - 1) as usize][..3],
            self.day
        )
    }

    /// "2026-11-30".
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl From<Date> for String {
    fn from(date: Date) -> String {
        date.iso()
    }
}

impl TryFrom<String> for Date {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        let mut parts = text.split('-');
        let mut next = || parts.next().and_then(|p| p.parse::<i64>().ok());
        match (next(), next(), next()) {
            (Some(y), Some(m), Some(d)) => {
                let (year, month, day) = (
                    i32::try_from(y).map_err(|_| format!("bad year in {text}"))?,
                    u32::try_from(m).map_err(|_| format!("bad month in {text}"))?,
                    u32::try_from(d).map_err(|_| format!("bad day in {text}"))?,
                );
                Date::new(year, month, day).ok_or_else(|| format!("no such date: {text}"))
            }
            _ => Err(format!("not a YYYY-MM-DD date: {text}")),
        }
    }
}

/// A calendar month, for paging the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct YearMonth {
    pub year: i32,
    /// 1 to 12.
    pub month: u32,
}

impl YearMonth {
    /// The month that holds `date`.
    pub fn of(date: Date) -> Self {
        Self {
            year: date.year,
            month: date.month,
        }
    }

    /// The month `n` months later (earlier when negative).
    pub fn add_months(self, n: i32) -> Self {
        let index = self.year * 12 + self.month as i32 - 1 + n;
        Self {
            year: index.div_euclid(12),
            month: (index.rem_euclid(12) + 1) as u32,
        }
    }

    /// Its first day.
    pub fn first_day(self) -> Date {
        Date {
            year: self.year,
            month: self.month,
            day: 1,
        }
    }

    /// How many days it has.
    pub fn day_count(self) -> u32 {
        days_in_month(self.year, self.month)
    }

    /// "November 2026".
    pub fn label(self) -> String {
        format!("{} {}", MONTH_NAMES[(self.month - 1) as usize], self.year)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::new(y, m, day).expect("valid test date")
    }

    #[test]
    fn epoch_round_trips() {
        assert_eq!(d(1970, 1, 1).days_since_epoch(), 0);
        assert_eq!(d(2000, 3, 1).days_since_epoch(), 11_017);
        for days in [-800_000, -1, 0, 1, 19_000, 20_422, 400_000] {
            assert_eq!(Date::from_days_since_epoch(days).days_since_epoch(), days);
        }
    }

    #[test]
    fn weekdays_are_right() {
        assert_eq!(d(1970, 1, 1).weekday(), 4); // Thursday
        assert_eq!(d(2026, 11, 30).weekday(), 1); // Monday
        assert_eq!(d(2024, 2, 29).weekday(), 4); // Thursday
        assert_eq!(d(2026, 11, 30).start_of_week(), d(2026, 11, 29));
    }

    #[test]
    fn month_lengths_and_leap_years() {
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(1900, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert!(Date::new(2026, 2, 29).is_none());
        assert!(Date::new(2026, 13, 1).is_none());
    }

    #[test]
    fn adding_days_crosses_months_and_years() {
        assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
        assert_eq!(d(2026, 3, 1).add_days(-1), d(2026, 2, 28));
        assert_eq!(d(2026, 11, 1).days_until(d(2026, 11, 30)), 29);
    }

    #[test]
    fn year_month_paging() {
        let nov = YearMonth::of(d(2026, 11, 30));
        assert_eq!(
            nov.add_months(2),
            YearMonth {
                year: 2027,
                month: 1
            }
        );
        assert_eq!(
            nov.add_months(-11),
            YearMonth {
                year: 2025,
                month: 12
            }
        );
        assert_eq!(nov.day_count(), 30);
        assert_eq!(nov.label(), "November 2026");
    }

    #[test]
    fn dates_serialize_as_iso_strings() {
        let json = serde_json::to_string(&d(2026, 7, 4)).expect("serializes");
        assert_eq!(json, "\"2026-07-04\"");
        let back: Date = serde_json::from_str(&json).expect("parses");
        assert_eq!(back, d(2026, 7, 4));
        assert!(serde_json::from_str::<Date>("\"2026-02-30\"").is_err());
    }

    #[test]
    fn labels() {
        assert_eq!(d(2026, 11, 30).long_label(), "Monday, November 30");
        assert_eq!(d(2026, 11, 30).short_label(), "Nov 30");
    }
}
