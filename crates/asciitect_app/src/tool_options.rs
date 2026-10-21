//! The options of the painting tools, on a line of their own above the canvas: what the tools
//! write, how far Fill reaches, whether Rectangle and Ellipse fill their inside, and the mirror
//! axes of the drawing. All are always there, Fill and Filled greyed while their tools are on
//! neither mouse button, so choosing a tool never moves anything.

use asciitect_core::{Channel, Session, Tool};
use eframe::egui::{
    self, Align, Align2, CursorIcon, Layout, Response, Sense, Stroke, StrokeKind, TextStyle, Ui,
    Vec2, WidgetInfo, WidgetType, vec2,
};

use crate::icons::{self, Icon};
use crate::{layout, theme, widgets};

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

/// Short word on the Fill choice that fills the touching cells: shorter so the line fits.
const WORD_TOUCHING: &str = "Local";

/// Short word on the Fill choice that fills every matching cell.
const WORD_EVERYWHERE: &str = "All";

/// Short word on the Fill option that reaches every frame of the layer.
const WORD_ALL_FRAMES: &str = "Frames";

/// Label before the Fill choices.
pub const FILL_LABEL: &str = "Fill";

/// Name of the toggle that makes Rectangle and Ellipse fill their inside.
pub const FILLED: &str = "Filled";

/// Name of the toggle for the vertical mirror axis, which reflects left to right.
pub const MIRROR_LEFT_RIGHT: &str = "Mirror left-right";

/// Name of the toggle for the horizontal mirror axis, which reflects top to bottom.
pub const MIRROR_TOP_BOTTOM: &str = "Mirror top-bottom";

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

/// What the Filled toggle says when the pointer rests on it.
const TIP_FILLED: &str = "Filled: Rectangle and Ellipse paint their inside too";

/// What the greyed Filled toggle says when the pointer rests on it.
const TIP_FILLED_GREYED: &str =
    "Choose Rectangle or Ellipse, on either mouse button, to fill their inside";

/// The Writes toggles, the Fill choices, the Filled toggle and the Mirror toggles. Each group
/// keeps together: when two do not fit side by side the line breaks between them, with no
/// separator at the end of a line or at the start of the next, as in the strip above (see
/// `layout::group_breaks`).
pub fn show(ui: &mut Ui, session: &mut Session) {
    ui.horizontal_wrapped(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let [fill_new_line, filled_new_line, mirror_new_line] = layout::group_breaks(
            ui.available_width(),
            gap,
            writes_width(ui),
            [fill_width(ui), filled_width(ui), mirror_width(ui)],
        );
        ui.horizontal(|ui| writes(ui, session));
        layout::begin_group(ui, fill_new_line);
        let fills = session.tool == Tool::Fill || session.right_tool() == Tool::Fill;
        ui.add_enabled_ui(fills, |ui| {
            fixed_row(ui, vec2(fill_width(ui), icon_toggle_size(ui).y), |ui| {
                fill_block(ui, session)
            });
        })
        .response
        .on_disabled_hover_text(TIP_FILL_GREYED);
        layout::begin_group(ui, filled_new_line);
        let shapes = [session.tool, session.right_tool()]
            .iter()
            .any(|tool| matches!(tool, Tool::Rect | Tool::Ellipse));
        ui.add_enabled_ui(shapes, |ui| {
            fixed_row(ui, vec2(filled_width(ui), icon_toggle_size(ui).y), |ui| {
                filled_block(ui, session)
            });
        });
        layout::begin_group(ui, mirror_new_line);
        fixed_row(ui, vec2(mirror_width(ui), icon_toggle_size(ui).y), |ui| {
            mirror_block(ui, session)
        });
    });
}

/// Runs `add` in a row of exactly `size`, its widgets centred on it, so a group made of one
/// tall widget sits on the line where its neighbours do, whatever their height.
fn fixed_row(ui: &mut Ui, size: Vec2, add: impl FnOnce(&mut Ui)) {
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), add);
}

/// How wide the Filled group is, in points: its one toggle.
fn filled_width(ui: &Ui) -> f32 {
    icon_toggle_size(ui).x
}

/// How wide the Mirror group is, in points: its two icon toggles.
fn mirror_width(ui: &Ui) -> f32 {
    2.0 * icon_toggle_size(ui).x + TOGGLE_GAP
}

/// The side of an icon toggle, in points: a little less than the word toggles are tall, so the
/// line fits the smallest window.
const ICON_TOGGLE: f32 = 30.0;

/// The size of an icon toggle.
fn icon_toggle_size(_ui: &Ui) -> Vec2 {
    Vec2::splat(ICON_TOGGLE)
}

/// How wide the Writes group is, in points: its label and its three toggles.
fn writes_width(ui: &Ui) -> f32 {
    let toggle = widgets::button_size(ui, &[WORD_GLYPH, WORD_COLOR, WORD_BACKGROUND]).x;
    // The label is followed by the usual gap, and the toggles by the closer one.
    text_width(ui, WRITES) + ui.spacing().item_spacing.x + 3.0 * toggle + 2.0 * TOGGLE_GAP
}

/// How wide the Fill group is, in points: its label, its two choices and its option.
fn fill_width(ui: &Ui) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    text_width(ui, FILL_LABEL)
        + gap
        + choice_width(ui, WORD_TOUCHING)
        + gap
        + choice_width(ui, WORD_EVERYWHERE)
        + gap
        + choice_width(ui, WORD_ALL_FRAMES)
}

/// How wide `text` is in the body font, in points.
fn text_width(ui: &Ui, text: &str) -> f32 {
    widgets::widest(ui, &[text], TextStyle::Body).x
}

/// How wide a radio button or a checkbox that reads `text` is: its mark, the gap and the text.
fn choice_width(ui: &Ui, text: &str) -> f32 {
    let spacing = ui.spacing();
    spacing.icon_width + spacing.icon_spacing + text_width(ui, text)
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

/// The Filled toggle: whether Rectangle and Ellipse paint their inside too.
fn filled_block(ui: &mut Ui, session: &mut Session) {
    let size = icon_toggle_size(ui);
    let response = icon_toggle(ui, Icon::Filled, FILLED, TIP_FILLED, session.filled, size);
    if response.clicked() {
        session.filled = !session.filled;
    }
    response.on_disabled_hover_text(TIP_FILLED_GREYED);
}

/// The two icon toggles of the mirror axes of the drawing, lit while they are on.
fn mirror_block(ui: &mut Ui, session: &mut Session) {
    ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
    let size = icon_toggle_size(ui);
    let (cols, rows) = (session.doc().cols(), session.doc().rows());
    let mirror = session.mirror();
    let left_right = icon_toggle(
        ui,
        Icon::MirrorLeftRight,
        MIRROR_LEFT_RIGHT,
        MIRROR_LEFT_RIGHT,
        mirror.vertical.is_some(),
        size,
    );
    if left_right.clicked() {
        session.set_mirror(mirror.with_vertical(mirror.vertical.is_none(), cols));
    }
    let mirror = session.mirror();
    let top_bottom = icon_toggle(
        ui,
        Icon::MirrorTopBottom,
        MIRROR_TOP_BOTTOM,
        MIRROR_TOP_BOTTOM,
        mirror.horizontal.is_some(),
        size,
    );
    if top_bottom.clicked() {
        session.set_mirror(mirror.with_horizontal(mirror.horizontal.is_none(), rows));
    }
}

/// One toggle shown by an icon, in the look of the word toggles; `name` is its accessible name and `tip` its tooltip.
fn icon_toggle(ui: &mut Ui, icon: Icon, name: &str, tip: &str, on: bool, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, name));
    if ui.is_rect_visible(rect) {
        let (fill, edge, ink) = if on {
            (theme::CARD2, theme::BLUE, theme::TEXT)
        } else {
            (theme::CARD, theme::LINE, theme::DIM)
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, fill);
        painter.rect_stroke(rect, 3.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        icons::paint(painter, rect, icon, ink);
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
    // The short words are shown; the accessible names keep the whole ones.
    let touching = ui.radio_value(&mut fill.everywhere, false, WORD_TOUCHING);
    let everywhere_choice = ui.radio_value(&mut fill.everywhere, true, WORD_EVERYWHERE);
    let everywhere = fill.everywhere;
    touching.widget_info(|| {
        WidgetInfo::selected(WidgetType::RadioButton, true, !everywhere, FILL_TOUCHING)
    });
    everywhere_choice.widget_info(|| {
        WidgetInfo::selected(WidgetType::RadioButton, true, everywhere, FILL_EVERYWHERE)
    });
    let frames = ui.add_enabled(
        everywhere,
        egui::Checkbox::new(&mut fill.all_frames, WORD_ALL_FRAMES),
    );
    let all_frames = fill.all_frames;
    frames.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Checkbox,
            everywhere,
            all_frames,
            FILL_ALL_FRAMES,
        )
    });
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use asciitect_core::Document;
    use eframe::egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// The widths the line is placed with must be the widths the groups take. Worked out too
    /// wide, a group would go to the next line with room left; too narrow, it would run past
    /// the end of the line.
    #[test]
    fn the_groups_take_the_widths_the_line_is_placed_with() {
        let session = Session::new(Document::new(4, 4, asciitect_io::default_font()).unwrap());
        let mut harness = Harness::builder()
            .with_size(egui::vec2(1000.0, 100.0))
            .build_ui_state(
                |ui, (session, widths): &mut (Session, [f32; 4])| {
                    *widths = [
                        writes_width(ui),
                        fill_width(ui),
                        filled_width(ui),
                        mirror_width(ui),
                    ];
                    show(ui, session);
                },
                (session, [0.0; 4]),
            );
        // The program's own look: sizes depend on it.
        theme::apply(&harness.ctx);
        harness.run();
        let [writes, fill, filled, mirror] = harness.state().1;
        let label = |name: &str| harness.get_by_role_and_label(Role::Label, name).rect();
        let named = |name: &str| harness.get_by_label(name).rect();
        let taken = [
            label(WRITES).left()..named(WRITES_BACKGROUND).right(),
            label(FILL_LABEL).left()..named(FILL_ALL_FRAMES).right(),
            named(FILLED).left()..named(FILLED).right(),
            named(MIRROR_LEFT_RIGHT).left()..named(MIRROR_TOP_BOTTOM).right(),
        ];
        for (worked_out, taken) in [writes, fill, filled, mirror].into_iter().zip(taken) {
            let actual = taken.end - taken.start;
            assert!(
                (worked_out - actual).abs() < 0.01,
                "worked out {worked_out}, taken {actual}"
            );
        }
    }
}
