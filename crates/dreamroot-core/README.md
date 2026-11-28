# dreamroot-core

The calendar core of [Dreamroot](https://github.com/xirtus/dreamroot):

- `civil`: proleptic Gregorian dates and Unix day numbers.
- `maya`: Long Count (GMT 584283), Tzolk'in and Haab'.
- `dreamspell`: the 13 Moon kin count, wave spells, castles and the destiny
  oracle (guide, analog, antipode, occult).
- `layout`: the oracle cross and wave spell grid of the 13 Moon day charts,
  wave gates, the Harmonic Module and its 52 portal days.
- `glyphs`: the twenty traced Maya day signs as vector paths (two layers,
  nonzero fill), and a path walker that needs no allocation.

`no_std`, no dependencies and no allocation, so an operating system's clock
and a desktop app can share it.

```rust
use dreamroot_core::{CivilDate, Kin, MayaDate};
let day = CivilDate::new(2026, 11, 28).unwrap();
assert_eq!(MayaDate::from_date(day).unwrap().long_count.to_string(), "13.0.14.2.10");
let kin = Kin::from_date(day);
assert_eq!((kin.number(), kin.tone_name(), kin.seal_name()), (94, "Electric", "White Wizard"));
```

Code: GPL-3.0-only. The day-sign data (`assets/maya/day-signs.txt`, embedded
by `glyphs`) is CC BY 2.5, after drawings by CJLL Wright; any program that
draws the signs must credit them (`glyphs::CREDIT`). See
`assets/maya/ATTRIBUTION.md`.
