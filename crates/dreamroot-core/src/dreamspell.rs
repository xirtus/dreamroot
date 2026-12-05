// SPDX-License-Identifier: GPL-3.0-only
//! The Dreamspell (13 Moon) kin count: 260 kin of 20 solar seals and 13
//! galactic tones, its wave spells and the destiny oracle (guide, analog,
//! antipode, occult). This is the modern Argüelles count, a different count
//! from the traditional Tzolk'in in [`crate::maya::Tzolkin`]: it skips 29 February
//! (that day keeps 28 February's kin) and is anchored on 21 December 2012 =
//! Kin 207, Blue Crystal Hand.

use crate::civil::{is_leap_year, CivilDate};

/// Unix day of 2012-12-21, the count's anchor (Kin 207).
const ANCHOR_UNIX_DAY: i64 = 15_695;

/// Seal 1..=20 (20 = Yellow Sun) and tone 1..=13 of one kin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kin(u16);

pub const SEALS: [&str; 20] = [
    "Red Dragon", "White Wind", "Blue Night", "Yellow Seed", "Red Serpent",
    "White Worldbridger", "Blue Hand", "Yellow Star", "Red Moon", "White Dog",
    "Blue Monkey", "Yellow Human", "Red Skywalker", "White Wizard", "Blue Eagle",
    "Yellow Warrior", "Red Earth", "White Mirror", "Blue Storm", "Yellow Sun",
];
pub const TONES: [&str; 13] = [
    "Magnetic", "Lunar", "Electric", "Self-Existing", "Overtone", "Rhythmic", "Resonant",
    "Galactic", "Solar", "Planetary", "Spectral", "Crystal", "Cosmic",
];
/// The five castles of 52 kin (four wave spells each).
pub const CASTLES: [&str; 5] = [
    "Red Eastern Castle of Turning", "White Northern Castle of Crossing", "Blue Western Castle of Burning",
    "Yellow Southern Castle of Giving", "Green Central Castle of Enchantment",
];

/// Seal colour: the four seal colours repeat red, white, blue, yellow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour { Red, White, Blue, Yellow }

/// The four companions of a kin, the destiny oracle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Oracle { pub destiny: Kin, pub guide: Kin, pub analog: Kin, pub antipode: Kin, pub occult: Kin }

impl Kin {
    /// Kin 1..=260.
    pub const fn new(number: u16) -> Option<Self> { if number >= 1 && number <= 260 { Some(Self(number)) } else { None } }
    /// The kin with `seal` 1..=20 and `tone` 1..=13 (one exists for every pair).
    pub fn from_seal_tone(seal: u8, tone: u8) -> Option<Self> {
        if !(1..=20).contains(&seal) || !(1..=13).contains(&tone) { return None; }
        (0..13u16).map(|k| k * 20 + seal as u16).find(|n| (n - 1) % 13 + 1 == tone as u16).and_then(Self::new)
    }
    pub const fn number(self) -> u16 { self.0 }
    pub const fn seal(self) -> u8 { ((self.0 - 1) % 20 + 1) as u8 }
    pub const fn tone(self) -> u8 { ((self.0 - 1) % 13 + 1) as u8 }
    pub fn seal_name(self) -> &'static str { SEALS[self.seal() as usize - 1] }
    pub fn tone_name(self) -> &'static str { TONES[self.tone() as usize - 1] }
    /// The seal's colour word and its animal: ("White", "Wizard").
    pub fn seal_parts(self) -> (&'static str, &'static str) { self.seal_name().split_once(' ').unwrap_or(("", self.seal_name())) }
    /// The castle (52 kin) this kin is in.
    pub fn castle(self) -> &'static str { CASTLES[(self.0 as usize - 1) / 52] }
    pub const fn colour(self) -> Colour {
        match self.seal() % 4 { 1 => Colour::Red, 2 => Colour::White, 3 => Colour::Blue, _ => Colour::Yellow }
    }

    /// The kin of a civil day (the day the person sees, in their zone).
    pub const fn from_date(date: CivilDate) -> Self {
        // 29 February keeps the kin of 28 February.
        let day = if date.month == 2 && date.day == 29 { CivilDate { day: 28, ..date } } else { date };
        let days = day.unix_day() - ANCHOR_UNIX_DAY;
        let leap = leap_days_before(day.year, day.month) - leap_days_before(2012, 12);
        Self(((206 + days - leap).rem_euclid(260) + 1) as u16)
    }
    pub const fn from_unix_day(unix_day: i64) -> Option<Self> {
        match CivilDate::from_unix_day(unix_day) { Some(d) => Some(Self::from_date(d)), None => None }
    }
    /// Unix seconds, already shifted into the person's zone.
    pub const fn from_unix_seconds(seconds: i64) -> Option<Self> { Self::from_unix_day(seconds.div_euclid(86_400)) }

    /// The wave spell (13 kin) this kin is in: its first kin, a tone-1 kin.
    pub fn wave_spell(self) -> Kin { Kin((((self.0 - 1) / 13 * 13 + 1))) }
    /// Which day of its wave spell, 1..=13 (the same as its tone).
    pub const fn wave_day(self) -> u8 { self.tone() }
    /// Wave spell 1..=20.
    pub const fn wave_number(self) -> u8 { ((self.0 - 1) / 13 + 1) as u8 }

    pub fn oracle(self) -> Oracle {
        let (s, t) = (self.seal() as i32, self.tone());
        let seal = |v: i32| (v - 1).rem_euclid(20) as u8 + 1;
        let guide_step = match t { 1 | 6 | 11 => 0, 2 | 7 | 12 => 12, 3 | 8 | 13 => 4, 4 | 9 => 16, _ => 8 };
        let at = |sl: u8, tn: u8| Kin::from_seal_tone(sl, tn).unwrap_or(self);
        Oracle {
            destiny: self,
            guide: at(seal(s + guide_step), t),
            analog: at(seal(19 - s), t),
            antipode: at(seal(s + 10), t),
            occult: at(seal(21 - s), 14 - t),
        }
    }
}

/// The civil day nearest `near` that has kin `kin`: at most 130 days either
/// way (131 across a 29 February, which repeats 28 February's kin).
pub fn date_near(kin: Kin, near: CivilDate) -> Option<CivilDate> {
    let have = Kin::from_date(near).number() as i64;
    let mut step = (kin.number() as i64 - have).rem_euclid(260);
    if step > 130 { step -= 260; }
    let mut d = near.add_days(step)?;
    // A 29 February between them shifts the count by one day.
    let dir = if step < 0 { -1 } else { 1 };
    for _ in 0..2 {
        if Kin::from_date(d) == kin && !(d.month == 2 && d.day == 29) { return Some(d); }
        d = d.add_days(dir)?;
    }
    None
}

/// The 260 civil days of the Tzolk'in round that `day` is in, by kin:
/// `out[n - 1]` is the date of Kin `n` (for a round that crosses 29 February,
/// that day shares 28 February's kin and is left out).
pub fn round(day: CivilDate) -> Option<[CivilDate; 260]> {
    let k = Kin::from_date(day);
    let first = date_near(Kin(1), day.add_days(1 - k.number() as i64)?)?;
    let mut out = [first; 260];
    let mut d = first;
    for slot in out.iter_mut() {
        if d.month == 2 && d.day == 29 { d = d.add_days(1)?; }
        *slot = d;
        d = d.add_days(1)?;
    }
    Some(out)
}

/// 29 Februaries before `year`-`month` (a month after February counts its
/// own year's), from year 0.
const fn leap_days_before(year: i64, month: u8) -> i64 {
    let y = year - 1;
    y.div_euclid(4) - y.div_euclid(100) + y.div_euclid(400) + (is_leap_year(year) && month > 2) as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    fn day(y: i64, m: u8, d: u8) -> Kin {
        Kin::from_date(CivilDate::new(y, m, d).unwrap())
    }
    #[test]
    fn anchors() {
        assert_eq!(day(2012, 12, 21).number(), 207); // Blue Crystal Hand
        assert_eq!((day(2012, 12, 21).seal_name(), day(2012, 12, 21).tone_name()), ("Blue Hand", "Crystal"));
        assert_eq!(day(2013, 7, 26).number(), 164); // Yellow Galactic Seed, 13 Moon new year
        assert_eq!(day(2026, 11, 28).number(), 94); // Electric White Wizard
        assert_eq!(day(2026, 11, 27).number(), 93);
        assert_eq!(day(2024, 2, 29), day(2024, 2, 28));
        assert_eq!(day(2024, 3, 1).number(), day(2024, 2, 28).number() % 260 + 1);
        assert_eq!(day(2012, 12, 20).number(), 206);
        assert_eq!(day(2012, 2, 29), day(2012, 2, 28));
        assert_eq!(day(2012, 3, 1).number(), day(2012, 2, 28).number() % 260 + 1);
        // Every year advances 365 kin = 105 mod 260, leap or not.
        for y in 1990..2100 {
            assert_eq!(day(y + 1, 7, 26).number(), (day(y, 7, 26).number() - 1 + 105) % 260 + 1, "{y}");
        }
    }
    #[test]
    fn names_of_kin_94() {
        let k = Kin::new(94).unwrap();
        assert_eq!((k.seal_parts(), k.tone_name()), (("White", "Wizard"), "Electric"));
        assert_eq!(k.castle(), "White Northern Castle of Crossing");
        assert_eq!(k.wave_spell().seal_name(), "Yellow Human");
        assert_eq!((Kin::new(52).unwrap().castle(), Kin::new(53).unwrap().castle(), Kin::new(260).unwrap().castle()),
            (CASTLES[0], CASTLES[1], CASTLES[4]));
    }
    #[test]
    fn rounds_and_nearest_days() {
        let d = CivilDate::new(2026, 11, 28).unwrap();
        let r = round(d).unwrap();
        for (i, x) in r.iter().enumerate() { assert_eq!(Kin::from_date(*x).number() as usize, i + 1, "{x:?}"); }
        assert_eq!(r[93], d);
        // A round across 29 February 2028 still names each kin once.
        let leap = round(CivilDate::new(2028, 2, 29).unwrap()).unwrap();
        for (i, x) in leap.iter().enumerate() { assert_eq!(Kin::from_date(*x).number() as usize, i + 1); assert!(!(x.month == 2 && x.day == 29)); }
        assert_eq!(date_near(Kin::new(100).unwrap(), d), d.add_days(6));
        assert_eq!(date_near(Kin::new(90).unwrap(), d), d.add_days(-4));
        for n in 1..=260u16 {
            let k = Kin::new(n).unwrap();
            let x = date_near(k, CivilDate::new(2028, 3, 10).unwrap()).unwrap();
            assert_eq!(Kin::from_date(x), k);
        }
    }
    #[test]
    fn oracle_of_kin_94() {
        let k = Kin::new(94).unwrap();
        let o = k.oracle();
        assert_eq!(o.guide.seal_name(), "White Mirror");
        assert_eq!(o.antipode.seal_name(), "Yellow Seed");
        assert_eq!(o.analog.seal_name(), "Red Serpent");
        assert_eq!((o.occult.seal_name(), o.occult.tone_name()), ("Blue Hand", "Spectral"));
        assert_eq!(o.occult.number(), 261 - 94);
        assert_eq!(k.wave_spell().seal_name(), "Yellow Human");
        assert_eq!((k.wave_number(), k.wave_day()), (8, 3));
        assert_eq!(k.colour(), Colour::White);
        for n in 1..=260 { let k = Kin::new(n).unwrap(); assert_eq!(Kin::from_seal_tone(k.seal(), k.tone()), Some(k)); assert_eq!(k.oracle().occult.number(), 261 - n); }
    }
}
