//! Widgets shared by several panels.

use eframe::egui::{self, Response, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, vec2};

/// A button whose label follows a state, like Play and Pause: always as wide as the widest
/// of `labels`, so switching from one to another never moves the widgets after it.
pub fn steady_button(ui: &mut Ui, label: &str, labels: &[impl AsRef<str>]) -> Response {
    let size = widest(ui, labels, TextStyle::Button) + 2.0 * ui.spacing().button_padding;
    let size = vec2(size.x, size.y.max(ui.spacing().interact_size.y));
    ui.add_sized(size, egui::Button::new(label))
}

/// A label whose text follows a state, like the zoom: always as wide as the widest of
/// `texts`, so a change never moves the widgets beside it.
pub fn steady_label(ui: &mut Ui, text: &str, texts: &[impl AsRef<str>]) -> Response {
    let size = widest(ui, texts, TextStyle::Body);
    ui.add_sized(size, egui::Label::new(text))
}

/// The size of the largest of `texts` set in `style`.
fn widest(ui: &Ui, texts: &[impl AsRef<str>], style: TextStyle) -> Vec2 {
    texts
        .iter()
        .map(|text| {
            WidgetText::from(text.as_ref())
                .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, style.clone())
                .size()
        })
        .fold(Vec2::ZERO, Vec2::max)
}
