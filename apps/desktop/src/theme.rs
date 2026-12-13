use egui::{Color32, Context, FontId, Stroke, Visuals};

pub const BACKGROUND: Color32 = Color32::from_rgb(244, 246, 250);
pub const SURFACE: Color32 = Color32::from_rgb(255, 255, 255);
pub const SURFACE_SOFT: Color32 = Color32::from_rgb(238, 242, 248);
pub const TEXT: Color32 = Color32::from_rgb(28, 35, 48);
pub const MUTED: Color32 = Color32::from_rgb(116, 128, 148);
pub const BLUE: Color32 = Color32::from_rgb(54, 117, 230);
pub const BLUE_SOFT: Color32 = Color32::from_rgb(229, 238, 255);
pub const GREEN: Color32 = Color32::from_rgb(37, 163, 115);
pub const AMBER: Color32 = Color32::from_rgb(196, 132, 32);
pub const RED: Color32 = Color32::from_rgb(204, 74, 82);
pub const BORDER: Color32 = Color32::from_rgb(229, 233, 240);

pub fn apply(ctx: &Context) {
    let mut visuals = Visuals::light();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(248, 249, 252);
    visuals.faint_bg_color = SURFACE_SOFT;
    visuals.selection.bg_fill = BLUE_SOFT;
    visuals.selection.stroke = Stroke::new(1.0, BLUE);
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, MUTED);
    visuals.widgets.hovered.bg_fill = BLUE_SOFT;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, BLUE);
    visuals.widgets.active.bg_fill = BLUE;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.override_text_color = Some(TEXT);
    visuals.window_corner_radius = egui::CornerRadius::same(18);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(14.0, 9.0);
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);
    style.override_font_id = Some(FontId::proportional(14.0));
    ctx.set_style_of(egui::Theme::Light, style);
}
