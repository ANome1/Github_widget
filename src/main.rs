#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod data;
mod github;
mod secrets;
mod style;
mod worker;

use eframe::egui::{self, WindowLevel};

fn main() -> eframe::Result {
    if let Err(error) = secrets::init() {
        eprintln!("coffre Windows indisponible : {error}");
    }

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
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(app::WidgetApp::new(&cc.egui_ctx)))
        }),
    )
}
