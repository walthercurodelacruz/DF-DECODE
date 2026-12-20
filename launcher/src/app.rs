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
        apply_theme(&cc.egui_ctx);

        let logo_texture = load_logo_texture(&cc.egui_ctx);
        let server = Arc::new(ServerManager::new());

        let local_ip = local_ip_address::local_ip()
            .map(|ip| ip.to_string())
            .unwrap_or_else(|_| "127.0.0.1".to_string());

        let port = server.start_server();

        // Si se abrió desde el explorador/terminal con un archivo .dfx/.dfd/.dfdx, abrir directo en navegador
        if let Some(file_path) = initial_file {
            if port > 0 {
                match server.register_pending_file(&file_path) {
                    Ok(file_id) => {
                        let url = format!("http://localhost:{}/?open={}", port, file_id);
                        if let Err(err) = open::that(&url) {
                            server.add_log("WARN", &format!("No se pudo abrir navegador automaticamente: {}", err));
                        } else {
                            server.add_log("OK", &format!("Redirigiendo al navegador: {}", url));
                        }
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
        if let Err(err) = open::that(&url) {
            self.server.add_log("ERROR", &format!("Error abriendo navegador: {}", err));
        } else {
            self.server.add_log("OK", &format!("Navegador abierto en {}", url));
        }
    }

    fn open_github_docs(&self) {
        if let Err(err) = open::that(GITHUB_DOCS_URL) {
            self.server.add_log("ERROR", &format!("No se pudo abrir GitHub: {}", err));
        } else {
            self.server.add_log("INFO", &format!("Abriendo documentacion en GitHub: {}", GITHUB_DOCS_URL));
        }
    }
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
                inner_margin: Margin::symmetric(18.0, 13.0),
                fill: Color32::from_rgb(13, 18, 30),
                stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.logo_texture {
                        ui.add(egui::Image::new(tex).fit_to_exact_size(egui::vec2(34.0, 34.0)).rounding(7.0));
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
                            status_pill(ui, "● ONLINE", COLOR_GREEN);
                        } else {
                            status_pill(ui, "● DETENIDO", COLOR_RED);
                        }
                        ui.add_space(4.0);
                        status_pill(ui, &format!("Puerto: {}", port), COLOR_CYAN);
                        ui.add_space(4.0);
                        status_pill(ui, &format!("LAN: {}", self.local_ip), COLOR_TEXT_MUTED);
                    });
                });
            });

        // Bottom Footer
        egui::TopBottomPanel::bottom("footer_panel")
            .frame(egui::Frame {
                inner_margin: Margin::symmetric(18.0, 10.0),
                fill: Color32::from_rgb(13, 18, 30),
                stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("df-decode v1.0.0  |  Desarrollado por Walther Curo De La Cruz")
                            .color(COLOR_TEXT_DIM)
                            .size(11.0),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("Consola de Eventos").clicked() {
                            self.selected_tab = Tab::Logs;
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Documentacion (GitHub)").color(COLOR_TEXT_PRIMARY))
                                    .stroke(Stroke::new(1.0_f32, COLOR_BLUE)),
                            )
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
                inner_margin: Margin::symmetric(18.0, 14.0),
                fill: COLOR_BG,
                ..Default::default()
            })
            .show(ctx, |ui| {
                // Tab Bar
                ui.horizontal(|ui| {
                    let app_selected = self.selected_tab == Tab::App;
                    let logs_selected = self.selected_tab == Tab::Logs;

                    if ui
                        .add(
                            Button::new(
                                RichText::new("Aplicacion y Servidor")
                                    .color(if app_selected { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED }),
                            )
                            .fill(if app_selected { Color32::from_rgb(24, 36, 58) } else { COLOR_BG })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if app_selected { COLOR_CYAN } else { COLOR_CARD_BORDER },
                            )),
                        )
                        .clicked()
                    {
                        self.selected_tab = Tab::App;
                    }

                    if ui
                        .add(
                            Button::new(
                                RichText::new("Consola de Eventos")
                                    .color(if logs_selected { COLOR_TEXT_PRIMARY } else { COLOR_TEXT_MUTED }),
                            )
                            .fill(if logs_selected { Color32::from_rgb(24, 36, 58) } else { COLOR_BG })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if logs_selected { COLOR_CYAN } else { COLOR_CARD_BORDER },
                            )),
                        )
                        .clicked()
                    {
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
                ui.label(
                    RichText::new("df-decode Studio (Editor e Interprete DFD)")
                        .color(COLOR_TEXT_PRIMARY)
                        .strong()
                        .size(15.0),
                );
                ui.add_space(4.0);
                status_pill(ui, if is_running { "LISTO" } else { "INACTIVO" }, if is_running { COLOR_CYAN } else { COLOR_AMBER });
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
                    RichText::new("  ▶  Ejecutar df-decode en Navegador  ")
                        .color(Color32::from_rgb(10, 15, 25))
                        .strong()
                        .size(13.0),
                )
                .fill(COLOR_CYAN)
                .stroke(Stroke::new(1.0_f32, COLOR_CYAN_LIGHT))
                .rounding(Rounding::same(8.0));

                if ui.add(open_btn).clicked() {
                    self.open_in_browser("");
                }

                if ui.button("Copiar URL").clicked() {
                    ui.ctx().copy_text(local_url.clone());
                    self.copy_feedback = Some(format!("Copiado: {}", local_url));
                    self.server.add_log("INFO", &format!("URL copiada al portapapeles: {}", local_url));
                }

                if self.server.has_tests() && ui.button("Abrir Pruebas").clicked() {
                    self.open_in_browser("tests.html");
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                status_pill(ui, &format!("Local: {}", local_url), COLOR_BLUE);
                status_pill(ui, &format!("Red LAN: {}", lan_url), COLOR_TEXT_MUTED);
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
                ui.label(
                    RichText::new("Servidor Web Local (Rust Core)")
                        .color(COLOR_TEXT_PRIMARY)
                        .strong()
                        .size(15.0),
                );
                ui.add_space(4.0);
                if is_running {
                    status_pill(ui, "ACTIVO", COLOR_GREEN);
                } else {
                    status_pill(ui, "DETENIDO", COLOR_RED);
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
                    if ui.button("Detener Servidor").clicked() {
                        self.server.stop_server();
                    }
                } else {
                    let start_btn = Button::new(
                        RichText::new("Iniciar Servidor").color(Color32::from_rgb(10, 15, 25)).strong(),
                    )
                    .fill(COLOR_GREEN);
                    if ui.add(start_btn).clicked() {
                        self.server.start_server();
                    }
                }

                if ui.button("Reiniciar").clicked() {
                    self.server.restart_server();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::Frame {
                        inner_margin: Margin::symmetric(10.0, 5.0),
                        rounding: Rounding::same(6.0),
                        fill: Color32::from_rgb(11, 15, 25),
                        stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
                        ..Default::default()
                    }
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!("Endpoint: http://localhost:{}/health", port))
                                .monospace()
                                .color(COLOR_TEXT_MUTED)
                                .size(11.0),
                        );
                    });
                });
            });
        });

        ui.add_space(12.0);

        // CARD 3 (Compacta): Documentacion y Repositorio
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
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
                    if ui.button("Abrir GitHub").clicked() {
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
                ui.label(RichText::new("Consola de Eventos del Servidor").strong().size(14.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Limpiar").clicked() {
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
                rounding: Rounding::same(8.0),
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

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let bytes = include_bytes!("../../assets/icon-512.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let pixels = img.into_raw();
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, &pixels);
    Some(ctx.load_texture("df-decode-logo", color_image, egui::TextureOptions::LINEAR))
}
