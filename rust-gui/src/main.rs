#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use winrar_keygen_gui::app::{window_icon, KeygenApp};

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([400.0, 640.0])
        .with_min_inner_size([360.0, 540.0]);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "WinRAR Keygen",
        options,
        Box::new(|cc| Ok(Box::new(KeygenApp::new(cc)))),
    )
}
