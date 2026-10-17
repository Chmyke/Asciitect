//! The options of the painting tools, on a line of their own above the canvas: what the tools
//! write, and how far Fill reaches. Both are always there, Fill greyed while it is on neither
//! mouse button, so choosing a tool never moves anything.

use asciitect_core::{Channel, Session, Tool};
use eframe::egui::{
    self, Align2, CursorIcon, Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo,
    WidgetType,
};

use crate::{theme, widgets};

/// Gap between two of the Writes toggles, in points.
const TOGGLE_GAP: f32 = 3.0;

/// Name of the label before the Writes toggles.
pub const WRITES: &str = "Writes";

/// Short word on the Glyph toggle.
const WORD_GLYPH: &str = "Glyph";

/// Short word on the Color toggle.
const WORD_COLOR: &str = "Color";

/// Short word on the Background toggle: abbreviated so the line fits the smallest window.
const WORD_BACKGROUND: &str = "Backgr.";

/// Label before the Fill choices.
const FILL_LABEL: &str = "Fill";

/// Name of the toggle that lets the painting tools write the glyph.
pub const WRITES_GLYPH: &str = "Writes glyph";

/// Name of the toggle that lets the painting tools write the glyph color.
pub const WRITES_COLOR: &str = "Writes color";

/// Name of the toggle that lets the painting tools write the background.
pub const WRITES_BACKGROUND: &str = "Writes background";

/// Name of the Fill choice that fills the cells touching the pressed one.
pub const FILL_TOUCHING: &str = "Touching cells";

/// Name of the Fill choice that fills every matching cell of the image.
pub const FILL_EVERYWHERE: &str = "Everywhere";

/// Name of the Fill option that reaches every frame of the layer too.
pub const FILL_ALL_FRAMES: &str = "All frames";

/// What the Glyph toggle says when the pointer rests on it.
const TIP_GLYPH: &str =
    "Writes glyph: the painting tools write the glyph. At least one Writes toggle stays on";

/// What the Color toggle says when the pointer rests on it.
const TIP_COLOR: &str =
    "Writes color: the painting tools write the glyph color. At least one Writes toggle stays on";

/// What the Background toggle says when the pointer rests on it.
const TIP_BACKGROUND: &str = "Writes background: the painting tools write the background. At least one Writes toggle stays on";

/// What the greyed Fill choices say when the pointer rests on them.
const TIP_FILL_GREYED: &str = "Choose Fill, on either mouse button, to change how far it fills";

/// The Writes toggles, then the Fill choices. Each group keeps together: in a narrow window
/// the line wraps between them, at a place that depends on the window alone.
pub fn show(ui: &mut Ui, session: &mut Session) {
    ui.horizontal_wrapped(|ui| {
        ui.horizontal(|ui| writes(ui, session));
        ui.separator();
        let fills = session.tool == Tool::Fill || session.right_tool() == Tool::Fill;
        ui.add_enabled_ui(fills, |ui| {
            ui.horizontal(|ui| fill_block(ui, session));
        })
        .response
        .on_disabled_hover_text(TIP_FILL_GREYED);
    });
}

/// The label `Writes` and its three toggles: the channels the painting tools write.
fn writes(ui: &mut Ui, session: &mut Session) {
    ui.weak(WRITES);
    ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
    let size = widgets::button_size(ui, &[WORD_GLYPH, WORD_COLOR, WORD_BACKGROUND]);
    for (channel, name, word, tip) in [
        (Channel::Glyph, WRITES_GLYPH, WORD_GLYPH, TIP_GLYPH),
        (Channel::Color, WRITES_COLOR, WORD_COLOR, TIP_COLOR),
        (
            Channel::Background,
            WRITES_BACKGROUND,
            WORD_BACKGROUND,
            TIP_BACKGROUND,
        ),
    ] {
        let on = session.mask().has(channel);
        if toggle(ui, name, word, tip, on, size).clicked() {
            // Refused for the last channel on: nothing changes then.
            session.toggle_channel(channel);
        }
    }
}

/// One Writes toggle: lit blue when its channel is on, grey when it is off.
fn toggle(ui: &mut Ui, name: &str, word: &str, tip: &str, on: bool, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, name));
    if ui.is_rect_visible(rect) {
        let (fill, edge, text) = if on {
            (theme::CARD2, theme::BLUE, theme::TEXT)
        } else {
            (theme::CARD, theme::LINE, theme::DIM)
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, fill);
        painter.rect_stroke(rect, 3.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            word,
            TextStyle::Body.resolve(ui.style()),
            text,
        );
    }
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
}

/// How far the fill reaches: the cells touching the pressed one or every matching cell, and
/// with the second, the other frames of the layer too.
fn fill_block(ui: &mut Ui, session: &mut Session) {
    ui.weak(FILL_LABEL);
    let fill = &mut session.fill;
    ui.radio_value(&mut fill.everywhere, false, FILL_TOUCHING);
    ui.radio_value(&mut fill.everywhere, true, FILL_EVERYWHERE);
    let everywhere = fill.everywhere;
    ui.add_enabled(
        everywhere,
        egui::Checkbox::new(&mut fill.all_frames, FILL_ALL_FRAMES),
    );
}
