#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod autostart;
mod backdrop;
mod background;
mod borderless;
mod config;
mod data;
mod github;
mod journal;
mod magnet;
mod monitors;
mod render;
mod secrets;
mod single_instance;
mod style;
mod tray;
mod worker;

use eframe::egui::{self, WindowLevel};

fn main() -> eframe::Result {
    if let Some(target) = backdrop::helper_target() {
        backdrop::run_helper(target);
        return Ok(());
    }
    let Some(_instance) = single_instance::acquire() else {
        return Ok(());
    };
    if let Err(error) = secrets::init() {
        journal::error("coffre Windows indisponible", error);
    }

    let config = config::Config::load();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Contributions")
        .with_inner_size(config.size())
        .with_min_inner_size(style::MIN_SIZE)
        .with_max_inner_size(style::MAX_SIZE)
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(!config.locked)
        .with_taskbar(false)
        .with_window_level(WindowLevel::AlwaysOnBottom);
    if let Some(position) = config
        .position()
        .filter(|position| monitors::is_visible(*position, config.size()))
    {
        viewport = viewport.with_position(position);
    }

    eframe::run_native(
        "contrib-widget",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(app::WidgetApp::new(&cc.egui_ctx, config)))
        }),
    )
}
