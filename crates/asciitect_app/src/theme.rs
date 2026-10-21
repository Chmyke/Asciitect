//! Dark theme copied from Sortypix: same palette, same widget styling, no shared code.
use eframe::egui::{self, Color32, Stroke};
pub const BG: Color32 = Color32::from_rgb(13, 17, 23);
pub const CARD: Color32 = Color32::from_rgb(22, 27, 34);
pub const CARD2: Color32 = Color32::from_rgb(28, 35, 44);
pub const LINE: Color32 = Color32::from_rgb(40, 48, 57);
pub const TEXT: Color32 = Color32::from_rgb(230, 237, 243);
pub const DIM: Color32 = Color32::from_rgb(139, 152, 165);
pub const BLUE: Color32 = Color32::from_rgb(88, 166, 255);
pub const RED: Color32 = Color32::from_rgb(248, 81, 73);
pub const AMBER: Color32 = Color32::from_rgb(210, 153, 34);
/// The mirror axes and their handles.
pub const VIOLET: Color32 = Color32::from_rgb(210, 168, 255);
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = CARD;
    style.visuals.extreme_bg_color = BG;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.weak_text_color = Some(DIM);
    style.visuals.selection.bg_fill = CARD2;
    style.visuals.selection.stroke = Stroke::new(1., BLUE);
    style.visuals.hyperlink_color = BLUE;
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.bg_fill = CARD2;
        widget.weak_bg_fill = CARD2;
        widget.bg_stroke = Stroke::new(1., LINE);
        widget.fg_stroke = Stroke::new(1., TEXT);
        // egui leaves a frameless button at rest (a toggle that is off, a tab) the size of
        // its framed self only when the expansion equals the border width; otherwise hovering
        // it adds the border and pushes everything after it. The same expansion in every
        // state keeps a framed button from growing on hover.
        widget.expansion = widget.bg_stroke.width;
    }
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1., BLUE);
    style.spacing.item_spacing = egui::vec2(12., 10.);
    style.spacing.button_padding = egui::vec2(14., 9.);
    ctx.set_style_of(egui::Theme::Dark, style);
}

/// Space between the content of a scroll area and its bar, in points.
pub const LANE_GAP: f32 = 2.0;

/// Gives the scroll areas `ui` shows next a solid bar in a lane of its own, beside the content
/// rather than over it, drawn before the pointer comes near: it hides nothing and takes no
/// click meant for the content. egui paints the bar with the colors of the widgets, which
/// this changes too: content with widgets of its own goes through `scroll_in_lane`.
pub fn lane_scroll_bar(ui: &mut egui::Ui) {
    ui.spacing_mut().scroll = egui::style::ScrollStyle {
        bar_inner_margin: LANE_GAP,
        ..egui::style::ScrollStyle::solid()
    };
    let visuals = ui.visuals_mut();
    visuals.extreme_bg_color = CARD;
    visuals.widgets.inactive.bg_fill = DIM;
    visuals.widgets.hovered.bg_fill = TEXT;
    visuals.widgets.active.bg_fill = TEXT;
}

/// Shows `area` with its bar in a lane of its own (`lane_scroll_bar`). The content keeps the
/// style of `ui`, and its width whether the bar shows or not, so the bar coming and going
/// moves nothing.
pub fn scroll_in_lane<R>(
    ui: &mut egui::Ui,
    area: egui::ScrollArea,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let plain = ui.style().clone();
    lane_scroll_bar(ui);
    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
    let inner = area
        .show(ui, |ui| {
            ui.set_style(plain.clone());
            ui.set_width(width);
            content(ui)
        })
        .inner;
    ui.set_style(plain);
    inner
}
