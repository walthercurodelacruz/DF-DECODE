#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod server;
mod theme;

use std::path::PathBuf;
use app::LauncherApp;

fn percent_decode_path(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = (bytes[i + 1] as char).to_digit(16);
            let h2 = (bytes[i + 2] as char).to_digit(16);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push(((a << 4) | b) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn resolve_file_arg(arg: &str) -> PathBuf {
    if let Some(rest) = arg.strip_prefix("file://") {
        let stripped = rest.strip_prefix("localhost").unwrap_or(rest);
        #[cfg(windows)]
        let stripped = stripped.strip_prefix('/').unwrap_or(stripped);
        return PathBuf::from(percent_decode_path(stripped));
    }
    PathBuf::from(arg)
}

fn find_initial_file_arg() -> Option<PathBuf> {
    for arg in std::env::args().skip(1) {
        if arg.starts_with('-') {
            continue;
        }
        let path = resolve_file_arg(&arg);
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
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-v" | "--version" => {
                println!("df-decode {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-h" | "--help" => {
                println!(
                    "df-decode {} — Launcher Nativo y Servidor Local\n\nUso:\n  df-decode [ARCHIVO.dfx | ARCHIVO.dfd | ARCHIVO.dfdx]\n\nOpciones:\n  -h, --help     Muestra esta ayuda\n  -v, --version  Muestra la version",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            _ => {}
        }
    }

    let initial_file = find_initial_file_arg();

    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_app_id("df-decode")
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
        "df-decode",
        native_options,
        Box::new(move |cc| Ok(Box::new(LauncherApp::new(cc, initial_file)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_encoded_file_uris() {
        assert_eq!(
            percent_decode_path("/home/user/Mi%20Algoritmo%20v1.1.dfx"),
            "/home/user/Mi Algoritmo v1.1.dfx"
        );
        assert_eq!(
            percent_decode_path("/tmp/c%C3%B3digo.dfd"),
            "/tmp/código.dfd"
        );
    }

    #[test]
    fn resolves_plain_and_file_uri_paths() {
        assert_eq!(
            resolve_file_arg("ejemplo.dfx"),
            PathBuf::from("ejemplo.dfx")
        );
        #[cfg(not(windows))]
        assert_eq!(
            resolve_file_arg("file:///home/user/Mi%20Diagrama.dfx"),
            PathBuf::from("/home/user/Mi Diagrama.dfx")
        );
        #[cfg(not(windows))]
        assert_eq!(
            resolve_file_arg("file://localhost/tmp/test.dfd"),
            PathBuf::from("/tmp/test.dfd")
        );
    }
}
