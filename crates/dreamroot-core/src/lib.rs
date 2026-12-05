// SPDX-License-Identifier: GPL-3.0-only
//! Dreamroot's calendar core: the Maya Long Count and Calendar Round
//! ([`maya`]), the Dreamspell (13 Moon) kin count with its wave spells and
//! destiny oracle ([`dreamspell`]), the layout of the oracle cross and wave
//! spell ([`layout`]), and the twenty traced Maya day signs ([`glyphs`]).
//!
//! Every count is keyed on a civil day: a proleptic Gregorian [`CivilDate`],
//! or its Unix day number (days since 1970-01-01). Time zones are the
//! caller's: give the day the person sees on their wall.
//!
//! `no_std`, no dependencies and no allocation, so an operating system's
//! clock (SexOS's SilkBar) and a desktop app share exactly the same math.
#![cfg_attr(not(test), no_std)]

pub mod civil;
pub mod dreamspell;
pub mod glyphs;
pub mod layout;
pub mod maya;

pub use civil::{is_leap_year, CivilDate};
pub use dreamspell::{Colour, Kin, Oracle};
pub use maya::{Cycle, Haab, LongCount, MayaDate, Tzolkin};

/// Maya numerals for 0..=19 (a tone is 1..=13): the number of bars (fives)
/// and dots (ones).
pub const fn numeral(n: u8) -> (u8, u8) { (n / 5, n % 5) }

#[cfg(test)]
mod tests {
    #[test]
    fn numerals() {
        assert_eq!(super::numeral(13), (2, 3));
        assert_eq!(super::numeral(5), (1, 0));
        assert_eq!(super::numeral(1), (0, 1));
    }
}
