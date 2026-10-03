//! The color column: the brush preview, its two color wells and the document palette.

use asciitect_core::{ColorId, Rgb, Session, Well};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Rect, Response, Sense, Stroke, StrokeKind, TextStyle, Ui,
    WidgetInfo, WidgetType, vec2,
};

use crate::bars::action_button;
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::Icon;
use crate::shortcuts::Action;
use crate::theme;

/// Side of a palette block, in points.
const BLOCK: f32 = 18.0;

/// Blocks per row of the palette.
const COLUMNS: usize = 8;

/// The palette scrolls beyond this many rows.
const MAX_ROWS: f32 = 12.0;

/// Side of the brush preview, in points.
const PREVIEW: f32 = 48.0;

/// Height of a well row, in points.
const ROW: f32 = 24.0;

/// Name of the row that makes the glyph color the one the palette changes.
pub const WELL_GLYPH: &str = "Glyph color";

/// Name of the row that makes the background color the one the palette changes.
pub const WELL_BACKGROUND: &str = "Background color";

/// Name of the block that makes the brush background transparent.
pub const NO_BACKGROUND: &str = "No background";

/// Name of the square that shows what the brush paints.
pub const BRUSH_PREVIEW: &str = "Brush preview";

/// A request for the color dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum ColorRequest {
    Edit(ColorId),
    Add,
}

/// What the color column keeps from one frame to the next.
#[derive(Default)]
pub struct ColorPanel {
    /// The well a click on the palette paints.
    pub active: Well,
}

/// The name of a palette swatch; tests find swatches by it.
pub fn swatch_name(id: ColorId) -> String {
    format!("Color {}", id.0)
}

/// The palette, the brush preview with the swap button, then the two wells. Returns a request
/// for the color dialog.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut ColorPanel,
    sheet: &mut GlyphSheet,
) -> Option<ColorRequest> {
    ui.weak("Colors");
    let request = palette(ui, &mut editor.session, panel.active);
    ui.horizontal(|ui| {
        brush_preview(ui, editor, sheet);
        if action_button(ui, Icon::Swap, Action::SwapColors, false, true) {
            editor.session.swap_brush_colors();
        }
    });
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        let session = &mut editor.session;
        let full = ui.available_width();
        well_row(ui, session, panel, Well::Glyph, full);
        ui.horizontal(|ui| {
            let width = full - BLOCK - ui.spacing().item_spacing.x;
            well_row(ui, session, panel, Well::Background, width);
            if no_background_block(ui).clicked() {
                session.clear_background();
            }
        });
    });
    request
}

/// The palette as a table of touching blocks: click paints the active well, right-click the
/// background, double-click asks to edit. The "+" block, last, asks to add a color.
fn palette(ui: &mut Ui, session: &mut Session, active: Well) -> Option<ColorRequest> {
    let mut request = None;
    let colors = session.doc().palette.colors().to_vec();
    let glyph_entry = session.brush_entry(Well::Glyph);
    let background_entry = session.brush_entry(Well::Background);
    let blocks = colors.len() + 1;
    egui::ScrollArea::vertical()
        .id_salt("palette")
        .max_height(MAX_ROWS * BLOCK)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            for first in (0..blocks).step_by(COLUMNS) {
                ui.horizontal(|ui| {
                    for index in first..(first + COLUMNS).min(blocks) {
                        let Some(&rgb) = colors.get(index) else {
                            if add_block(ui).clicked() {
                                request = Some(ColorRequest::Add);
                            }
                            continue;
                        };
                        let id = ColorId(index as u32);
                        let response = swatch(ui, rgb, id, glyph_entry, background_entry);
                        // Two quick clicks soon after another one count as three for egui.
                        if response.double_clicked() || response.triple_clicked() {
                            request = Some(ColorRequest::Edit(id));
                        } else if response.clicked() {
                            session.set_brush_color(active, id);
                        } else if response.secondary_clicked() {
                            session.set_brush_color(Well::Background, id);
                        }
                    }
                });
            }
        });
    request
}

/// One palette block. The color of the glyph gets a blue inner outline, the background
/// a light one; a color the palette lacks gets neither.
fn swatch(
    ui: &mut Ui,
    rgb: Rgb,
    id: ColorId,
    glyph_entry: Option<ColorId>,
    background_entry: Option<ColorId>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    let name = swatch_name(id);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, to_color(rgb));
        if background_entry == Some(id) {
            painter.rect_stroke(rect, 0.0, Stroke::new(2.0, theme::TEXT), StrokeKind::Inside);
        }
        if glyph_entry == Some(id) {
            let inner = if background_entry == Some(id) {
                rect.shrink(2.0)
            } else {
                rect
            };
            painter.rect_stroke(
                inner,
                0.0,
                Stroke::new(2.0, theme::BLUE),
                StrokeKind::Inside,
            );
        }
    }
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_ui(|ui| {
            ui.label(format!(
                "#{} · click: paint the active color · right-click: background · double-click: edit",
                rgb.to_hex()
            ));
        })
}

/// The "+" block that asks for a new color.
fn add_block(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "+"));
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        ui.painter().rect_filled(rect, 0.0, fill);
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "+",
            TextStyle::Body.resolve(ui.style()),
            theme::TEXT,
        );
    }
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Add color")
}

/// What the brush paints: the glyph in its color on its background.
fn brush_preview(ui: &mut Ui, editor: &Editor, sheet: &mut GlyphSheet) {
    let (rect, response) = ui.allocate_exact_size(vec2(PREVIEW, PREVIEW), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, BRUSH_PREVIEW));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let session = &editor.session;
    let painter = ui.painter();
    match session.brush_rgb(Well::Background) {
        Some(rgb) => {
            painter.rect_filled(rect, 0.0, to_color(rgb));
        }
        None => checkerboard(painter, rect),
    }
    if let Some(id) = session.brush.glyph {
        let tint = session.brush_rgb(Well::Glyph).map_or(theme::TEXT, to_color);
        glyphs::paint_glyph(ui, sheet, &session.doc().font, id, rect.shrink(4.0), tint);
    }
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, theme::LINE),
        StrokeKind::Outside,
    );
}

/// A 2 x 2 checkerboard: what a transparent background looks like.
fn checkerboard(painter: &egui::Painter, rect: Rect) {
    let half = rect.size() / 2.0;
    for (column, row, color) in [
        (0.0, 0.0, theme::CARD),
        (1.0, 0.0, theme::CARD2),
        (0.0, 1.0, theme::CARD2),
        (1.0, 1.0, theme::CARD),
    ] {
        let cell = Rect::from_min_size(rect.min + vec2(column * half.x, row * half.y), half);
        painter.rect_filled(cell, 0.0, color);
    }
}

/// A clickable row naming a well, with a square of its color. The active one is outlined.
fn well_row(ui: &mut Ui, session: &Session, panel: &mut ColorPanel, well: Well, width: f32) {
    let (name, word) = match well {
        Well::Glyph => (WELL_GLYPH, "Glyph"),
        Well::Background => (WELL_BACKGROUND, "Background"),
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if response.hovered() {
            painter.rect_filled(rect, 3.0, theme::CARD2);
        }
        let square = Rect::from_min_size(
            rect.left_center() + vec2(3.0, -BLOCK / 2.0),
            vec2(BLOCK, BLOCK),
        );
        match session.brush_rgb(well) {
            Some(rgb) => {
                painter.rect_filled(square, 0.0, to_color(rgb));
            }
            None => crossed(painter, square),
        }
        painter.rect_stroke(
            square,
            0.0,
            Stroke::new(1.0, theme::LINE),
            StrokeKind::Outside,
        );
        painter.text(
            square.right_center() + vec2(8.0, 0.0),
            Align2::LEFT_CENTER,
            word,
            TextStyle::Body.resolve(ui.style()),
            theme::TEXT,
        );
        if panel.active == well {
            painter.rect_stroke(rect, 3.0, Stroke::new(1.0, theme::BLUE), StrokeKind::Inside);
        }
    }
    if response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(format!("{name}: the palette paints it"))
        .clicked()
    {
        panel.active = well;
    }
}

/// The block that makes the brush background transparent.
fn no_background_block(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, NO_BACKGROUND));
    if ui.is_rect_visible(rect) {
        crossed(ui.painter(), rect);
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, theme::LINE),
            StrokeKind::Outside,
        );
    }
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text("Transparent background")
}

/// A crossed square: no color.
fn crossed(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, theme::CARD);
    painter.line_segment(
        [rect.left_bottom(), rect.right_top()],
        Stroke::new(1.5, theme::DIM),
    );
}

fn to_color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}
