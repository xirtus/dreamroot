// SPDX-License-Identifier: GPL-3.0-only
//! The twenty Maya day signs (the Dreamspell's solar seals) as vector paths:
//! traces of CJLL Wright's day-sign drawings (Wikimedia Commons, CC BY 2.5;
//! the data, not this code, is under that licence; credit in
//! `assets/maya/ATTRIBUTION.md`), written by `scripts/maya_glyphs.py`.
//!
//! Each sign has two filled layers on a 24-unit square: [`Sign::back`], the
//! cartouche's silhouette, filled in the seal's colour, and [`Sign::ink`],
//! the drawing, whose holes are wound against their outlines. Fill both by
//! the nonzero rule so the holes stay open. Paths use only absolute `M`,
//! `L`, `C` and `Z`; [`segments`] walks them without allocating.

use crate::dreamspell::Colour;

/// The path data, one line per layer: `NN seal layer PATH`.
pub static SOURCE: &str = include_str!("../../../assets/maya/day-signs.txt");

/// The credit any program drawing these signs must show.
pub const CREDIT: &str = "Maya day signs after drawings by CJLL Wright (Wikimedia Commons), CC BY 2.5";

/// The grid the paths are drawn on: 0..24 in x and y, y down.
pub const GRID: f32 = 24.0;

/// Default seal colours (0xRRGGBB) and the ink the drawings are made in.
pub const fn seal_colour(c: Colour) -> u32 {
    match c { Colour::Red => 0xD8453E, Colour::White => 0xF2EFE9, Colour::Blue => 0x3F6FD1, Colour::Yellow => 0xF2C230 }
}
pub const INK: u32 = 0x1C1A1B;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign { pub back: &'static str, pub ink: &'static str }

/// Seal 1..=20 (1 = Imix, Red Dragon; 20 = Ajaw, Yellow Sun).
pub fn sign(seal: u8) -> Option<Sign> {
    let mut back = None;
    for l in SOURCE.lines() {
        if l.starts_with('#') { continue; }
        let mut it = l.splitn(4, ' ');
        let (Some(n), Some(_name), Some(layer), Some(data)) = (it.next(), it.next(), it.next(), it.next()) else { continue };
        if n.parse::<u8>().ok() != Some(seal) { continue; }
        match layer { "back" => back = Some(data), "ink" => return back.map(|back| Sign { back, ink: data }), _ => {} }
    }
    None
}

/// One path command, in grid units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    MoveTo(f32, f32),
    LineTo(f32, f32),
    CubicTo(f32, f32, f32, f32, f32, f32),
    Close,
}

/// The commands of one layer's path. Stops at the first malformed command.
pub fn segments(data: &str) -> Segments<'_> { Segments { words: data.split_ascii_whitespace() } }

pub struct Segments<'a> { words: core::str::SplitAsciiWhitespace<'a> }

impl Segments<'_> {
    fn num(&mut self, first: Option<&str>) -> Option<f32> { first.or_else(|| self.words.next())?.parse().ok() }
}

impl Iterator for Segments<'_> {
    type Item = Segment;
    fn next(&mut self) -> Option<Segment> {
        let w = self.words.next()?;
        let (cmd, rest) = w.split_at(1);
        let first = if rest.is_empty() { None } else { Some(rest) };
        Some(match cmd {
            "M" => Segment::MoveTo(self.num(first)?, self.num(None)?),
            "L" => Segment::LineTo(self.num(first)?, self.num(None)?),
            "C" => Segment::CubicTo(self.num(first)?, self.num(None)?, self.num(None)?, self.num(None)?, self.num(None)?, self.num(None)?),
            "Z" | "z" => Segment::Close,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_sign_parses() {
        for seal in 1..=20 {
            let s = sign(seal).expect("sign");
            for data in [s.back, s.ink] {
                let words = data.split_ascii_whitespace().filter(|w| w.starts_with(['M', 'L', 'C', 'Z'])).count();
                let segs: usize = segments(data).count();
                assert_eq!(segs, words, "seal {seal}");
                for seg in segments(data) {
                    let pts: &[f32] = match seg {
                        Segment::MoveTo(x, y) | Segment::LineTo(x, y) => &[x, y],
                        Segment::CubicTo(a, b, c, d, e, f) => &[a, b, c, d, e, f],
                        Segment::Close => &[],
                    };
                    assert!(pts.iter().all(|v| (-0.5..=GRID + 0.5).contains(v)), "seal {seal}: {pts:?}");
                }
            }
        }
        assert!(sign(0).is_none() && sign(21).is_none());
    }
}
