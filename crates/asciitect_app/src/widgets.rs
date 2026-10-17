//! Widgets shared by several panels.

use eframe::egui::text::TextWrapping;
use eframe::egui::{
    self, Align, Context, Id, InnerResponse, Layout, ModalResponse, Response, TextStyle,
    TextWrapMode, Ui, Vec2, WidgetText, vec2,
};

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

/// The same with the text at the left of its place, like a readout that grows to the right.
/// `text` may be empty, and may be styled: the width comes from `texts` alone.
pub fn steady_label_left(
    ui: &mut Ui,
    text: impl Into<WidgetText>,
    texts: &[impl AsRef<str>],
) -> Response {
    let size = widest(ui, texts, TextStyle::Body);
    fixed_row(ui, size, |ui| ui.add(egui::Label::new(text)))
}

/// A value to drag or type, always as wide as `longest`, its longest text, would make it: a
/// value that gains a digit, or that is being typed, never moves the widgets after it.
pub fn steady_value(ui: &mut Ui, value: egui::DragValue, longest: &str) -> Response {
    let style = ui.style().drag_value_text_style.clone();
    let width = widest(ui, &[longest], style).x + 2.0 * ui.spacing().button_padding.x;
    ui.scope(|ui| {
        // A value is drawn, and typed, at least as wide as `interact_size`.
        let least = &mut ui.spacing_mut().interact_size.x;
        *least = least.max(width);
        ui.add(value)
    })
    .inner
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
pub fn widest(ui: &Ui, texts: &[impl AsRef<str>], style: TextStyle) -> Vec2 {
    texts
        .iter()
        .map(|text| {
            WidgetText::from(text.as_ref())
                .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, style.clone())
                .size()
        })
        .fold(Vec2::ZERO, Vec2::max)
}

/// The width of every dialog whose content changes while it is open.
const DIALOG_WIDTH: f32 = 460.0;

/// A dialog whose content changes while it is open, shown as `egui::Modal` shows one. egui
/// centres a dialog on its own size, so a dialog that grew or shrank with what it shows would
/// move every widget in it, the one under the pointer included. This one keeps its width (see
/// `keep_dialog_width`); its height holds still as long as whatever comes and goes in it has a
/// place of its own, kept by `fixed_region` or `message_slot`.
pub fn steady_modal<R>(
    ctx: &Context,
    id: Id,
    contents: impl FnOnce(&mut Ui) -> R,
) -> ModalResponse<R> {
    egui::Modal::new(id).show(ctx, |ui| {
        keep_dialog_width(ui);
        contents(ui)
    })
}

/// Gives the dialog `ui` holds the width of every dialog whose content changes, whatever it
/// shows: a longer text wraps instead of widening it. For a modal that shows several dialogs,
/// some of which never change.
pub fn keep_dialog_width(ui: &mut Ui) {
    ui.set_width(DIALOG_WIDTH);
}

/// Lays `contents` out from the top left of a region of `size`, which it keeps whatever it
/// holds: what follows the region never moves. Contents that need less leave the rest empty;
/// contents that need more widen or lengthen it.
pub fn fixed_region<R>(ui: &mut Ui, size: Vec2, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(size, Layout::top_down(Align::Min), |ui| {
        ui.set_min_size(size);
        contents(ui)
    })
    .inner
}

/// Lays `contents` out in a row, from the left of a place of `size` that it keeps whatever it
/// holds, centred vertically: what follows the place never moves. Contents that need more widen
/// it.
pub fn fixed_row<R>(ui: &mut Ui, size: Vec2, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_size(size);
        contents(ui)
    })
    .inner
}

/// A message that comes and goes, in a place kept for it: as tall as the tallest of `rooms`
/// set at the available width, whether `message` shows or not, so its coming never moves what
/// follows. A longer message takes the room it needs.
pub fn message_slot(ui: &mut Ui, rooms: &[&str], message: Option<impl Into<WidgetText>>) {
    let width = ui.available_width();
    let height = rooms
        .iter()
        .map(|room| {
            WidgetText::from(*room)
                .into_galley(ui, Some(TextWrapMode::Wrap), width, TextStyle::Body)
                .size()
                .y
        })
        .fold(0.0, f32::max);
    slot(ui, height, message);
}

/// The same for a message whose words are not known in advance, an error: `lines` lines of
/// text are kept for it.
pub fn message_lines(ui: &mut Ui, lines: usize, message: Option<impl Into<WidgetText>>) {
    let height = lines as f32 * ui.text_style_height(&TextStyle::Body);
    slot(ui, height, message);
}

/// `message`, if any, in a place at least `height` tall, as wide as `ui` has room for.
fn slot(ui: &mut Ui, height: f32, message: Option<impl Into<WidgetText>>) {
    fixed_region(ui, vec2(ui.available_width(), height), |ui| {
        if let Some(message) = message {
            ui.label(message);
        }
    });
}

/// A row of widgets as tall as a button from its start. egui starts a row at the height of
/// `interact_size`, below that of the buttons and values of this theme, and centres each
/// widget in the height the row has when it comes: a label placed before a value would sit
/// above its centre.
pub fn row<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let button = ui.text_style_height(&TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
    let size = vec2(
        ui.available_size_before_wrap().x,
        button.max(ui.spacing().interact_size.y),
    );
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), contents)
}
