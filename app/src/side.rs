// SPDX-License-Identifier: GPL-3.0-only
//! The day panel: the chosen day in both counts, its oracle cross and wave
//! spell (laid out like the 13 Moon day charts), its place in every cycle at
//! once, and its agenda.

use dreamroot_core::{layout, CivilDate, Kin, MayaDate};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Shape, Stroke, StrokeKind};

use crate::app::{Action, Dreamroot};
use crate::glyph;
use crate::theme::{self, Palette};

pub fn show(app: &mut Dreamroot, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
    let mut actions = Vec::new();
    let day = app.selected;
    let kin = Kin::from_date(day);
    let w = ui.available_width();

    // The day, both ways.
    ui.add_space(4.0);
    ui.label(egui::RichText::new(day.weekday_name().to_uppercase()).size(11.0).color(p.dim).extra_letter_spacing(1.5));
    ui.label(egui::RichText::new(format!("{} {} {}", day.day, day.month_name(), day.year)).size(22.0).color(p.text));
    if let Some(m) = MayaDate::from_date(day) {
        ui.add_space(2.0);
        ui.label(egui::RichText::new(m.long_count.to_string()).monospace().size(18.0).color(p.accent))
            .on_hover_text("Long Count (b'ak'tun.k'atun.tun.winal.k'in), GMT 584283 correlation");
        ui.label(egui::RichText::new(format!("Tzolk'in {}  ·  Haab' {}", m.tzolkin, m.haab)).size(12.5).color(p.dim))
            .on_hover_text("The classic Calendar Round, counted with the Long Count");
    }
    ui.add_space(10.0);

    // Kin headline with its big sign.
    let (row, _) = ui.allocate_exact_size(vec2(w, 64.0), Sense::hover());
    let painter = ui.painter().clone();
    app.glyphs.kin(&painter, Rect::from_min_size(row.min, vec2(52.0, 64.0)), kin, p.text, true);
    let (colour, animal) = kin.seal_parts();
    painter.text(pos2(row.left() + 64.0, row.top() + 12.0), Align2::LEFT_TOP,
        format!("{colour} {} {animal}", kin.tone_name()), FontId::proportional(17.0), p.text);
    painter.text(pos2(row.left() + 64.0, row.top() + 36.0), Align2::LEFT_TOP,
        format!("Kin {}  ·  day {} of 13{}", kin.number(), kin.wave_day(), if layout::is_portal(kin.number()) { "  ·  portal" } else { "" }),
        FontId::proportional(12.5), p.dim);
    ui.add_space(8.0);

    // Oracle cross and wave spell.
    let c = (w * 0.145).floor();
    let t = ((w - 3.0 * c - 14.0) / 5.0).floor().min(c * 0.8);
    let (band, _) = ui.allocate_exact_size(vec2(w, 5.0 * t), Sense::hover());
    let or = kin.oracle();
    let cross_top = band.top() + (5.0 * t - 3.0 * c) / 2.0;
    let names = ["Guide", "Antipode", "Destiny", "Analog", "Occult"];
    for (i, k) in [or.guide, or.antipode, or.destiny, or.analog, or.occult].into_iter().enumerate() {
        let (col, rw) = layout::CROSS[i];
        let r = Rect::from_min_size(pos2(band.left() + col as f32 * c, cross_top + rw as f32 * c), vec2(c, c)).shrink(2.0);
        if i == layout::DESTINY { painter.rect(r, 8.0, Color32::TRANSPARENT, Stroke::new(1.5, p.today), StrokeKind::Inside); }
        app.glyphs.kin(&painter, r.shrink(4.0), k, p.text, true);
        let resp = ui.interact(r, ui.scope_id().with(("oracle", i)), Sense::hover());
        resp.on_hover_text(format!("{}: {} {} (Kin {})", names[i], k.tone_name(), k.seal_name(), k.number()));
    }
    let wx = band.right() - 5.0 * t;
    let first = kin.wave_spell().number();
    let dates = crate::views::round_dates(day);
    for d in 1..=13u8 {
        let Some(k) = Kin::new(first + d as u16 - 1) else { continue };
        let (col, rw) = layout::wave_slot(d);
        let r = Rect::from_min_size(pos2(wx + col as f32 * t, band.top() + rw as f32 * t), vec2(t, t)).shrink(1.5);
        if k == kin {
            painter.rect(r, 6.0, Color32::TRANSPARENT, Stroke::new(1.5, p.today), StrokeKind::Inside);
        } else if layout::is_gate(d) {
            painter.rect_filled(r, 6.0, p.text.gamma_multiply(0.08));
        }
        app.glyphs.sign(&painter, r.shrink(3.0), k.seal(), Color32::WHITE);
        let date = Some(dates[k.number() as usize - 1]);
        let resp = ui.interact(r, ui.scope_id().with(("wave", d)), Sense::click());
        if resp.clicked() { if let Some(dd) = date { actions.push(Action::Select(dd)); } }
        resp.on_hover_text(format!("Day {d}: {} {} (Kin {}){}", k.tone_name(), k.seal_name(), k.number(),
            date.map(|x| format!(" · {} {} {}", x.day, &x.month_name()[..3], x.year)).unwrap_or_default()));
    }
    painter.text(pos2(wx + 2.5 * t, band.top() + 0.5 * t), Align2::CENTER_CENTER, format!("Wave {}", kin.wave_number()), FontId::proportional(11.5), p.dim);
    painter.text(pos2(wx + 2.0 * t, band.top() + 2.2 * t), Align2::CENTER_CENTER, format!("Kin {}", kin.number()), FontId::proportional(13.0), p.text);
    painter.text(pos2(wx + 2.0 * t, band.top() + 2.9 * t), Align2::CENTER_CENTER, format!("Day {} of 13", kin.wave_day()), FontId::proportional(11.5), p.dim);
    ui.add_space(6.0);
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new(format!("{} wave spell", kin.wave_spell().seal_name())).size(12.5).color(p.dim));
        ui.label(egui::RichText::new(kin.castle()).size(12.5).color(p.dim));
    });
    ui.add_space(12.0);

    cycles(app, ui, p, day, kin);
    ui.add_space(12.0);

    // Agenda.
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("AGENDA").size(11.0).color(p.dim).extra_letter_spacing(1.5));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("+ Add").clicked() { actions.push(Action::New(day, None)); }
        });
    });
    let events: Vec<_> = app.store.on(day.unix_day()).into_iter().cloned().collect();
    if events.is_empty() {
        ui.label(egui::RichText::new("Nothing planned. Double-click a day to add an event.").size(12.5).color(p.faint));
    }
    for e in events {
        let (r, resp) = ui.allocate_exact_size(vec2(w, 40.0), Sense::click());
        let fill = if resp.hovered() { p.card } else { Color32::TRANSPARENT };
        painter.rect_filled(r, 8.0, fill);
        painter.rect_filled(Rect::from_min_size(r.min + vec2(4.0, 8.0), vec2(3.0, 24.0)), 2.0, theme::event_colour(p, e.colour));
        painter.text(r.min + vec2(14.0, 7.0), Align2::LEFT_TOP, &e.title, FontId::proportional(14.0), p.text);
        painter.text(r.min + vec2(14.0, 24.0), Align2::LEFT_TOP, format!("{}{}", e.time_label(),
            if e.repeat != crate::events::Repeat::Never { format!("  ·  {}", e.repeat.label().to_lowercase()) } else { String::new() }),
            FontId::proportional(11.5), p.dim);
        if resp.clicked() { actions.push(Action::Edit(e.id)); }
    }
    actions
}

/// Concentric rings: where the day stands in the week, the wave spell, the
/// seals, the month, the Tzolk'in and the Haab', all at once.
fn cycles(app: &Dreamroot, ui: &mut egui::Ui, p: &Palette, day: CivilDate, kin: Kin) {
    let _ = app;
    ui.label(egui::RichText::new("CYCLES").size(11.0).color(p.dim).extra_letter_spacing(1.5));
    let w = ui.available_width();
    let size = (w * 0.5).min(170.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, size), Sense::hover());
    let painter = ui.painter();
    let centre = pos2(r.left() + size / 2.0, r.center().y);
    let haab = MayaDate::from_date(day).map(|m| m.haab);
    let dim = dreamroot_core::civil::days_in_month(day.year, day.month);
    let rings: [(&str, u16, u16, Color32); 6] = [
        ("Week", day.weekday() as u16 + 1, 7, p.dim),
        ("Wave", kin.wave_day() as u16, 13, glyph::colour_of(kin.wave_spell())),
        ("Seal", kin.seal() as u16, 20, glyph::colour_of(kin)),
        ("Month", day.day as u16, dim as u16, p.text.gamma_multiply(0.7)),
        ("Tzolk'in", kin.number(), 260, p.accent),
        ("Haab'", haab.map_or(1, |h| h.month as u16 * 20 + h.day as u16 + 1), 365, p.today),
    ];
    let outer = size / 2.0 - 4.0;
    let step = (outer - 18.0) / 5.0;
    for (i, (_, pos, len, col)) in rings.iter().enumerate() {
        let rad = 18.0 + i as f32 * step;
        painter.circle_stroke(centre, rad, Stroke::new(1.0, p.line));
        let frac = *pos as f32 / *len as f32;
        let start = -std::f32::consts::FRAC_PI_2;
        let n = (64.0 * frac).ceil().max(2.0) as usize;
        let pts: Vec<_> = (0..=n).map(|k| {
            let a = start + std::f32::consts::TAU * frac * k as f32 / n as f32;
            centre + rad * vec2(a.cos(), a.sin())
        }).collect();
        let end = *pts.last().unwrap();
        painter.add(Shape::line(pts, Stroke::new(2.0, *col)));
        painter.circle_filled(end, 3.0, *col);
    }
    painter.text(centre, Align2::CENTER_CENTER, kin.number().to_string(), FontId::proportional(12.0), p.text);
    let lx = r.left() + size + 12.0;
    let lh = size / 6.5;
    for (i, (name, pos, len, col)) in rings.iter().enumerate().rev() {
        let y = r.top() + 6.0 + (5 - i) as f32 * lh;
        painter.circle_filled(pos2(lx + 4.0, y + lh / 2.0), 3.5, *col);
        painter.text(pos2(lx + 14.0, y + lh / 2.0), Align2::LEFT_CENTER, *name, FontId::proportional(12.0), p.dim);
        painter.text(pos2(r.right(), y + lh / 2.0), Align2::RIGHT_CENTER, format!("{pos} / {len}"), FontId::monospace(11.5), p.text);
    }
}
