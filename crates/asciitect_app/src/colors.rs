//! The color column: the document palette, the brush preview, its two color wells and the
//! color picker.

use asciitect_core::{Channel, ColorId, Rgb, Session, Tool, Well};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Key, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextEdit, TextStyle, Ui, WidgetInfo, WidgetType, vec2,
};

use crate::bars::action_button;
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::Icon;
use crate::picker::{self, Hsv};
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

/// Gap between two of the Writes toggles, in points.
const TOGGLE_GAP: f32 = 3.0;

/// Name of the label above the Writes toggles.
pub const WRITES: &str = "Writes";

/// Short word on the Glyph toggle.
const WORD_GLYPH: &str = "Glyph";

/// Short word on the Color toggle.
const WORD_COLOR: &str = "Color";

/// Short word on the Background toggle: abbreviated to fit the narrow column.
const WORD_BACKGROUND: &str = "Backgr.";

/// Label above the Fill choices.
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

/// Name of the block that makes the brush background transparent.
pub const NO_BACKGROUND: &str = "No background";

/// Name of the square that shows what the brush paints.
pub const BRUSH_PREVIEW: &str = "Brush preview";

/// Name of the hex field under the color picker.
pub const HEX_FIELD: &str = "Hex";

/// Name of the block that adds the picker's color to the palette.
pub const ADD_COLOR: &str = "Add color";

/// Name of the button that keeps the swatch being edited.
pub const EDIT_DONE: &str = "Done";

/// Name of the button that gives the swatch being edited its color back.
pub const EDIT_CANCEL: &str = "Cancel";

/// Tells that a swatch is being edited, and what that does to the drawing.
pub const EDIT_BANNER: &str = "Editing swatch — every cell using it changes";

/// What the color column keeps from one frame to the next.
#[derive(Default)]
pub struct ColorPanel {
    /// The well a click on the palette paints.
    pub active: Well,
    /// The color of the picker. Hue, saturation and value rather than RGB, so the hue stays
    /// while the color passes through a grey or a black.
    pub hsv: Hsv,
    /// The text of the hex field.
    pub hex: String,
    /// The hex field holds something that is not a color.
    pub hex_error: bool,
    /// The color the picker last showed or chose; the picker only follows the session when the
    /// color it should show differs from this one.
    synced: Option<Rgb>,
    usage: Option<(ColorId, usize)>,
    /// The swatch being edited when the column was last drawn; a change to a swatch scrolls the
    /// edit area into view.
    edit_seen: Option<ColorId>,
}

/// The name of a palette swatch; tests find swatches by it.
pub fn swatch_name(id: ColorId) -> String {
    format!("Color {}", id.0)
}

/// Parses a color code: six hexadecimal digits, an initial `#` and spaces around allowed.
pub fn parse_hex(text: &str) -> Option<Rgb> {
    let text = text.trim();
    Rgb::from_hex(text.strip_prefix('#').unwrap_or(text))
}

/// The palette, the brush preview with the swap button, the two wells, then the picker. In a
/// window too short for all of it, the column scrolls.
pub fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut ColorPanel, sheet: &mut GlyphSheet) {
    egui::ScrollArea::vertical()
        .id_salt("color_column")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let editing_now = editor.session.palette_edit();
            let reveal = editing_now.is_some() && editing_now != panel.edit_seen;
            panel.edit_seen = editing_now;
            ui.weak("Colors");
            palette(ui, &mut editor.session, panel);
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
            writes(ui, &mut editor.session);
            if editor.session.tool == Tool::Fill || editor.session.right_tool() == Tool::Fill {
                fill_block(ui, &mut editor.session);
            }
            if editor.session.palette_edit().is_none() {
                let entry = editor.session.brush_entry(panel.active);
                if ui
                    .add_enabled(entry.is_some(), egui::Button::new("Edit shared swatch"))
                    .on_hover_text("Change this palette color everywhere it is used")
                    .clicked()
                    && let Some(id) = entry
                {
                    editor.session.begin_palette_edit(id);
                }
            }
            let edit_top = ui.cursor().min;
            editing(ui, &mut editor.session, panel);
            picker(ui, &mut editor.session, panel);
            if reveal {
                // The banner, its buttons and the hex field: exact color entry must not wait
                // for a scroll of the person's.
                let area = Rect::from_min_max(
                    edit_top,
                    egui::pos2(ui.min_rect().right(), ui.min_rect().bottom()),
                );
                ui.scroll_to_rect(area, None);
            }
        });
}

/// The palette as a table of touching blocks: click paints the active well, right-click the
/// background, double-click edits the swatch. The "+" block, last, adds the picker's color.
fn palette(ui: &mut Ui, session: &mut Session, panel: &ColorPanel) {
    let active = panel.active;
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
                                session.finish_palette_edit();
                                let id = session.add_color(panel.hsv.to_rgb());
                                session.set_brush_color(active, id);
                            }
                            continue;
                        };
                        let id = ColorId(index as u32);
                        let response = swatch(ui, rgb, id, glyph_entry, background_entry);
                        // Two quick clicks soon after another one count as three for egui.
                        if response.double_clicked() || response.triple_clicked() {
                            session.begin_palette_edit(id);
                        } else if response.clicked() {
                            session.finish_palette_edit();
                            session.set_brush_color(active, id);
                        } else if response.secondary_clicked() {
                            session.finish_palette_edit();
                            session.set_brush_color(Well::Background, id);
                        }
                    }
                });
            }
        });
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
        .on_hover_text(format!(
            "#{} · click: paint the active color · right-click: background · double-click: edit",
            rgb.to_hex()
        ))
}

/// The "+" block that adds the picker's color to the palette.
fn add_block(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ADD_COLOR));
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
        .on_hover_text(ADD_COLOR)
}

/// While a swatch is edited: what is going on, the buttons that end it, and Escape.
fn editing(ui: &mut Ui, session: &mut Session, panel: &mut ColorPanel) {
    let Some(id) = session.palette_edit() else {
        panel.usage = None;
        return;
    };
    if panel.usage.is_none_or(|(cached, _)| cached != id) {
        let count = session
            .doc()
            .cels()
            .iter()
            .flat_map(|grid| grid.cells())
            .filter(|cell| cell.bg == Some(id) || cell.ink.is_some_and(|ink| ink.fg == id))
            .count();
        panel.usage = Some((id, count));
    }
    ui.label(RichText::new(EDIT_BANNER).color(theme::AMBER));
    if let Some((_, count)) = panel.usage {
        ui.weak(format!("{count} cells use this swatch"));
    }
    ui.horizontal(|ui| {
        if ui.button(EDIT_DONE).clicked() {
            session.finish_palette_edit();
        }
        if ui.button(EDIT_CANCEL).clicked() {
            session.cancel_palette_edit();
        }
    });
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        session.cancel_palette_edit();
    }
}

/// The color picker and its hex field. They show the swatch being edited, else the color of
/// the active well; a color chosen in them goes to the swatch, else to the active well.
fn picker(ui: &mut Ui, session: &mut Session, panel: &mut ColorPanel) {
    let shown = match session.palette_edit() {
        Some(id) => session.doc().palette.get(id),
        None => session.brush_rgb(panel.active),
    };
    if let Some(rgb) = shown
        && shown != panel.synced
    {
        show_in_picker(panel, rgb);
    }
    if picker::show(ui, &mut panel.hsv) {
        let rgb = panel.hsv.to_rgb();
        // Moving the hue of a grey changes nothing the brush can show.
        if panel.synced != Some(rgb) {
            panel.hex = rgb.to_hex();
            panel.hex_error = false;
            choose(session, panel, rgb);
        }
    }
    ui.horizontal(|ui| {
        let label = ui.label(HEX_FIELD);
        let field = TextEdit::singleline(&mut panel.hex)
            .desired_width(ui.available_width())
            .text_color_opt(panel.hex_error.then_some(theme::RED));
        if ui.add(field).labelled_by(label.id).changed() {
            match parse_hex(&panel.hex) {
                Some(rgb) => {
                    panel.hsv = Hsv::of(rgb, panel.hsv.h);
                    panel.hex_error = false;
                    choose(session, panel, rgb);
                }
                None => panel.hex_error = true,
            }
        }
    });
}

/// Makes the picker and the hex field show `rgb`; a grey keeps the hue the picker had.
fn show_in_picker(panel: &mut ColorPanel, rgb: Rgb) {
    panel.hsv = Hsv::of(rgb, panel.hsv.h);
    panel.hex = rgb.to_hex();
    panel.hex_error = false;
    panel.synced = Some(rgb);
}

/// Applies a color chosen in the picker.
fn choose(session: &mut Session, panel: &mut ColorPanel, rgb: Rgb) {
    panel.synced = Some(rgb);
    if session.palette_edit().is_some() {
        session.preview_palette_edit(rgb);
    } else {
        session.set_free_color(panel.active, rgb);
    }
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

/// The label `Writes` and the three toggles under it: the channels the painting tools write.
fn writes(ui: &mut Ui, session: &mut Session) {
    ui.weak(WRITES);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = TOGGLE_GAP;
        let width = (ui.available_width() - 2.0 * TOGGLE_GAP) / 3.0;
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
            if toggle(ui, name, word, tip, on, width).clicked() {
                // Refused for the last channel on: nothing changes then.
                session.toggle_channel(channel);
            }
        }
    });
}

/// One Writes toggle: lit blue when its channel is on, grey when it is off.
fn toggle(ui: &mut Ui, name: &str, word: &str, tip: &str, on: bool, width: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), Sense::click());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hex_takes_six_digits_with_an_optional_hash() {
        for good in ["#ABCDEF", " abcdef ", "abcdef", " #abcdef"] {
            assert_eq!(
                parse_hex(good),
                Some(Rgb::new(0xab, 0xcd, 0xef)),
                "{good:?}"
            );
        }
        for bad in ["abc", "##abcdef", "12345g", "", "#", "# abcdef"] {
            assert_eq!(parse_hex(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn the_writes_labels_fit_their_toggles() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut width = 0.0;
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let font = TextStyle::Body.resolve(ui.style());
            for word in [WORD_GLYPH, WORD_COLOR, WORD_BACKGROUND] {
                let galley = ui
                    .painter()
                    .layout_no_wrap(word.into(), font.clone(), theme::TEXT);
                width = f32::max(width, galley.size().x);
            }
        });
        output.drop_without_applying_deltas();
        let toggle = (147.0 - 2.0 * TOGGLE_GAP) / 3.0;
        assert!(width + 2.0 * 2.0 <= toggle, "{width} in {toggle}");
    }
}
