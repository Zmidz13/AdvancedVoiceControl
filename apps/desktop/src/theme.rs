use egui::{Color32, Context, FontId, Stroke, Visuals};

thread_local! {static DARK:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
pub fn dark() -> bool {
    DARK.get()
}
pub fn set_dark(value: bool) {
    DARK.set(value)
}
pub fn background() -> Color32 {
    if dark() {
        Color32::from_rgb(19, 23, 31)
    } else {
        Color32::from_rgb(244, 246, 250)
    }
}
pub fn surface() -> Color32 {
    if dark() {
        Color32::from_rgb(30, 36, 47)
    } else {
        Color32::from_rgb(255, 255, 255)
    }
}
pub fn surface_soft() -> Color32 {
    if dark() {
        Color32::from_rgb(41, 49, 63)
    } else {
        Color32::from_rgb(238, 242, 248)
    }
}
pub fn text() -> Color32 {
    if dark() {
        Color32::from_rgb(238, 243, 250)
    } else {
        Color32::from_rgb(28, 35, 48)
    }
}
pub fn muted() -> Color32 {
    if dark() {
        Color32::from_rgb(171, 185, 204)
    } else {
        Color32::from_rgb(86, 101, 124)
    }
}
thread_local! {static ACCENT:std::cell::Cell<u8>=const{std::cell::Cell::new(0)};}
pub fn accent(name: &str) -> bool {
    let id = match name {
        "violet" => 1,
        "green" => 2,
        _ => 0,
    };
    ACCENT.replace(id) != id
}
pub fn primary() -> Color32 {
    match ACCENT.get() {
        1 => Color32::from_rgb(103, 64, 201),
        2 => Color32::from_rgb(0, 115, 98),
        _ => Color32::from_rgb(35, 87, 206),
    }
}
pub fn blue() -> Color32 {
    if !dark() {
        primary()
    } else {
        match ACCENT.get() {
            1 => Color32::from_rgb(192, 163, 255),
            2 => Color32::from_rgb(94, 221, 192),
            _ => Color32::from_rgb(139, 184, 255),
        }
    }
}
pub fn blue_soft() -> Color32 {
    surface().lerp_to_gamma(blue(), if dark() { 0.16 } else { 0.09 })
}
pub fn green() -> Color32 {
    if dark() {
        Color32::from_rgb(94, 218, 170)
    } else {
        Color32::from_rgb(10, 118, 80)
    }
}
pub fn amber() -> Color32 {
    if dark() {
        Color32::from_rgb(244, 190, 103)
    } else {
        Color32::from_rgb(145, 90, 8)
    }
}
pub fn red() -> Color32 {
    if dark() {
        Color32::from_rgb(255, 127, 140)
    } else {
        Color32::from_rgb(181, 47, 60)
    }
}
pub fn border() -> Color32 {
    if dark() {
        Color32::from_rgb(56, 67, 86)
    } else {
        Color32::from_rgb(229, 233, 240)
    }
}

pub fn apply(ctx: &Context) {
    let mut visuals = if dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = background();
    visuals.window_fill = surface();
    visuals.extreme_bg_color = background();
    visuals.faint_bg_color = surface_soft();
    visuals.selection.bg_fill = blue_soft();
    visuals.selection.stroke = Stroke::new(1.0, blue());
    visuals.widgets.noninteractive.bg_fill = surface();
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, text());
    visuals.widgets.inactive.bg_fill = surface_soft();
    visuals.widgets.inactive.bg_stroke = Stroke::new(1., muted());
    visuals.widgets.inactive.weak_bg_fill = surface_soft();
    visuals.hyperlink_color = blue();
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, muted());
    visuals.widgets.hovered.bg_fill = blue_soft();
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, blue());
    visuals.widgets.active.bg_fill = primary();
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.5, blue());
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    visuals.override_text_color = Some(text());
    visuals.window_corner_radius = egui::CornerRadius::same(18);
    let selected = if dark() {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(selected);

    let mut style = (*ctx.style_of(selected)).clone();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(9.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(12);
    style.visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(12);
    style.visuals.widgets.active.corner_radius = egui::CornerRadius::same(12);
    style.override_font_id = Some(FontId::proportional(14.0));
    ctx.set_style_of(selected, style.clone());
    ctx.set_style_of(
        if dark() {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        },
        style,
    );
}
