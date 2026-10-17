//! View-only helpers: transparent ground, cell grid and the actual brush gesture.

use asciitect_core::{FillMode, GlyphId, Rgb, Session, Tool};
use eframe::egui::{Color32, Painter, Rect, Stroke, Ui, pos2, vec2};

use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::shortcuts::{Action, Keyboard};
use crate::{theme, view};

pub fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Pencil => "Pencil",
        Tool::Eraser => "Eraser",
        Tool::Line => "Line",
        Tool::Rect => "Rectangle",
        Tool::Fill => "Fill",
        Tool::Picker => "Picker",
        Tool::Select => "Selection",
        Tool::Text => "Text",
    }
}

/// Help line of the fill that stays with the cells touching the pressed one; `{undo}` stands for
/// the key that undoes.
const HINT_FILL_TOUCHING: &str = "Click to fill connected cells · {undo} undoes";

/// Help line of the fill that replaces every matching cell of the image.
const HINT_FILL_EVERYWHERE: &str = "Click to replace every matching cell · {undo} undoes";

/// Help line of the fill that replaces every matching cell of every frame of the layer.
const HINT_FILL_EVERY_FRAME: &str =
    "Click to replace every matching cell in every frame · {undo} undoes";

/// The line of help under the canvas for `tool`, the fill saying how far it reaches. The keys it
/// names are those of the shortcut table as `keys` writes them, so a Mac reads Cmd where
/// Windows reads Ctrl.
pub fn hint(tool: Tool, fill: FillMode, keys: Keyboard) -> String {
    let key = |action| {
        keys.binding(action)
            .map(|binding| keys.describe(binding))
            .unwrap_or_default()
    };
    match tool {
        Tool::Line | Tool::Rect => "Drag to draw · Esc cancels · Space + drag pans".into(),
        Tool::Select => format!(
            "Drag to select · Drag inside to move · {} / {}",
            key(Action::Copy),
            key(Action::Paste)
        ),
        Tool::Text => "Click to type · Enter starts a line · Esc ends text".into(),
        Tool::Picker => "Click to pick the glyph and both colors".into(),
        Tool::Fill => {
            let line = match (fill.everywhere, fill.all_frames) {
                (false, _) => HINT_FILL_TOUCHING,
                (true, false) => HINT_FILL_EVERYWHERE,
                (true, true) => HINT_FILL_EVERY_FRAME,
            };
            line.replace("{undo}", &key(Action::Undo))
        }
        Tool::Eraser => "Drag to erase · Space + drag pans · Wheel zooms".into(),
        Tool::Pencil => "Drag to draw · Space + drag pans · Wheel zooms".into(),
    }
}

pub fn checkerboard(painter: &Painter, rect: Rect) {
    const STEP: f32 = 8.0;
    let x0 = (rect.left() / STEP).floor() as i32;
    let y0 = (rect.top() / STEP).floor() as i32;
    let x1 = (rect.right() / STEP).ceil() as i32;
    let y1 = (rect.bottom() / STEP).ceil() as i32;
    for y in y0..y1 {
        for x in x0..x1 {
            let color = if (x + y) % 2 == 0 {
                theme::CARD
            } else {
                theme::CARD2
            };
            let tile =
                Rect::from_min_size(pos2(x as f32 * STEP, y as f32 * STEP), vec2(STEP, STEP));
            painter.rect_filled(tile.intersect(rect), 0.0, color);
        }
    }
}

pub fn grid(painter: &Painter, image: Rect, cols: u32, rows: u32) {
    let clip = image.intersect(painter.clip_rect());
    let cell = image.size() / vec2(cols as f32, rows as f32);
    if cell.x < 6.0 || cell.y < 6.0 || !clip.is_positive() {
        return;
    }
    let start = ((clip.min - image.min) / cell).floor();
    let end = ((clip.max - image.min) / cell).ceil();
    let line = Stroke::new(1.0, Color32::from_white_alpha(28));
    for x in start.x as u32..=end.x as u32 {
        let x = image.left() + x as f32 * cell.x;
        painter.line_segment([pos2(x, clip.top()), pos2(x, clip.bottom())], line);
    }
    for y in start.y as u32..=end.y as u32 {
        let y = image.top() + y as f32 * cell.y;
        painter.line_segment([pos2(clip.left(), y), pos2(clip.right(), y)], line);
    }
}

fn color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

/// The tool whose result the preview shows: the one of the gesture in progress, which may be
/// the right button's, or else the active tool.
fn preview_tool(session: &Session) -> Tool {
    session.gesture_tool().unwrap_or(session.tool)
}

/// A shape preview uses the real bitmap and brush colors, including unsaved free colors, and
/// shows each cell as the mask will write it.
pub fn gesture(
    ui: &Ui,
    painter: &Painter,
    image: Rect,
    editor: &Editor,
    sheet: &mut GlyphSheet,
    transparency: bool,
) {
    let session = &editor.session;
    let doc = session.doc();
    let tool = preview_tool(session);
    let mut points = session.preview();
    if points.is_empty()
        && matches!(tool, Tool::Pencil | Tool::Eraser)
        && let Some(at) = editor.hover
        && !doc.layers()[session.layer()].locked
    {
        points.push(at);
    }
    for (x, y) in points {
        if x < 0 || y < 0 || x >= doc.cols() as i32 || y >= doc.rows() as i32 {
            continue;
        }
        let rect = view::cells_rect(image, doc.cols(), doc.rows(), x, y, 1, 1);
        if !rect.intersects(painter.clip_rect()) {
            continue;
        }
        let (ink, bg) = brush_composite(session, tool, x, y);
        painter.rect_filled(rect, 0.0, theme::CARD);
        if transparency && bg.is_none() {
            checkerboard(painter, rect.intersect(painter.clip_rect()));
        }
        if let Some(rgb) = bg {
            painter.rect_filled(rect, 0.0, color(rgb));
        }
        if let Some((id, rgb)) = ink {
            glyphs::paint_glyph(ui, sheet, &doc.font, id, rect, color(rgb));
        }
    }
    selection(ui, painter, image, editor, sheet, transparency);
}

/// Only sample visible cells: moving even a full canvas never rebuilds a full preview.
fn selection(
    ui: &Ui,
    painter: &Painter,
    image: Rect,
    editor: &Editor,
    sheet: &mut GlyphSheet,
    transparency: bool,
) {
    let session = &editor.session;
    if !session.has_floating_selection() {
        return;
    }
    let doc = session.doc();
    let to_rect = |outline: asciitect_core::Outline| {
        view::cells_rect(
            image,
            doc.cols(),
            doc.rows(),
            outline.x,
            outline.y,
            outline.w,
            outline.h,
        )
    };
    let Some(destination) = session.selection_outline().map(to_rect) else {
        return;
    };
    let affected = session
        .selection_source_outline()
        .map(to_rect)
        .map_or(destination, |source| source.union(destination));
    let clip = image.intersect(painter.clip_rect()).intersect(affected);
    if !clip.is_positive() {
        return;
    }
    let (x0, y0) = view::cell_at(image, doc.cols(), doc.rows(), clip.min);
    let (x1, y1) = view::cell_at(image, doc.cols(), doc.rows(), clip.max);
    for y in y0.max(0)..=y1.min(doc.rows() as i32 - 1) {
        for x in x0.max(0)..=x1.min(doc.cols() as i32 - 1) {
            let Some(cell) = session.selection_preview_at(x, y) else {
                continue;
            };
            let rect = view::cells_rect(image, doc.cols(), doc.rows(), x, y, 1, 1);
            painter.rect_filled(rect, 0.0, theme::CARD);
            if let Some(rgb) = cell.bg.and_then(|id| doc.palette.get(id)) {
                painter.rect_filled(rect, 0.0, color(rgb));
            } else if transparency {
                checkerboard(painter, rect.intersect(painter.clip_rect()));
            }
            if let Some(ink) = cell.ink
                && let Some(rgb) = doc.palette.get(ink.fg)
            {
                glyphs::paint_glyph(
                    ui,
                    sheet,
                    session.selection_preview_font(),
                    ink.glyph,
                    rect,
                    color(rgb),
                );
            }
        }
    }
}

pub fn shade_cropped(painter: &Painter, image: Rect, kept: Rect) {
    let overlap = image.intersect(kept);
    let shade = Color32::from_black_alpha(150);
    for outside in [
        Rect::from_min_max(image.min, pos2(image.right(), overlap.top())),
        Rect::from_min_max(pos2(image.left(), overlap.bottom()), image.max),
        Rect::from_min_max(
            pos2(image.left(), overlap.top()),
            pos2(overlap.left(), overlap.bottom()),
        ),
        Rect::from_min_max(
            pos2(overlap.right(), overlap.top()),
            pos2(image.right(), overlap.bottom()),
        ),
    ] {
        if outside.is_positive() {
            painter.rect_filled(outside, 0.0, shade);
        }
    }
}

/// Same top-to-bottom composition as Document::flatten_cell, with the active cell as `tool`
/// would write it through the mask. Free brush colors can preview without entering the palette.
fn brush_composite(
    session: &Session,
    tool: Tool,
    x: i32,
    y: i32,
) -> (Option<(GlyphId, Rgb)>, Option<Rgb>) {
    let doc = session.doc();
    let mut ink = None;
    for (layer, info) in doc.layers().iter().enumerate().rev() {
        if !info.visible {
            continue;
        }
        let stored = || {
            let cell = doc
                .cel(layer, session.frame())
                .and_then(|grid| grid.get(x, y))
                .unwrap_or_default();
            (
                cell.ink
                    .and_then(|i| doc.palette.get(i.fg).map(|rgb| (i.glyph, rgb))),
                cell.bg.and_then(|id| doc.palette.get(id)),
            )
        };
        // A cell the tool would not write, like one under a brush without a color, shows as
        // it is.
        let (above, bg) = if layer == session.layer() {
            session
                .painted_preview(tool, x, y)
                .map_or_else(stored, |look| (look.ink, look.bg))
        } else {
            stored()
        };
        ink = ink.or(above);
        if bg.is_some() {
            return (ink, bg);
        }
    }
    (ink, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{Button, Cell, Channel, ColorId, Document, Ink, Well};
    use asciitect_io::default_font;

    #[test]
    fn a_transparent_shape_replaces_the_old_glyph_and_keeps_visible_lower_layers() {
        let mut doc = Document::new(2, 1, default_font()).unwrap();
        let glyph = doc.font.glyphs()[1].id();
        let lower = Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(1),
            }),
            bg: Some(ColorId(2)),
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, lower);
        let top = doc.add_layer("Top");
        doc.cel_mut(top, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: Some(Ink {
                    glyph,
                    fg: ColorId(3),
                }),
                bg: None,
            },
        );
        let mut session = Session::new(doc);
        session.set_layer(top);
        session.brush.glyph = None;
        session.clear_background();
        assert_eq!(
            brush_composite(&session, Tool::Pencil, 0, 0),
            (
                Some((glyph, session.doc().palette.get(ColorId(1)).unwrap())),
                session.doc().palette.get(ColorId(2))
            )
        );
        let free = Rgb::new(1, 9, 7);
        session.set_free_color(Well::Background, free);
        assert_eq!(
            brush_composite(&session, Tool::Pencil, 0, 0),
            (None, Some(free))
        );
    }

    /// A drawing of two layers: on the lower one, cell (0, 0) has background color 2.
    fn over_a_colored_cell() -> Session {
        let mut doc = Document::new(2, 1, default_font()).unwrap();
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(2)),
            },
        );
        let top = doc.add_layer("Top");
        let mut session = Session::new(doc);
        session.set_layer(top);
        session.clear_background();
        session
    }

    #[test]
    fn a_hidden_layer_does_not_show_under_the_brush() {
        let mut session = over_a_colored_cell();
        let below = session.doc().palette.get(ColorId(2));
        assert_eq!(
            brush_composite(&session, Tool::Pencil, 0, 0).1,
            below,
            "visible, it shows"
        );
        session.set_layer(0);
        let mut lower = session.doc().layers()[0].clone();
        lower.visible = false;
        session.update_layer(lower);
        session.set_layer(1);
        assert_eq!(brush_composite(&session, Tool::Pencil, 0, 0).1, None);
    }

    #[test]
    fn the_eraser_shows_what_lies_under_the_cell_it_clears() {
        let mut session = over_a_colored_cell();
        session.set_free_color(Well::Background, Rgb::new(1, 9, 7));
        assert_eq!(
            brush_composite(&session, Tool::Eraser, 0, 0),
            (None, session.doc().palette.get(ColorId(2)))
        );
    }

    #[test]
    fn the_hover_preview_follows_the_gesture_in_progress() {
        let mut session = Session::new(Document::new(4, 1, default_font()).unwrap());
        assert_eq!(session.tool, Tool::Pencil);
        for x in 0..4 {
            session.pointer_down(x, 0);
            session.pointer_up(x, 0);
        }
        assert_eq!(preview_tool(&session), Tool::Pencil, "without a gesture");
        session.pointer_down_by(Button::Right, 0, 0);
        assert_eq!(preview_tool(&session), Tool::Eraser);
        assert_eq!(
            brush_composite(&session, preview_tool(&session), 2, 0),
            (None, None)
        );
        assert!(
            session
                .doc()
                .cel(0, 0)
                .unwrap()
                .get(2, 0)
                .unwrap()
                .ink
                .is_some(),
            "the document still holds the cell"
        );
    }

    #[test]
    fn a_masked_preview_keeps_the_channels_that_are_off() {
        let mut doc = Document::new(2, 1, default_font()).unwrap();
        let a = doc.font.by_char('A').unwrap();
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: Some(Ink {
                    glyph: a,
                    fg: ColorId(1),
                }),
                bg: Some(ColorId(2)),
            },
        );
        let mut session = Session::new(doc);
        assert!(session.toggle_channel(Channel::Glyph));
        assert!(session.toggle_channel(Channel::Background));
        let brush = session.brush_rgb(Well::Glyph).unwrap();
        assert_ne!(Some(brush), session.doc().palette.get(ColorId(1)));
        assert_eq!(
            brush_composite(&session, Tool::Pencil, 0, 0),
            (Some((a, brush)), session.doc().palette.get(ColorId(2)))
        );
    }

    #[test]
    fn a_brush_without_a_color_previews_the_cell_unchanged() {
        let mut session = over_a_colored_cell();
        session.set_layer(0);
        session.brush.fg = ColorId(u32::MAX);
        assert_eq!(session.brush_rgb(Well::Glyph), None);
        assert_eq!(
            brush_composite(&session, Tool::Pencil, 0, 0),
            (None, session.doc().palette.get(ColorId(2)))
        );
    }

    #[test]
    fn on_the_desktop_every_hint_reads_as_it_always_did() {
        let desktop = Keyboard::DESKTOP;
        for (tool, text) in [
            (Tool::Line, "Drag to draw · Esc cancels · Space + drag pans"),
            (Tool::Rect, "Drag to draw · Esc cancels · Space + drag pans"),
            (
                Tool::Select,
                "Drag to select · Drag inside to move · Ctrl+C / Ctrl+V",
            ),
            (
                Tool::Text,
                "Click to type · Enter starts a line · Esc ends text",
            ),
            (Tool::Picker, "Click to pick the glyph and both colors"),
            (Tool::Fill, "Click to fill connected cells · Ctrl+Z undoes"),
            (
                Tool::Eraser,
                "Drag to erase · Space + drag pans · Wheel zooms",
            ),
            (
                Tool::Pencil,
                "Drag to draw · Space + drag pans · Wheel zooms",
            ),
        ] {
            assert_eq!(hint(tool, FillMode::default(), desktop), text, "{tool:?}");
        }
    }

    #[test]
    fn on_a_mac_only_the_hints_that_name_a_key_change() {
        let mac = Keyboard {
            browser: false,
            mac: true,
        };
        assert_eq!(
            hint(Tool::Select, FillMode::default(), mac),
            "Drag to select · Drag inside to move · Cmd+C / Cmd+V"
        );
        assert_eq!(
            hint(Tool::Fill, FillMode::default(), mac),
            "Click to fill connected cells · Cmd+Z undoes"
        );
        for tool in [
            Tool::Line,
            Tool::Rect,
            Tool::Text,
            Tool::Picker,
            Tool::Eraser,
            Tool::Pencil,
        ] {
            assert_eq!(
                hint(tool, FillMode::default(), mac),
                hint(tool, FillMode::default(), Keyboard::DESKTOP),
                "{tool:?}"
            );
        }
    }

    #[test]
    fn the_fill_hint_names_how_far_the_fill_goes() {
        let desktop = Keyboard::DESKTOP;
        let hint = |everywhere, all_frames| {
            hint(
                Tool::Fill,
                FillMode {
                    everywhere,
                    all_frames,
                },
                desktop,
            )
        };
        assert_eq!(
            hint(false, false),
            "Click to fill connected cells · Ctrl+Z undoes"
        );
        assert_eq!(
            hint(true, false),
            "Click to replace every matching cell · Ctrl+Z undoes"
        );
        assert_eq!(
            hint(true, true),
            "Click to replace every matching cell in every frame · Ctrl+Z undoes"
        );
    }
}
