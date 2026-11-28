// SPDX-License-Identifier: GPL-3.0-only
//! The Dreamroot window: top bar, day panel, the chosen view, and the event editor.

use chrono::{Datelike, Local, Timelike};
use dreamroot_core::{CivilDate, Kin};
use egui::{vec2, Align, Color32, Key, Layout, RichText};

use crate::events::{self, Event, Repeat, Store};
use crate::glyph::Glyphs;
use crate::theme::{self, Palette};
use crate::{side, views};

#[derive(Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum View { Month, Week, Loom }

pub enum Action { Select(CivilDate), New(CivilDate, Option<u16>), Edit(u64) }

struct Editor { ev: Event, date: String, start: String, end: String, all_day: bool, new: bool, focused: bool }

#[derive(serde::Serialize, serde::Deserialize)]
struct Settings { view: View, theme: String }

pub struct Dreamroot {
    pub today: CivilDate,
    pub now_minutes: u16,
    pub selected: CivilDate,
    pub view: View,
    pub store: Store,
    pub glyphs: Glyphs,
    pub scrolled_week: bool,
    editor: Option<Editor>,
    about: bool,
    status: Option<String>,
    theme: egui::ThemePreference,
}

fn today_local() -> (CivilDate, u16) {
    let now = Local::now();
    let d = CivilDate::new(now.year() as i64, now.month() as u8, now.day() as u8).unwrap_or(CivilDate { year: 2026, month: 1, day: 1 });
    (d, (now.hour() * 60 + now.minute()) as u16)
}

fn settings_path() -> Option<std::path::PathBuf> { events::data_dir().map(|d| d.join("settings.json")) }

impl Dreamroot {
    pub fn new(ctx: &egui::Context) -> Self {
        theme::install(ctx);
        let settings: Option<Settings> = settings_path().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok());
        let theme = match settings.as_ref().map(|s| s.theme.as_str()) {
            Some("light") => egui::ThemePreference::Light,
            Some("system") => egui::ThemePreference::System,
            _ => egui::ThemePreference::Dark,
        };
        ctx.set_theme(theme);
        let (today, now_minutes) = today_local();
        Self {
            today, now_minutes, selected: today,
            view: settings.map_or(View::Month, |s| s.view),
            store: Store::load(), glyphs: Glyphs::default(), scrolled_week: false,
            editor: None, about: false, status: None, theme,
        }
    }

    fn save_settings(&self) {
        let theme = match self.theme { egui::ThemePreference::Light => "light", egui::ThemePreference::System => "system", _ => "dark" };
        if let Some(p) = settings_path() {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, serde_json::to_vec(&Settings { view: self.view, theme: theme.into() }).unwrap_or_default());
        }
    }

    fn save(&mut self) {
        if let Err(e) = self.store.save() { self.status = Some(format!("Could not save events: {e}")); }
    }

    fn apply(&mut self, actions: Vec<Action>) {
        for a in actions {
            match a {
                Action::Select(d) => self.selected = d,
                Action::New(d, at) => {
                    self.selected = d;
                    let ev = Event { id: self.store.next_id(), title: String::new(), day: d.unix_day(), start: at, end: at.map(|m| (m + 60).min(24 * 60 - 1)), repeat: Repeat::Never, notes: String::new(), colour: 4 };
                    self.editor = Some(editor_for(ev, true));
                }
                Action::Edit(id) => {
                    if let Some(ev) = self.store.events.iter().find(|e| e.id == id).cloned() { self.editor = Some(editor_for(ev, false)); }
                }
            }
        }
    }

    fn step(&mut self, dir: i64) {
        let s = self.selected;
        self.selected = match self.view {
            View::Month => s.add_months(dir),
            View::Week => s.add_days(7 * dir),
            View::Loom => s.add_days(260 * dir),
        }.unwrap_or(s);
    }

    fn title(&self) -> String {
        let s = self.selected;
        match self.view {
            View::Month => format!("{} {}", s.month_name(), s.year),
            View::Week => {
                let a = s.add_days(-(s.weekday() as i64)).unwrap_or(s);
                let b = a.add_days(6).unwrap_or(a);
                if a.month == b.month { format!("{} – {} {} {}", a.day, b.day, b.month_name(), b.year) }
                else { format!("{} {} – {} {} {}", a.day, &a.month_name()[..3], b.day, &b.month_name()[..3], b.year) }
            }
            View::Loom => views::round_title(s),
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.horizontal_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
            self.glyphs.sign(ui.painter(), r, 20, Color32::WHITE);
            ui.label(RichText::new("Dreamroot").size(17.0).color(p.text).strong());
            ui.add_space(18.0);
            if ui.button("Today").clicked() { self.selected = self.today; self.scrolled_week = false; }
            if ui.button("‹").on_hover_text("Back (←)").clicked() { self.step(-1); }
            if ui.button("›").on_hover_text("Forward (→)").clicked() { self.step(1); }
            ui.add_space(8.0);
            ui.label(RichText::new(self.title()).size(17.0).color(p.text));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.menu_button("Menu", |ui| {
                    if ui.button("Import .ics…").clicked() { ui.close(); self.import(); }
                    if ui.button("Export .ics…").clicked() { ui.close(); self.export(); }
                    ui.separator();
                    for (t, label) in [(egui::ThemePreference::Dark, "Night"), (egui::ThemePreference::Light, "Day"), (egui::ThemePreference::System, "Follow system")] {
                        if ui.radio(self.theme == t, label).clicked() { self.theme = t; ui.ctx().set_theme(t); self.save_settings(); }
                    }
                    ui.separator();
                    if ui.button("About Dreamroot").clicked() { ui.close(); self.about = true; }
                });
                if ui.add(egui::Button::new(RichText::new("+ Event").color(if p.dark { Color32::BLACK } else { Color32::WHITE })).fill(p.accent)).clicked() {
                    self.apply(vec![Action::New(self.selected, None)]);
                }
                ui.add_space(10.0);
                for (v, label, hint) in [(View::Loom, "260", "The Tzolk'in round, 13 × 20 (L)"), (View::Week, "Week", "W"), (View::Month, "Month", "M")] {
                    if ui.selectable_label(self.view == v, label).on_hover_text(hint).clicked() { self.view = v; self.save_settings(); }
                }
            });
        });
    }

    fn keys(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.editor.is_some() { return; }
        let pressed = |k| ctx.input(|i| i.key_pressed(k));
        if pressed(Key::ArrowLeft) { self.step(-1); }
        if pressed(Key::ArrowRight) { self.step(1); }
        if pressed(Key::ArrowUp) { self.selected = self.selected.add_days(-1).unwrap_or(self.selected); }
        if pressed(Key::ArrowDown) { self.selected = self.selected.add_days(1).unwrap_or(self.selected); }
        if pressed(Key::T) { self.selected = self.today; }
        if pressed(Key::M) { self.view = View::Month; }
        if pressed(Key::W) { self.view = View::Week; }
        if pressed(Key::L) { self.view = View::Loom; }
        if pressed(Key::N) { self.apply(vec![Action::New(self.selected, None)]); }
    }

    fn import(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("iCalendar", &["ics"]).pick_file() else { return };
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let evs = events::from_ics(&text, self.store.next_id());
                let n = evs.len();
                for e in evs { self.store.upsert(e); }
                self.save();
                self.status = Some(format!("Imported {n} event{}", if n == 1 { "" } else { "s" }));
            }
            Err(e) => self.status = Some(format!("Could not read {}: {e}", path.display())),
        }
    }

    fn export(&mut self) {
        let Some(path) = rfd::FileDialog::new().add_filter("iCalendar", &["ics"]).set_file_name("dreamroot.ics").save_file() else { return };
        self.status = Some(match std::fs::write(&path, events::to_ics(&self.store.events)) {
            Ok(()) => format!("Exported {} events", self.store.events.len()),
            Err(e) => format!("Could not write {}: {e}", path.display()),
        });
    }

    fn editor_window(&mut self, ctx: &egui::Context, p: &Palette) {
        let Some(mut editor) = self.editor.take() else { return };
        let ed = &mut editor;
        let mut close = false;
        let mut save = false;
        let mut delete = false;
        let modal = egui::Modal::new(egui::Id::unique("editor")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.label(RichText::new(if ed.new { "New event" } else { "Edit event" }).size(16.0).color(p.text));
            ui.add_space(6.0);
            let title = ui.add(egui::TextEdit::singleline(&mut ed.ev.title).hint_text("Title").desired_width(f32::INFINITY));
            if !ed.focused { title.request_focus(); ed.focused = true; }
            ui.add_space(4.0);
            let date = parse_date(&ed.date);
            ui.horizontal(|ui| {
                ui.label("Date");
                ui.add(egui::TextEdit::singleline(&mut ed.date).desired_width(110.0).hint_text("YYYY-MM-DD"));
                match date {
                    Some(d) => {
                        let k = Kin::from_date(d);
                        ui.label(RichText::new(format!("{} · {} {}", d.weekday_name(), k.tone_name(), k.seal_name())).color(p.dim).size(12.0));
                    }
                    None => { ui.label(RichText::new("not a date").color(Color32::from_rgb(0xD8, 0x45, 0x3E))); }
                }
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut ed.all_day, "All day");
                if !ed.all_day {
                    ui.add(egui::TextEdit::singleline(&mut ed.start).desired_width(52.0).hint_text("09:00"));
                    ui.label("to");
                    ui.add(egui::TextEdit::singleline(&mut ed.end).desired_width(52.0).hint_text("10:00"));
                }
            });
            egui::ComboBox::from_id_salt("repeat").selected_text(ed.ev.repeat.label()).width(260.0).show_ui(ui, |ui| {
                for r in Repeat::ALL { ui.selectable_value(&mut ed.ev.repeat, r, r.label()); }
            });
            ui.horizontal(|ui| {
                ui.label("Colour");
                for i in 0..theme::EVENT_COLOURS {
                    let (r, resp) = ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::click());
                    ui.painter().circle_filled(r.center(), 8.0, theme::event_colour(p, i));
                    if ed.ev.colour == i { ui.painter().circle_stroke(r.center(), 10.0, egui::Stroke::new(1.5, p.text)); }
                    if resp.clicked() { ed.ev.colour = i; }
                }
            });
            ui.add(egui::TextEdit::multiline(&mut ed.ev.notes).hint_text("Notes").desired_rows(3).desired_width(f32::INFINITY));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let ok = date.is_some() && (ed.all_day || parse_hm(&ed.start).is_some());
                if ui.add_enabled(ok, egui::Button::new(RichText::new("Save").color(if p.dark { Color32::BLACK } else { Color32::WHITE })).fill(p.accent)).clicked()
                    || (ok && ui.input(|i| i.key_pressed(Key::Enter) && i.modifiers.command)) { save = true; }
                if ui.button("Cancel").clicked() { close = true; }
                if !ed.new {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| { if ui.button("Delete").clicked() { delete = true; } });
                }
            });
        });
        if modal.should_close() { close = true; }
        if save {
            let mut ev = ed.ev.clone();
            if let Some(d) = parse_date(&ed.date) { ev.day = d.unix_day(); self.selected = d; }
            if ed.all_day { ev.start = None; ev.end = None; } else {
                ev.start = parse_hm(&ed.start);
                ev.end = parse_hm(&ed.end).filter(|&e| Some(e) > ev.start);
            }
            if ev.title.trim().is_empty() { ev.title = "Untitled".into(); }
            self.store.upsert(ev);
            self.save();
            close = true;
        }
        if delete { let id = ed.ev.id; self.store.remove(id); self.save(); close = true; }
        if !close { self.editor = Some(editor); }
    }

    fn about_window(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.about { return; }
        let modal = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(RichText::new("Dreamroot").size(20.0).color(p.text));
            ui.label(RichText::new(concat!("Version ", env!("CARGO_PKG_VERSION"))).color(p.dim));
            ui.add_space(8.0);
            ui.label("A planning calendar that keeps the Gregorian month and week beside the Maya cycles: the Long Count, the Tzolk'in and Haab', and the Dreamspell's 13 tones and 20 seals.");
            ui.add_space(6.0);
            ui.label(RichText::new("Long Count and Calendar Round: GMT 584283 correlation. Day signs, oracle and wave spells: the Dreamspell count (29 February keeps 28 February's kin).").size(12.0).color(p.dim));
            ui.add_space(6.0);
            ui.label(RichText::new(dreamroot_core::glyphs::CREDIT).size(12.0).color(p.dim));
            ui.hyperlink_to("creativecommons.org/licenses/by/2.5", "https://creativecommons.org/licenses/by/2.5/");
            ui.label(RichText::new("Dreamroot is free software under the GNU GPL, version 3.").size(12.0).color(p.dim));
            ui.hyperlink_to("github.com/xirtus/dreamroot", "https://github.com/xirtus/dreamroot");
            ui.add_space(8.0);
            if ui.button("Close").clicked() { ui.close(); }
        });
        if modal.should_close() { self.about = false; }
    }
}

fn editor_for(ev: Event, new: bool) -> Editor {
    let d = CivilDate::from_unix_day(ev.day).unwrap_or(CivilDate { year: 2026, month: 1, day: 1 });
    Editor {
        date: format!("{:04}-{:02}-{:02}", d.year, d.month, d.day),
        start: ev.start.map(events::hm).unwrap_or_else(|| "09:00".into()),
        end: ev.end.map(events::hm).unwrap_or_else(|| "10:00".into()),
        all_day: ev.start.is_none(),
        ev, new, focused: false,
    }
}

fn parse_date(s: &str) -> Option<CivilDate> {
    let mut it = s.trim().splitn(3, '-');
    let y: i64 = it.next()?.parse().ok()?;
    CivilDate::new(y, it.next()?.parse().ok()?, it.next()?.parse().ok()?)
}

fn parse_hm(s: &str) -> Option<u16> {
    let s = s.trim();
    let (h, m) = s.split_once(':').unwrap_or((s, "0"));
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

impl eframe::App for Dreamroot {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let (today, now) = today_local();
        if today != self.today {
            if self.selected == self.today { self.selected = today; }
            self.today = today;
        }
        self.now_minutes = now;
        ctx.request_repaint_after(std::time::Duration::from_secs(30));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = theme::palette(&ctx);
        self.keys(&ctx);
        egui::Panel::top("top").exact_size(52.0)
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::symmetric(16, 8)))
            .show(ui, |ui| self.top_bar(ui, &p));
        if let Some(msg) = self.status.clone() {
            egui::Panel::bottom("status").frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::symmetric(16, 4))).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(msg).size(12.0).color(p.dim));
                    if ui.small_button("×").clicked() { self.status = None; }
                });
            });
        }
        let side_actions = egui::Panel::left("day").exact_size(330.0).resizable(false)
            .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(18, 14)))
            .show(ui, |ui| egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| side::show(self, ui, &p)).inner)
            .inner;
        let view_actions = egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg).inner_margin(egui::Margin::symmetric(14, 10)))
            .show(ui, |ui| match self.view {
                View::Month => views::month(self, ui, &p),
                View::Week => views::week(self, ui, &p),
                View::Loom => views::loom(self, ui, &p),
            })
            .inner;
        self.apply(side_actions);
        self.apply(view_actions);
        self.editor_window(&ctx, &p);
        self.about_window(&ctx, &p);
    }
}
