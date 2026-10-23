//! The options of the painting tools, on a line of their own above the canvas: the brush of the
//! pencil and the eraser, what the tools write, how far Fill reaches, whether Rectangle and Ellipse fill their inside, and the mirror
//! axes of the drawing. All are always there, Fill and Filled greyed while their tools are on
//! neither mouse button, and Brush while neither is the Pencil or the Eraser, so choosing a tool
//! never moves anything.

use asciitect_core::{BrushTip, Channel, MAX_SIZE, MIN_SIZE, Session, TipShape, Tool};
use eframe::egui::{
    self, Align, Align2, CursorIcon, Layout, Popup, PopupCloseBehavior, Response, Sense, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, WidgetType, vec2,
};
use std::borrow::Cow;

use crate::icons::{self, Icon};
use crate::stepper::{self, StepperState};
use crate::{layout, theme, widgets};
use asciitect_text::{Phrase, ToolText};

/// Gap between two of the Writes toggles, in points.
const TOGGLE_GAP: f32 = 3.0;

/// The Brush group, the Writes toggles, the Fill choices, the Filled toggle and the Mirror toggles. Each group
/// keeps together: when two do not fit side by side the line breaks between them, with no
/// separator at the end of a line or at the start of the next, as in the strip above (see
/// `layout::group_breaks`).
pub fn show(ui: &mut Ui, session: &mut Session, brush: &mut StepperState) {
    ui.horizontal_wrapped(|ui| {
        let gap = ui.spacing().item_spacing.x;
        let [
            writes_new_line,
            fill_new_line,
            filled_new_line,
            mirror_new_line,
        ] = layout::group_breaks(
            ui.available_width(),
            gap,
            brush_width(ui),
            [writes_width(ui), fill_width(ui), FILLED_WIDTH, MIRROR_WIDTH],
        );
        ui.add_enabled_ui(session.tip_tool().is_some(), |ui| {
            fixed_row(ui, vec2(brush_width(ui), toggle_height(ui)), |ui| {
                brush_block(ui, session, brush)
            });
        })
        .response
        .on_disabled_hover_text(ToolText::TipBrushGreyed.show());
        layout::begin_group(ui, writes_new_line);
        fixed_row(ui, vec2(writes_width(ui), toggle_height(ui)), |ui| {
            writes(ui, session)
        });
        layout::begin_group(ui, fill_new_line);
        let fills = session.tool == Tool::Fill || session.right_tool() == Tool::Fill;
        ui.add_enabled_ui(fills, |ui| {
            fixed_row(ui, vec2(fill_width(ui), ICON_TOGGLE), |ui| {
                fill_block(ui, session)
            });
        })
        .response
        .on_disabled_hover_text(ToolText::TipFillGreyed.show());
        layout::begin_group(ui, filled_new_line);
        let shapes = [session.tool, session.right_tool()]
            .iter()
            .any(|tool| matches!(tool, Tool::Rect | Tool::Ellipse));
        ui.add_enabled_ui(shapes, |ui| {
            fixed_row(ui, vec2(FILLED_WIDTH, ICON_TOGGLE), |ui| {
                filled_block(ui, session)
            });
        });
        layout::begin_group(ui, mirror_new_line);
        fixed_row(ui, vec2(MIRROR_WIDTH, ICON_TOGGLE), |ui| {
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
const FILLED_WIDTH: f32 = ICON_TOGGLE;

/// How wide the Mirror group is, in points: its two icon toggles.
const MIRROR_WIDTH: f32 = 2.0 * ICON_TOGGLE + TOGGLE_GAP;

/// The side of an icon toggle, in points: a little less than the word toggles are tall, so the
/// line fits the smallest window.
const ICON_TOGGLE: f32 = 30.0;

/// The size of the shape button of the Brush group, in points: narrower than the other icon
/// toggles, so that the whole line takes one row at 1280 points.
const BRUSH_BUTTON: Vec2 = vec2(26.0, ICON_TOGGLE);

/// The most digits of a brush size: `MAX_SIZE` has two.
const BRUSH_DIGITS: usize = 2;

/// How wide the Brush group is, in points: the shape button and the stepper.
fn brush_width(ui: &Ui) -> f32 {
    BRUSH_BUTTON.x + TOGGLE_GAP + stepper::width(ui, BRUSH_DIGITS)
}

/// How high the Brush and Writes groups are, in points: as the Writes toggles, which are the
/// tallest widgets of the line, so that each group is centred on the same row.
fn toggle_height(ui: &Ui) -> f32 {
    widgets::button_size(ui, &writes_words()).y
}

/// How wide the Writes group is, in points: its label and its three toggles.
fn writes_width(ui: &Ui) -> f32 {
    let toggle = widgets::button_size(ui, &writes_words()).x;
    // The label is followed by the usual gap, and the toggles by the closer one.
    text_width(ui, &ToolText::Writes.show())
        + ui.spacing().item_spacing.x
        + 3.0 * toggle
        + 2.0 * TOGGLE_GAP
}

/// How wide the Fill group is, in points: its label, its two choices and its option.
fn fill_width(ui: &Ui) -> f32 {
    let gap = ui.spacing().item_spacing.x;
    text_width(ui, &ToolText::Fill.show())
        + gap
        + choice_width(ui, &ToolText::FillTouchingShort.show())
        + gap
        + choice_width(ui, &ToolText::FillEverywhereShort.show())
        + gap
        + choice_width(ui, &ToolText::FillAllFramesShort.show())
}

/// The short words on the Writes toggles: abbreviated so the line fits the smallest window.
fn writes_words() -> [Cow<'static, str>; 3] {
    [
        ToolText::Glyph.show(),
        ToolText::Color.show(),
        ToolText::BackgroundShort.show(),
    ]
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

/// The shape button and the size of a tip: the tip of the tool the group is about
/// (`Session::tip_tool`). With neither mouse button on the Pencil or the Eraser the group is
/// greyed and shows the pencil's tip. The button shows the shape and opens a menu of the four.
fn brush_block(ui: &mut Ui, session: &mut Session, state: &mut StepperState) {
    let tool = session.tip_tool().unwrap_or(Tool::Pencil);
    let Some(tip) = session.tip(tool) else {
        return;
    };
    ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
    let current = shape_look(tip.shape);
    let name = ToolText::BrushShape {
        name: current.1.show().into_owned(),
    }
    .show();
    let button = icon_toggle(ui, current.0, &name, &name, false, BRUSH_BUTTON);
    Popup::from_toggle_button_response(&button)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            for shape in TipShape::ALL {
                let (icon, label) = shape_look(shape);
                if shape_row(ui, icon, &label.show(), shape == tip.shape) {
                    session.set_tip(tool, BrushTip::new(shape, tip.size));
                    ui.close();
                }
            }
        });
    let names = stepper::Names {
        smaller: ToolText::BrushSmaller.to_string(),
        larger: ToolText::BrushLarger.to_string(),
        field: ToolText::BrushSizeField.to_string(),
        smallest: ToolText::BrushSmallest.to_string(),
        largest: ToolText::BrushLargest.to_string(),
    };
    let range = u32::from(MIN_SIZE)..=u32::from(MAX_SIZE);
    if let Some(asked) = stepper::show(ui, state, u32::from(tip.size), &range, BRUSH_DIGITS, &names)
    {
        session.set_tip(tool, BrushTip::new(tip.shape, asked as u8));
    }
}

/// The icon and the name of a tip shape.
fn shape_look(shape: TipShape) -> (Icon, ToolText) {
    match shape {
        TipShape::Round => (Icon::BrushRound, ToolText::BrushRound),
        TipShape::Square => (Icon::BrushSquare, ToolText::BrushSquare),
        TipShape::Horizontal => (Icon::BrushHorizontal, ToolText::BrushHorizontal),
        TipShape::Vertical => (Icon::BrushVertical, ToolText::BrushVertical),
    }
}

/// A row of the shape menu: the icon and the name of a shape, lit when it is the current one.
/// Returns whether it was clicked. The rows are as wide as the widest name, whatever the menu.
fn shape_row(ui: &mut Ui, icon: Icon, name: &str, current: bool) -> bool {
    let widest = TipShape::ALL
        .map(|shape| text_width(ui, &shape_look(shape).1.show()))
        .into_iter()
        .fold(0.0, f32::max);
    let size = vec2(ICON_TOGGLE + TOGGLE_GAP + widest + 12.0, ICON_TOGGLE);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, current, name));
    if ui.is_rect_visible(rect) {
        let lit = current || response.hovered();
        if lit {
            ui.painter().rect_filled(rect, 3.0, theme::CARD2);
        }
        let ink = if lit { theme::TEXT } else { theme::DIM };
        let icon_rect = egui::Rect::from_min_size(rect.min, Vec2::splat(ICON_TOGGLE));
        icons::paint(ui.painter(), icon_rect, icon, ink);
        ui.painter().text(
            egui::pos2(icon_rect.right() + TOGGLE_GAP, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            TextStyle::Body.resolve(ui.style()),
            ink,
        );
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// The label `Writes` and its three toggles: the channels the painting tools write.
fn writes(ui: &mut Ui, session: &mut Session) {
    ui.weak(ToolText::Writes.show());
    ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
    let size = widgets::button_size(ui, &writes_words());
    for (channel, name, word, tip) in [
        (
            Channel::Glyph,
            ToolText::WritesGlyph,
            ToolText::Glyph,
            ToolText::TipGlyph,
        ),
        (
            Channel::Color,
            ToolText::WritesColor,
            ToolText::Color,
            ToolText::TipColor,
        ),
        (
            Channel::Background,
            ToolText::WritesBackground,
            ToolText::BackgroundShort,
            ToolText::TipBackground,
        ),
    ] {
        let on = session.mask().has(channel);
        if toggle(ui, &name.show(), &word.show(), &tip.show(), on, size).clicked() {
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
    let size = Vec2::splat(ICON_TOGGLE);
    let response = icon_toggle(
        ui,
        Icon::Filled,
        &ToolText::Filled.show(),
        &ToolText::TipFilled.show(),
        session.filled,
        size,
    );
    if response.clicked() {
        session.filled = !session.filled;
    }
    response.on_disabled_hover_text(ToolText::TipFilledGreyed.show());
}

/// The two icon toggles of the mirror axes of the drawing, lit while they are on.
fn mirror_block(ui: &mut Ui, session: &mut Session) {
    ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
    let size = Vec2::splat(ICON_TOGGLE);
    let (cols, rows) = (session.doc().cols(), session.doc().rows());
    let mirror = session.mirror();
    let left_right = icon_toggle(
        ui,
        Icon::MirrorLeftRight,
        &ToolText::MirrorLeftRight.show(),
        &ToolText::MirrorLeftRight.show(),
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
        &ToolText::MirrorTopBottom.show(),
        &ToolText::MirrorTopBottom.show(),
        mirror.horizontal.is_some(),
        size,
    );
    if top_bottom.clicked() {
        session.set_mirror(mirror.with_horizontal(mirror.horizontal.is_none(), rows));
    }
}

/// One toggle shown by an icon, in the look of the word toggles; `name` is its accessible name
/// and `tip` its tooltip.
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
    ui.weak(ToolText::Fill.show());
    let fill = &mut session.fill;
    // The short words are shown; the accessible names keep the whole ones.
    let touching = ui.radio_value(
        &mut fill.everywhere,
        false,
        ToolText::FillTouchingShort.show(),
    );
    let everywhere_choice = ui.radio_value(
        &mut fill.everywhere,
        true,
        ToolText::FillEverywhereShort.show(),
    );
    let everywhere = fill.everywhere;
    touching.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::RadioButton,
            true,
            !everywhere,
            ToolText::FillTouching.show(),
        )
    });
    everywhere_choice.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::RadioButton,
            true,
            everywhere,
            ToolText::FillEverywhere.show(),
        )
    });
    let frames = ui.add_enabled(
        everywhere,
        egui::Checkbox::new(&mut fill.all_frames, ToolText::FillAllFramesShort.show()),
    );
    let all_frames = fill.all_frames;
    frames.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Checkbox,
            everywhere,
            all_frames,
            ToolText::FillAllFrames.show(),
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
                |ui, (session, brush, widths): &mut (Session, StepperState, [f32; 5])| {
                    *widths = [
                        brush_width(ui),
                        writes_width(ui),
                        fill_width(ui),
                        FILLED_WIDTH,
                        MIRROR_WIDTH,
                    ];
                    show(ui, session, brush);
                },
                (session, StepperState::default(), [0.0; 5]),
            );
        // The program's own look: sizes depend on it.
        theme::apply(&harness.ctx);
        harness.run();
        let [brush, writes, fill, filled, mirror] = harness.state().2;
        let label = |name: &str| harness.get_by_role_and_label(Role::Label, name).rect();
        let named = |name: &str| harness.get_by_label(name).rect();
        let taken = [
            named(
                &ToolText::BrushShape {
                    name: ToolText::BrushRound.show().into_owned(),
                }
                .show(),
            )
            .left()..named(&ToolText::BrushLarger.show()).right(),
            label(&ToolText::Writes.show()).left()
                ..named(&ToolText::WritesBackground.show()).right(),
            label(&ToolText::Fill.show()).left()..named(&ToolText::FillAllFrames.show()).right(),
            named(&ToolText::Filled.show()).left()..named(&ToolText::Filled.show()).right(),
            named(&ToolText::MirrorLeftRight.show()).left()
                ..named(&ToolText::MirrorTopBottom.show()).right(),
        ];
        for (worked_out, taken) in [brush, writes, fill, filled, mirror].into_iter().zip(taken) {
            let actual = taken.end - taken.start;
            assert!(
                (worked_out - actual).abs() < 0.01,
                "worked out {worked_out}, taken {actual}"
            );
        }
    }
}
