// SPDX-License-Identifier: GPL-3.0-only
//! Proleptic Gregorian civil dates and Unix day numbers.

/// Supported years: wide enough for every Long Count date before b'ak'tun
/// 20 000 or so, and small enough that no day arithmetic can overflow.
pub const MIN_YEAR: i64 = -1_000_000;
pub const MAX_YEAR: i64 = 1_000_000;

pub const fn is_leap_year(year: i64) -> bool { year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) }

pub const fn days_in_month(year: i64, month: u8) -> u8 {
    match month { 2 => if is_leap_year(year) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 }
}

pub const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June",
    "July", "August", "September", "October", "November", "December",
];
/// 0 = Monday .. 6 = Sunday.
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// One proleptic Gregorian day (astronomical years: 0 is 1 BCE).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate { pub year: i64, pub month: u8, pub day: u8 }

impl CivilDate {
    pub const fn new(year: i64, month: u8, day: u8) -> Option<Self> {
        if year < MIN_YEAR || year > MAX_YEAR || month < 1 || month > 12 || day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    pub const fn unix_day(self) -> i64 {
        let y = if self.month <= 2 { self.year - 1 } else { self.year };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The day `days` after 1970-01-01 (`civil_from_days`); `None` outside
    /// [`MIN_YEAR`]..=[`MAX_YEAR`].
    pub const fn from_unix_day(days: i64) -> Option<Self> {
        if days < -400_000_000 || days > 400_000_000 { return None; }
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = yoe + era * 400 + (month <= 2) as i64;
        Self::new(year, month, day)
    }

    /// The civil day of `seconds` since the Unix epoch (already shifted into
    /// the person's zone, if wanted).
    pub const fn from_unix_seconds(seconds: i64) -> Option<Self> { Self::from_unix_day(seconds.div_euclid(86_400)) }

    /// 0 = Monday .. 6 = Sunday.
    pub const fn weekday(self) -> u8 { (self.unix_day() + 3).rem_euclid(7) as u8 }

    /// The day `n` days later (or earlier, for negative `n`).
    pub const fn add_days(self, n: i64) -> Option<Self> { Self::from_unix_day(self.unix_day() + n) }

    /// The same day of the month `n` months away, clamped to that month's length.
    pub const fn add_months(self, n: i64) -> Option<Self> {
        let m = self.year * 12 + self.month as i64 - 1 + n;
        let (year, month) = (m.div_euclid(12), (m.rem_euclid(12) + 1) as u8);
        if year < MIN_YEAR || year > MAX_YEAR { return None; }
        let dim = days_in_month(year, month);
        Self::new(year, month, if self.day > dim { dim } else { self.day })
    }

    pub const fn month_name(self) -> &'static str { MONTHS[self.month as usize - 1] }
    pub const fn weekday_name(self) -> &'static str { WEEKDAYS[self.weekday() as usize] }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trips() {
        assert_eq!(CivilDate::new(1970, 1, 1).unwrap().unix_day(), 0);
        assert_eq!(CivilDate::new(2012, 12, 21).unwrap().unix_day(), 15_695);
        assert_eq!(CivilDate::new(1970, 1, 1).unwrap().weekday(), 3); // Thursday
        assert_eq!(CivilDate::new(2026, 11, 28).unwrap().weekday_name(), "Saturday");
        for d in -800_000..800_000 {
            assert_eq!(CivilDate::from_unix_day(d).unwrap().unix_day(), d);
        }
        assert!(CivilDate::new(2023, 2, 29).is_none());
        assert_eq!(CivilDate::new(2024, 1, 31).unwrap().add_months(1), CivilDate::new(2024, 2, 29));
        assert_eq!(CivilDate::new(2024, 1, 31).unwrap().add_months(-2), CivilDate::new(2023, 11, 30));
        assert_eq!(CivilDate::from_unix_seconds(-1), CivilDate::new(1969, 12, 31));
    }
}
