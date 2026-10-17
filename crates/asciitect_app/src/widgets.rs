//! Widgets shared by several panels.

use eframe::egui::text::TextWrapping;
use eframe::egui::{self, Response, TextStyle, TextWrapMode, Ui, Vec2, WidgetText, vec2};

/// A button whose label follows a state, like Play and Pause: always as wide as the widest
/// of `labels`, so switching from one to another never moves the widgets after it.
pub fn steady_button(ui: &mut Ui, label: &str, labels: &[impl AsRef<str>]) -> Response {
    ui.add_sized(button_size(ui, labels), egui::Button::new(label))
}

/// A label whose text follows a state, like the zoom: always as wide as the widest of
/// `texts`, so a change never moves the widgets beside it.
pub fn steady_label(ui: &mut Ui, text: &str, texts: &[impl AsRef<str>]) -> Response {
    let size = widest(ui, texts, TextStyle::Body);
    ui.add_sized(size, egui::Label::new(text))
}

/// A selectable label of a fixed `width`, like a cell of the timeline: each line of a longer
/// text is cut with "…" and the whole text shows on hover, so no text ever widens the cell
/// nor moves the cells after it.
pub fn fixed_selectable(ui: &mut Ui, width: f32, selected: bool, text: &str) -> Response {
    let padding = ui.spacing().button_padding;
    let wrapping = TextWrapping {
        max_width: (width - 2.0 * padding.x).max(0.0),
        max_rows: text.lines().count().max(1),
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = WidgetText::from(text).into_galley_impl(
        ui.ctx(),
        ui.style(),
        wrapping,
        TextStyle::Button.into(),
        ui.text_valign(),
    );
    let cut = galley.elided;
    let height = (galley.size().y + 2.0 * padding.y).max(ui.spacing().interact_size.y);
    let response = ui.add_sized(
        vec2(width, height),
        egui::Button::selectable(selected, galley),
    );
    if cut {
        response.on_hover_text(text)
    } else {
        response
    }
}

/// Room for a button that shows the widest of `texts`: their width and the button's padding,
/// at least as tall as any widget a pointer acts on.
pub fn button_size(ui: &Ui, texts: &[impl AsRef<str>]) -> Vec2 {
    let size = widest(ui, texts, TextStyle::Button) + 2.0 * ui.spacing().button_padding;
    vec2(size.x, size.y.max(ui.spacing().interact_size.y))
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
