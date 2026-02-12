use egui::{Color32, FontFamily, FontId, TextStyle, Visuals};

pub fn setup_dark_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();

    // Custom dark theme colors
    visuals.override_text_color = Some(Color32::from_rgb(220, 220, 220));
    visuals.panel_fill = Color32::from_rgb(30, 30, 30);
    visuals.window_fill = Color32::from_rgb(30, 30, 30);
    visuals.extreme_bg_color = Color32::from_rgb(20, 20, 20);
    visuals.faint_bg_color = Color32::from_rgb(45, 45, 45);
    visuals.code_bg_color = Color32::from_rgb(40, 40, 40);
    visuals.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(60, 60, 60));
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(35, 35, 35);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(50, 50, 50);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(60, 60, 60);
    visuals.widgets.active.bg_fill = Color32::from_rgb(70, 70, 70);
    visuals.widgets.open.bg_fill = Color32::from_rgb(80, 80, 80);
    visuals.selection.bg_fill = Color32::from_rgb(0, 120, 215);
    visuals.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(255, 255, 255));

    ctx.set_visuals(visuals);

    // Font settings
    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(20.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Monospace,
            FontId::new(13.0, FontFamily::Monospace),
        ),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Small,
            FontId::new(12.0, FontFamily::Proportional),
        ),
    ]
    .into();

    ctx.set_style(style);
}
