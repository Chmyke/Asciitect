//! The canvas size button in the top bar and the small panel it opens.

use asciitect_core::{Align, Anchor, MAX_CANVAS};
use eframe::egui::{
    Key, Popup, PopupCloseBehavior, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo,
    WidgetType, vec2,
};

use crate::dialogs::number;
use crate::editor::{Editor, ResizePreview};
use crate::theme;

/// Name of the button that applies the size asked for.
pub const APPLY: &str = "Apply";

/// Side of an anchor button, in points.
const ANCHOR_SIZE: f32 = 22.0;

/// The size button's text, e.g. "80 × 25".
pub fn size_label(cols: u32, rows: u32) -> String {
    format!("{cols} × {rows}")
}

/// Accessible name of the anchor button for `anchor`.
pub fn anchor_name(anchor: Anchor) -> &'static str {
    use Align::{Center, End, Start};
    match (anchor.h, anchor.v) {
        (Start, Start) => "Anchor top left",
        (Center, Start) => "Anchor top",
        (End, Start) => "Anchor top right",
        (Start, Center) => "Anchor left",
        (Center, Center) => "Anchor center",
        (End, Center) => "Anchor right",
        (Start, End) => "Anchor bottom left",
        (Center, End) => "Anchor bottom",
        (End, End) => "Anchor bottom right",
    }
}

/// What the size panel keeps between frames: whether it is open, and the size asked for.
#[derive(Default)]
pub struct ResizePanel {
    pub open: bool,
    pub cols: u32,
    pub rows: u32,
    pub anchor: Anchor,
}

/// The button showing the canvas size; a click opens or closes the panel under it.
/// While the panel is open the editor previews the size it asks for.
pub fn size_button(ui: &mut Ui, editor: &mut Editor, panel: &mut ResizePanel) {
    let doc = editor.session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let button = ui
        .button(size_label(cols, rows))
        .on_hover_text("Canvas size");
    let mut just_opened = false;
    if button.clicked() {
        panel.open = !panel.open;
        if panel.open {
            (panel.cols, panel.rows, panel.anchor) = (cols, rows, Anchor::CENTER);
            just_opened = true;
        }
    }
    let applied = Popup::from_response(&button)
        .open_bool(&mut panel.open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            number(ui, "Columns", &mut panel.cols, MAX_CANVAS);
            number(ui, "Rows", &mut panel.rows, MAX_CANVAS);
            let anchor_focused = anchor_grid(ui, &mut panel.anchor);
            // Enter applies too; a field being edited has committed its text by now. The
            // Enter that opened the panel from the keyboard, or that picks a focused anchor,
            // is not an Apply.
            let enter = !just_opened && !anchor_focused && ui.input(|i| i.key_pressed(Key::Enter));
            ui.button(APPLY).clicked() || enter
        })
        .is_some_and(|shown| shown.inner);
    if applied {
        editor.resize(panel.cols, panel.rows, panel.anchor).ok();
        panel.open = false;
    }
    editor.resize_preview = panel.open.then_some(ResizePreview {
        cols: panel.cols,
        rows: panel.rows,
        anchor: panel.anchor,
    });
}

/// Nine small buttons, one per anchor; the chosen one is highlighted.
/// Returns whether one of them has keyboard focus.
fn anchor_grid(ui: &mut Ui, chosen: &mut Anchor) -> bool {
    let mut focused = false;
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    for v in [Align::Start, Align::Center, Align::End] {
        ui.horizontal(|ui| {
            for h in [Align::Start, Align::Center, Align::End] {
                let anchor = Anchor { h, v };
                let response = anchor_button(ui, anchor, anchor == *chosen);
                if response.clicked() {
                    *chosen = anchor;
                }
                focused |= response.has_focus();
            }
        });
    }
    focused
}

fn anchor_button(ui: &mut Ui, anchor: Anchor, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ANCHOR_SIZE, ANCHOR_SIZE), Sense::click());
    let name = anchor_name(anchor);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let response = response.on_hover_text(name);
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if selected {
            theme::BLUE
        } else if response.hovered() {
            theme::SLIDER_TRACK
        } else {
            theme::CARD2
        };
        painter.rect_filled(rect, 4.0, fill);
        painter.rect_stroke(rect, 4.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    }
    response
}
