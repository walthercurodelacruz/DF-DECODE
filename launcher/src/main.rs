#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod server;
mod theme;

use std::path::PathBuf;
use app::LauncherApp;

fn find_initial_file_arg() -> Option<PathBuf> {
    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') {
            continue;
        }
        let path = PathBuf::from(&arg);
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let low = ext.to_ascii_lowercase();
            if matches!(low.as_str(), "dfx" | "dfd" | "dfdx") && path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../assets/icon-512.png");
    eframe::icon_data::from_png_bytes(bytes).ok()
}

fn main() -> eframe::Result<()> {
    let initial_file = find_initial_file_arg();

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([700.0, 580.0])
        .with_min_inner_size([580.0, 480.0])
        .with_title("df-decode v1.1 — Launcher & Servidor Local")
        .with_active(true);

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "df-decode Launcher",
        native_options,
        Box::new(move |cc| Ok(Box::new(LauncherApp::new(cc, initial_file)))),
    )
}
