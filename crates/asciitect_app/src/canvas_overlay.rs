//! View-only helpers: transparent ground, cell grid, the actual brush gesture and the floating
//! selection.

use asciitect_core::{
    CellGeometry, CellRect, Dirty, Document, Font, GlyphId, Outline, Rgb, Session, Tool, ViewId,
};
use asciitect_render::{Image, render_reduced};
use eframe::egui::{
    Color32, ColorImage, Context, Id, Painter, Pos2, Rect, Stroke, TextureHandle, TextureId,
    TextureOptions, Ui, pos2, vec2,
};

use crate::canvas::color_image;
use crate::editor::Editor;
use crate::frame::Display;
use crate::glyphs::{self, GlyphSheet};
use crate::{theme, view};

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
fn checker_texture(ctx: &Context) -> TextureId {
    let key = Id::new("checkerboard-texture");
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(key)) {
        return texture.id();
    }
    let texture = ctx.load_texture(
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
fn checker_uv(rect: Rect) -> Rect {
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
    transparency: bool,
) {
    let session = &editor.session;
    let doc = session.doc();
    let geometry = CellGeometry::of(&doc.font, editor.shown_shape());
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
            let place = glyph_box(rect, geometry);
            glyphs::paint_glyph(ui, sheet, &doc.font, id, place, color(rgb));
        }
    }
}

/// The floating selection's own account of the session's changes. The interface numbers the
/// views: 1 is the canvas's onion skin, 2 the animation preview.
const FLOATING_VIEW: ViewId = ViewId(3);

/// A font compared by its data, which is shared until someone edits it.
#[derive(Clone)]
struct SameFont(Font);

impl PartialEq for SameFont {
    fn eq(&self, other: &Self) -> bool {
        self.0.same_data(&other.0)
    }
}

/// What the textures of the floating selection were drawn for: they are drawn again for any
/// other. The changes the session reports are not part of it, `Floating` keeps them apart.
#[derive(PartialEq)]
struct FloatingKey {
    outline: Outline,
    source: Option<Outline>,
    /// The cells of the destination and of the source that are in sight, whole blocks of the
    /// texture each, or `None` where none is.
    visible: [Option<CellRect>; 2],
    layer: usize,
    frame: usize,
    display: Display,
    options: TextureOptions,
    font: SameFont,
}

struct Drawn {
    key: FloatingKey,
    /// The textures of the destination and of the source, as `key.visible` has them.
    textures: [Option<TextureHandle>; 2],
}

/// The floating selection, drawn into textures that stay as they are until what they show
/// changes. Moving it never draws a cell at a time: the part of the canvas under the destination
/// and under the source is drawn as the canvas draws it, with the floating cells in place.
#[derive(Default)]
pub struct Floating {
    /// The session reported a change since the textures were drawn.
    stale: bool,
    drawn: Option<Drawn>,
}

impl Floating {
    /// Takes the changes of the session since the last frame. Moving the selection reports
    /// none, but an edit under it does: call it every frame.
    pub fn sync(&mut self, session: &mut Session) {
        self.stale |= session.take_changes(FLOATING_VIEW) != Dirty::None;
    }

    /// Draws the floating selection over the canvas texture, in the cells of `display` and with
    /// the filters of `options`, those of the canvas texture.
    pub fn paint(
        &mut self,
        painter: &Painter,
        image: Rect,
        session: &Session,
        (display, options): (Display, TextureOptions),
        transparency: bool,
    ) {
        let Some(outline) = session
            .selection_outline()
            .filter(|_| session.has_floating_selection())
        else {
            self.drawn = None;
            return;
        };
        let doc = session.doc();
        let (cols, rows) = (doc.cols(), doc.rows());
        let in_sight = image.intersect(painter.clip_rect());
        let source = session.selection_source_outline();
        let visible = [Some(outline), source].map(|outline| {
            let outline = outline?;
            let place = view::cells_rect(
                image, cols, rows, outline.x, outline.y, outline.w, outline.h,
            );
            visible_cells(image, (cols, rows), in_sight.intersect(place), display.step)
        });
        let key = FloatingKey {
            outline,
            source,
            visible,
            layer: session.layer(),
            frame: session.frame(),
            display,
            options,
            font: SameFont(session.selection_preview_font().clone()),
        };
        if self.stale || self.drawn.as_ref().is_none_or(|drawn| drawn.key != key) {
            self.refresh(painter.ctx(), session, key);
        }
        let Some(drawn) = &self.drawn else {
            return;
        };
        for (texture, cells) in drawn.textures.iter().zip(drawn.key.visible) {
            let (Some(texture), Some(cells)) = (texture, cells) else {
                continue;
            };
            let (x, y) = (cells.x as i32, cells.y as i32);
            let place = view::cells_rect(image, cols, rows, x, y, cells.w, cells.h);
            // The canvas texture under it is covered whatever the cells hold: what is transparent
            // shows the ground, as it does on the canvas.
            if transparency {
                checkerboard(painter, place);
            } else {
                painter.rect_filled(place, 0.0, theme::CARD);
            }
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(texture.id(), place, whole, Color32::WHITE);
        }
    }

    /// Draws the textures again for `key`, in the same handles where there are some.
    fn refresh(&mut self, ctx: &Context, session: &Session, key: FloatingKey) {
        let mut textures = self
            .drawn
            .take()
            .map(|drawn| drawn.textures)
            .unwrap_or_default();
        for (texture, cells) in textures.iter_mut().zip(key.visible) {
            let image = cells.and_then(|cells| piece(session, cells, key.display));
            *texture = upload(ctx, texture.take(), image, key.options);
        }
        self.drawn = Some(Drawn { key, textures });
        self.stale = false;
    }
}

/// Puts `image` in `texture`, loading it if there is none yet. No image, no texture.
fn upload(
    ctx: &Context,
    texture: Option<TextureHandle>,
    image: Option<Image>,
    options: TextureOptions,
) -> Option<TextureHandle> {
    let image = color_image(&image?);
    match texture {
        Some(mut texture) => {
            texture.set(image, options);
            Some(texture)
        }
        None => Some(ctx.load_texture("floating-selection", image, options)),
    }
}

/// The cells of `shown`, a part of the screen, that are in sight, widened to whole blocks of a
/// texture reduced by `step` so that a piece has the pixels the canvas texture has there. `None`
/// where none is.
fn visible_cells(
    image: Rect,
    (cols, rows): (u32, u32),
    shown: Rect,
    step: u32,
) -> Option<CellRect> {
    if !shown.is_positive() {
        return None;
    }
    let cell = image.size() / vec2(cols as f32, rows as f32);
    let first = ((shown.min - image.min) / cell).floor();
    let end = ((shown.max - image.min) / cell).ceil();
    // A block of the texture starts at a pixel that is a multiple of `step`, which the pixel of
    // a cell is when its number is.
    let blocks = |first: f32, end: f32, count: u32| {
        let first = first.max(0.0) as u32 / step * step;
        let end = (end.max(0.0) as u32).div_ceil(step).saturating_mul(step);
        (first, end.min(count))
    };
    let (x0, x1) = blocks(first.x, end.x, cols);
    let (y0, y1) = blocks(first.y, end.y, rows);
    (x1 > x0 && y1 > y0).then_some(CellRect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    })
}

/// The cells of `cells` as the canvas will show them once the floating selection is placed,
/// drawn as the canvas draws its texture. `None` when they cannot be drawn.
fn piece(session: &Session, cells: CellRect, display: Display) -> Option<Image> {
    let doc = session.doc();
    let mut grid = doc.flatten_rect(session.frame(), cells)?;
    for y in 0..cells.h {
        for x in 0..cells.w {
            let (at_x, at_y) = ((cells.x + x) as i32, (cells.y + y) as i32);
            if let Some(cell) = session.selection_preview_at(at_x, at_y) {
                grid.set(x as i32, y as i32, cell);
            }
        }
    }
    // The renderer draws documents: this one holds the piece alone, with the font that the
    // floating cells need.
    let font = session.selection_preview_font().clone();
    let mut shown = Document::new(cells.w, cells.h, font).ok()?;
    shown.palette = doc.palette.clone();
    *shown.cel_mut(0, 0)? = grid;
    let whole = CellRect {
        x: 0,
        y: 0,
        w: cells.w,
        h: cells.h,
    };
    render_reduced(&shown, 0, whole, display.shape, display.step)
        .ok()
        .map(|(_, _, image)| image)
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
    use crate::canvas::{Surface, show};
    use asciitect_core::{
        Button, Cell, CellRect, CellShape, Channel, ColorId, Document, Ink, Well,
    };
    use asciitect_io::default_font;
    use asciitect_render::{render_reduced, render_region_as};
    use eframe::egui::{self, Pos2};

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
            gesture(ui, &painter, image, editor, &mut sheet, false);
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
        let tall = asciitect_io::builtin_fonts().remove(1).1;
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

    /// What one frame of the canvas drew and sent to the graphics card.
    struct Frame {
        shapes: Vec<egui::epaint::ClippedShape>,
        uploads: Vec<(egui::TextureId, egui::epaint::ImageDelta)>,
    }

    impl Frame {
        /// The images the frame drew: the texture and where it lies on the screen.
        fn images(&self) -> Vec<(egui::TextureId, Rect)> {
            self.shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                        Some((mesh.texture_id, mesh.calc_bounds()))
                    }
                    _ => None,
                })
                .collect()
        }

        /// The textures the frame sent whole, of `size` pixels.
        fn uploaded(&self, size: [usize; 2]) -> Vec<(egui::TextureId, egui::ColorImage)> {
            self.uploads
                .iter()
                .filter(|(_, delta)| delta.pos.is_none() && delta.image.size() == size)
                .map(|(id, delta)| {
                    let egui::ImageData::Color(image) = &delta.image;
                    (*id, (**image).clone())
                })
                .collect()
        }
    }

    /// Runs one frame of the canvas of `editor` at its real size, in a window of 600 x 400
    /// points.
    fn run_frame(ctx: &egui::Context, editor: &mut Editor, surface: &mut Surface) -> Frame {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0))),
            ..egui::RawInput::default()
        };
        editor.fit_pending = false;
        let mut output = ctx.run_ui(input, |ui| show(ui, editor, surface, true));
        let frame = Frame {
            shapes: std::mem::take(&mut output.shapes),
            uploads: output
                .textures_delta
                .set
                .drain()
                .flat_map(|(id, deltas)| deltas.into_iter().map(move |delta| (id, delta)))
                .collect(),
        };
        output.drop_without_applying_deltas();
        frame
    }

    /// The pixels of `image` as the graphics card gets them.
    fn pixels_of(image: &asciitect_render::Image) -> Vec<Color32> {
        let size = [image.width as usize, image.height as usize];
        egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba).pixels
    }

    /// A drawing of 12 x 6 cells with a glyph in its first cell, copied and pasted to float over
    /// cell (4, 2).
    fn floating_cell() -> Editor {
        let mut editor = Editor::blank(12, 6).unwrap();
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        editor.session.tool = Tool::Select;
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        editor.session.copy();
        editor.session.paste(4, 2);
        assert!(editor.session.has_floating_selection());
        editor
    }

    /// How many pieces of 8 x 8 pixels `frames` frames of the canvas send to the graphics card.
    fn renders(
        ctx: &egui::Context,
        editor: &mut Editor,
        surface: &mut Surface,
        frames: usize,
    ) -> usize {
        (0..frames)
            .map(|_| run_frame(ctx, editor, surface).uploaded([8, 8]).len())
            .sum()
    }

    #[test]
    fn a_floating_selection_is_rendered_once_until_it_changes() {
        let ctx = egui::Context::default();
        let mut editor = floating_cell();
        let mut surface = Surface::default();
        // Its piece of the drawing is the cell it covers: 8 x 8 pixels.
        assert_eq!(
            renders(&ctx, &mut editor, &mut surface, 5),
            1,
            "five frames of the same selection"
        );
        editor.session.move_selection(1, 0);
        assert_eq!(
            renders(&ctx, &mut editor, &mut surface, 5),
            1,
            "one cell further, once more"
        );
        editor
            .session
            .set_palette_color(ColorId(1), Rgb::new(9, 9, 9));
        assert!(editor.session.has_floating_selection());
        assert_eq!(
            renders(&ctx, &mut editor, &mut surface, 5),
            1,
            "a color of the drawing changed under it"
        );
    }

    /// The shapes of a frame that shows a floating selection of `w` x `h` cells, pasted in a
    /// drawing of 30 x 12 cells.
    fn shapes_with_a_selection(w: u32, h: u32) -> usize {
        let mut editor = Editor::blank(30, 12).unwrap();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                editor.session.pointer_down(x, y);
                editor.session.pointer_up(x, y);
            }
        }
        editor.session.tool = Tool::Select;
        editor.session.pointer_down(0, 0);
        editor.session.pointer_drag(w as i32 - 1, h as i32 - 1);
        editor.session.pointer_up(w as i32 - 1, h as i32 - 1);
        editor.session.copy();
        editor.session.paste(5, 3);
        assert!(editor.session.has_floating_selection());
        let ctx = egui::Context::default();
        let mut surface = Surface::default();
        run_frame(&ctx, &mut editor, &mut surface);
        run_frame(&ctx, &mut editor, &mut surface).shapes.len()
    }

    #[test]
    fn the_shapes_of_a_floating_selection_do_not_depend_on_its_size() {
        assert_eq!(
            shapes_with_a_selection(2, 1),
            shapes_with_a_selection(20, 10)
        );
    }

    /// A drawing of 6 x 4 square cells of the odd font, a glyph in its first cell, copied whole
    /// and pasted to float from cell (1, 1).
    fn floating_square_drawing() -> Editor {
        let mut editor = Editor::new(Document::new(6, 4, odd_font()).unwrap());
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        editor.session.set_cell_shape(CellShape::Square);
        editor.session.select_all();
        editor.session.copy();
        editor.session.paste(1, 1);
        assert!(editor.session.has_floating_selection());
        editor
    }

    #[test]
    fn a_floating_selection_puts_its_glyphs_where_the_render_does() {
        let ctx = egui::Context::default();
        let mut editor = floating_square_drawing();
        let mut committed = floating_square_drawing();
        committed.session.commit_floating();
        let frame = run_frame(&ctx, &mut editor, &mut Surface::default());
        // Square cells of 16 pixels: the drawing is 96 x 64, and the selection shows the 5 x 3
        // cells from (1, 1) that the canvas holds of it.
        let piece = CellRect {
            x: 1,
            y: 1,
            w: 5,
            h: 3,
        };
        let expected =
            render_region_as(committed.session.doc(), 0, piece, CellShape::Square, 1).unwrap();
        let [(texture, sent)] = frame.uploaded([80, 48]).try_into().expect("one piece");
        assert_eq!(sent.pixels, pixels_of(&expected));
        let [(_, canvas)] = frame.uploaded([96, 64]).try_into().expect("the canvas");
        assert_eq!(canvas.size, [96, 64]);
        let drawn: Vec<_> = frame.images();
        let image = drawn
            .iter()
            .find(|(_, rect)| rect.size() == vec2(96.0, 64.0))
            .expect("the canvas is drawn")
            .1;
        let (_, at) = drawn.iter().find(|(id, _)| *id == texture).unwrap();
        assert_eq!(*at, view::cells_rect(image, 6, 4, 1, 1, 5, 3));
    }

    #[test]
    fn a_reduced_canvas_draws_the_selection_in_the_blocks_of_the_canvas() {
        // 257 columns of 8 pixels are wider than the 2048 pixels a texture is assumed to hold:
        // the canvas is shown reduced by 2.
        let floating = || {
            let mut editor = Editor::blank(257, 4).unwrap();
            editor.session.pointer_down(0, 0);
            editor.session.pointer_up(0, 0);
            editor.session.tool = Tool::Select;
            editor.session.pointer_down(0, 0);
            editor.session.pointer_up(0, 0);
            editor.session.copy();
            editor.session.paste(101, 1);
            editor
        };
        let ctx = egui::Context::default();
        let mut editor = floating();
        let mut committed = floating();
        committed.session.commit_floating();
        let frame = run_frame(&ctx, &mut editor, &mut Surface::default());
        assert_eq!(frame.uploaded([1028, 16]).len(), 1, "the canvas, reduced");
        // The cell is in the middle of a block of 2 by 2 cells: the piece takes the whole block,
        // so that its pixels are those the canvas has there.
        let block = CellRect {
            x: 100,
            y: 0,
            w: 2,
            h: 2,
        };
        let (_, _, expected) =
            render_reduced(committed.session.doc(), 0, block, CellShape::Native, 2).unwrap();
        let [(_, sent)] = frame.uploaded([8, 8]).try_into().expect("one piece");
        assert_eq!(sent.pixels, pixels_of(&expected));
    }

    #[test]
    fn a_transparent_selection_shows_the_checkerboard_under_it() {
        let ctx = egui::Context::default();
        let mut editor = floating_cell();
        let mut surface = Surface::default();
        surface.transparency = true;
        let frame = run_frame(&ctx, &mut editor, &mut surface);
        let [(checker, _)] = frame.uploaded([2, 2]).try_into().expect("the checkerboard");
        let [(piece, _)] = frame.uploaded([8, 8]).try_into().expect("one piece");
        let drawn = frame.images();
        let cell = drawn.iter().find(|(id, _)| *id == piece).unwrap().1;
        assert!(
            drawn.contains(&(checker, cell)),
            "one checkerboard under the whole piece"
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
}
