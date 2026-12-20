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

// Iconos vectoriales Font Awesome 6 Free (Solid & Brands)
pub const ICON_PLAY: &str = "\u{f04b}";       // fa-play
pub const ICON_RESTART: &str = "\u{f021}";    // fa-arrows-rotate
pub const ICON_COPY: &str = "\u{f0c5}";       // fa-copy
pub const ICON_TERMINAL: &str = "\u{f120}";   // fa-terminal
pub const ICON_BOOK: &str = "\u{f02d}";       // fa-book
pub const ICON_GLOBE: &str = "\u{f0ac}";      // fa-globe
pub const ICON_POWER: &str = "\u{f011}";      // fa-power-off
pub const ICON_BOXES: &str = "\u{f1b3}";      // fa-cubes
pub const ICON_VIAL: &str = "\u{f492}";       // fa-vial
pub const ICON_GITHUB: &str = "\u{f09b}";     // fa-github (brands)
pub const ICON_EXTERNAL: &str = "\u{f08e}";   // fa-arrow-up-right-from-square
pub const ICON_TRASH: &str = "\u{f1f8}";      // fa-trash-can
pub const ICON_SERVER: &str = "\u{f233}";     // fa-server
pub const ICON_CHECK: &str = "\u{f00c}";      // fa-check

pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;

    visuals.panel_fill = COLOR_BG;
    visuals.window_fill = COLOR_BG;
    visuals.extreme_bg_color = Color32::from_rgb(9, 13, 22);
    visuals.faint_bg_color = Color32::from_rgb(18, 26, 44);
    visuals.window_stroke = Stroke::new(1.0_f32, COLOR_CARD_BORDER);
    visuals.window_rounding = Rounding::same(12.0_f32);

    let inactive_bg = Color32::from_rgb(24, 34, 54);
    let hovered_bg = Color32::from_rgb(33, 47, 74);

    // Importante en egui 0.29: los botones usan weak_bg_fill, no solo bg_fill
    visuals.widgets.noninteractive.bg_fill = COLOR_CARD_BG;
    visuals.widgets.noninteractive.weak_bg_fill = COLOR_CARD_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, COLOR_CARD_BORDER);
    visuals.widgets.noninteractive.rounding = Rounding::same(8.0_f32);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.inactive.bg_fill = inactive_bg;
    visuals.widgets.inactive.weak_bg_fill = inactive_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(44, 60, 88));
    visuals.widgets.inactive.rounding = Rounding::same(7.0_f32);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, COLOR_TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = hovered_bg;
    visuals.widgets.hovered.weak_bg_fill = hovered_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, COLOR_CYAN);
    visuals.widgets.hovered.rounding = Rounding::same(7.0_f32);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = COLOR_CYAN;
    visuals.widgets.active.weak_bg_fill = COLOR_CYAN;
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
    style.spacing.button_padding = egui::vec2(12.0, 6.5);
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

pub fn render_pill(ui: &mut egui::Ui, text: &str, text_color: Color32, dot_color: Option<Color32>) {
    let fill = Color32::from_rgba_unmultiplied(text_color.r(), text_color.g(), text_color.b(), 26);
    let border = Color32::from_rgba_unmultiplied(text_color.r(), text_color.g(), text_color.b(), 105);
    let padding = egui::vec2(10.0, 4.0);
    let dot_w = if dot_color.is_some() { 12.0 } else { 0.0 };

    let font_id = egui::FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_id, text_color);
    let size = egui::vec2(galley.size().x + dot_w + padding.x * 2.0, galley.size().y + padding.y * 2.0);
    let (raw_rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());

    let rect = egui::Rect::from_min_size(
        egui::pos2(raw_rect.min.x.round(), raw_rect.min.y.round()),
        egui::vec2(size.x.round(), size.y.round()),
    );

    ui.painter().rect(
        rect,
        Rounding::same(6.0_f32),
        fill,
        Stroke::new(1.0_f32, border),
    );

    if let Some(dc) = dot_color {
        let dot_center = egui::pos2((rect.min.x + padding.x + 3.5).round(), rect.center().y.round());
        ui.painter().circle_filled(dot_center, 3.5, dc);
    }

    ui.painter().galley(
        egui::pos2(
            (rect.min.x + padding.x + dot_w).round(),
            (rect.center().y - galley.size().y / 2.0).round(),
        ),
        galley,
        text_color,
    );
}

pub fn render_chip(ui: &mut egui::Ui, text: &str, text_color: Color32) {
    let padding = egui::vec2(10.0, 4.5);
    let font_id = egui::FontId::monospace(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font_id, text_color);
    let size = galley.size() + padding * 2.0;
    let (raw_rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());

    let rect = egui::Rect::from_min_size(
        egui::pos2(raw_rect.min.x.round(), raw_rect.min.y.round()),
        egui::vec2(size.x.round(), size.y.round()),
    );

    ui.painter().rect(
        rect,
        Rounding::same(6.0_f32),
        Color32::from_rgb(10, 14, 24),
        Stroke::new(1.0_f32, COLOR_CARD_BORDER),
    );
    ui.painter().galley(
        egui::pos2((rect.min.x + padding.x).round(), (rect.center().y - galley.size().y / 2.0).round()),
        galley,
        text_color,
    );
}
