//! The options of the painting tools, on a line of their own above the canvas: the brush of the
//! pencil and the eraser, the thickness of Line, Rectangle and Ellipse or the shape, dither and
//! ramp of the gradient, what the tools write, how far Fill reaches, whether Rectangle and
//! Ellipse fill their inside, and the mirror axes of the drawing. All are always there: Fill and
//! Filled greyed while their tools are on neither mouse button (the Magic wand and the gradient,
//! which take the cells Fill would paint, light Fill too), and Brush while it has nothing to set
//! (no such tool, or the box, whose lines are one cell thick), so choosing a tool never moves
//! anything.

use asciitect_core::{BrushTip, Channel, MAX_SIZE, MIN_SIZE, SelectShape, Session, TipShape, Tool};
use eframe::egui::{
    self, Align, Align2, CursorIcon, Layout, Popup, PopupCloseBehavior, Response, Sense, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, WidgetType, vec2,
};
use std::borrow::Cow;

use crate::icons::{self, Icon};
use crate::shortcuts::{self, Action, Keyboard};
use crate::stepper::{self, StepperState};
use crate::{layout, theme, widgets};
use asciitect_text::{Phrase, ToolText};

mod gradient;

/// What the Brush group keeps between frames: its stepper, whether its menu was open, what it
/// showed, and the glyphs of the drawing's font the ramp of the gradient is drawn with.
#[derive(Default)]
pub struct BrushMenu {
    stepper: StepperState,
    open: bool,
    face: Face,
    sheet: crate::glyphs::GlyphSheet,
}

/// What the button of the Brush group showed: its menu belongs to it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Face {
    #[default]
    Tip,
    Thickness,
    Gradient,
}

/// What the Brush group is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushSubject {
    /// The tip of the pencil or of the eraser.
    Tip(Tool),
    /// The thickness of Line, Rectangle and Ellipse.
    Thickness,
    /// The box, whose lines are one cell thick: the group is greyed.
    Box,
    /// The shape, the dither and the ramp of the gradient.
    Gradient,
    /// No tool with a tip, a thickness or a ramp on either button: the group is greyed.
    Nothing,
}

/// What the Brush group is about, and so what the size keys and the wheel over it change: the
/// left tool when it is the pencil, the eraser, Line, Rectangle, Ellipse or Gradient, else the
/// right tool when it is one of them.
///
/// WHY: one place for the three, not a group for the gradient: the line has no room for
/// another group in the smallest window without a third row, which the canvas cannot spare.
pub fn brush_subject(session: &Session) -> BrushSubject {
    if session.tool == Tool::Gradient {
        return BrushSubject::Gradient;
    }
    let left_shape = session.shape_tool().filter(|tool| *tool == session.tool);
    match left_shape
        .or_else(|| session.tip_tool())
        .or_else(|| session.shape_tool())
    {
        Some(tool @ (Tool::Pencil | Tool::Eraser)) => BrushSubject::Tip(tool),
        Some(tool) if session.boxing(tool) => BrushSubject::Box,
        Some(_) => BrushSubject::Thickness,
        None if session.right_tool() == Tool::Gradient => BrushSubject::Gradient,
        None => BrushSubject::Nothing,
    }
}

impl BrushMenu {
    /// Whether the menu was open in the last frame: Escape then closes it and does nothing else.
    pub fn is_open(&self) -> bool {
        self.open
    }
}

/// Gap between two of the Writes toggles, in points.
const TOGGLE_GAP: f32 = 3.0;

/// The Brush group, the Writes toggles, the Fill choices, the Filled toggle and the Mirror
/// toggles. Each group keeps together: when two do not fit side by side the line breaks between
/// them, with no separator at the end of a line or at the start of the next, as in the strip
/// above (see `layout::group_breaks`).
pub fn show(ui: &mut Ui, session: &mut Session, brush: &mut BrushMenu) {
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
        let subject = brush_subject(session);
        let greyed = match subject {
            BrushSubject::Box => ToolText::TipBoxThickness,
            _ => ToolText::TipBrushGreyed,
        };
        let enabled = matches!(
            subject,
            BrushSubject::Tip(_) | BrushSubject::Thickness | BrushSubject::Gradient
        );
        ui.add_enabled_ui(enabled, |ui| {
            fixed_row(ui, vec2(brush_width(ui), toggle_height(ui)), |ui| {
                brush_block(ui, session, brush, subject)
            });
        })
        .response
        .on_disabled_hover_text(greyed.show());
        layout::begin_group(ui, writes_new_line);
        fixed_row(ui, vec2(writes_width(ui), toggle_height(ui)), |ui| {
            writes(ui, session)
        });
        layout::begin_group(ui, fill_new_line);
        let fills = session.tool == Tool::Fill || session.right_tool() == Tool::Fill;
        // The right-click tool is never Select: only the left one can be the wand.
        let wand = session.tool == Tool::Select && session.select_shape() == SelectShape::Wand;
        let gradients = [session.tool, session.right_tool()].contains(&Tool::Gradient);
        // Why Frames is greyed when Fill is on neither button: it is for Fill alone.
        let frames_greyed = if gradients {
            ToolText::TipFramesGradient
        } else {
            ToolText::TipFramesWand
        };
        ui.add_enabled_ui(fills || wand || gradients, |ui| {
            fixed_row(ui, vec2(fill_width(ui), ICON_TOGGLE), |ui| {
                fill_block(ui, session, fills, frames_greyed)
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

/// The most digits of a brush size: `MAX_SIZE` has two.
const BRUSH_DIGITS: usize = 2;

/// The room the shape icon takes on the Brush button, in points.
const BRUSH_ICON: f32 = 18.0;

/// The margin of the Brush button, and the gap between its icon and its number, in points.
const BRUSH_PAD: f32 = 3.0;

/// How wide the Brush group is, in points: its one button, the icon and room for the most
/// digits, so its width never follows the size.
fn brush_width(ui: &Ui) -> f32 {
    3.0 * BRUSH_PAD + BRUSH_ICON + text_width(ui, &"0".repeat(BRUSH_DIGITS))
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

/// The Brush group as `subject` has it: a tip, a thickness (`thickness_block`) or the gradient
/// (`gradient::block`); with nothing to set the group is greyed and shows the pencil's tip.
fn brush_block(ui: &mut Ui, session: &mut Session, menu: &mut BrushMenu, subject: BrushSubject) {
    match subject {
        BrushSubject::Tip(tool) => tip_block(ui, session, menu, tool),
        BrushSubject::Nothing => tip_block(ui, session, menu, Tool::Pencil),
        BrushSubject::Thickness | BrushSubject::Box => thickness_block(ui, session, menu),
        BrushSubject::Gradient => gradient::block(ui, session, menu),
    }
}

/// The menu of the Brush button: opened by a click, closed by a click outside, and closed when
/// the group is greyed or turns to another `face` (a tip, a thickness, the gradient), since it
/// edits what the group is about.
fn brush_popup<'a>(ui: &Ui, button: &'a Response, menu: &mut BrushMenu, face: Face) -> Popup<'a> {
    let popup = Popup::from_toggle_button_response(button)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    if !ui.is_enabled() || menu.face != face {
        Popup::close_id(ui.ctx(), popup.get_id());
    }
    menu.face = face;
    popup
}

/// Notes whether the menu is open once it was drawn.
fn brush_menu_drawn(menu: &mut BrushMenu, open: bool) {
    menu.open = open;
    if !menu.open {
        // A field that is not drawn cannot lose focus: what was typed in it goes with the menu.
        menu.stepper.forget_typing();
    }
}

/// The Brush button for Line, Rectangle and Ellipse: an icon of thickness and the thickness,
/// and the menu it opens, with the stepper alone (a thickness has no shape). The box draws one
/// cell thick: the group, greyed then, says 1. The wheel over the closed button changes it.
fn thickness_block(ui: &mut Ui, session: &mut Session, menu: &mut BrushMenu) {
    let range = u32::from(MIN_SIZE)..=u32::from(MAX_SIZE);
    let size = if ui.is_enabled() {
        session.thickness()
    } else {
        MIN_SIZE
    };
    let name = ToolText::Thickness { size }.show();
    let button = brush_button(
        ui,
        Icon::Thickness,
        size,
        &name,
        ToolText::WhatThicknessMenu,
    );
    let popup = brush_popup(ui, &button, menu, Face::Thickness);
    let wheel = button.hovered() && ui.is_enabled() && !popup.is_open();
    if let Some(asked) = stepper::wheel(ui, &mut menu.stepper, wheel, u32::from(size), &range) {
        session.set_thickness(asked as u8);
    }
    let shown = popup.show(|ui| {
        let names = stepper::Names {
            smaller: ToolText::ThicknessThinner.to_string(),
            larger: ToolText::ThicknessThicker.to_string(),
            field: ToolText::ThicknessField.to_string(),
            smallest: ToolText::ThicknessThinnest.to_string(),
            largest: ToolText::ThicknessThickest.to_string(),
            keys: brush_keys(ui),
        };
        ui.horizontal(|ui| {
            if let Some(asked) = stepper::show(
                ui,
                &mut menu.stepper,
                u32::from(session.thickness()),
                &range,
                BRUSH_DIGITS,
                &names,
            ) {
                session.set_thickness(asked as u8);
            }
        });
    });
    brush_menu_drawn(menu, shown.is_some());
}

/// The Brush button, which shows the shape and the size of the tip of `tool`, and the menu it
/// opens: the four shapes and the stepper of the size. The wheel over the closed button changes
/// the size.
fn tip_block(ui: &mut Ui, session: &mut Session, menu: &mut BrushMenu, tool: Tool) {
    let Some(tip) = session.tip(tool) else {
        return;
    };
    let range = u32::from(MIN_SIZE)..=u32::from(MAX_SIZE);
    let current = shape_look(tip.shape);
    let name = ToolText::BrushShape {
        name: current.1.show().into_owned(),
        size: tip.size,
    }
    .show();
    let button = brush_button(ui, current.0, tip.size, &name, ToolText::WhatBrushMenu);
    let popup = brush_popup(ui, &button, menu, Face::Tip);
    let wheel = button.hovered() && ui.is_enabled() && !popup.is_open();
    if let Some(asked) = stepper::wheel(ui, &mut menu.stepper, wheel, u32::from(tip.size), &range) {
        session.set_tip(tool, BrushTip::new(tip.shape, asked as u8));
    }
    let shown = popup.show(|ui| {
        for shape in TipShape::ALL {
            let (icon, label) = shape_look(shape);
            if shape_row(ui, icon, &label.show(), shape == tip.shape) {
                session.set_tip(tool, BrushTip::new(shape, tip.size));
            }
        }
        let names = stepper::Names {
            smaller: ToolText::BrushSmaller.to_string(),
            larger: ToolText::BrushLarger.to_string(),
            field: ToolText::BrushSizeField.to_string(),
            smallest: ToolText::BrushSmallest.to_string(),
            largest: ToolText::BrushLargest.to_string(),
            keys: brush_keys(ui),
        };
        let tip = session.tip(tool).unwrap_or(tip);
        ui.horizontal(|ui| {
            if let Some(asked) = stepper::show(
                ui,
                &mut menu.stepper,
                u32::from(tip.size),
                &range,
                BRUSH_DIGITS,
                &names,
            ) {
                session.set_tip(tool, BrushTip::new(tip.shape, asked as u8));
            }
        });
    });
    brush_menu_drawn(menu, shown.is_some());
}

/// The Brush button: the icon of the shape and the size, lit while its menu is open. `name`
/// is its accessible name and its tooltip.
fn brush_button(ui: &mut Ui, icon: Icon, size: u8, name: &str, what: ToolText) -> Response {
    let font = TextStyle::Body.resolve(ui.style());
    let button = vec2(brush_width(ui), toggle_height(ui));
    let tip = brush_tip(ui, name, what);
    menu_button(ui, button, name, &tip, |painter, rect, ink| {
        let slot = egui::Rect::from_min_size(
            rect.min + vec2(BRUSH_PAD, 0.0),
            vec2(BRUSH_ICON, rect.height()),
        );
        icons::paint(painter, slot, icon, ink);
        painter.text(
            egui::pos2(slot.right() + BRUSH_PAD, rect.center().y),
            Align2::LEFT_CENTER,
            size.to_string(),
            font,
            ink,
        );
    })
}

/// A button of exactly `size` that opens a menu, lit while the menu is open, its face drawn by
/// `face` in the ink of that state. `name` is its accessible name and `tip` its tooltip.
fn menu_button(
    ui: &mut Ui,
    size: Vec2,
    name: &str,
    tip: &str,
    face: impl FnOnce(&egui::Painter, egui::Rect, egui::Color32),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), name));
    if ui.is_rect_visible(rect) {
        let open = Popup::is_id_open(ui.ctx(), Popup::default_response_id(&response));
        let (fill, edge, ink) = if open {
            (theme::CARD2, theme::BLUE, theme::TEXT)
        } else {
            (theme::CARD, theme::LINE, theme::DIM)
        };
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, fill);
        painter.rect_stroke(rect, 3.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        face(painter, rect, ink);
    }
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
}

/// The keys of the smaller and the larger step of the brush, `[` and `]`.
fn brush_keys(ui: &Ui) -> [Option<String>; 2] {
    let keyboard = Keyboard::of(ui.ctx());
    [Action::SmallerBrush, Action::LargerBrush]
        .map(|action| keyboard.first_key(action).map(|key| keyboard.describe(key)))
}

/// The tooltip of the Brush button: its name, what its menu holds and the keys of the size.
fn brush_tip(ui: &Ui, name: &str, what: ToolText) -> String {
    let keys = Keyboard::of(ui.ctx()).pair(Action::SmallerBrush, Action::LargerBrush);
    shortcuts::tip(name, &what.show(), keys.as_deref())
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
    let size = vec2(
        ICON_TOGGLE + icons::MENU_GAP + widest + icons::MENU_PAD,
        ICON_TOGGLE,
    );
    icons::menu_row(ui, size, icon, name, None, current)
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
        &shortcuts::tip(
            &ToolText::MirrorLeftRight.show(),
            &ToolText::WhatMirrorLeftRight.show(),
            None,
        ),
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
        &shortcuts::tip(
            &ToolText::MirrorTopBottom.show(),
            &ToolText::WhatMirrorTopBottom.show(),
            None,
        ),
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
/// with the second, the other frames of the layer too. The wand and the gradient read the first
/// two only: with Fill on neither button (`fills` false), Frames stays greyed and says why
/// (`frames_greyed`).
fn fill_block(ui: &mut Ui, session: &mut Session, fills: bool, frames_greyed: ToolText) {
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
    let frames_on = everywhere && fills;
    let frames = ui.add_enabled(
        frames_on,
        egui::Checkbox::new(&mut fill.all_frames, ToolText::FillAllFramesShort.show()),
    );
    let all_frames = fill.all_frames;
    frames.widget_info(|| {
        WidgetInfo::selected(
            WidgetType::Checkbox,
            frames_on,
            all_frames,
            ToolText::FillAllFrames.show(),
        )
    });
    // Lit for the wand or the gradient alone: the group's own tooltip speaks when it is greyed
    // whole.
    if !fills && ui.is_enabled() {
        frames.on_disabled_hover_text(frames_greyed.show());
    }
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
                |ui, (session, brush, widths): &mut (Session, BrushMenu, [f32; 5])| {
                    *widths = [
                        brush_width(ui),
                        writes_width(ui),
                        fill_width(ui),
                        FILLED_WIDTH,
                        MIRROR_WIDTH,
                    ];
                    show(ui, session, brush);
                },
                (session, BrushMenu::default(), [0.0; 5]),
            );
        // The program's own look: sizes depend on it.
        theme::apply(&harness.ctx);
        harness.run();
        let [brush, writes, fill, filled, mirror] = harness.state().2;
        let label = |name: &str| harness.get_by_role_and_label(Role::Label, name).rect();
        let named = |name: &str| harness.get_by_label(name).rect();
        let taken = [
            {
                let button = named(
                    &ToolText::BrushShape {
                        name: ToolText::BrushRound.show().into_owned(),
                        size: 1,
                    }
                    .show(),
                );
                button.left()..button.right()
            },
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
