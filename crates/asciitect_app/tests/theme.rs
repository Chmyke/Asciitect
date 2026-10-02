use asciitect_app::theme;
use eframe::egui;

#[test]
fn the_theme_is_dark_with_the_blue_accent() {
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    let style = ctx.style_of(egui::Theme::Dark);
    assert_eq!(style.visuals.panel_fill, theme::BG);
    assert_eq!(style.visuals.override_text_color, Some(theme::TEXT));
    assert_eq!(style.visuals.selection.stroke.color, theme::BLUE);
    assert_eq!(style.visuals.widgets.hovered.bg_stroke.color, theme::BLUE);
}
