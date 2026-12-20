use egui::{Color32, Margin, Rounding, Stroke, Visuals};

pub const COLOR_BG: Color32 = Color32::from_rgb(11, 15, 25);
pub const COLOR_CARD_BG: Color32 = Color32::from_rgb(16, 23, 40);
pub const COLOR_CARD_BORDER: Color32 = Color32::from_rgb(30, 41, 59);

pub const COLOR_CYAN: Color32 = Color32::from_rgb(6, 182, 212);
pub const COLOR_CYAN_LIGHT: Color32 = Color32::from_rgb(34, 211, 238);
pub const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(248, 250, 252);
pub const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
pub const COLOR_TEXT_DIM: Color32 = Color32::from_rgb(100, 116, 139);

pub const COLOR_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const COLOR_RED: Color32 = Color32::from_rgb(239, 68, 68);
pub const COLOR_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const COLOR_BLUE: Color32 = Color32::from_rgb(59, 130, 246);

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    visuals.panel_fill = COLOR_BG;
    visuals.window_fill = COLOR_BG;
    visuals.window_stroke = Stroke::new(1.0_f32, COLOR_CARD_BORDER);
    visuals.window_rounding = Rounding::same(12.0_f32);

    visuals.widgets.noninteractive.bg_fill = COLOR_CARD_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, COLOR_CARD_BORDER);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0_f32);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.inactive.bg_fill = Color32::from_rgb(22, 31, 50);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(38, 52, 78));
    visuals.widgets.inactive.rounding = Rounding::same(7.0_f32);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(32, 45, 72);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, COLOR_CYAN);
    visuals.widgets.hovered.rounding = Rounding::same(7.0_f32);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = COLOR_CYAN;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, COLOR_CYAN_LIGHT);
    visuals.widgets.active.rounding = Rounding::same(7.0_f32);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(11, 15, 25));

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, egui::FontId::new(17.5, egui::FontFamily::Proportional)),
        (egui::TextStyle::Name("Subheading".into()), egui::FontId::new(14.5, egui::FontFamily::Proportional)),
        (egui::TextStyle::Body, egui::FontId::new(12.5, egui::FontFamily::Proportional)),
        (egui::TextStyle::Button, egui::FontId::new(12.0, egui::FontFamily::Proportional)),
        (egui::TextStyle::Small, egui::FontId::new(10.5, egui::FontFamily::Proportional)),
        (egui::TextStyle::Monospace, egui::FontId::new(11.5, egui::FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(13.0, 6.5);
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame {
        inner_margin: Margin::symmetric(18.0_f32, 15.0_f32),
        rounding: Rounding::same(12.0_f32),
        fill: Color32::from_rgb(15, 23, 42),
        stroke: Stroke::new(1.0_f32, COLOR_CARD_BORDER),
        ..Default::default()
    }
}

pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let fill = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    let stroke = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120);
    egui::Frame {
        inner_margin: Margin::symmetric(9.0, 3.0),
        rounding: Rounding::same(99.0),
        fill,
        stroke: Stroke::new(1.0_f32, stroke),
        ..Default::default()
    }
    .show(ui, |ui| {
        ui.label(egui::RichText::new(text).color(color).strong().size(11.0));
    });
}
