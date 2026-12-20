use std::path::PathBuf;
use std::sync::Arc;
use eframe::egui::{self, Align, Button, Color32, Layout, Margin, RichText, Rounding, ScrollArea, Stroke};

use crate::server::ServerManager;
use crate::theme::*;

const GITHUB_DOCS_URL: &str = "https://github.com/walthercurodelacruz/DF-DECODE";

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
    App,
    Logs,
}

pub struct LauncherApp {
    pub server: Arc<ServerManager>,
    pub local_ip: String,
    pub selected_tab: Tab,
    pub auto_scroll: bool,
    pub copy_feedback: Option<String>,
    logo_texture: Option<egui::TextureHandle>,
}

impl LauncherApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_file: Option<PathBuf>) -> Self {
        register_fonts(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx);

        let logo_texture = load_logo_texture(&cc.egui_ctx);
        let server = Arc::new(ServerManager::new());

        let local_ip = local_ip_address::local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = server.start_server();

        if let Some(file_path) = initial_file {
            if port > 0 {
                match server.register_pending_file(&file_path) {
                    Ok(file_id) => {
                        let url = format!("http://localhost:{}/?open={}", port, file_id);
                        launch_url_async(
                            &server,
                            url.clone(),
                            "OK",
                            format!("Redirigiendo al navegador: {}", url),
                            "WARN",
                            "No se pudo abrir navegador automaticamente",
                        );
                    }
                    Err(err) => server.add_log("ERROR", &err),
                }
            }
        }

        Self {
            server,
            local_ip,
            selected_tab: Tab::App,
            auto_scroll: true,
            copy_feedback: None,
            logo_texture,
        }
    }

    fn open_in_browser(&self, path: &str) {
        let port = if self.server.is_running() {
            self.server.current_port()
        } else {
            self.server.start_server()
        };
        if port == 0 {
            self.server.add_log("ERROR", "No se pudo iniciar el servidor local para abrir el navegador.");
            return;
        }
        let clean = path.trim_start_matches('/');
        let url = if clean.is_empty() {
            format!("http://localhost:{}/", port)
        } else {
            format!("http://localhost:{}/{}", port, clean)
        };
        launch_url_async(
            &self.server,
            url.clone(),
            "OK",
            format!("Navegador abierto en {}", url),
            "ERROR",
            "Error abriendo navegador",
        );
    }

    fn open_github_docs(&self) {
        launch_url_async(
            &self.server,
            GITHUB_DOCS_URL.to_string(),
            "INFO",
            format!("Abriendo documentacion en GitHub: {}", GITHUB_DOCS_URL),
            "ERROR",
            "No se pudo abrir GitHub",
        );
    }
}

fn launch_url_async(
    server: &Arc<ServerManager>,
    url: String,
    ok_level: &'static str,
    ok_msg: String,
    err_level: &'static str,
    err_prefix: &'static str,
) {
    let srv = Arc::clone(server);
    std::thread::spawn(move || {
        if let Err(err) = open::that_detached(&url) {
            srv.add_log(err_level, &format!("{}: {}", err_prefix, err));
        } else {
            srv.add_log(ok_level, &ok_msg);
        }
    });
}

impl eframe::App for LauncherApp {
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.server.stop_server();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {

        let is_running = self.server.is_running();
        let port = self.server.current_port();

        // Top Header
        egui::TopBottomPanel::top("header_panel")
            .frame(egui::Frame {
                inner_margin: Margin::symmetric(20.0_f32, 13.0_f32),
                fill: Color32::from_rgb(13, 18, 30),
                stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_texture {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(34.0, 34.0)).rounding(7.0_f32));
                        ui.add_space(6.0);
                    }

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new("DF-DECODE").color(COLOR_TEXT_PRIMARY).strong().size(16.5));
                        ui.label(
                            RichText::new("Diagramas de Flujo de Datos & Launcher Nativo")
                                .color(COLOR_TEXT_MUTED)
                                .size(11.0),
                        );
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_running {
                            render_pill(ui, "ONLINE", COLOR_GREEN, Some(COLOR_GREEN));
                        } else {
                            render_pill(ui, "DETENIDO", COLOR_RED, Some(COLOR_RED));
                        }
                        ui.add_space(4.0);
                        render_pill(ui, &format!("Puerto: {}", port), COLOR_CYAN, None);
                        ui.add_space(4.0);
                        render_pill(ui, &format!("LAN: {}", self.local_ip), COLOR_TEXT_MUTED, None);
                    });
                });
            });

        // Bottom Footer
        egui::TopBottomPanel::bottom("footer_panel")
            .frame(egui::Frame {
                inner_margin: Margin::symmetric(20.0_f32, 10.0_f32),
                fill: Color32::from_rgb(13, 18, 30),
                stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("df-decode v1.1.0  |  Desarrollado por Walther Curo De La Cruz")
                            .color(COLOR_TEXT_DIM)
                            .size(11.0),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(dark_button(format!("{}  Consola de Eventos", ICON_TERMINAL), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                            .clicked()
                        {
                            self.selected_tab = Tab::Logs;
                        }
                        if ui
                            .add(dark_button(format!("{}  Documentacion (GitHub)", ICON_BOOK), COLOR_TEXT_PRIMARY, COLOR_BLUE))
                            .clicked()
                        {
                            self.open_github_docs();
                        }
                    });
                });
            });

        // Central Body
        egui::CentralPanel::default()
            .frame(egui::Frame {
                inner_margin: Margin::symmetric(20.0_f32, 14.0_f32),
                fill: COLOR_BG,
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if render_tab_button(ui, self.selected_tab == Tab::App, ICON_BOXES, "Aplicacion y Servidor") {
                        self.selected_tab = Tab::App;
                    }
                    if render_tab_button(ui, self.selected_tab == Tab::Logs, ICON_TERMINAL, "Consola de Eventos") {
                        self.selected_tab = Tab::Logs;
                    }
                });

                ui.add_space(12.0);

                match self.selected_tab {
                    Tab::App => self.render_main_tab(ui, is_running, port),
                    Tab::Logs => self.render_logs_tab(ui),
                }
            });

        ctx.request_repaint_after(std::time::Duration::from_millis(500));
    }
}

impl LauncherApp {
    fn render_main_tab(&mut self, ui: &mut egui::Ui, is_running: bool, port: u16) {
        let local_url = format!("http://localhost:{}/", port);
        let lan_url = format!("http://{}:{}/", self.local_ip, port);

        // CARD 1: df-decode Studio (Redirige al navegador)
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(ICON_GLOBE).color(COLOR_CYAN_LIGHT).size(15.0));
                ui.label(
                    RichText::new("df-decode Studio (Editor e Interprete DFD)")
                        .color(COLOR_TEXT_PRIMARY)
                        .strong()
                        .size(15.0),
                );
                ui.add_space(4.0);
                render_pill(
                    ui,
                    if is_running { "LISTO" } else { "INACTIVO" },
                    if is_running { COLOR_CYAN } else { COLOR_AMBER },
                    None,
                );
            });

            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Disena algoritmos en diagramas de flujo, depura paso a paso, genera tablas de prueba de escritorio y traduce en vivo a Pseudocodigo, Python, JS y C++ directamente en tu navegador.",
                )
                .color(COLOR_TEXT_MUTED)
                .size(12.0),
            );

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let open_btn = Button::new(
                    RichText::new(format!("  {}   Ejecutar df-decode en Navegador  ", ICON_PLAY))
                        .color(Color32::from_rgb(10, 15, 25))
                        .strong()
                        .size(12.5),
                )
                .fill(COLOR_CYAN)
                .stroke(Stroke::new(1.0_f32, COLOR_CYAN_LIGHT))
                .rounding(Rounding::same(7.0_f32));

                if ui.add(open_btn).clicked() {
                    self.open_in_browser("");
                }

                if ui
                    .add(dark_button(format!("{}  Copiar URL", ICON_COPY), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                    .clicked()
                {
                    ui.ctx().copy_text(local_url.clone());
                    self.copy_feedback = Some(format!("{}  Copiado: {}", ICON_CHECK, local_url));
                    self.server.add_log("INFO", &format!("URL copiada al portapapeles: {}", local_url));
                }

                if self.server.has_tests()
                    && ui
                        .add(dark_button(format!("{}  Abrir Pruebas", ICON_VIAL), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                        .clicked()
                {
                    self.open_in_browser("tests.html");
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                render_chip(ui, &format!("Local: {}", local_url), COLOR_CYAN_LIGHT);
                render_chip(ui, &format!("Red LAN: {}", lan_url), COLOR_TEXT_MUTED);
                if let Some(msg) = &self.copy_feedback {
                    ui.label(RichText::new(msg).color(COLOR_GREEN).size(11.0));
                }
            });
        });

        ui.add_space(12.0);

        // CARD 2: Servidor HTTP Local Embebido
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(ICON_SERVER).color(COLOR_GREEN).size(15.0));
                ui.label(
                    RichText::new("Servidor Web Local (Rust Core)")
                        .color(COLOR_TEXT_PRIMARY)
                        .strong()
                        .size(15.0),
                );
                ui.add_space(4.0);
                if is_running {
                    render_pill(ui, "ACTIVO", COLOR_GREEN, Some(COLOR_GREEN));
                } else {
                    render_pill(ui, "DETENIDO", COLOR_RED, Some(COLOR_RED));
                }
            });

            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Servidor HTTP estatico embebido 100% offline. Selecciona automaticamente un puerto libre en el rango 90xx / 80xx y atiende archivos .dfx y .dfd abiertos desde el sistema.",
                )
                .color(COLOR_TEXT_MUTED)
                .size(12.0),
            );

            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if is_running {
                    if ui
                        .add(dark_button(format!("{}  Detener Servidor", ICON_POWER), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                        .clicked()
                    {
                        self.server.stop_server();
                    }
                } else {
                    let start_btn = Button::new(
                        RichText::new(format!("{}  Iniciar Servidor", ICON_PLAY))
                            .color(Color32::from_rgb(10, 15, 25))
                            .strong(),
                    )
                    .fill(COLOR_GREEN)
                    .stroke(Stroke::new(1.0_f32, COLOR_GREEN))
                    .rounding(Rounding::same(7.0_f32));
                    if ui.add(start_btn).clicked() {
                        self.server.start_server();
                    }
                }

                if ui
                    .add(dark_button(format!("{}  Reiniciar", ICON_RESTART), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                    .clicked()
                {
                    self.server.restart_server();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    render_chip(ui, &format!("Endpoint: http://localhost:{}/health", port), COLOR_TEXT_MUTED);
                });
            });
        });

        ui.add_space(12.0);

        // CARD 3 (Compacta): Documentacion en GitHub
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(ICON_GITHUB).color(COLOR_TEXT_PRIMARY).size(18.0));
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("Documentacion Oficial en GitHub")
                            .color(COLOR_TEXT_PRIMARY)
                            .strong()
                            .size(14.0),
                    );
                    ui.label(
                        RichText::new("Manual de operadores, atajos de teclado, ejemplos y codigo fuente bajo licencia GPLv3.")
                            .color(COLOR_TEXT_MUTED)
                            .size(11.5),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(dark_button(format!("{}  Abrir GitHub", ICON_EXTERNAL), COLOR_TEXT_PRIMARY, COLOR_BLUE))
                        .clicked()
                    {
                        self.open_github_docs();
                    }
                });
            });
        });
    }

    fn render_logs_tab(&mut self, ui: &mut egui::Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(ICON_TERMINAL).color(COLOR_CYAN_LIGHT).size(14.0));
                ui.label(RichText::new("Consola de Eventos del Servidor").color(COLOR_TEXT_PRIMARY).strong().size(14.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(dark_button(format!("{}  Limpiar", ICON_TRASH), COLOR_TEXT_PRIMARY, COLOR_CARD_BORDER))
                        .clicked()
                    {
                        self.server.clear_logs();
                    }
                    ui.checkbox(&mut self.auto_scroll, "Auto-scroll");
                });
            });

            ui.add_space(8.0);

            let logs = self
                .server
                .logs
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();

            egui::Frame {
                inner_margin: Margin::same(10.0),
                rounding: Rounding::same(8.0_f32),
                fill: Color32::from_rgb(9, 13, 22),
                stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                ..Default::default()
            }
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .max_height(330.0)
                    .stick_to_bottom(self.auto_scroll)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if logs.is_empty() {
                            ui.label(RichText::new("Sin eventos registrados.").color(COLOR_TEXT_DIM).monospace());
                        } else {
                            for entry in logs {
                                let level_color = match entry.level.as_str() {
                                    "OK" => COLOR_GREEN,
                                    "WARN" => COLOR_AMBER,
                                    "ERROR" => COLOR_RED,
                                    _ => COLOR_CYAN,
                                };
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(format!("[{}]", entry.time))
                                            .monospace()
                                            .color(COLOR_TEXT_DIM)
                                            .size(11.0),
                                    );
                                    ui.label(
                                        RichText::new(format!("[{}]", entry.level))
                                            .monospace()
                                            .strong()
                                            .color(level_color)
                                            .size(11.0),
                                    );
                                    ui.label(
                                        RichText::new(entry.message)
                                            .monospace()
                                            .color(COLOR_TEXT_PRIMARY)
                                            .size(11.0),
                                    );
                                });
                            }
                        }
                    });
            });
        });
    }
}

fn dark_button(text: String, text_color: Color32, border_color: Color32) -> Button<'static> {
    Button::new(RichText::new(text).color(text_color).size(12.0))
        .fill(Color32::from_rgb(24, 34, 54))
        .stroke(Stroke::new(1.0_f32, border_color))
        .rounding(Rounding::same(7.0_f32))
}

fn render_tab_button(ui: &mut egui::Ui, is_selected: bool, icon: &str, label: &str) -> bool {
    let padding = egui::vec2(14.0, 7.0);
    let (icon_color, label_color) = if is_selected {
        (COLOR_CYAN_LIGHT, COLOR_TEXT_PRIMARY)
    } else {
        (COLOR_TEXT_MUTED, COLOR_TEXT_MUTED)
    };

    let icon_font = egui::FontId::new(13.0, egui::FontFamily::Name("icons".into()));
    let label_font = egui::FontId::proportional(12.5);

    let icon_galley = ui.painter().layout_no_wrap(icon.to_string(), icon_font, icon_color);
    let label_galley = ui.painter().layout_no_wrap(label.to_string(), label_font, label_color);

    let gap = 7.0;
    let content_size = egui::vec2(
        icon_galley.size().x + gap + label_galley.size().x,
        icon_galley.size().y.max(label_galley.size().y),
    );
    let total_size = content_size + padding * 2.0;

    let (raw_rect, response) = ui.allocate_exact_size(total_size, egui::Sense::click());
    let rect = egui::Rect::from_min_size(
        egui::pos2(raw_rect.min.x.round(), raw_rect.min.y.round()),
        egui::vec2(total_size.x.round(), total_size.y.round()),
    );

    let (bg, stroke) = if is_selected {
        (
            Color32::from_rgb(28, 38, 60),
            Stroke::new(1.0_f32, Color32::from_rgb(45, 62, 92)),
        )
    } else if response.hovered() {
        (
            Color32::from_rgb(20, 28, 44),
            Stroke::new(1.0_f32, Color32::from_rgb(34, 46, 70)),
        )
    } else {
        (Color32::TRANSPARENT, Stroke::NONE)
    };

    if bg != Color32::TRANSPARENT || stroke != Stroke::NONE {
        ui.painter().rect(rect, Rounding::same(7.0_f32), bg, stroke);
    }

    let icon_size = icon_galley.size();
    let label_size = label_galley.size();

    ui.painter().galley(
        egui::pos2(rect.min.x + padding.x, (rect.center().y - icon_size.y / 2.0).round()),
        icon_galley,
        icon_color,
    );
    ui.painter().galley(
        egui::pos2(
            (rect.min.x + padding.x + icon_size.x + gap).round(),
            (rect.center().y - label_size.y / 2.0).round(),
        ),
        label_galley,
        label_color,
    );

    response.clicked()
}

fn register_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "roboto-regular".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Regular.ttf")),
    );
    fonts.font_data.insert(
        "roboto-medium".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Medium.ttf")),
    );
    fonts.font_data.insert(
        "roboto-bold".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Roboto-Bold.ttf")),
    );
    fonts.font_data.insert(
        "fa-solid".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/fa-solid-900.ttf")),
    );
    fonts.font_data.insert(
        "fa-brands".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/fa-brands-400.ttf")),
    );

    let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
    prop.insert(0, "roboto-regular".to_owned());
    prop.insert(1, "roboto-medium".to_owned());
    prop.push("fa-solid".to_owned());
    prop.push("fa-brands".to_owned());

    let mono = fonts.families.entry(egui::FontFamily::Monospace).or_default();
    mono.push("fa-solid".to_owned());
    mono.push("fa-brands".to_owned());

    fonts.families.insert(
        egui::FontFamily::Name("icons".into()),
        vec!["fa-solid".to_owned(), "fa-brands".to_owned()],
    );

    ctx.set_fonts(fonts);
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../../assets/icon-512.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = img.into_raw();
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    Some(ctx.load_texture("df-decode-logo", color_image, egui::TextureOptions::LINEAR))
}
