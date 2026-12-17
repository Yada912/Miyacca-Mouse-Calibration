#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod branding;
mod style;
mod views;
mod widgets;

use app::MiyaccaApp;
use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([880.0, 600.0])
            .with_min_inner_size([620.0, 440.0])
            .with_icon(Arc::new(branding::window_icon()))
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "Miyacca Mouse Calibration",
        options,
        Box::new(|cc| Ok(Box::new(MiyaccaApp::new(cc)))),
    )
}
