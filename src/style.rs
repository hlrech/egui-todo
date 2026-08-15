use eframe::egui::{
    self,
    Color32,
    CornerRadius,
    Stroke,
    Style,
    Theme,
    style::Selection,
    vec2,
};

pub fn setup(ctx: &egui::Context) {
    ctx.style_mut_of(Theme::Light, custom_style);
    ctx.style_mut_of(Theme::Dark, custom_style);
}

fn custom_style(style: &mut Style) {
    style.visuals.hyperlink_color = Color32::from_rgb(202, 135, 227);

    style.visuals.text_cursor.stroke.color =
        Color32::from_rgb(234, 208, 244);

    style.visuals.selection = Selection {
        bg_fill: Color32::from_rgb(105, 67, 119),
        stroke: Stroke::new(
            1.0,
            Color32::from_rgb(234, 208, 244),
        ),
    };

    let visuals = &mut style.visuals;

    visuals.widgets.active.corner_radius = CornerRadius::ZERO;
    visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;
    visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;
    visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;
    visuals.widgets.open.corner_radius = CornerRadius::ZERO;
    visuals.menu_corner_radius = CornerRadius::ZERO;

    style.spacing.button_padding = vec2(10.0, 2.5);
}