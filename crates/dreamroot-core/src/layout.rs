// SPDX-License-Identifier: GPL-3.0-only
//! Where things go in the 13 Moon day chart: the oracle cross on a 3 x 3
//! grid and the wave spell's 13 days as a U on a 5 x 5 grid (days 1..=5
//! down the left, 6..=9 along the bottom, 10..=12 up the right, 13 beside
//! 12). Cells are `(column, row)` from the top left; scale them to pixels.

/// The cross cells: guide above, antipode left, destiny centre, analog
/// right, occult below, in [`crate::Oracle`] field order.
pub const CROSS: [(u8, u8); 5] = [(1, 0), (0, 1), (1, 1), (2, 1), (1, 2)];
pub const GUIDE: usize = 0;
pub const ANTIPODE: usize = 1;
pub const DESTINY: usize = 2;
pub const ANALOG: usize = 3;
pub const OCCULT: usize = 4;

/// The wave spell cell of day `tone` 1..=13.
pub const fn wave_slot(tone: u8) -> (u8, u8) {
    match tone {
        1..=5 => (0, tone - 1),
        6..=9 => (tone - 5, 4),
        10..=12 => (4, 13 - tone),
        _ => (3, 1),
    }
}

/// Days 1, 5, 9 and 13 are the wave spell's gates (magnetic, overtone,
/// solar, cosmic): purpose, power, intention, presence.
pub const fn is_gate(tone: u8) -> bool { matches!(tone, 1 | 5 | 9 | 13) }

/// The 260-day Harmonic Module: kin `n` sits in column `(n - 1) / 20`
/// (13 columns) and row `(n - 1) % 20` (20 rows, seals 1..=20 top to bottom).
pub const fn module_cell(kin: u16) -> (u8, u8) { (((kin - 1) / 20) as u8, ((kin - 1) % 20) as u8) }

/// The 52 galactic activation portal kin of the Dreamspell's Harmonic
/// Module (the "loom of Maya"), symmetric: `n` is a portal when `261 - n` is.
pub const PORTALS: [u16; 52] = [
    1, 20, 22, 39, 43, 50, 51, 58, 64, 69, 72, 77, 85, 88, 93, 96,
    106, 107, 108, 109, 110, 111, 112, 113, 114, 115,
    146, 147, 148, 149, 150, 151, 152, 153, 154, 155,
    165, 168, 173, 176, 184, 189, 192, 197, 203, 210, 211, 218, 222, 239, 241, 260,
];
pub const fn is_portal(kin: u16) -> bool {
    let mut i = 0;
    while i < PORTALS.len() { if PORTALS[i] == kin { return true; } i += 1; }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave_u() {
        let cells: [(u8, u8); 13] = core::array::from_fn(|i| wave_slot(i as u8 + 1));
        for (i, a) in cells.iter().enumerate() { for b in &cells[i + 1..] { assert_ne!(a, b); } }
        assert_eq!(wave_slot(1), (0, 0));
        assert_eq!(wave_slot(9), (4, 4));
        assert_eq!(wave_slot(12), (4, 1));
        assert_eq!(module_cell(1), (0, 0));
        assert_eq!(module_cell(260), (12, 19));
        for n in 1..=260u16 { assert_eq!(is_portal(n), is_portal(261 - n), "{n}"); }
    }
}
