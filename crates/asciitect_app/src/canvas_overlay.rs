//! View-only helpers: transparent ground, cell grid, the actual brush gesture, the floating
//! selection, the outline of the selection and the path of the lasso.

use asciitect_core::effects::Chain;
use asciitect_core::{
    Cell, CellGeometry, CellRect, ColorId, GlyphId, Ink, Placed, Reflection, Rgb, Session, Tool,
};
use eframe::egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, Stroke, TextureHandle, TextureId,
    TextureOptions, Ui, pos2, vec2,
};

use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::reference::Ground;
use crate::{theme, view};

mod floating;
mod outline;

pub use floating::Floating;
pub use outline::{SelectionOutline, lasso_path};

/// The cell of the screen where cell `cell` of the current layer's drawing shows what the tools
/// do: moved with the layer when its pose is a move (`Session::shown_offset`).
pub fn on_screen(session: &Session, (x, y): (i32, i32)) -> (i32, i32) {
    let (ox, oy) = session.shown_offset();
    (x.saturating_add(ox), y.saturating_add(oy))
}

/// Side of a tile of the transparency checkerboard, in points.
const TILE: f32 = 8.0;

/// The 2 x 2 texture of the checkerboard: one texel to a tile, the colors alternating as the
/// tiles of the screen do.
fn checker_image() -> ColorImage {
    ColorImage::new(
        [2, 2],
        vec![theme::CARD, theme::CARD2, theme::CARD2, theme::CARD],
    )
}

/// The texture of the checkerboard, which the context keeps once it has loaded it.
pub(crate) fn checker_texture(ctx: &Context) -> TextureId {
    let key = Id::new("checkerboard-texture");
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return texture.id();
    }
    let texture = ctx.load_texture(
        // text-ok: the name of the texture
        "checkerboard",
        checker_image(),
        TextureOptions::NEAREST_REPEAT,
    );
    let id = texture.id();
    ctx.data_mut(|data| data.insert_temp(key, texture));
    id
}

/// The part of the repeated checker texture that lies under `rect`. The texture is two tiles
/// wide, so the tiles keep the places they have on the screen, whatever the rectangle: those of
/// one checkerboard line up with those of another, and with the one of the whole drawing.
pub(crate) fn checker_uv(rect: Rect) -> Rect {
    let period = 2.0 * TILE;
    let to_uv = |point: Pos2| pos2(point.x / period, point.y / period);
    Rect::from_min_max(to_uv(rect.min), to_uv(rect.max))
}

/// What a transparent background looks like: one image of the checker texture.
pub fn checkerboard(painter: &Painter, rect: Rect) {
    if rect.is_positive() {
        let texture = checker_texture(painter.ctx());
        painter.image(texture, rect, checker_uv(rect), Color32::WHITE);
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

/// Where the glyph goes in `cell`, a cell as the canvas draws it: the box the renderer gives a
/// glyph in a cell of `geometry`, at the scale of the screen. A square cell holds its glyph
/// in the middle, a native cell is the glyph.
pub fn glyph_box(cell: Rect, geometry: CellGeometry) -> Rect {
    let scale = cell.width() / geometry.cell_w as f32;
    let offset = vec2(geometry.glyph_x as f32, geometry.glyph_y as f32) * scale;
    let size = vec2(geometry.glyph_w as f32, geometry.glyph_h as f32) * scale;
    Rect::from_min_size(cell.min + offset, size)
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
    ground: &Ground,
) {
    let session = &editor.session;
    let doc = session.doc();
    let geometry = CellGeometry::of(&doc.font, editor.shown_shape());
    // The tools work in the drawing's cells. On a turned or scaled layer they would land
    // elsewhere than they are drawn here: only the hovered cell shows (by the canvas).
    if !session.current_posing().is_translation() {
        return;
    }
    let tool = preview_tool(session);
    // A box's frame shows the characters the release writes, joined with the drawing; a
    // gradient, which may cover the whole picture, the cells on screen alone.
    let mut points = if tool == Tool::Gradient {
        visible_cells(session, image, painter.clip_rect())
            .map(|visible| session.gradient_preview(visible))
            .unwrap_or_default()
    } else {
        session.preview_cells()
    };
    if points.is_empty()
        && matches!(tool, Tool::Pencil | Tool::Eraser)
        && let Some(at) = editor.hover.and_then(|(x, y)| session.source_cell(x, y))
        && doc.paintable(session.layer())
    {
        points = session
            .hover_copies(at)
            .into_iter()
            .map(|(cell, reflection)| (cell, reflection, None))
            .collect();
    }
    let layers = shown_layers(session);
    for ((x, y), reflection, glyph) in points {
        let (sx, sy) = on_screen(session, (x, y));
        if sx < 0 || sy < 0 || sx >= doc.cols() as i32 || sy >= doc.rows() as i32 {
            continue;
        }
        let rect = view::cells_rect(image, doc.cols(), doc.rows(), sx, sy, 1, 1);
        if !rect.intersects(painter.clip_rect()) {
            continue;
        }
        let (ink, bg) = brush_composite(session, &layers, tool, x, y, reflection, glyph);
        if let Some(rgb) = bg {
            painter.rect_filled(rect, 0.0, color(rgb));
        } else {
            ground.paint(painter, rect);
        }
        if let Some((id, rgb)) = ink {
            let place = glyph_box(rect, geometry);
            glyphs::paint_glyph(ui, sheet, &doc.font, id, place, color(rgb));
        }
    }
}

/// The cells of the current layer's drawing that show in `clip` on the canvas drawn in `image`,
/// where its pose moves them (`on_screen`); `None` when none of the canvas shows.
pub fn visible_cells(session: &Session, image: Rect, clip: Rect) -> Option<CellRect> {
    let doc = session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let shown = image.intersect(clip);
    if !shown.is_positive() || cols == 0 || rows == 0 {
        return None;
    }
    let cell = image.size() / vec2(cols as f32, rows as f32);
    let first = ((shown.min - image.min) / cell).floor();
    let past = ((shown.max - image.min) / cell).ceil();
    let (ox, oy) = session.shown_offset();
    // Screen cells, then the drawing's cells they show, kept on the drawing.
    let span = |from: f32, to: f32, offset: i32, most: u32| {
        let from = (from as i64 - i64::from(offset)).clamp(0, i64::from(most));
        let to = (to as i64 - i64::from(offset)).clamp(0, i64::from(most));
        (from as u32, (to - from).max(0) as u32)
    };
    let (x, w) = span(first.x, past.x, ox, cols);
    let (y, h) = span(first.y, past.y, oy, rows);
    (w > 0 && h > 0).then_some(CellRect { x, y, w, h })
}

/// The cells of the current frame where a visible layer shows a glyph whose character the font
/// being tried lacks, row by row, where the layer's pose shows them; none outside a trial or
/// when the closest characters replace them.
pub fn lacking_cells(session: &Session) -> Vec<(i32, i32)> {
    let Some(lacking) = session
        .lacking_glyphs()
        .filter(|lacking| !lacking.is_empty())
    else {
        return Vec::new();
    };
    if session.replaces_lacking() {
        return Vec::new();
    }
    let doc = session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let geo = doc.geometry();
    let frame = session.frame();
    let mut marked = vec![false; (cols * rows) as usize];
    for layer in (0..doc.layers().len()).filter(|&layer| doc.shown(layer)) {
        let Some(grid) = doc.cel(layer, frame) else {
            continue;
        };
        let lacks = |cell: Cell| cell.ink.is_some_and(|ink| lacking.contains_key(&ink.glyph));
        let posing = doc.posing(layer, frame);
        if posing.is_identity() {
            for (index, cell) in grid.cells().iter().enumerate() {
                marked[index] |= lacks(*cell);
            }
            continue;
        }
        // A posed layer shows its cells elsewhere: each cell of the canvas asks which one it shows.
        for (index, mark) in marked.iter_mut().enumerate() {
            let (x, y) = ((index as u32 % cols) as i32, (index as u32 / cols) as i32);
            *mark |= posing
                .source_cell(&geo, cols, rows, x, y)
                .and_then(|(sx, sy)| grid.get(sx as i32, sy as i32))
                .is_some_and(lacks);
        }
    }
    marked
        .iter()
        .enumerate()
        .filter(|(_, marked)| **marked)
        .map(|(index, _)| ((index as u32 % cols) as i32, (index as u32 / cols) as i32))
        .collect()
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

/// How a cell shows: its glyph and the glyph's colour, and its background.
type Look = (Option<(GlyphId, Rgb)>, Option<Rgb>);

/// How `cell` shows with the palette of the drawing, a colour it lacks as nothing.
fn look_of(session: &Session, cell: Cell) -> Look {
    let palette = &session.doc().palette;
    (
        cell.ink
            .and_then(|ink| palette.get(ink.fg).map(|rgb| (ink.glyph, rgb))),
        cell.bg.and_then(|id| palette.get(id)),
    )
}

/// Same top-to-bottom composition as Document::flatten_cell, with the active cell as `tool`
/// would write it through the mask for the copy `reflection`, writing `glyph` instead of the
/// brush glyph when there is one (a joined character of a box). Free brush colors can preview
/// without entering the palette. (`x`, `y`) is a cell of the current layer's drawing, shown at
/// `on_screen`, where the other layers are read as posed.
fn brush_composite(
    session: &Session,
    layers: &[Placed],
    tool: Tool,
    x: i32,
    y: i32,
    reflection: Reflection,
    glyph: Option<GlyphId>,
) -> Look {
    // A cell the tool would not write, like one under a brush without a color, shows as it is.
    let current = session
        .painted_preview_with(tool, x, y, reflection, glyph)
        .map(|look| (look.ink, look.bg));
    composite(session, layers, x, y, current)
}

/// The layers the composites read at the current frame, top first, each placed with the poses
/// and the live effects the screen shows it through: worked out once per paint, since a chain of
/// effects costs a lookup per effect, not once per cell.
fn shown_layers(session: &Session) -> Vec<Placed> {
    let doc = session.doc();
    let (frame, solo) = (session.frame(), session.solo());
    (0..doc.layers().len())
        .rev()
        .filter(|&layer| {
            // The layer in solo is the only one shown, whatever its eye says.
            let shown = solo.map_or(doc.shown(layer), |solo| doc.subtree(solo).contains(&layer));
            shown && doc.layers()[layer].group.is_none()
        })
        .map(|layer| doc.placed_layer_only(layer, frame, solo))
        .collect()
}

/// Same top-to-bottom composition as Document::flatten_cell, over `layers` (`shown_layers`),
/// with cell (`x`, `y`) of the current layer's drawing shown as `current` when there is one, and
/// as it is otherwise. The cell shows at `on_screen`, where the other layers are read as posed.
/// Every layer, the current one and its `current` look included, is seen through its live
/// effects.
fn composite(session: &Session, layers: &[Placed], x: i32, y: i32, current: Option<Look>) -> Look {
    let doc = session.doc();
    let (frame, screen) = (session.frame(), on_screen(session, (x, y)));
    let mut ink = None;
    for placed in layers {
        let layer = placed.layer;
        let chain = placed.effects.as_deref();
        let stored = || {
            let cell = if layer == session.layer() {
                doc.cel(layer, frame)
                    .and_then(|grid| grid.get(x, y))
                    .map(|cell| chain.map_or(cell, |chain| chain.apply(cell)))
            } else {
                doc.placed_cell(placed, frame, screen.0, screen.1)
            }
            .unwrap_or_default();
            look_of(session, cell)
        };
        let (above, bg) = match current {
            Some(look) if layer == session.layer() => seen(session, chain, look),
            _ => stored(),
        };
        ink = ink.or(above);
        if bg.is_some() {
            return (ink, bg);
        }
    }
    (ink, None)
}

/// `look`, a cell about to be written, as `chain` shows it. A colour the palette lacks (a free
/// brush colour) is left as it is: the effects map entries of the palette.
fn seen(session: &Session, chain: Option<&Chain>, look: Look) -> Look {
    let Some(chain) = chain else {
        return look;
    };
    let palette = &session.doc().palette;
    // An id past the palette, which the chain leaves alone, stands for a colour it lacks.
    let outside = ColorId(u32::MAX);
    let id = |rgb| palette.find(rgb).unwrap_or(outside);
    let cell = chain.apply(Cell {
        ink: look.0.map(|(glyph, rgb)| Ink { glyph, fg: id(rgb) }),
        bg: look.1.map(id),
    });
    let colour = |made: ColorId, rgb| palette.get(made).filter(|_| made != outside).unwrap_or(rgb);
    (
        cell.ink
            .zip(look.0)
            .map(|(ink, (_, rgb))| (ink.glyph, colour(ink.fg, rgb))),
        cell.bg.zip(look.1).map(|(made, rgb)| colour(made, rgb)),
    )
}

/// The open filter, shown on the drawing before it is written: the cells on screen that it
/// changes, composed with the other layers as the gesture previews are. Nothing on a layer
/// turned or scaled at this frame, whose cells the screen does not show one for one.
pub fn filter(
    ui: &Ui,
    painter: &Painter,
    image: Rect,
    editor: &Editor,
    sheet: &mut GlyphSheet,
    ground: &Ground,
) {
    let session = &editor.session;
    if session.filter().is_none() || !session.current_posing().is_translation() {
        return;
    }
    let Some(visible) = visible_cells(session, image, painter.clip_rect()) else {
        return;
    };
    let doc = session.doc();
    let geometry = CellGeometry::of(&doc.font, editor.shown_shape());
    let layers = shown_layers(session);
    for ((x, y), cell) in session.filter_preview(visible) {
        let (sx, sy) = on_screen(session, (x, y));
        if sx < 0 || sy < 0 || sx >= doc.cols() as i32 || sy >= doc.rows() as i32 {
            continue;
        }
        let rect = view::cells_rect(image, doc.cols(), doc.rows(), sx, sy, 1, 1);
        if !rect.intersects(painter.clip_rect()) {
            continue;
        }
        let (ink, bg) = composite(session, &layers, x, y, Some(look_of(session, cell)));
        if let Some(rgb) = bg {
            painter.rect_filled(rect, 0.0, color(rgb));
        } else {
            ground.paint(painter, rect);
        }
        if let Some((id, rgb)) = ink {
            let place = glyph_box(rect, geometry);
            glyphs::paint_glyph(ui, sheet, &doc.font, id, place, color(rgb));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fonts::tall_font;
    use asciitect_core::{Button, Cell, CellShape, Channel, ColorId, Document, Ink, Well};
    use asciitect_io::default_font;
    use eframe::egui;

    #[test]
    fn only_the_shown_cells_of_a_lacking_glyph_are_marked_while_a_font_is_tried() {
        let mut doc = Document::new(4, 2, default_font()).unwrap();
        let corner = doc.font.by_char('╭').unwrap();
        let hash = doc.font.by_char('#').unwrap();
        let hidden = doc.add_layer("Hidden");
        doc.layer_mut(hidden).unwrap().visible = false;
        let ink = |glyph| Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(0),
            }),
            bg: None,
        };
        for (layer, x, y, glyph) in [
            (0, 0, 0, corner),
            (0, 3, 1, corner),
            (0, 1, 0, hash),
            (hidden, 2, 1, corner),
        ] {
            doc.cel_mut(layer, 0).unwrap().set(x, y, ink(glyph));
        }
        let mut session = Session::new(doc);
        assert!(lacking_cells(&session).is_empty(), "no font is tried");
        let vga = asciitect_io::builtin_fonts()
            .iter()
            .find(|entry| entry.name == "VGA 8×16")
            .unwrap()
            .font
            .clone();
        session.begin_font_trial();
        session.try_font(&vga).unwrap();
        assert_eq!(lacking_cells(&session), [(0, 0), (3, 1)]);
        session.set_replace_lacking(true).unwrap();
        assert!(
            lacking_cells(&session).is_empty(),
            "replaced cells are not marked"
        );
    }

    #[test]
    fn the_marks_of_a_moved_or_turned_layer_are_where_its_cells_show() {
        use asciitect_core::{Property, Value};
        let mut doc = Document::new(4, 2, default_font()).unwrap();
        let corner = doc.font.by_char('╭').unwrap();
        let ink = Cell {
            ink: Some(Ink {
                glyph: corner,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, ink);
        doc.cel_mut(0, 0).unwrap().set(2, 1, ink);
        let vga = asciitect_io::builtin_fonts()
            .iter()
            .find(|entry| entry.name == "VGA 8×16")
            .unwrap()
            .font
            .clone();
        let marks = |property, value| {
            let mut doc = doc.clone();
            assert!(doc.layer_mut(0).unwrap().motion.set(property, None, value));
            let mut session = Session::new(doc);
            session.begin_font_trial();
            session.try_font(&vga).unwrap();
            lacking_cells(&session)
        };
        assert_eq!(
            marks(Property::Position, Value::Point((2, 0))),
            [(2, 0)],
            "moved two cells right, the other one off the canvas"
        );
        assert_eq!(
            marks(Property::Rotation, Value::Number(180)),
            [(1, 0), (3, 1)],
            "half a turn about the middle"
        );
    }

    #[test]
    fn the_checkerboard_is_one_shape() {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 1200.0));
            checkerboard(ui.painter(), rect);
        });
        let shapes = output.shapes.len();
        output.drop_without_applying_deltas();
        assert_eq!(shapes, 1);
    }

    #[test]
    fn the_checker_texture_repeats_and_is_loaded_once() {
        let ctx = egui::Context::default();
        let uploaded = (0..3)
            .map(|_| {
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    checkerboard(
                        ui.painter(),
                        Rect::from_min_size(Pos2::ZERO, vec2(40.0, 40.0)),
                    );
                });
                let sent: Vec<_> = output
                    .textures_delta
                    .set
                    .drain()
                    .flat_map(|(_, deltas)| deltas)
                    .filter(|delta| delta.image.size() == [2, 2])
                    .collect();
                output.drop_without_applying_deltas();
                sent
            })
            .collect::<Vec<_>>();
        let [first, later @ ..] = uploaded.as_slice() else {
            unreachable!("three frames");
        };
        let [sent] = first.as_slice() else {
            panic!(
                "the texture is sent once, with the first checkerboard: {}",
                first.len()
            );
        };
        assert_eq!(sent.options, TextureOptions::NEAREST_REPEAT);
        let egui::ImageData::Color(image) = &sent.image;
        assert_eq!(image.pixels, checker_image().pixels);
        assert!(later.iter().all(Vec::is_empty), "and kept");
    }

    /// The color of the tile under `point` as the checkerboard drew it when it filled one
    /// rectangle per tile.
    fn tile_color(point: Pos2) -> Color32 {
        let tile = |value: f32| (value / 8.0).floor() as i32;
        if (tile(point.x) + tile(point.y)) % 2 == 0 {
            theme::CARD
        } else {
            theme::CARD2
        }
    }

    /// The color of the texture of the checkerboard, repeated, at `uv`.
    fn texel_at(uv: Pos2) -> Color32 {
        let texel = |value: f32| (value * 2.0).floor().rem_euclid(2.0) as usize;
        checker_image().pixels[texel(uv.y) * 2 + texel(uv.x)]
    }

    #[test]
    fn checker_uv_keeps_the_parity_of_the_old_tiles() {
        let rect = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
        let shown = [
            rect(0.0, 0.0, 100.0, 60.0),
            // Starting on both sides of the origin, between two tiles.
            rect(-37.5, -12.25, 90.0, 44.0),
            rect(-1000.0, -1000.0, -900.0, -950.0),
            rect(5.0, 7.0, 21.0, 9.0),
            rect(3000.5, 4000.25, 3100.0, 4100.0),
        ];
        for shown in shown {
            let uv = checker_uv(shown);
            for i in 0..40 {
                for j in 0..40 {
                    // Strictly inside a tile: a tile edge is where the old rule is not tested.
                    let at = vec2((i as f32 + 0.37) / 40.0, (j as f32 + 0.61) / 40.0);
                    let point = shown.min + at * shown.size();
                    let texel = uv.min + at * uv.size();
                    assert_eq!(texel_at(texel), tile_color(point), "{shown:?} at {point:?}");
                }
            }
        }
    }

    #[test]
    fn glyph_box_puts_the_glyph_where_the_render_does() {
        let boxed = |cell: Rect, glyph_w, glyph_h, shape| {
            glyph_box(cell, CellGeometry::new(glyph_w, glyph_h, shape))
        };
        let rect = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
        // A square cell twice the size of the pixels: the glyph is centered across.
        let square = rect(0.0, 0.0, 32.0, 32.0);
        assert_eq!(
            boxed(square, 8, 16, CellShape::Square),
            rect(8.0, 0.0, 24.0, 32.0)
        );
        // The extra pixel of an odd margin goes to the right, as the render has it.
        assert_eq!(
            boxed(square, 7, 16, CellShape::Square),
            rect(8.0, 0.0, 22.0, 32.0)
        );
        // A native cell is its glyph.
        let native = rect(0.0, 0.0, 16.0, 32.0);
        assert_eq!(boxed(native, 8, 16, CellShape::Native), native);
        // The glyph of a wide font is centered down.
        assert_eq!(
            boxed(square, 16, 8, CellShape::Square),
            rect(0.0, 8.0, 32.0, 24.0)
        );
        // The cell need not start at the origin.
        let moved = rect(10.0, 20.0, 42.0, 52.0);
        assert_eq!(
            boxed(moved, 8, 16, CellShape::Square),
            rect(18.0, 20.0, 34.0, 52.0)
        );
    }

    /// The boxes in which `gesture` paints glyphs, for `editor` drawn at twice its size with its
    /// top-left corner at (10, 10).
    fn painted_glyph_boxes(editor: &Editor) -> Vec<Rect> {
        let ctx = egui::Context::default();
        let doc = editor.session.doc();
        let (width, height) = crate::frame::display(doc, editor.shown_shape(), u32::MAX).size;
        let image = Rect::from_min_size(pos2(10.0, 10.0), vec2(width as f32, height as f32) * 2.0);
        let mut sheet = GlyphSheet::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter().clone();
            gesture(ui, &painter, image, editor, &mut sheet, &Ground::default());
        });
        let boxes = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        boxes
    }

    /// A 6 x 4 drawing in `font` with cells of `shape`, the pointer over cell (1, 1).
    fn hovering_over_a_cell(font: asciitect_core::Font, shape: CellShape) -> Editor {
        let mut editor = Editor::new(Document::new(6, 4, font).unwrap());
        editor.session.set_cell_shape(shape);
        editor.hover = Some((1, 1));
        editor
    }

    /// A font whose glyphs are 7 pixels wide and 16 high, one of them the `#` of the brush: in a
    /// square cell they leave a margin of 9 pixels, which cannot be shared evenly.
    fn odd_font() -> asciitect_core::Font {
        let mut font = asciitect_core::Font::new(7, 16).unwrap();
        font.insert(asciitect_core::GlyphId(1), Some('#'), vec![true; 7 * 16])
            .unwrap();
        font
    }

    #[test]
    fn a_tool_preview_puts_the_glyph_where_the_render_does() {
        let rect = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
        let tall = tall_font();
        // Square cells of 16 pixels, drawn at twice their size: cell (1, 1) is at (42, 42).
        let square = hovering_over_a_cell(tall.clone(), CellShape::Square);
        assert_eq!(painted_glyph_boxes(&square), [rect(50.0, 42.0, 66.0, 74.0)]);
        // Native cells are their glyph: cell (1, 1) is at (26, 42).
        let native = hovering_over_a_cell(tall, CellShape::Native);
        assert_eq!(painted_glyph_boxes(&native), [rect(26.0, 42.0, 42.0, 74.0)]);
        // Of an odd margin, the pixel that is left goes to the right: 4 before the glyph, 5 after.
        let odd = hovering_over_a_cell(odd_font(), CellShape::Square);
        assert_eq!(painted_glyph_boxes(&odd), [rect(50.0, 42.0, 64.0, 74.0)]);
    }

    #[test]
    fn a_tool_preview_moves_with_a_moved_layer_and_is_left_out_on_a_turned_one() {
        use asciitect_core::{Property, Value};
        let rect = |x0, y0, x1, y1| Rect::from_min_max(pos2(x0, y0), pos2(x1, y1));
        let posed = |property, value| {
            let mut doc = Document::new(6, 4, tall_font()).unwrap();
            assert!(doc.layer_mut(0).unwrap().motion.set(property, None, value));
            let mut editor = Editor::new(doc);
            editor.hover = Some((3, 2));
            editor
        };
        // Moved by (2, 1): the pointer over (3, 2) paints (1, 1) of the drawing, shown under it.
        let moved = posed(Property::Position, Value::Point((2, 1)));
        assert_eq!(moved.session.source_cell(3, 2), Some((1, 1)));
        assert_eq!(painted_glyph_boxes(&moved), [rect(58.0, 74.0, 74.0, 106.0)]);
        let turned = posed(Property::Rotation, Value::Number(90));
        assert!(painted_glyph_boxes(&turned).is_empty());
    }

    #[test]
    fn the_brush_reads_the_other_layers_where_it_is_shown() {
        use asciitect_core::{Property, Value};
        let mut doc = Document::new(4, 1, default_font()).unwrap();
        doc.add_layer("top");
        assert!(doc.layer_mut(1).unwrap().motion.set(
            Property::Position,
            None,
            Value::Point((2, 0))
        ));
        let mut session = Session::new(doc);
        // A glyph on the bottom layer at (2, 0), under (0, 0) of the moved top layer.
        session.pointer_down(2, 0);
        session.pointer_up(2, 0);
        session.set_layer(1);
        session.brush.glyph = None;
        session.brush.bg = None;
        let (ink, _) = brush_composite(
            &session,
            &shown_layers(&session),
            Tool::Pencil,
            0,
            0,
            Reflection::Itself,
            None,
        );
        assert!(ink.is_some(), "the bottom layer shows under the moved cell");
        let (ink, _) = brush_composite(
            &session,
            &shown_layers(&session),
            Tool::Pencil,
            2,
            0,
            Reflection::Itself,
            None,
        );
        assert!(ink.is_none());
    }

    #[test]
    fn the_visible_cells_are_those_under_the_clip_kept_on_the_drawing() {
        let session = Session::new(Document::new(10, 5, default_font()).unwrap());
        // Cells of 10 points: the canvas from (100, 50) to (200, 100).
        let image = Rect::from_min_size(pos2(100.0, 50.0), vec2(100.0, 50.0));
        let cells = |clip: Rect| visible_cells(&session, image, clip);
        assert_eq!(
            cells(Rect::EVERYTHING),
            Some(CellRect {
                x: 0,
                y: 0,
                w: 10,
                h: 5
            })
        );
        // A clip that cuts cells takes them whole.
        let clip = Rect::from_min_max(pos2(125.0, 61.0), pos2(151.0, 70.0));
        assert_eq!(
            cells(clip),
            Some(CellRect {
                x: 2,
                y: 1,
                w: 4,
                h: 1
            })
        );
        assert_eq!(
            cells(Rect::from_min_size(pos2(0.0, 0.0), vec2(50.0, 50.0))),
            None
        );
    }

    #[test]
    fn a_box_preview_shows_the_joined_character_its_release_writes() {
        let doc = Document::new(8, 4, default_font()).unwrap();
        let cross = doc.font.by_char('┼').unwrap();
        let mut session = Session::new(doc);
        session.tool = Tool::Rect;
        session.set_rect_shape(asciitect_core::RectShape::Box);
        session.pointer_down(0, 1);
        session.pointer_drag(4, 3);
        session.pointer_up(4, 3);
        // A second box whose left side crosses the top side of the first at (2, 1).
        session.pointer_down(2, 0);
        session.pointer_drag(6, 2);
        let (_, reflection, glyph) = session
            .preview_cells()
            .into_iter()
            .find(|(cell, _, _)| *cell == (2, 1))
            .expect("the crossing is in the preview");
        assert_eq!(glyph, Some(cross));
        let (ink, _) = brush_composite(
            &session,
            &shown_layers(&session),
            Tool::Rect,
            2,
            1,
            reflection,
            glyph,
        );
        assert_eq!(
            ink.map(|(id, _)| id),
            Some(cross),
            "shown as the release writes it"
        );
        let (ink, _) = brush_composite(
            &session,
            &shown_layers(&session),
            Tool::Rect,
            2,
            1,
            reflection,
            None,
        );
        assert_ne!(
            ink.map(|(id, _)| id),
            Some(cross),
            "the brush glyph without it"
        );
    }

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
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            ),
            (
                Some((glyph, session.doc().palette.get(ColorId(1)).unwrap())),
                session.doc().palette.get(ColorId(2))
            )
        );
        let free = Rgb::new(1, 9, 7);
        session.set_free_color(Well::Background, free);
        assert_eq!(
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            ),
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
    fn a_composite_reads_effects_placed_once_per_paint() {
        use asciitect_core::effects::{Effect, ParamValue, chain_builds};
        let mut session = over_a_colored_cell();
        // A Replace color 2 -> 5 on each layer: the lower one shows 5 under the brush.
        for layer in [0, 1] {
            session.set_layer(layer);
            session.add_effect(Effect::ReplaceColor).unwrap();
            session
                .set_effect_param(0, 0, ParamValue::Color(ColorId(2)))
                .unwrap();
            session
                .set_effect_param(0, 1, ParamValue::Color(ColorId(5)))
                .unwrap();
        }
        let before = chain_builds();
        let layers = shown_layers(&session);
        let looks: Vec<Look> = (0..100)
            .map(|_| composite(&session, &layers, 0, 0, None))
            .collect();
        assert_eq!(
            chain_builds() - before,
            2,
            "one chain per layer, not per cell"
        );
        assert_eq!(looks[0].1, session.doc().palette.get(ColorId(5)));
    }

    #[test]
    fn a_hidden_layer_does_not_show_under_the_brush() {
        let mut session = over_a_colored_cell();
        let below = session.doc().palette.get(ColorId(2));
        assert_eq!(
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            )
            .1,
            below,
            "visible, it shows"
        );
        session.set_layer(0);
        let mut lower = session.doc().layers()[0].clone();
        lower.visible = false;
        session.update_layer(lower);
        session.set_layer(1);
        assert_eq!(
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            )
            .1,
            None
        );
    }

    #[test]
    fn the_eraser_shows_what_lies_under_the_cell_it_clears() {
        let mut session = over_a_colored_cell();
        session.set_free_color(Well::Background, Rgb::new(1, 9, 7));
        assert_eq!(
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Eraser,
                0,
                0,
                Reflection::Itself,
                None
            ),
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
            brush_composite(
                &session,
                &shown_layers(&session),
                preview_tool(&session),
                2,
                0,
                Reflection::Itself,
                None
            ),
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
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            ),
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
            brush_composite(
                &session,
                &shown_layers(&session),
                Tool::Pencil,
                0,
                0,
                Reflection::Itself,
                None
            ),
            (None, session.doc().palette.get(ColorId(2)))
        );
    }
}
