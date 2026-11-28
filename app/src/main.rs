// SPDX-License-Identifier: GPL-3.0-only
//! Dreamroot: a planning calendar in both the Maya and the Gregorian count.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod events;
mod glyph;
mod side;
mod theme;
mod views;

fn icon() -> Option<egui::IconData> {
    // The Ajaw (Yellow Sun) sign.
    let rgba = glyph::rgba(20, 256)?;
    Some(egui::IconData { rgba, width: 256, height: 256 })
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Dreamroot")
        .with_app_id("dreamroot")
        .with_inner_size([1320.0, 860.0])
        .with_min_inner_size([980.0, 640.0]);
    if let Some(i) = icon() { viewport = viewport.with_icon(i); }
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native("Dreamroot", options, Box::new(|cc| Ok(Box::new(app::Dreamroot::new(&cc.egui_ctx)))))
}
