// SPDX-License-Identifier: GPL-3.0-only
//! Dreamroot's look: a night-sky dark theme and a paper light theme, with
//! the four seal colours and a gold accent.

use dreamroot_core::Colour;
use egui::{Color32, CornerRadius, Stroke, Theme, Visuals};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub line: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub faint: Color32,
    pub accent: Color32,
    pub today: Color32,
    pub dark: bool,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x0C, 0x0F, 0x14),
    panel: Color32::from_rgb(0x11, 0x15, 0x1C),
    card: Color32::from_rgb(0x18, 0x1D, 0x26),
    line: Color32::from_rgb(0x26, 0x2D, 0x38),
    text: Color32::from_rgb(0xE8, 0xE6, 0xE1),
    dim: Color32::from_rgb(0x9A, 0xA0, 0xA8),
    faint: Color32::from_rgb(0x5C, 0x63, 0x6E),
    accent: Color32::from_rgb(0xE3, 0xB9, 0x64),
    today: Color32::from_rgb(0x3F, 0xB9, 0x50),
    dark: true,
};

pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xF6, 0xF3, 0xEC),
    panel: Color32::from_rgb(0xEF, 0xEB, 0xE2),
    card: Color32::from_rgb(0xFF, 0xFD, 0xF8),
    line: Color32::from_rgb(0xDC, 0xD6, 0xC9),
    text: Color32::from_rgb(0x1C, 0x1A, 0x1B),
    dim: Color32::from_rgb(0x5E, 0x5A, 0x55),
    faint: Color32::from_rgb(0xA1, 0x9A, 0x90),
    accent: Color32::from_rgb(0xA8, 0x74, 0x12),
    today: Color32::from_rgb(0x1F, 0x8A, 0x33),
    dark: false,
};

pub fn palette(ctx: &egui::Context) -> Palette { if ctx.theme() == Theme::Dark { DARK } else { LIGHT } }

pub fn seal(c: Colour) -> Color32 {
    let v = dreamroot_core::glyphs::seal_colour(c);
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Event colours: the four seal colours and the accent.
pub fn event_colour(p: &Palette, i: u8) -> Color32 {
    match i {
        0 => seal(Colour::Red),
        1 => Color32::from_rgb(0x9A, 0xA6, 0xB4),
        2 => seal(Colour::Blue),
        3 => seal(Colour::Yellow),
        _ => p.accent,
    }
}
pub const EVENT_COLOURS: u8 = 5;

pub fn install(ctx: &egui::Context) {
    for (theme, p, mut v) in [(Theme::Dark, DARK, Visuals::dark()), (Theme::Light, LIGHT, Visuals::light())] {
        v.panel_fill = p.panel;
        v.window_fill = p.card;
        v.extreme_bg_color = p.bg;
        v.faint_bg_color = p.card;
        v.window_stroke = Stroke::new(1.0, p.line);
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(10);
        v.selection.bg_fill = p.accent.gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, p.accent);
        v.hyperlink_color = p.accent;
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = CornerRadius::same(8);
        }
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
        v.widgets.inactive.weak_bg_fill = p.card;
        v.widgets.inactive.bg_fill = p.card;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
        ctx.set_visuals_of(theme, v);
        ctx.style_mut_of(theme, |s| {
            s.spacing.item_spacing = egui::vec2(8.0, 6.0);
            s.spacing.button_padding = egui::vec2(10.0, 5.0);
            s.spacing.interact_size.y = 26.0;
        });
    }
}
