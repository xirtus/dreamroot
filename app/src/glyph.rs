// SPDX-License-Identifier: GPL-3.0-only
//! Draws the traced Maya day signs (`dreamroot_core::glyphs`) and Maya
//! numerals. Each sign is rasterized once per pixel size with tiny-skia
//! (nonzero fill, so the drawings' holes stay open) and kept as a texture.

use std::collections::HashMap;

use dreamroot_core::glyphs::{self, Segment};
use dreamroot_core::Kin;
use egui::{Color32, Painter, Pos2, Rect, TextureHandle, TextureOptions};

use crate::theme;

#[derive(Default)]
pub struct Glyphs { cache: HashMap<(u8, u32), TextureHandle> }

fn path(data: &str, scale: f32) -> Option<tiny_skia::Path> {
    let mut b = tiny_skia::PathBuilder::new();
    for s in glyphs::segments(data) {
        match s {
            Segment::MoveTo(x, y) => b.move_to(x * scale, y * scale),
            Segment::LineTo(x, y) => b.line_to(x * scale, y * scale),
            Segment::CubicTo(a, c, d, e, f, g) => b.cubic_to(a * scale, c * scale, d * scale, e * scale, f * scale, g * scale),
            Segment::Close => b.close(),
        }
    }
    b.finish()
}

/// Seal 1..=20 as `px` x `px` straight-alpha RGBA: cartouche in its colour, drawing in ink.
pub fn rgba(seal: u8, px: u32) -> Option<Vec<u8>> {
    let sign = glyphs::sign(seal)?;
    let mut pm = tiny_skia::Pixmap::new(px, px)?;
    let scale = px as f32 / glyphs::GRID;
    let colour = glyphs::seal_colour(Kin::from_seal_tone(seal, 1)?.colour());
    for (data, c) in [(sign.back, colour), (sign.ink, glyphs::INK)] {
        let p = path(data, scale)?;
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8((c >> 16) as u8, (c >> 8) as u8, c as u8, 255);
        paint.anti_alias = true;
        pm.fill_path(&p, &paint, tiny_skia::FillRule::Winding, tiny_skia::Transform::identity(), None);
    }
    let mut out = Vec::with_capacity((px * px * 4) as usize);
    for p in pm.pixels() {
        let c = p.demultiply();
        out.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some(out)
}

impl Glyphs {
    fn texture(&mut self, ctx: &egui::Context, seal: u8, px: u32) -> Option<&TextureHandle> {
        if let std::collections::hash_map::Entry::Vacant(e) = self.cache.entry((seal, px)) {
            let rgba = rgba(seal, px)?;
            let img = egui::ColorImage::from_rgba_unmultiplied([px as usize, px as usize], &rgba);
            let tex = ctx.load_texture(format!("seal-{seal}-{px}"), img, TextureOptions::LINEAR);
            e.insert(tex);
        }
        self.cache.get(&(seal, px))
    }

    /// The day sign of `seal` filling the square `rect` (dimmed by `tint`).
    pub fn sign(&mut self, painter: &Painter, rect: Rect, seal: u8, tint: Color32) {
        let ppp = painter.ctx().pixels_per_point();
        let px = ((rect.width().min(rect.height()) * ppp).round() as u32).clamp(8, 512);
        // Quantize so resizing does not mint a texture per pixel.
        let px = if px > 64 { px.div_ceil(8) * 8 } else { px.div_ceil(2) * 2 };
        let side = rect.width().min(rect.height());
        let r = Rect::from_center_size(rect.center(), egui::vec2(side, side));
        let ctx = painter.ctx().clone();
        if let Some(t) = self.texture(&ctx, seal, px) {
            painter.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
        }
    }

    /// A kin: its tone in Maya numerals above its day sign, in `rect`.
    pub fn kin(&mut self, painter: &Painter, rect: Rect, kin: Kin, ink: Color32, tone: bool) {
        if !tone { return self.sign(painter, rect, kin.seal(), Color32::WHITE); }
        let strip = (rect.height() * 0.26).min(rect.width() * 0.3);
        let glyph = Rect::from_min_max(egui::pos2(rect.left(), rect.top() + strip), rect.max);
        numeral(painter, Rect::from_min_max(rect.min, egui::pos2(rect.right(), rect.top() + strip * 0.92)), kin.tone(), ink);
        self.sign(painter, glyph, kin.seal(), Color32::WHITE);
    }
}

/// `n` 1..=19 in Maya dots and bars, centred in `rect` (bars at the bottom).
pub fn numeral(painter: &Painter, rect: Rect, n: u8, ink: Color32) {
    let (bars, dots) = dreamroot_core::numeral(n);
    let rows = bars as f32 + if dots > 0 { 1.0 } else { 0.0 };
    if rows == 0.0 { return; }
    let unit = (rect.height() / (rows * 1.6)).min(rect.width() / 9.0).max(1.0);
    let gap = unit * 0.6;
    let bar_w = (unit * 7.0).min(rect.width());
    let mut y = rect.bottom();
    for _ in 0..bars {
        y -= unit;
        painter.rect_filled(Rect::from_min_size(egui::pos2(rect.center().x - bar_w / 2.0, y), egui::vec2(bar_w, unit)), unit * 0.3, ink);
        y -= gap;
    }
    if dots > 0 {
        let span = dots as f32 * unit + (dots - 1) as f32 * unit * 0.8;
        let mut x = rect.center().x - span / 2.0 + unit / 2.0;
        for _ in 0..dots {
            painter.circle_filled(egui::pos2(x, y - unit / 2.0), unit / 2.0, ink);
            x += unit * 1.8;
        }
    }
}

/// The seal colour of a kin, for borders and ribbons.
pub fn colour_of(kin: Kin) -> Color32 { theme::seal(kin.colour()) }
