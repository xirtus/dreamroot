// SPDX-License-Identifier: GPL-3.0-only
//! The three ways to look at time: the Gregorian month with the 13-day wave
//! spells flowing through its weeks, the week by the hour, and the 260-day
//! loom (13 x 20) with the Gregorian dates woven into it.

use dreamroot_core::{layout, CivilDate, Kin};
use egui::text::{LayoutJob, TextWrapping};
use egui::{pos2, vec2, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind};

use crate::app::{Action, Dreamroot};
use crate::events::Event;
use crate::glyph;
use crate::theme::{self, Palette};

fn short(d: CivilDate) -> String { format!("{} {}", d.day, &d.month_name()[..3]) }

fn tip(d: CivilDate) -> String {
    let k = Kin::from_date(d);
    let (c, a) = k.seal_parts();
    format!("{} {} {} {}\n{c} {} {a} · Kin {}", d.weekday_name(), d.day, d.month_name(), d.year, k.tone_name(), k.number())
}

/// A one-line label cut to `width`.
fn text_line(painter: &egui::Painter, pos: egui::Pos2, text: &str, size: f32, colour: Color32, width: f32) {
    if width <= 4.0 { return; }
    let mut job = LayoutJob::simple_singleline(text.to_owned(), FontId::proportional(size), colour);
    job.wrap = TextWrapping::truncate_at_width(width);
    let g = painter.layout_job(job);
    painter.galley(pos, g, colour);
}

fn chip(painter: &egui::Painter, r: Rect, e: &Event, p: &Palette) {
    let c = theme::event_colour(p, e.colour);
    painter.rect_filled(r, 4.0, c.gamma_multiply(if p.dark { 0.22 } else { 0.18 }));
    painter.rect_filled(Rect::from_min_size(r.min, vec2(3.0, r.height())), 1.5, c);
    let label = match e.start { Some(s) => format!("{} {}", crate::events::hm(s), e.title), None => e.title.clone() };
    text_line(painter, r.min + vec2(6.0, (r.height() - 12.0) / 2.0 - 1.0), &label, 11.5, p.text, r.width() - 8.0);
}

pub fn month(app: &mut Dreamroot, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
    let mut actions = Vec::new();
    let sel = app.selected;
    let first = CivilDate::new(sel.year, sel.month, 1).unwrap();
    let grid_start = first.add_days(-(first.weekday() as i64)).unwrap();
    let area = ui.available_rect_before_wrap();
    let painter = ui.painter_at(area);
    let head = 26.0;
    let cw = area.width() / 7.0;
    let ch = (area.height() - head) / 6.0;
    for (i, n) in dreamroot_core::civil::WEEKDAYS.iter().enumerate() {
        painter.text(pos2(area.left() + cw * (i as f32 + 0.5), area.top() + head / 2.0), Align2::CENTER_CENTER,
            n[..3].to_uppercase(), FontId::proportional(11.0), p.dim);
    }
    for i in 0..42 {
        let Some(d) = grid_start.add_days(i) else { continue };
        let kin = Kin::from_date(d);
        let r = Rect::from_min_size(pos2(area.left() + cw * (i % 7) as f32, area.top() + head + ch * (i / 7) as f32), vec2(cw, ch)).shrink(2.0);
        let inside = d.month == sel.month;
        let resp = ui.interact(r, ui.scope_id().with(("m", d.unix_day())), Sense::click());
        let fill = if resp.hovered() { p.card.gamma_multiply(1.0) } else if inside { p.card.gamma_multiply(if p.dark { 0.75 } else { 1.0 }) } else { Color32::TRANSPARENT };
        painter.rect_filled(r, 10.0, fill);
        // The wave spell ribbon: one colour per 13-day wave, so each wave reads
        // as a thread running through the weeks.
        let wave = glyph::colour_of(kin.wave_spell());
        let ribbon = Rect::from_min_size(r.min + vec2(8.0, 0.0), vec2(r.width() - 16.0, 3.0));
        painter.rect_filled(ribbon, 1.5, wave.gamma_multiply(if inside { 0.9 } else { 0.35 }));
        if layout::is_gate(kin.tone()) {
            painter.circle_filled(pos2(r.left() + 8.0, r.top() + 1.5), 3.0, wave);
        }
        let dim = if inside { 1.0 } else { 0.4 };
        let is_today = d == app.today;
        let num_pos = r.min + vec2(10.0, 10.0);
        if is_today {
            painter.circle_filled(num_pos + vec2(8.0, 8.0), 12.0, p.today);
        }
        painter.text(num_pos + vec2(8.0, 8.0), Align2::CENTER_CENTER, d.day.to_string(), FontId::proportional(14.0),
            if is_today { Color32::WHITE } else { p.text.gamma_multiply(dim) });
        if d == sel { painter.rect(r, 10.0, Color32::TRANSPARENT, Stroke::new(1.5, p.accent), StrokeKind::Inside); }
        // The kin: tone and sign, top right.
        let gs = (ch * 0.42).clamp(18.0, 46.0).min(cw * 0.36);
        let gr = Rect::from_min_size(pos2(r.right() - gs - 8.0, r.top() + 8.0), vec2(gs, gs * 1.3));
        let tint = Color32::WHITE.gamma_multiply(if inside { 1.0 } else { 0.35 });
        glyph::numeral(&painter, Rect::from_min_size(gr.min, vec2(gs, gs * 0.28)), kin.tone(), p.text.gamma_multiply(dim * 0.85));
        app.glyphs.sign(&painter, Rect::from_min_size(gr.min + vec2(0.0, gs * 0.3), vec2(gs, gs)), kin.seal(), tint);
        if layout::is_portal(kin.number()) {
            painter.rect(Rect::from_min_size(gr.min + vec2(0.0, gs * 0.3), vec2(gs, gs)).expand(2.0), 5.0, Color32::TRANSPARENT,
                Stroke::new(1.0, p.accent.gamma_multiply(0.6 * dim)), StrokeKind::Outside);
        }
        let mut y = r.top() + 34.0;
        if kin.tone() == 1 && ch > 70.0 {
            text_line(&painter, pos2(r.left() + 10.0, y), &format!("{} wave", kin.seal_parts().1), 10.5, wave.gamma_multiply(dim), cw - gs - 24.0);
            y += 14.0;
        }
        // Events.
        let events = app.store.on(d.unix_day());
        // Under the sign when they all fit there, else beside it.
        let below = gr.bottom() + 4.0;
        let y0 = if (r.bottom() - below - 4.0) / 19.0 >= events.len() as f32 { below } else { y };
        let room = ((r.bottom() - y0 - 4.0) / 19.0).floor().max(0.0) as usize;
        let shown = if events.len() > room { room.saturating_sub(1) } else { events.len() };
        let mut y = y0;
        for e in events.iter().take(shown) {
            // Beside the sign while level with it, full width under it.
            let w = if y < gr.bottom() { r.width() - 12.0 - gs - 8.0 } else { r.width() - 12.0 };
            let er = Rect::from_min_size(pos2(r.left() + 6.0, y), vec2(w, 17.0));
            chip(&painter, er, e, p);
            if ui.interact(er, ui.scope_id().with(("me", e.id, d.unix_day())), Sense::click()).clicked() { actions.push(Action::Edit(e.id)); }
            y += 19.0;
        }
        if events.len() > shown {
            painter.text(pos2(r.left() + 10.0, y), Align2::LEFT_TOP, format!("+{} more", events.len() - shown), FontId::proportional(11.0), p.dim);
        }
        if resp.double_clicked() { actions.push(Action::New(d, None)); }
        else if resp.clicked() { actions.push(Action::Select(d)); }
        resp.on_hover_text(tip(d));
    }
    ui.allocate_rect(area, Sense::hover());
    actions
}

pub fn week(app: &mut Dreamroot, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
    let mut actions = Vec::new();
    let sel = app.selected;
    let start = sel.add_days(-(sel.weekday() as i64)).unwrap();
    let days: Vec<CivilDate> = (0..7).filter_map(|i| start.add_days(i)).collect();
    let full = ui.available_rect_before_wrap();
    let gutter = 52.0;
    let cw = (full.width() - gutter) / 7.0;
    let head = 92.0;
    let painter = ui.painter_at(full);

    // Day headers: date, kin, and a ribbon for the wave spell.
    for (i, d) in days.iter().enumerate() {
        let kin = Kin::from_date(*d);
        let r = Rect::from_min_size(pos2(full.left() + gutter + cw * i as f32, full.top()), vec2(cw, head)).shrink(3.0);
        let resp = ui.interact(r, ui.scope_id().with(("wh", i)), Sense::click());
        if resp.hovered() { painter.rect_filled(r, 10.0, p.card); }
        if *d == sel { painter.rect(r, 10.0, Color32::TRANSPARENT, Stroke::new(1.5, p.accent), StrokeKind::Inside); }
        painter.rect_filled(Rect::from_min_size(r.min + vec2(8.0, 0.0), vec2(r.width() - 16.0, 3.0)), 1.5, glyph::colour_of(kin.wave_spell()));
        let today = *d == app.today;
        painter.text(r.min + vec2(10.0, 12.0), Align2::LEFT_TOP, d.weekday_name()[..3].to_uppercase(), FontId::proportional(11.0), if today { p.today } else { p.dim });
        if today { painter.circle_filled(r.min + vec2(24.0, 44.0), 15.0, p.today); }
        painter.text(r.min + vec2(if today { 24.0 } else { 10.0 }, 44.0), if today { Align2::CENTER_CENTER } else { Align2::LEFT_CENTER },
            d.day.to_string(), FontId::proportional(22.0), if today { Color32::WHITE } else { p.text });
        let gs = (r.height() - 26.0).min(cw * 0.4);
        app.glyphs.kin(&painter, Rect::from_min_size(pos2(r.right() - gs - 6.0, r.top() + 8.0), vec2(gs * 0.8, gs)), kin, p.text, true);
        text_line(&painter, r.min + vec2(10.0, 66.0), &format!("{} {}", kin.tone_name(), kin.seal_parts().1), 11.0, p.dim, r.width() - 16.0);
        if resp.clicked() { actions.push(Action::Select(*d)); }
        resp.on_hover_text(tip(*d));
    }

    // All-day row.
    let all_day: Vec<Vec<Event>> = days.iter().map(|d| app.store.on(d.unix_day()).into_iter().filter(|e| e.start.is_none()).cloned().collect()).collect();
    let rows = all_day.iter().map(Vec::len).max().unwrap_or(0).max(1);
    let ad_top = full.top() + head + 2.0;
    let ad_h = rows as f32 * 20.0 + 6.0;
    painter.text(pos2(full.left() + gutter - 8.0, ad_top + 10.0), Align2::RIGHT_CENTER, "all day", FontId::proportional(10.5), p.faint);
    for (i, evs) in all_day.iter().enumerate() {
        for (j, e) in evs.iter().enumerate() {
            let r = Rect::from_min_size(pos2(full.left() + gutter + cw * i as f32 + 3.0, ad_top + 2.0 + j as f32 * 20.0), vec2(cw - 6.0, 18.0));
            chip(&painter, r, e, p);
            if ui.interact(r, ui.scope_id().with(("ad", e.id, i)), Sense::click()).clicked() { actions.push(Action::Edit(e.id)); }
        }
    }
    painter.line_segment([pos2(full.left(), ad_top + ad_h), pos2(full.right(), ad_top + ad_h)], Stroke::new(1.0, p.line));

    // Hours.
    let body = Rect::from_min_max(pos2(full.left(), ad_top + ad_h + 1.0), full.max);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
    let hour_h = 48.0;
    egui::ScrollArea::vertical().id_salt("week-hours").auto_shrink([false, false]).show(&mut child, |ui| {
        let (r, _) = ui.allocate_exact_size(vec2(body.width(), hour_h * 24.0), Sense::hover());
        let painter = ui.painter();
        if !app.scrolled_week {
            ui.scroll_to_rect(Rect::from_min_size(pos2(r.left(), r.top() + hour_h * 7.5), vec2(1.0, body.height())), Some(egui::Align::Min));
            app.scrolled_week = true;
        }
        for h in 0..24 {
            let y = r.top() + h as f32 * hour_h;
            painter.line_segment([pos2(r.left() + gutter, y), pos2(r.right(), y)], Stroke::new(1.0, p.line.gamma_multiply(0.7)));
            if h > 0 { painter.text(pos2(r.left() + gutter - 8.0, y), Align2::RIGHT_CENTER, format!("{h:02}:00"), FontId::monospace(10.5), p.faint); }
        }
        for (i, d) in days.iter().enumerate() {
            let col = Rect::from_min_size(pos2(r.left() + gutter + cw * i as f32, r.top()), vec2(cw, r.height()));
            painter.line_segment([col.left_top(), col.left_bottom()], Stroke::new(1.0, p.line.gamma_multiply(0.5)));
            let resp = ui.interact(col, ui.scope_id().with(("wc", i)), Sense::click());
            if resp.double_clicked() || resp.clicked() {
                if let Some(pos) = resp.interact_pointer_pos() {
                    let m = (((pos.y - r.top()) / hour_h * 2.0).floor() as u16 * 30).min(23 * 60 + 30);
                    if resp.double_clicked() { actions.push(Action::New(*d, Some(m))); } else { actions.push(Action::Select(*d)); }
                }
            }
            // Timed events, overlaps side by side.
            let evs: Vec<Event> = app.store.on(d.unix_day()).into_iter().filter(|e| e.start.is_some()).cloned().collect();
            let span = |e: &Event| { let s = e.start.unwrap(); (s, e.end.filter(|&x| x > s).unwrap_or(s + 60).min(24 * 60)) };
            let mut lanes: Vec<u16> = Vec::new();
            let mut lane_of = Vec::new();
            for e in &evs {
                let (s, en) = span(e);
                let l = lanes.iter().position(|&end| end <= s).unwrap_or_else(|| { lanes.push(0); lanes.len() - 1 });
                lanes[l] = en;
                lane_of.push(l);
            }
            let n = lanes.len().max(1) as f32;
            for (e, l) in evs.iter().zip(lane_of) {
                let (s, en) = span(e);
                let lw = (cw - 6.0) / n;
                let er = Rect::from_min_max(
                    pos2(col.left() + 3.0 + lw * l as f32, r.top() + s as f32 / 60.0 * hour_h + 1.0),
                    pos2(col.left() + 3.0 + lw * (l as f32 + 1.0) - 2.0, r.top() + en as f32 / 60.0 * hour_h - 1.0));
                let c = theme::event_colour(p, e.colour);
                painter.rect_filled(er, 6.0, c.gamma_multiply(if p.dark { 0.28 } else { 0.22 }));
                painter.rect_filled(Rect::from_min_size(er.min, vec2(3.0, er.height())), 1.5, c);
                text_line(painter, er.min + vec2(7.0, 4.0), &e.title, 12.0, p.text, er.width() - 10.0);
                if er.height() > 34.0 { text_line(painter, er.min + vec2(7.0, 20.0), &e.time_label(), 10.5, p.dim, er.width() - 10.0); }
                if ui.interact(er, ui.scope_id().with(("we", e.id, i)), Sense::click()).clicked() { actions.push(Action::Edit(e.id)); }
            }
            if *d == app.today {
                let y = r.top() + app.now_minutes as f32 / 60.0 * hour_h;
                painter.line_segment([pos2(col.left(), y), pos2(col.right(), y)], Stroke::new(2.0, p.today));
                painter.circle_filled(pos2(col.left(), y), 4.0, p.today);
            }
        }
    });
    ui.allocate_rect(full, Sense::hover());
    actions
}

/// The 260-day Tzolk'in round as the Harmonic Module: 13 columns of 20 kin,
/// seals down the side, with the Gregorian day each kin falls on this round.
pub fn loom(app: &mut Dreamroot, ui: &mut egui::Ui, p: &Palette) -> Vec<Action> {
    let mut actions = Vec::new();
    let sel = app.selected;
    let kin = Kin::from_date(sel);
    let dates = round_dates(sel);
    let area = ui.available_rect_before_wrap();
    let painter = ui.painter_at(area);
    let head = 22.0;
    let legend = (area.height() / 21.0).min(44.0).max(18.0);
    let cw = (area.width() - legend - 8.0) / 13.0;
    let ch = (area.height() - head) / 20.0;
    for c in 0..13 {
        painter.text(pos2(area.left() + legend + 8.0 + cw * (c as f32 + 0.5), area.top() + head / 2.0), Align2::CENTER_CENTER,
            format!("{}–{}", c * 20 + 1, c * 20 + 20), FontId::monospace(10.0), p.faint);
    }
    for s in 1..=20u8 {
        let y = area.top() + head + ch * (s - 1) as f32;
        let side = ch.min(legend) - 4.0;
        app.glyphs.sign(&painter, Rect::from_min_size(pos2(area.left() + (legend - side) / 2.0, y + (ch - side) / 2.0), vec2(side, side)), s, Color32::WHITE);
    }
    let wave = kin.wave_spell().number();
    for n in 1..=260u16 {
        let k = Kin::new(n).unwrap();
        let (c, rw) = layout::module_cell(n);
        let r = Rect::from_min_size(pos2(area.left() + legend + 8.0 + cw * c as f32, area.top() + head + ch * rw as f32), vec2(cw, ch)).shrink(1.0);
        let d = dates[n as usize - 1];
        let in_wave = n >= wave && n < wave + 13;
        let base = if layout::is_portal(n) { p.text.gamma_multiply(if p.dark { 0.16 } else { 0.12 }) } else { p.card.gamma_multiply(if p.dark { 0.7 } else { 1.0 }) };
        painter.rect_filled(r, 4.0, base);
        if in_wave { painter.rect_filled(r, 4.0, glyph::colour_of(k.wave_spell()).gamma_multiply(0.22)); }
        let resp = ui.interact(r, ui.scope_id().with(("l", n)), Sense::click());
        if resp.hovered() { painter.rect(r, 4.0, Color32::TRANSPARENT, Stroke::new(1.0, p.dim), StrokeKind::Inside); }
        if d == app.today { painter.rect(r, 4.0, Color32::TRANSPARENT, Stroke::new(1.5, p.today), StrokeKind::Inside); }
        if d == sel { painter.rect(r, 4.0, Color32::TRANSPARENT, Stroke::new(1.5, p.accent), StrokeKind::Inside); }
        // Tone at left, date at right, a dot per event.
        let nr = Rect::from_min_size(r.min + vec2(3.0, 3.0), vec2((r.height() * 0.9).min(r.width() * 0.32), r.height() - 6.0));
        glyph::numeral(&painter, nr, k.tone(), glyph::colour_of(k).gamma_multiply(if p.dark { 1.0 } else { 0.9 }).lerp_to_gamma(p.text, if k.colour() == dreamroot_core::Colour::White && !p.dark { 0.6 } else { 0.0 }));
        if r.width() > 46.0 {
            let label = if d.day == 1 || n == 1 { format!("{} {}", d.day, &d.month_name()[..3]) } else { d.day.to_string() };
            painter.text(pos2(r.right() - 4.0, r.center().y), Align2::RIGHT_CENTER, label, FontId::proportional((ch * 0.4).clamp(9.0, 12.5)),
                if d.day == 1 { p.accent } else { p.dim });
        }
        let count = app.store.on(d.unix_day()).len().min(3);
        for i in 0..count {
            painter.circle_filled(pos2(r.center().x - 4.0 + i as f32 * 4.0, r.bottom() - 3.0), 1.5, p.accent);
        }
        if resp.clicked() { actions.push(Action::Select(d)); }
        if resp.double_clicked() { actions.push(Action::New(d, None)); }
        let names: Vec<String> = app.store.on(d.unix_day()).iter().map(|e| format!("\n• {}  {}", e.time_label(), e.title)).collect();
        resp.on_hover_text(format!("{}{}", tip(d), names.concat()));
    }
    ui.allocate_rect(area, Sense::hover());
    actions
}

/// The day each kin 1..=260 falls on in the round that holds `sel` (index
/// `kin - 1`). Counted day by day, because 29 February repeats 28 February's kin.
pub fn round_dates(sel: CivilDate) -> Vec<CivilDate> {
    let kin_of = |d: CivilDate| Kin::from_date(d).number();
    let mut start = sel;
    loop {
        let prev = start.add_days(-1).unwrap_or(start);
        if kin_of(start) == 1 && kin_of(prev) != 1 || prev == start { break; }
        start = prev;
    }
    let mut out = Vec::with_capacity(260);
    let mut d = start;
    while out.len() < 260 {
        if kin_of(d) as usize == out.len() + 1 { out.push(d); }
        match d.add_days(1) { Some(n) => d = n, None => break }
    }
    while out.len() < 260 { out.push(d); }
    out
}

pub fn round_title(sel: CivilDate) -> String {
    let r = round_dates(sel);
    let (a, b) = (r[0], r[259]);
    format!("Tzolk'in round  ·  {} {} – {} {}", short(a), a.year, short(b), b.year)
}
