// SPDX-License-Identifier: GPL-3.0-only
//! The Maya Long Count and Calendar Round (Tzolk'in and Haab').
//!
//! The Long Count uses the Goodman–Martínez–Thompson correlation GMT 584283
//! on civil days. B'ak'tun is not wrapped modulo 13, and days before the
//! Long Count origin (11 August 3114 BCE) are rejected rather than given an
//! unspecified signed notation.

use crate::CivilDate;

/// GMT correlation: Julian Day Number of Long Count 0.0.0.0.0.
pub const GMT_CORRELATION: i64 = 584_283;
/// Julian Day Number of 1970-01-01.
pub const UNIX_EPOCH_JDN: i64 = 2_440_588;
/// Long Count days at 1970-01-01.
pub const UNIX_EPOCH_LONG_COUNT_DAYS: i64 = UNIX_EPOCH_JDN - GMT_CORRELATION;

pub const BAKTUN_DAYS: i64 = 144_000;
pub const KATUN_DAYS: i64 = 7_200;
pub const TUN_DAYS: i64 = 360;
pub const WINAL_DAYS: i64 = 20;

/// Long Count days since 0.0.0.0.0 of a Unix day; `None` before the origin.
pub const fn days_of_unix_day(unix_day: i64) -> Option<i64> {
    let days = unix_day + UNIX_EPOCH_LONG_COUNT_DAYS;
    if days < 0 { None } else { Some(days) }
}

/// A Long Count date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LongCount { pub baktun: u64, pub katun: u8, pub tun: u8, pub winal: u8, pub kin: u8 }

impl LongCount {
    pub const fn from_days(days: i64) -> Option<Self> {
        if days < 0 { return None; }
        Some(Self {
            baktun: (days / BAKTUN_DAYS) as u64,
            katun: (days % BAKTUN_DAYS / KATUN_DAYS) as u8,
            tun: (days % KATUN_DAYS / TUN_DAYS) as u8,
            winal: (days % TUN_DAYS / WINAL_DAYS) as u8,
            kin: (days % WINAL_DAYS) as u8,
        })
    }
    pub const fn from_unix_day(unix_day: i64) -> Option<Self> {
        match days_of_unix_day(unix_day) { Some(d) => Self::from_days(d), None => None }
    }
    pub const fn from_date(date: CivilDate) -> Option<Self> { Self::from_unix_day(date.unix_day()) }

    /// Days since the origin, rejecting out-of-range places.
    pub fn days(self) -> Option<i64> {
        if self.katun >= 20 || self.tun >= 20 || self.winal >= 18 || self.kin >= 20 { return None; }
        (i64::try_from(self.baktun).ok()?).checked_mul(BAKTUN_DAYS)?
            .checked_add(self.katun as i64 * KATUN_DAYS + self.tun as i64 * TUN_DAYS
                + self.winal as i64 * WINAL_DAYS + self.kin as i64)
    }
    pub fn unix_day(self) -> Option<i64> { self.days()?.checked_sub(UNIX_EPOCH_LONG_COUNT_DAYS) }
    pub fn to_date(self) -> Option<CivilDate> { CivilDate::from_unix_day(self.unix_day()?) }

    /// The five places, b'ak'tun first (b'ak'tun saturates at `u8::MAX`).
    pub const fn places(self) -> [u8; 5] {
        [if self.baktun > 255 { 255 } else { self.baktun as u8 }, self.katun, self.tun, self.winal, self.kin]
    }
}

impl core::fmt::Display for LongCount {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}.{}.{}.{}.{}", self.baktun, self.katun, self.tun, self.winal, self.kin)
    }
}

pub const PLACE_NAMES: [&str; 5] = ["B'ak'tun", "K'atun", "Tun", "Winal", "K'in"];
/// How many of each place make one of the place above it (b'ak'tun: 20 to a
/// piktun; the present era turns at 13).
pub const PLACE_SIZES: [u8; 5] = [20, 20, 20, 18, 20];
/// Days in one of each place.
pub const PLACE_DAYS: [i64; 5] = [BAKTUN_DAYS, KATUN_DAYS, TUN_DAYS, WINAL_DAYS, 1];

/// Where one day stands in one Long Count cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cycle {
    /// Which place (index into [`PLACE_NAMES`]): the cycle is one of this place.
    pub place: usize,
    /// Days of this cycle already behind the day (0 on its first day).
    pub done: i64,
    /// Days in the whole cycle.
    pub length: i64,
    /// Long Count days of the cycle's first day.
    pub start: i64,
}

impl Cycle {
    /// The day's cycles, longest first: the b'ak'tun it is in (144,000 days),
    /// the k'atun (7,200), the tun (360), the winal (20) and the k'in (1).
    pub const fn of(days: i64) -> [Cycle; 5] {
        let mut out = [Cycle { place: 0, done: 0, length: 1, start: 0 }; 5];
        let mut i = 0;
        while i < 5 {
            let length = PLACE_DAYS[i];
            let done = days.rem_euclid(length);
            out[i] = Cycle { place: i, done, length, start: days - done };
            i += 1;
        }
        out
    }
    /// Which sub-place of this cycle the day is in, 0-based (the winal of a
    /// tun, the tun of a k'atun, ...), and how many there are.
    pub const fn step(self) -> (u8, u8) {
        if self.place >= 4 { return (0, 1); }
        ((self.done / PLACE_DAYS[self.place + 1]) as u8, PLACE_SIZES[self.place + 1])
    }
}

/// The 260-day Tzolk'in: a number 1..=13 with one of twenty day names (`name` 0..=19, 0 = Imix).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tzolkin { pub number: u8, pub name: u8 }

/// The 365-day Haab': day 0..=19 of months 0..=17, or 0..=4 of Wayeb' (18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Haab { pub day: u8, pub month: u8 }

pub const TZOLKIN_NAMES: [&str; 20] = [
    "Imix", "Ik'", "Ak'bal", "K'an", "Chikchan", "Kimi", "Manik'", "Lamat", "Muluk", "Ok",
    "Chuwen", "Eb", "Ben", "Ix", "Men", "Kib", "Kaban", "Etz'nab", "Kawak", "Ajaw",
];
pub const HAAB_MONTHS: [&str; 19] = [
    "Pop", "Wo'", "Sip", "Sotz'", "Sek", "Xul", "Yaxk'in", "Mol", "Ch'en", "Yax",
    "Sak'", "Keh", "Mak", "K'ank'in", "Muwan", "Pax", "K'ayab", "Kumk'u", "Wayeb'",
];

impl Tzolkin {
    /// 0.0.0.0.0 is 4 Ajaw.
    pub const fn from_days(days: i64) -> Self {
        Self { number: ((days + 3).rem_euclid(13) + 1) as u8, name: (days + 19).rem_euclid(20) as u8 }
    }
    pub const fn name(self) -> &'static str { TZOLKIN_NAMES[self.name as usize % 20] }
    /// Position 1..=260 in the 260-day count (1 Imix = 1, 13 Ajaw = 260).
    pub const fn position(self) -> u16 {
        let (n, s) = (self.number as u16 - 1, self.name as u16);
        // The k with k % 13 == n and k % 20 == s, 0..260.
        let mut k = s;
        while k % 13 != n { k += 20; }
        k + 1
    }
}

impl core::fmt::Display for Tzolkin {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { write!(f, "{} {}", self.number, self.name()) }
}

impl Haab {
    /// 0.0.0.0.0 is 8 Kumk'u.
    pub const fn from_days(days: i64) -> Self {
        let at = (days + 17 * 20 + 8).rem_euclid(365);
        Self { day: (at % 20) as u8, month: (at / 20) as u8 }
    }
    pub const fn month_name(self) -> &'static str { HAAB_MONTHS[self.month as usize % 19] }
}

impl core::fmt::Display for Haab {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { write!(f, "{} {}", self.day, self.month_name()) }
}

/// A full Maya date for one day: Long Count plus Calendar Round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MayaDate { pub long_count: LongCount, pub tzolkin: Tzolkin, pub haab: Haab }

impl MayaDate {
    pub const fn from_days(days: i64) -> Option<Self> {
        match LongCount::from_days(days) {
            Some(long_count) => Some(Self { long_count, tzolkin: Tzolkin::from_days(days), haab: Haab::from_days(days) }),
            None => None,
        }
    }
    pub const fn from_unix_day(unix_day: i64) -> Option<Self> {
        match days_of_unix_day(unix_day) { Some(d) => Self::from_days(d), None => None }
    }
    pub const fn from_date(date: CivilDate) -> Option<Self> { Self::from_unix_day(date.unix_day()) }
    /// Unix seconds, already shifted into the person's zone if wanted.
    pub const fn from_unix_seconds(seconds: i64) -> Option<Self> { Self::from_unix_day(seconds.div_euclid(86_400)) }

    /// "13.0.14.2.10" into `out`; returns the length written (truncates).
    pub fn write_long_count(&self, out: &mut [u8]) -> usize {
        let lc = self.long_count;
        let mut w = Writer { out, n: 0 };
        w.num(lc.baktun);
        for place in [lc.katun, lc.tun, lc.winal, lc.kin] { w.put(b"."); w.num(place as u64); }
        w.n
    }
    /// "11 Ok 3 Mak" into `out`; returns the length written (truncates).
    pub fn write_calendar_round(&self, out: &mut [u8]) -> usize {
        let mut w = Writer { out, n: 0 };
        w.num(self.tzolkin.number as u64); w.put(b" "); w.put(self.tzolkin.name().as_bytes());
        w.put(b" ");
        w.num(self.haab.day as u64); w.put(b" "); w.put(self.haab.month_name().as_bytes());
        w.n
    }
    /// "13.0.14.2.10 11 Ok 3 Mak" into `out`; returns the length written.
    pub fn write_full(&self, out: &mut [u8]) -> usize {
        let mut n = self.write_long_count(out);
        if n < out.len() { out[n] = b' '; n += 1; }
        n + self.write_calendar_round(&mut out[n..])
    }
}

impl core::fmt::Display for MayaDate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} {} {}", self.long_count, self.tzolkin, self.haab)
    }
}

struct Writer<'a> { out: &'a mut [u8], n: usize }
impl Writer<'_> {
    fn put(&mut self, bytes: &[u8]) {
        for &b in bytes { if self.n < self.out.len() { self.out[self.n] = b; self.n += 1; } }
    }
    fn num(&mut self, mut v: u64) {
        let mut d = [0u8; 20];
        let mut k = 0;
        loop { d[k] = b'0' + (v % 10) as u8; k += 1; v /= 10; if v == 0 { break; } }
        while k > 0 { k -= 1; self.put(&[d[k]]); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn lc(b: u64, k: u8, t: u8, w: u8, i: u8) -> LongCount { LongCount { baktun: b, katun: k, tun: t, winal: w, kin: i } }
    fn day(y: i64, m: u8, d: u8) -> MayaDate { MayaDate::from_date(CivilDate::new(y, m, d).unwrap()).unwrap() }
    #[test]
    fn cycles_of_a_day() {
        let days = lc(13, 0, 14, 2, 10).days().unwrap();
        let c = Cycle::of(days);
        assert_eq!((c[0].done, c[0].length), (14 * TUN_DAYS + 2 * WINAL_DAYS + 10, BAKTUN_DAYS));
        assert_eq!(c[0].step(), (0, 20));
        assert_eq!(c[1].step(), (14, 20));
        assert_eq!(c[2].step(), (2, 18));
        assert_eq!(c[3].step(), (10, 20));
        assert_eq!((c[3].start, c[3].done), (days - 10, 10));
        assert_eq!(c[4].step(), (0, 1));
    }

    #[test]
    fn anchors() {
        let e = day(2012, 12, 21);
        assert_eq!(e.long_count, lc(13, 0, 0, 0, 0));
        assert_eq!((e.tzolkin.to_string(), e.haab.to_string()), ("4 Ajaw".into(), "3 K'ank'in".into()));
        assert_eq!(day(2026, 11, 28).long_count.to_string(), "13.0.14.2.10");
        assert_eq!(day(2012, 12, 20).long_count, lc(12, 19, 19, 17, 19));
        // GMT 584283: 0.0.0.0.0 is 11 August 3114 BCE (astronomical -3113).
        let origin = CivilDate::new(-3113, 8, 11).unwrap();
        assert_eq!(LongCount::from_date(origin), Some(lc(0, 0, 0, 0, 0)));
        assert!(LongCount::from_date(origin.add_days(-1).unwrap()).is_none());
        let o = MayaDate::from_days(0).unwrap();
        assert_eq!((o.tzolkin.to_string(), o.haab.to_string()), ("4 Ajaw".into(), "8 Kumk'u".into()));
        let mut buf = [0u8; 40];
        let n = day(2026, 11, 28).write_full(&mut buf);
        assert_eq!(core::str::from_utf8(&buf[..n]).unwrap(), day(2026, 11, 28).to_string());
    }

    #[test]
    fn carries_and_round_trips() {
        assert_eq!(LongCount::from_days(19), Some(lc(0, 0, 0, 0, 19)));
        assert_eq!(LongCount::from_days(20), Some(lc(0, 0, 0, 1, 0)));
        assert_eq!(LongCount::from_days(360), Some(lc(0, 0, 1, 0, 0)));
        assert_eq!(LongCount::from_days(7_200), Some(lc(0, 1, 0, 0, 0)));
        assert_eq!(LongCount::from_days(144_000), Some(lc(1, 0, 0, 0, 0)));
        assert_eq!(LongCount::from_days(14 * 144_000), Some(lc(14, 0, 0, 0, 0)));
        for days in (0..3_000_000).step_by(97) {
            let date = LongCount::from_days(days).unwrap();
            assert_eq!(date.days(), Some(days));
            assert_eq!(LongCount::from_date(date.to_date().unwrap()), Some(date));
        }
        assert_eq!((0..365).map(Haab::from_days).filter(|h| h.month == 18).count(), 5);
        for d in 0..260 { assert_eq!(Tzolkin::from_days(d).position() as i64, (d + 159).rem_euclid(260) + 1); }
        assert_eq!(Tzolkin { number: 1, name: 0 }.position(), 1);
        assert_eq!(Tzolkin { number: 13, name: 19 }.position(), 260);
    }
}
