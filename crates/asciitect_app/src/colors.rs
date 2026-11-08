//! The color column: the document palette, the brush block (its glyph button and its two color
//! squares) and the color picker.

use asciitect_core::{CellGeometry, ColorId, Rgb, Session, Well};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, Key, Rect, Response, Sense, Stroke, StrokeKind, TextEdit,
    TextStyle, Ui, WidgetInfo, WidgetType, vec2,
};

use crate::bars::action_button_sized;
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::{self, Icon};
use crate::picker::{self, Hsv};
use crate::screen_pick::{Outcome, ScreenPick, color_code};
use crate::shortcuts::{self, Action};
use crate::theme;
use crate::widgets;
use asciitect_text::{CommonText, Phrase, ToolText};

/// Side of a palette block, in points.
const BLOCK: f32 = 18.0;

/// Blocks per row of the palette.
const COLUMNS: usize = 8;

/// Rows of the default palette with its "+" block. The palette keeps their height whatever its
/// length, and scrolls beyond: a new color never moves what lies below it.
const PALETTE_ROWS: usize = 9;

/// Vertical gap between the parts of the column, in points.
const COLUMN_GAP: f32 = 8.0;

/// Side of the brush glyph button, in points.
const GLYPH_BUTTON: f32 = 64.0;

/// Side of each of the two color squares, in points.
const SQUARE: f32 = 26.0;

/// How far the back square lies right of and below the front one, in points. More than the
/// square's half, so the back square keeps a clickable part around its center.
const SQUARE_SHIFT: f32 = 16.0;

/// Side of the swap and reset buttons, in points.
const SMALL_BUTTON: f32 = 26.0;

/// Gap between the parts of the brush block, in points.
const BLOCK_GAP: f32 = 4.0;

/// Side of the screen eyedropper button beside the hex field, in points.
const EYEDROPPER_BUTTON: f32 = 22.0;

/// What the color column keeps from one frame to the next.
#[derive(Default)]
pub struct ColorPanel {
    /// The well a click on the palette paints.
    pub active: Well,
    /// Raised by a click on the brush glyph button: the glyph window is asked for. Whatever
    /// shows that window takes the signal (reads it, then clears it); until it does, this
    /// stays set and changes nothing on screen.
    pub open_glyph_window: bool,
    /// Where the brush glyph button was last drawn: the character window opens beside it.
    pub glyph_button: Option<Rect>,
    /// Where the brush block (glyph button, colors, buttons) was last drawn: the glyph bubble
    /// sits above it.
    pub brush_rect: Option<Rect>,
    /// The character window is open; its button is outlined while it is. Set by the window.
    pub glyph_window_open: bool,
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
    /// The palette swatch under the pointer when the column was last drawn.
    hovered: Option<ColorId>,
    /// The color last chosen: a swatch clicked, a color of the picker or of the hex field, or a
    /// color picked on the screen. The keys that send a color to a well send this one when no
    /// swatch is under the pointer.
    last: Option<Chosen>,
    /// The screen eyedropper, started by the button beside the hex field or by its key.
    pub screen: ScreenPick,
}

/// A color chosen in the column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chosen {
    Swatch(ColorId),
    Free(Rgb),
}

impl ColorPanel {
    /// Paints `well` with the swatch under the pointer, else with the color last chosen, else
    /// with the color of the active well.
    pub fn send_to(&mut self, session: &mut Session, well: Well) {
        let chosen = self.hovered.map(Chosen::Swatch).or(self.last).or_else(|| {
            match session.brush_entry(self.active) {
                Some(id) => Some(Chosen::Swatch(id)),
                None => session.brush_rgb(self.active).map(Chosen::Free),
            }
        });
        let Some(chosen) = chosen else {
            return;
        };
        session.finish_palette_edit();
        match chosen {
            Chosen::Swatch(id) => {
                session.set_brush_color(well, id);
            }
            Chosen::Free(rgb) => session.set_free_color(well, rgb),
        }
        self.last = Some(chosen);
    }
}

impl ColorPanel {
    /// Asks for the glyph window to be open: a window already open stays open, where a click on
    /// the brush glyph button closes it.
    pub fn open_glyph_window(&mut self) {
        if !self.glyph_window_open {
            self.open_glyph_window = true;
        }
    }
}

/// The name of a palette swatch; tests find swatches by it.
pub fn swatch_name(id: ColorId) -> String {
    ToolText::SwatchName { id: id.0 }.to_string()
}

/// Parses a color code: six hexadecimal digits, an initial `#` and spaces around allowed.
pub fn parse_hex(text: &str) -> Option<Rgb> {
    let text = text.trim();
    Rgb::from_hex(text.strip_prefix('#').unwrap_or(text))
}

/// The palette, the brush block (its glyph button, its two color squares, the swap and reset
/// buttons and the reading of both colors), the button that edits a shared swatch, then the
/// picker; what the painting tools write is above the canvas (`tool_options`). The column holds
/// whole in the usual window; in a shorter one it scrolls, its bar in the lane the panel leaves
/// it on the right (`layout::COLORS_WIDTH`).
pub fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut ColorPanel, sheet: &mut GlyphSheet) {
    let column = egui::ScrollArea::vertical()
        .id_salt("color_column")
        .auto_shrink([false, false]);
    theme::scroll_in_lane(ui, column, |ui| {
        // A little tighter than the theme, so the column holds whole in the usual window.
        ui.spacing_mut().item_spacing.y = COLUMN_GAP;
        let editing_now = editor.session.palette_edit();
        let reveal = editing_now.is_some() && editing_now != panel.edit_seen;
        panel.edit_seen = editing_now;
        panel.hovered = None;
        palette(ui, &mut editor.session, panel);
        brush_block(ui, editor, panel, sheet);
        let edit_top = ui.cursor().min;
        edit_row(ui, &mut editor.session, panel);
        picker(ui, &mut editor.session, panel);
        if reveal {
            // The buttons that end the edit and the hex field: exact color entry must not wait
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
fn palette(ui: &mut Ui, session: &mut Session, panel: &mut ColorPanel) {
    let active = panel.active;
    let colors = session.doc().palette.colors().to_vec();
    let glyph_entry = session.brush_entry(Well::Glyph);
    let background_entry = session.brush_entry(Well::Background);
    let blocks = colors.len() + 1;
    let height = PALETTE_ROWS as f32 * BLOCK;
    let area = egui::ScrollArea::vertical()
        .id_salt("palette")
        .min_scrolled_height(height)
        .max_height(height)
        .auto_shrink([false, false]);
    theme::scroll_in_lane(ui, area, |ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for first in (0..blocks).step_by(COLUMNS) {
            ui.horizontal(|ui| {
                for index in first..(first + COLUMNS).min(blocks) {
                    let Some(&rgb) = colors.get(index) else {
                        if add_block(ui).clicked() {
                            session.finish_palette_edit();
                            let id = session.add_color(panel.hsv.to_rgb());
                            session.set_brush_color(active, id);
                            panel.last = Some(Chosen::Swatch(id));
                        }
                        continue;
                    };
                    let id = ColorId(index as u32);
                    let response = swatch(ui, rgb, id, glyph_entry, background_entry);
                    if response.hovered() {
                        panel.hovered = Some(id);
                    }
                    // Two quick clicks soon after another one count as three for egui.
                    if response.double_clicked() || response.triple_clicked() {
                        session.begin_palette_edit(id);
                    } else if response.clicked() {
                        session.finish_palette_edit();
                        session.set_brush_color(active, id);
                        panel.last = Some(Chosen::Swatch(id));
                    } else if response.secondary_clicked() {
                        session.finish_palette_edit();
                        session.set_brush_color(Well::Background, id);
                        panel.last = Some(Chosen::Swatch(id));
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
        .on_hover_text(ToolText::SwatchTip { hex: rgb.to_hex() }.show())
}

/// The "+" block that adds the picker's color to the palette.
fn add_block(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ToolText::AddColor.show()));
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
        .on_hover_text(shortcuts::tip(
            &ToolText::AddColor.show(),
            &ToolText::WhatAddColor.show(),
            None,
        ))
}

/// The button that starts editing the swatch of the active well. While a swatch is edited, the
/// buttons that end it take its row, so the picker below stays where it is; the status bar
/// tells what the edit does (`edit_status`). Escape cancels it.
fn edit_row(ui: &mut Ui, session: &mut Session, panel: &ColorPanel) {
    // One height for the button that starts the edit and for the icons that end it: the picker
    // under them stays where it is.
    let height = (ui.text_style_height(&egui::TextStyle::Button)
        + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(icons::BUTTON);
    widgets::fixed_row(ui, vec2(ui.available_width(), height), |ui| {
        if session.palette_edit().is_some() {
            let enter = Some(shortcuts::key_name(Key::Enter));
            let esc = Some(shortcuts::key_name(Key::Escape));
            let done = ToolText::EditDone.show();
            let tip = shortcuts::tip(&done, &ToolText::WhatEditDone.show(), enter.as_deref());
            if icons::button(ui, Icon::Apply, &done, &tip, false, true).clicked() {
                session.finish_palette_edit();
            }
            let cancel = CommonText::Cancel.show();
            let tip = shortcuts::tip(&cancel, &ToolText::WhatEditCancel.show(), esc.as_deref());
            if icons::button(ui, Icon::Cancel, &cancel, &tip, false, true).clicked() {
                session.cancel_palette_edit();
            }
            return;
        }
        let entry = session.brush_entry(panel.active);
        let name = ToolText::EditSwatch.show();
        let tip = shortcuts::tip(&name, &ToolText::WhatEditSwatch.show(), None);
        if icons::labeled(ui, Icon::Pencil, &name, &tip, entry.is_some()).clicked()
            && let Some(id) = entry
        {
            session.begin_palette_edit(id);
        }
    });
    // Enter in the hex field of the picker is the field's.
    if session.palette_edit().is_some() && crate::widgets::enter_answers(ui) {
        session.finish_palette_edit();
    }
    if session.palette_edit().is_some() && ui.input(|i| i.key_pressed(Key::Escape)) {
        session.cancel_palette_edit();
    }
}

/// What the status bar tells while a swatch is edited: what the edit does, and to how many
/// cells. The cells are counted once per swatch edited.
pub fn edit_status(panel: &mut ColorPanel, session: &Session) -> Option<String> {
    let Some(id) = session.palette_edit() else {
        panel.usage = None;
        return None;
    };
    let count = match panel.usage {
        Some((cached, count)) if cached == id => count,
        _ => {
            let count = session
                .doc()
                .cels()
                .iter()
                .flat_map(|grid| grid.cells())
                .filter(|cell| cell.bg == Some(id) || cell.ink.is_some_and(|ink| ink.fg == id))
                .count();
            panel.usage = Some((id, count));
            count
        }
    };
    Some(ToolText::EditBannerUsage { count }.to_string())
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
        let label = ui.label(ToolText::HexField.show());
        let eyedropper = (panel.screen.available)();
        let room = if eyedropper {
            EYEDROPPER_BUTTON + ui.spacing().item_spacing.x
        } else {
            0.0
        };
        let field = TextEdit::singleline(&mut panel.hex)
            .desired_width(ui.available_width() - room)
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
        if eyedropper {
            let open = panel.screen.is_open();
            if action_button_sized(
                ui,
                Icon::Picker,
                EYEDROPPER_BUTTON,
                Action::ScreenPicker,
                open,
                !open,
            ) {
                panel.screen.request();
            }
        }
    });
}

/// Starts the screen eyedropper asked for, and takes its color once picked: into the well its
/// key named, else where a color of the picker goes (the active well, or the swatch being
/// edited). The code of the color goes to the clipboard, as Shotoshot does.
pub fn screen_pick(ctx: &egui::Context, session: &mut Session, panel: &mut ColorPanel) {
    let Some(Outcome::Picked { rgb, well }) = panel.screen.poll(ctx) else {
        if panel.screen.is_open() {
            // The eyedropper asks for a frame when it ends; this is a fallback, should that
            // request come while no frame can follow it.
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        return;
    };
    match well {
        Some(well) => {
            session.finish_palette_edit();
            session.set_free_color(well, rgb);
        }
        None => {
            show_in_picker(panel, rgb);
            choose(session, panel, rgb);
        }
    }
    panel.last = Some(Chosen::Free(rgb));
    ctx.copy_text(color_code(rgb));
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
    panel.last = Some(Chosen::Free(rgb));
    if session.palette_edit().is_some() {
        session.preview_palette_edit(rgb);
    } else {
        session.set_free_color(panel.active, rgb);
    }
}

/// The brush block: the glyph button, the two color squares with the block that clears the
/// background under them, the swap and reset buttons, then the reading of both colors.
fn brush_block(ui: &mut Ui, editor: &mut Editor, panel: &mut ColorPanel, sheet: &mut GlyphSheet) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(BLOCK_GAP, BLOCK_GAP);
        let block = ui.horizontal(|ui| {
            glyph_button(ui, editor, panel, sheet);
            ui.vertical(|ui| {
                color_squares(ui, &editor.session, panel);
                if no_background_block(ui).clicked() {
                    editor.session.clear_background();
                }
            });
            ui.vertical(|ui| {
                if action_button_sized(
                    ui,
                    Icon::Swap,
                    SMALL_BUTTON,
                    Action::SwapColors,
                    false,
                    true,
                ) {
                    editor.session.swap_brush_colors();
                }
                if action_button_sized(
                    ui,
                    Icon::Reset,
                    SMALL_BUTTON,
                    Action::ResetColors,
                    false,
                    true,
                ) {
                    editor.session.reset_brush_colors();
                }
            });
        });
        panel.brush_rect = Some(block.response.rect);
    });
}

/// What the brush paints: one cell as the image will hold it, in its exact proportions, the glyph
/// in its color on its background (a checkerboard when it has none). A click raises `ColorPanel::open_glyph_window`.
fn glyph_button(ui: &mut Ui, editor: &Editor, panel: &mut ColorPanel, sheet: &mut GlyphSheet) {
    let (rect, response) = ui.allocate_exact_size(vec2(GLYPH_BUTTON, GLYPH_BUTTON), Sense::click());
    response
        .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ToolText::BrushGlyph.show()));
    panel.glyph_button = Some(rect);
    if ui.is_rect_visible(rect) {
        let session = &editor.session;
        let doc = session.doc();
        let geometry = CellGeometry::of(&doc.font, doc.cell_shape());
        let (cell, glyph) = brush_cell(geometry, rect.shrink(4.0), ui.ctx().pixels_per_point());
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, theme::CARD);
        match session.brush_rgb(Well::Background) {
            Some(rgb) => {
                painter.rect_filled(cell, 0.0, to_color(rgb));
            }
            None => checkerboard(painter, cell),
        }
        if let Some(id) = session.brush.glyph {
            let tint = session.brush_rgb(Well::Glyph).map_or(theme::TEXT, to_color);
            glyphs::paint_glyph(ui, sheet, &doc.font, id, glyph, tint);
        }
        let outline = if response.hovered() || panel.glyph_window_open {
            theme::BLUE
        } else {
            theme::LINE
        };
        ui.painter()
            .rect_stroke(rect, 0.0, Stroke::new(1.0, outline), StrokeKind::Outside);
    }
    if response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(shortcuts::tip(
            &ToolText::BrushGlyph.show(),
            &ToolText::WhatBrushGlyph.show(),
            None,
        ))
        .clicked()
    {
        panel.open_glyph_window = true;
    }
}

/// Where the brush preview puts one cell of the drawing in `within`, and its glyph in that cell:
/// the cell keeps the proportions it has in the image (padding of a square cell included), drawn
/// at whole screen pixels per image pixel when there is room, centered.
fn brush_cell(geometry: CellGeometry, within: Rect, pixels_per_point: f32) -> (Rect, Rect) {
    let pixels = vec2(geometry.cell_w as f32, geometry.cell_h as f32);
    let point = glyphs::screen_scale(pixels, within.size(), pixels_per_point) / pixels_per_point;
    let cell = Rect::from_center_size(within.center(), pixels * point);
    let glyph = Rect::from_min_size(
        cell.min + vec2(geometry.glyph_x as f32, geometry.glyph_y as f32) * point,
        vec2(geometry.glyph_w as f32, geometry.glyph_h as f32) * point,
    );
    (cell, glyph)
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

/// The two color squares, one over the other: the glyph color in front (up and left), the
/// background color behind (down and right, crossed when transparent). A click makes a square
/// the active well; the back one stays clickable where the front one does not cover it.
fn color_squares(ui: &mut Ui, session: &Session, panel: &mut ColorPanel) {
    let side = SQUARE + SQUARE_SHIFT;
    let (area, _) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    let front = Rect::from_min_size(area.min, vec2(SQUARE, SQUARE));
    let back = front.translate(vec2(SQUARE_SHIFT, SQUARE_SHIFT));
    // The back square is added first: where they overlap, the front one gets the click.
    let back_response = square_response(ui, back, Well::Background);
    let front_response = square_response(ui, front, Well::Glyph);
    if ui.is_rect_visible(area) {
        let painter = ui.painter();
        for (rect, well) in [(back, Well::Background), (front, Well::Glyph)] {
            match session.brush_rgb(well) {
                Some(rgb) => {
                    painter.rect_filled(rect, 0.0, to_color(rgb));
                }
                None => crossed(painter, rect),
            }
            if panel.active != well {
                painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
            }
        }
        // The active square is outlined last: the front one never hides the outline of the back.
        let active = match panel.active {
            Well::Glyph => front,
            Well::Background => back,
        };
        painter.rect_stroke(
            active,
            0.0,
            Stroke::new(2.0, theme::BLUE),
            StrokeKind::Inside,
        );
    }
    for (response, well) in [
        (back_response, Well::Background),
        (front_response, Well::Glyph),
    ] {
        let tip = ToolText::WellTip {
            name: well_name(well),
        };
        if response
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tip.show())
            .clicked()
        {
            panel.active = well;
        }
    }
}

/// What the squares call a well.
fn well_name(well: Well) -> String {
    match well {
        Well::Glyph => ToolText::WellGlyph.to_string(),
        Well::Background => ToolText::WellBackground.to_string(),
    }
}

/// The clickable area of one color square, named for tests and screen readers.
fn square_response(ui: &mut Ui, rect: Rect, well: Well) -> Response {
    let id = ui.id().with(("brush_square", well as u8)); // text-ok: an id salt
    let response = ui.interact(rect, id, Sense::click());
    let name = well_name(well);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
    response
}

/// The block that makes the brush background transparent.
fn no_background_block(ui: &mut Ui) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(BLOCK, BLOCK), Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(WidgetType::Button, true, ToolText::NoBackground.show())
    });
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
        .on_hover_text(shortcuts::tip(
            &ToolText::NoBackground.show(),
            &ToolText::WhatNoBackground.show(),
            None,
        ))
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
    fn the_palette_keeps_the_rows_of_the_default_palette() {
        let blocks = asciitect_core::Palette::resurrect_64().len() + 1;
        assert_eq!(PALETTE_ROWS, blocks.div_ceil(COLUMNS));
    }

    #[test]
    fn the_brush_preview_keeps_the_proportions_of_a_cell_of_the_image() {
        use asciitect_core::CellShape;
        let within = Rect::from_min_size(egui::pos2(0.0, 0.0), vec2(56.0, 56.0));
        // A 12 x 24 glyph: the cell is twice as tall as wide, never padded into a square.
        let tall = CellGeometry::new(12, 24, CellShape::Native);
        let (cell, glyph) = brush_cell(tall, within, 1.0);
        assert_eq!(cell.size(), vec2(24.0, 48.0));
        assert_eq!(cell.center(), within.center());
        assert_eq!(glyph, cell);
        // Same at a fractional display scale: the ratio holds whatever the pixels per point.
        let (cell, _) = brush_cell(tall, within, 1.25);
        assert!((cell.height() / cell.width() - 2.0).abs() < 1e-4);
        assert!(within.contains_rect(cell));
        // Square cells: the cell is square and the glyph sits in its middle, as in the image.
        let square = CellGeometry::new(12, 24, CellShape::Square);
        let (cell, glyph) = brush_cell(square, within, 1.0);
        assert_eq!(cell.size(), vec2(48.0, 48.0));
        assert_eq!(glyph.size(), vec2(24.0, 48.0));
        assert_eq!(glyph.center(), cell.center());
    }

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
}
