//! ROLE: The Brush group while it is about the gradient: its button, of the group's fixed
//! width, shows the shape of the gradient and opens its menu, with the two shapes, the dither
//! stepper, the field of the ramp's characters and Reset, and the ramp as the drawing's font
//! ranks it.
//! INVARIANTS: The button keeps the size of the Brush button whatever the settings, so nothing
//! moves; the menu grows downward only, under the ramp field. The ramp is drawn with the glyphs
//! of the drawing's font, never of a font being tried; a character that font lacks is struck
//! through in the interface's own font, and a tooltip names it.

use asciitect_core::density::{DEFAULT_RAMP, MAX_RAMP_CHARS, Ramp};
use asciitect_core::{Font, GradientShape, Session};
use eframe::egui::{
    self, Align2, Rect, Sense, Stroke, TextEdit, TextStyle, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use super::{
    BrushMenu, Face, ICON_TOGGLE, brush_menu_drawn, brush_popup, brush_width, menu_button,
    text_width, toggle_height,
};
use crate::glyphs::{self, GlyphSheet};
use crate::icons::{self, Icon};
use crate::shortcuts::Action;
use crate::stepper::{self, StepperState};
use crate::theme;
use asciitect_text::{Phrase, ToolText};

/// How wide the content of the menu is, in points, whatever it holds.
const MENU_WIDTH: f32 = 220.0;

/// The most digits of a dither strength: 100 has three.
const DITHER_DIGITS: usize = 3;

/// How tall a cell of the drawn ramp is at most, in points.
const RAMP_CELL: f32 = 18.0;

/// The gap between two cells of the drawn ramp, in points.
const RAMP_GAP: f32 = 2.0;

/// The icon and the name of a shape of gradient.
fn shape_look(shape: GradientShape) -> (Icon, ToolText) {
    match shape {
        GradientShape::Linear => (Icon::GradientLinear, ToolText::GradientLinear),
        GradientShape::Radial => (Icon::GradientRadial, ToolText::GradientRadial),
    }
}

/// The Gradient button and the menu it opens. A ramp of fewer than two characters of the
/// drawing's font draws nothing: the button's tooltip says so.
pub(super) fn block(ui: &mut Ui, session: &mut Session, menu: &mut BrushMenu) {
    let (icon, shape) = shape_look(session.gradient_shape());
    let name = ToolText::GradientNamed {
        shape: shape.show().into_owned(),
    }
    .show();
    let tip = crate::shortcuts::tip(&name, &ToolText::WhatGradientMenu.show(), None);
    let tip = if session.gradient_ramp().steps.len() < 2 {
        format!(
            "{tip}
{}",
            ToolText::GradientTooFew.show()
        )
    } else {
        tip
    };
    let size = vec2(brush_width(ui), toggle_height(ui));
    let button = menu_button(ui, size, &name, &tip, |painter, rect, ink| {
        icons::paint(painter, rect, icon, ink);
    });
    let popup = brush_popup(ui, &button, menu, Face::Gradient);
    let (stepper, sheet) = (&mut menu.stepper, &mut menu.sheet);
    let shown = popup.show(|ui| {
        ui.set_width(MENU_WIDTH);
        ui.strong(Action::Gradient.label());
        for shape in GradientShape::ALL {
            let (icon, label) = shape_look(shape);
            let row = vec2(MENU_WIDTH, ICON_TOGGLE);
            let current = shape == session.gradient_shape();
            if icons::menu_row(ui, row, icon, &label.show(), None, current) {
                session.set_gradient_shape(shape);
            }
        }
        dither_row(ui, session, stepper);
        ramp_row(ui, session);
        let ramp = session.gradient_ramp();
        paint_ramp(ui, sheet, session.drawing_font(), &ramp);
        if !ramp.missing.is_empty() {
            paint_missing(ui, &ramp.missing);
        }
    });
    brush_menu_drawn(menu, shown.is_some());
}

/// The label Dither and the stepper of its strength, from 0 to 100.
fn dither_row(ui: &mut Ui, session: &mut Session, stepper: &mut StepperState) {
    ui.horizontal(|ui| {
        ui.weak(ToolText::GradientDither.show());
        let names = stepper::Names {
            smaller: ToolText::DitherLess.to_string(),
            larger: ToolText::DitherMore.to_string(),
            field: ToolText::GradientDitherField.to_string(),
            smallest: ToolText::DitherNone.to_string(),
            largest: ToolText::DitherFull.to_string(),
            keys: [None, None],
        };
        let value = u32::from(session.gradient_dither());
        if let Some(asked) = stepper::show(ui, stepper, value, &(0..=100), DITHER_DIGITS, &names) {
            session.set_gradient_dither(asked as u8);
        }
    });
}

/// The label Ramp, the field of the characters of the ramp, and Reset, which brings back the
/// characters the gradient comes with.
fn ramp_row(ui: &mut Ui, session: &mut Session) {
    ui.horizontal(|ui| {
        let gap = ui.spacing().item_spacing.x;
        ui.weak(ToolText::GradientRamp.show());
        let reset = ToolText::GradientReset.show();
        let margin = vec2(2.0, 2.0);
        let field_width = MENU_WIDTH
            - text_width(ui, &ToolText::GradientRamp.show())
            - crate::widgets::button_size(ui, &[&reset]).x
            - 2.0 * gap
            - 2.0 * margin.x;
        let mut chars = session.gradient_chars().to_owned();
        let field = TextEdit::singleline(&mut chars)
            .desired_width(field_width)
            .margin(margin)
            .char_limit(MAX_RAMP_CHARS)
            .show(ui)
            .response
            .response;
        ui.ctx().accesskit_node_builder(field.id, |node| {
            node.set_label(ToolText::GradientRampField.to_string());
        });
        if field.changed() {
            session.set_gradient_chars(&chars);
        }
        let reset = ui
            .button(reset)
            .on_hover_text(ToolText::GradientResetTip.show());
        if reset.clicked() {
            session.set_gradient_chars(DEFAULT_RAMP);
        }
    });
}

/// The size of a cell of the drawn ramp, in the proportions of the cells of `font`: at most
/// `RAMP_CELL` points tall, and never wider than the menu.
fn ramp_cell(font: &Font) -> egui::Vec2 {
    let (w, h) = (font.cell_w() as f32, font.cell_h() as f32);
    let scale = (RAMP_CELL / h).min(MENU_WIDTH / w);
    vec2(w, h) * scale
}

/// The steps of `ramp`, from light to full, left to right and line by line, each a glyph of
/// `font` on a cell of its own, so that a space shows too.
fn paint_ramp(ui: &mut Ui, sheet: &mut GlyphSheet, font: &Font, ramp: &Ramp) {
    let cell = ramp_cell(font);
    let per_line = (((MENU_WIDTH + RAMP_GAP) / (cell.x + RAMP_GAP)).floor() as usize).max(1);
    let lines = ramp.steps.len().div_ceil(per_line).max(1);
    let height = lines as f32 * (cell.y + RAMP_GAP) - RAMP_GAP;
    let (rect, response) = ui.allocate_exact_size(vec2(MENU_WIDTH, height), Sense::hover());
    let chars: String = ramp.steps.iter().map(|step| step.ch).collect();
    response.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::Other,
            ui.is_enabled(),
            ToolText::GradientRampShown {
                chars: chars.clone(),
            }
            .show(),
        )
    });
    if !ui.is_rect_visible(rect) {
        return;
    }
    for (index, step) in ramp.steps.iter().enumerate() {
        let (col, line) = ((index % per_line) as f32, (index / per_line) as f32);
        let place = Rect::from_min_size(
            rect.min + vec2(col * (cell.x + RAMP_GAP), line * (cell.y + RAMP_GAP)),
            cell,
        );
        ui.painter().rect_filled(place, 1.0, theme::CARD2);
        glyphs::paint_glyph(ui, sheet, font, step.glyph, place, theme::TEXT);
    }
}

/// The characters of the ramp the drawing's font lacks, struck through, in a line of their
/// own under the ramp; a tooltip names them.
fn paint_missing(ui: &mut Ui, missing: &[char]) {
    let lacks = ToolText::FontLacks {
        chars: missing.to_vec(),
    }
    .show();
    let font = TextStyle::Body.resolve(ui.style());
    let height = ui.text_style_height(&TextStyle::Body);
    let (rect, response) = ui.allocate_exact_size(vec2(MENU_WIDTH, height), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, ui.is_enabled(), &lacks));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let mut x = rect.left() + 2.0;
        for ch in missing {
            let drawn = painter.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                ch.to_string(),
                font.clone(),
                theme::DIM,
            );
            let y = drawn.center().y;
            painter.line_segment(
                [pos2(drawn.left() - 1.0, y), pos2(drawn.right() + 1.0, y)],
                Stroke::new(1.5, theme::RED),
            );
            x = drawn.right() + 2.0 * RAMP_GAP;
            if x >= rect.right() {
                break;
            }
        }
    }
    response.on_hover_text(lacks);
}
