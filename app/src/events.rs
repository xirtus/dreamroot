// SPDX-License-Identifier: GPL-3.0-only
//! Events: what the person plans, when it repeats (by the Gregorian
//! calendar or by Maya cycles), where it is kept, and iCalendar import and
//! export so Dreamroot can trade events with other calendars.

use std::path::PathBuf;

use dreamroot_core::CivilDate;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Repeat {
    #[default]
    Never,
    Daily,
    Weekly,
    Monthly,
    Yearly,
    /// Every 13 days: the same tone, each wave spell.
    Wave,
    /// Every 20 days: the same seal (a winal).
    Seal,
    /// Every 260 days: the same kin (a galactic return).
    Kin,
}

impl Repeat {
    pub const ALL: [Repeat; 8] = [Repeat::Never, Repeat::Daily, Repeat::Weekly, Repeat::Monthly, Repeat::Yearly, Repeat::Wave, Repeat::Seal, Repeat::Kin];
    pub fn label(self) -> &'static str {
        match self {
            Repeat::Never => "Does not repeat",
            Repeat::Daily => "Every day",
            Repeat::Weekly => "Every week",
            Repeat::Monthly => "Every month",
            Repeat::Yearly => "Every year",
            Repeat::Wave => "Every wave spell (13 days)",
            Repeat::Seal => "Every winal, same seal (20 days)",
            Repeat::Kin => "Every 260 days, same kin",
        }
    }
    fn every(self) -> Option<i64> {
        match self { Repeat::Daily => Some(1), Repeat::Weekly => Some(7), Repeat::Wave => Some(13), Repeat::Seal => Some(20), Repeat::Kin => Some(260), _ => None }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub title: String,
    /// Unix day of the first occurrence.
    pub day: i64,
    /// Minutes after midnight; `None` = all day.
    pub start: Option<u16>,
    pub end: Option<u16>,
    #[serde(default)]
    pub repeat: Repeat,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub colour: u8,
}

impl Event {
    pub fn occurs_on(&self, day: i64) -> bool {
        if day < self.day { return false; }
        if day == self.day { return true; }
        if let Some(n) = self.repeat.every() { return (day - self.day) % n == 0; }
        let (Some(a), Some(b)) = (CivilDate::from_unix_day(self.day), CivilDate::from_unix_day(day)) else { return false };
        match self.repeat {
            Repeat::Monthly => a.day == b.day,
            Repeat::Yearly => a.day == b.day && a.month == b.month,
            _ => false,
        }
    }
    pub fn time_label(&self) -> String {
        match (self.start, self.end) {
            (None, _) => "All day".into(),
            (Some(s), Some(e)) if e > s => format!("{} – {}", hm(s), hm(e)),
            (Some(s), _) => hm(s),
        }
    }
}

pub fn hm(m: u16) -> String { format!("{:02}:{:02}", m / 60, m % 60) }

#[derive(Default, Serialize, Deserialize)]
pub struct Store {
    pub events: Vec<Event>,
    #[serde(skip)]
    path: Option<PathBuf>,
}

pub fn data_dir() -> Option<PathBuf> { dirs::data_dir().map(|d| d.join("Dreamroot")) }

impl Store {
    pub fn load() -> Self {
        let path = data_dir().map(|d| d.join("events.json"));
        let mut s: Store = path.as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        s.path = path;
        s
    }
    pub fn save(&self) -> Result<(), String> {
        let Some(p) = &self.path else { return Err("no data folder on this system".into()) };
        if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, p).map_err(|e| e.to_string())
    }
    pub fn next_id(&self) -> u64 { self.events.iter().map(|e| e.id).max().unwrap_or(0) + 1 }
    pub fn upsert(&mut self, e: Event) {
        match self.events.iter_mut().find(|x| x.id == e.id) { Some(x) => *x = e, None => self.events.push(e) }
    }
    pub fn remove(&mut self, id: u64) { self.events.retain(|e| e.id != id); }
    /// Events on `day`, all-day first, then by start time.
    pub fn on(&self, day: i64) -> Vec<&Event> {
        let mut v: Vec<&Event> = self.events.iter().filter(|e| e.occurs_on(day)).collect();
        v.sort_by_key(|e| (e.start.map_or(0, |s| s as i32 + 1), e.id));
        v
    }
}

// ---- iCalendar (RFC 5545), the subset calendars trade every day ----

fn ics_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n")
}
fn ics_unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() { Some('n') | Some('N') => out.push('\n'), Some(o) => out.push(o), None => {} }
        } else { out.push(c); }
    }
    out
}
fn ymd(d: i64) -> String {
    let c = CivilDate::from_unix_day(d).unwrap_or(CivilDate { year: 1970, month: 1, day: 1 });
    format!("{:04}{:02}{:02}", c.year, c.month, c.day)
}

pub fn to_ics(events: &[Event]) -> String {
    let mut s = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Dreamroot//Dreamroot 0.1//EN\r\nCALSCALE:GREGORIAN\r\n");
    for e in events {
        s += "BEGIN:VEVENT\r\n";
        s += &format!("UID:dreamroot-{}@dreamroot\r\n", e.id);
        s += &format!("DTSTAMP:{}T000000Z\r\n", ymd(e.day));
        match e.start {
            None => {
                s += &format!("DTSTART;VALUE=DATE:{}\r\n", ymd(e.day));
                s += &format!("DTEND;VALUE=DATE:{}\r\n", ymd(e.day + 1));
            }
            Some(st) => {
                let en = e.end.filter(|&en| en > st).unwrap_or(st + 60).min(24 * 60 - 1);
                s += &format!("DTSTART:{}T{:02}{:02}00\r\n", ymd(e.day), st / 60, st % 60);
                s += &format!("DTEND:{}T{:02}{:02}00\r\n", ymd(e.day), en / 60, en % 60);
            }
        }
        let rule = match e.repeat {
            Repeat::Never => None,
            Repeat::Daily => Some("FREQ=DAILY".to_string()),
            Repeat::Weekly => Some("FREQ=WEEKLY".into()),
            Repeat::Monthly => Some("FREQ=MONTHLY".into()),
            Repeat::Yearly => Some("FREQ=YEARLY".into()),
            Repeat::Wave => Some("FREQ=DAILY;INTERVAL=13".into()),
            Repeat::Seal => Some("FREQ=DAILY;INTERVAL=20".into()),
            Repeat::Kin => Some("FREQ=DAILY;INTERVAL=260".into()),
        };
        if let Some(r) = rule { s += &format!("RRULE:{r}\r\n"); }
        s += &fold(&format!("SUMMARY:{}", ics_escape(&e.title)));
        if !e.notes.is_empty() { s += &fold(&format!("DESCRIPTION:{}", ics_escape(&e.notes))); }
        s += "END:VEVENT\r\n";
    }
    s += "END:VCALENDAR\r\n";
    s
}

/// One content line, folded at 75 octets.
fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut n = 0;
    for c in line.chars() {
        if n + c.len_utf8() > 74 { out += "\r\n "; n = 1; }
        out.push(c);
        n += c.len_utf8();
    }
    out + "\r\n"
}

/// (unix day, minutes) of an iCalendar date or date-time value. UTC times
/// (`Z`) are moved into the local zone; zoned and floating times are taken as local.
fn parse_when(v: &str) -> Option<(i64, Option<u16>)> {
    let v = v.trim();
    let date = |s: &str| -> Option<CivilDate> {
        CivilDate::new(s.get(0..4)?.parse().ok()?, s.get(4..6)?.parse().ok()?, s.get(6..8)?.parse().ok()?)
    };
    let d = date(v)?;
    let Some(t) = v.get(9..15) else { return Some((d.unix_day(), None)) };
    let (h, m): (u16, u16) = (t.get(0..2)?.parse().ok()?, t.get(2..4)?.parse().ok()?);
    if v.ends_with('Z') {
        use chrono::{Local, TimeZone};
        let secs = d.unix_day() * 86_400 + h as i64 * 3600 + m as i64 * 60;
        let local = Local.timestamp_opt(secs, 0).single()?.naive_local();
        let day = local.and_utc().timestamp().div_euclid(86_400);
        let mins = (local.and_utc().timestamp().rem_euclid(86_400) / 60) as u16;
        return Some((day, Some(mins)));
    }
    Some((d.unix_day(), Some(h * 60 + m)))
}

pub fn from_ics(text: &str, mut next_id: u64) -> Vec<Event> {
    // Unfold continuation lines.
    let mut lines: Vec<String> = Vec::new();
    for raw in text.split('\n') {
        let raw = raw.trim_end_matches('\r');
        if (raw.starts_with(' ') || raw.starts_with('\t')) && !lines.is_empty() {
            lines.last_mut().unwrap().push_str(&raw[1..]);
        } else { lines.push(raw.to_string()); }
    }
    let mut out = Vec::new();
    let mut cur: Option<(Option<(i64, Option<u16>)>, Option<(i64, Option<u16>)>, String, String, Repeat)> = None;
    for l in &lines {
        let Some((key, value)) = l.split_once(':') else { continue };
        let name = key.split(';').next().unwrap_or("").to_ascii_uppercase();
        match (name.as_str(), value) {
            ("BEGIN", "VEVENT") => cur = Some((None, None, String::new(), String::new(), Repeat::Never)),
            ("END", "VEVENT") => {
                if let Some((Some((day, start)), end, title, notes, repeat)) = cur.take() {
                    let end = match (start, end) { (Some(_), Some((d2, Some(m)))) if d2 == day => Some(m), _ => None };
                    out.push(Event { id: next_id, title: if title.is_empty() { "Untitled".into() } else { title }, day, start, end, repeat, notes, colour: 4 });
                    next_id += 1;
                }
            }
            (n, v) => if let Some(c) = cur.as_mut() {
                match n {
                    "DTSTART" => c.0 = parse_when(v),
                    "DTEND" => c.1 = parse_when(v),
                    "SUMMARY" => c.2 = ics_unescape(v),
                    "DESCRIPTION" => c.3 = ics_unescape(v),
                    "RRULE" => {
                        let part = |k: &str| v.split(';').find_map(|p| p.strip_prefix(k).map(str::to_string));
                        let interval: i64 = part("INTERVAL=").and_then(|i| i.parse().ok()).unwrap_or(1);
                        c.4 = match (part("FREQ=").as_deref(), interval) {
                            (Some("DAILY"), 1) => Repeat::Daily,
                            (Some("DAILY"), 7) | (Some("WEEKLY"), 1) => Repeat::Weekly,
                            (Some("DAILY"), 13) => Repeat::Wave,
                            (Some("DAILY"), 20) => Repeat::Seal,
                            (Some("DAILY"), 260) => Repeat::Kin,
                            (Some("MONTHLY"), 1) => Repeat::Monthly,
                            (Some("YEARLY"), 1) => Repeat::Yearly,
                            _ => Repeat::Never,
                        };
                    }
                    _ => {}
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ev(day: i64, repeat: Repeat) -> Event {
        Event { id: 1, title: "Tea, with \"friends\"; then a walk".into(), day, start: Some(9 * 60 + 30), end: Some(11 * 60), repeat, notes: "line 1\nline 2".into(), colour: 0 }
    }
    #[test]
    fn repeats() {
        let d = CivilDate::new(2026, 11, 28).unwrap().unix_day();
        assert!(ev(d, Repeat::Wave).occurs_on(d + 26) && !ev(d, Repeat::Wave).occurs_on(d + 25));
        assert!(ev(d, Repeat::Kin).occurs_on(d + 260) && !ev(d, Repeat::Kin).occurs_on(d - 260));
        let m = CivilDate::new(2027, 1, 28).unwrap().unix_day();
        assert!(ev(d, Repeat::Monthly).occurs_on(m) && !ev(d, Repeat::Yearly).occurs_on(m));
        assert!(ev(d, Repeat::Yearly).occurs_on(CivilDate::new(2030, 11, 28).unwrap().unix_day()));
    }
    #[test]
    fn ics_round_trip() {
        let d = CivilDate::new(2026, 11, 28).unwrap().unix_day();
        let mut all = ev(d, Repeat::Kin);
        all.id = 2; all.start = None; all.end = None; all.repeat = Repeat::Wave;
        let src = vec![ev(d, Repeat::Kin), all];
        let back = from_ics(&to_ics(&src), 1);
        assert_eq!(back.len(), 2);
        for (a, b) in src.iter().zip(&back) {
            assert_eq!((a.day, a.start, a.end, a.repeat, &a.title, &a.notes), (b.day, b.start, b.end, b.repeat, &b.title, &b.notes));
        }
    }
}
