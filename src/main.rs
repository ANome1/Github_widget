// En release : pas de fenêtre console derrière le widget.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod style;

use eframe::egui::{self, WindowLevel};

fn main() -> eframe::Result {
    let calendar = data::demo_calendar(style::WEEKS);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Contributions")
            .with_inner_size(style::window_size(style::WEEKS))
            .with_decorations(false) 
            .with_transparent(true) 
            .with_resizable(false)
            .with_taskbar(false) 
            .with_window_level(WindowLevel::AlwaysOnBottom), 
        ..Default::default()
    };

    eframe::run_native(
        "contrib-widget",
        options,
        Box::new(|_cc| Ok(Box::new(app::WidgetApp::new(calendar)))),
    )
}
