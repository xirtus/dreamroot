# Dreamroot

A planning calendar that lives in two counts at once: the Gregorian month and
week you schedule your life by, and the Maya cycles turning underneath it.
Plan events as simply as in any calendar app, and see every day's place in the
13 tones, the 20 day signs, the 13-day wave spell, the 260-day Tzolk'in and
the Long Count.

![Month view](docs/screenshots/month.png)

## Three ways to look at time

- **Month.** The Gregorian month, each day with its Maya tone (dots and bars)
  and day sign. A coloured ribbon along the top of every day follows the
  13-day wave spell, so each wave reads as a thread running through the
  7-day weeks. Gates of the wave (days 1, 5, 9 and 13) and the 52 portal days
  are marked.
- **Week.** Hours for timed events, an all-day row, and each day's kin in the
  header.
- **260.** The Tzolk'in round as the Harmonic Module: 13 columns of 20 days,
  the day signs down the side, and the Gregorian date each day falls on this
  round. Events show as dots, and the current wave spell is tinted.

The day panel shows the chosen day both ways (date, Long Count, Tzolk'in and
Haab'), its oracle cross (guide, antipode, analog, occult) and wave spell laid
out like the 13 Moon day charts, and a dial of concentric rings showing where
the day stands in the week, wave, seal, month, Tzolk'in and Haab' together.

| Week | 260 | Day theme |
| --- | --- | --- |
| ![Week view](docs/screenshots/week.png) | ![260 view](docs/screenshots/loom.png) | ![Day theme](docs/screenshots/month-day-theme.png) |

## Planning

- Double-click a day (or an hour in the week view) to add an event; click an
  event to edit it.
- Events can repeat by the Gregorian calendar (daily, weekly, monthly,
  yearly) or by Maya cycles: every wave spell (13 days), every winal with the
  same seal (20 days), or every 260 days on the same kin.
- Import and export `.ics` files from the menu, to trade events with Google
  Calendar, Apple Calendar and others. Maya repeats export as standard
  `FREQ=DAILY;INTERVAL=13/20/260` rules, so they survive the trip.
- Events are kept in `events.json` in your data folder
  (`~/.local/share/Dreamroot` on Linux, `~/Library/Application Support/Dreamroot`
  on macOS, `%APPDATA%\Dreamroot` on Windows).

Keys: ← → move by a month, week or round; ↑ ↓ move a day; T today; M, W, L
switch view; N new event.

## Download and build

Every push builds Linux, macOS (Apple silicon, as `Dreamroot.app`) and Windows
binaries in [CI](../../actions); download them from the run's artifacts.

To build yourself, install [Rust](https://rustup.rs) and run:

```sh
cargo run --release -p dreamroot
```

On Linux you need the usual desktop libraries (X11 or Wayland, OpenGL and
`libxkbcommon`), which any desktop install already has.

## The counts

- **Long Count and Calendar Round** (Tzolk'in and Haab'): the classic Maya
  count, using the Goodman–Martínez–Thompson correlation GMT 584283. Today in
  the Long Count is shown as, for example, `13.0.14.2.10`.
- **Day signs, tones, oracle and wave spells:** the Dreamspell (13 Moon)
  count, anchored on 21 December 2012 = Kin 207, in which 29 February keeps
  28 February's kin. It runs differently from the classic Tzolk'in, which
  Dreamroot shows alongside it in words.

## dreamroot-core

All the calendar math and the day-sign artwork live in
[`crates/dreamroot-core`](crates/dreamroot-core): `no_std`, no dependencies, no
allocation. The [SexOS](https://github.com/xirtus/sexos) desktop clock uses the
same crate, so both always agree on the day.

## Licence

Dreamroot's code is under the GNU General Public License, version 3 (see
`LICENSE`).

The Maya day signs are traced from drawings by CJLL Wright (Wikimedia
Commons) and are under Creative Commons Attribution 2.5, not the GPL. See
[`assets/maya/ATTRIBUTION.md`](assets/maya/ATTRIBUTION.md); keep that credit
with them when you reuse them.
