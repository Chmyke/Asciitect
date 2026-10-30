//! ROLE: Draw the floating selection once into textures, and again only when what they show
//! changes.
//! INVARIANTS: What the textures cover is what a cell-by-cell drawing would cover: the cells the
//! selection changes, and no others, so that what lies under the rest of its box (the onion skin)
//! is untouched. The cost of a frame does not depend on the size of the selection.

use asciitect_core::{CellRect, Dirty, Document, Font, Grid, Outline, Region, Session, ViewId};
use asciitect_render::{Image, render_reduced};
use eframe::egui::{Color32, Context, Painter, Rect, TextureHandle, TextureOptions, pos2, vec2};

use crate::frame::{Display, color_image};
use crate::reference::Ground;
use crate::view;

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
    /// The session's count of changes of the floating content: a flip keeps the outline and
    /// still changes what is in it.
    revision: u64,
    /// The cells of the destination and of the source that are in sight, whole blocks of the
    /// texture each, or `None` where none is.
    visible: [Option<CellRect>; 2],
    layer: usize,
    frame: usize,
    display: Display,
    options: TextureOptions,
    font: SameFont,
}

/// The cells of the selection that lie in one rectangle of the canvas, drawn.
struct Piece {
    /// The rectangle of the canvas that the texture is of.
    cells: CellRect,
    /// The cells of `cells` that the selection changes, as the canvas draws them: what is not
    /// theirs is clear.
    texture: TextureHandle,
    /// Runs of cells, one row each, that the selection changes and that have no background of
    /// their own: the ground shows through them, over what the canvas holds.
    backing: Vec<CellRect>,
}

struct Drawn {
    key: FloatingKey,
    /// The destination's piece, then the source's.
    pieces: [Option<Piece>; 2],
}

/// The floating selection, drawn into textures that stay as they are until what they show
/// changes. Moving it never draws a cell at a time: a piece of the canvas under the destination
/// and one under the source are drawn as the canvas draws its texture, with the floating cells
/// in place.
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

    /// Draws the floating selection where the canvas, drawn in `image` with the cells of
    /// `display` and the filters of `options` of its texture, has its cells. What is drawn
    /// covers what the canvas shows under the cells that change, and only these; `ground` shows
    /// under those that have no background.
    pub fn paint(
        &mut self,
        painter: &Painter,
        image: Rect,
        session: &Session,
        display: Display,
        options: TextureOptions,
        ground: &Ground,
    ) {
        // Where the screen shows them: moved with the layer.
        let shown = |region: Region| {
            let bounds = region.bounds();
            let (x, y) = super::on_screen(session, (bounds.x, bounds.y));
            Outline { x, y, ..bounds }
        };
        let Some(outline) = session
            .selection_outline()
            .filter(|_| session.has_floating_selection())
            .map(shown)
        else {
            self.drawn = None;
            return;
        };
        let doc = session.doc();
        let (cols, rows) = (doc.cols(), doc.rows());
        let in_sight = image.intersect(painter.clip_rect());
        let source = session.selection_source_outline().map(shown);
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
            revision: session.floating_revision(),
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
        let at = |cells: CellRect| {
            let (x, y) = (cells.x as i32, cells.y as i32);
            view::cells_rect(image, cols, rows, x, y, cells.w, cells.h)
        };
        for piece in drawn.pieces.iter().flatten() {
            let backing: Vec<Rect> = piece.backing.iter().map(|run| at(*run)).collect();
            ground.paint_all(painter, &backing);
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(piece.texture.id(), at(piece.cells), whole, Color32::WHITE);
        }
    }

    /// Draws the pieces again for `key`, in the same textures where there are some.
    fn refresh(&mut self, ctx: &Context, session: &Session, key: FloatingKey) {
        let old = self.drawn.take().map(|drawn| drawn.pieces);
        let mut pieces: [Option<Piece>; 2] = Default::default();
        for (index, cells) in key.visible.into_iter().enumerate() {
            let texture = old
                .as_ref()
                .and_then(|old| old[index].as_ref())
                .map(|piece| piece.texture.clone());
            pieces[index] = cells.map(|cells| {
                let (image, backing) = render_piece(session, cells, key.display);
                let image = color_image(&image);
                let texture = match texture {
                    Some(mut texture) => {
                        texture.set(image, key.options);
                        texture
                    }
                    // text-ok: the name of the texture
                    None => ctx.load_texture("floating-selection", image, key.options),
                };
                Piece {
                    cells,
                    texture,
                    backing,
                }
            });
        }
        self.drawn = Some(Drawn { key, pieces });
        self.stale = false;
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

/// The cells of `cells`, a non-empty rectangle of the canvas, that the floating selection
/// changes, drawn as the canvas draws its texture and clear everywhere else; and the runs of
/// them that have no background of their own.
///
/// It cannot fail: a rectangle of the canvas is a size a document can have, a document has the
/// layer and the frame it is read at, and a piece is smaller than the canvas texture, which
/// `frame::display` makes fit in what the renderer accepts.
fn render_piece(session: &Session, cells: CellRect, display: Display) -> (Image, Vec<CellRect>) {
    let doc = session.doc();
    let mut grid = Grid::new(cells.w, cells.h);
    let mut backing: Vec<CellRect> = Vec::new();
    // The layers placed once for the piece, not once per cell.
    let preview = session.selection_preview();
    for y in cells.y..cells.y + cells.h {
        for x in cells.x..cells.x + cells.w {
            let Some(cell) = preview
                .as_ref()
                .and_then(|preview| preview.at(x as i32, y as i32))
            else {
                continue;
            };
            grid.set((x - cells.x) as i32, (y - cells.y) as i32, cell);
            if cell.bg.and_then(|id| doc.palette.get(id)).is_none() {
                match backing.last_mut() {
                    Some(run) if run.y == y && run.x + run.w == x => run.w += 1,
                    _ => backing.push(CellRect { x, y, w: 1, h: 1 }),
                }
            }
        }
    }
    // The renderer draws documents: this one holds the piece alone, with the font that the
    // floating cells need.
    let font = session.selection_preview_font().clone();
    let mut shown = Document::new(cells.w, cells.h, font).expect("a rectangle of the canvas");
    shown.palette = session.selection_preview_palette().into_owned();
    *shown
        .cel_mut(0, 0)
        .expect("a document has a layer and a frame") = grid;
    let whole = CellRect {
        x: 0,
        y: 0,
        w: cells.w,
        h: cells.h,
    };
    let (_, _, image) = render_reduced(&shown, 0, whole, display.shape, display.step)
        .expect("a piece of the canvas fits the renderer");
    (image, backing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::display;
    use crate::theme;
    use asciitect_core::{CellGeometry, CellShape, ColorId, Rgb, TextShape, Tool, Turn, Well};
    use asciitect_io::default_font;
    use eframe::egui::{self, Mesh, Pos2, Shape, epaint};
    use std::sync::Arc;

    /// Where the top-left corner of the drawing lies on the screen of these tests.
    const ORIGIN: Pos2 = pos2(10.0, 10.0);

    /// What one frame drew and sent to the graphics card.
    struct Frame {
        shapes: Vec<epaint::ClippedShape>,
        uploads: Vec<(egui::TextureId, epaint::ImageDelta)>,
    }

    impl Frame {
        /// The meshes the frame drew, in the order it drew them.
        fn meshes(&self) -> Vec<Arc<Mesh>> {
            self.shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    Shape::Mesh(mesh) => Some(mesh.clone()),
                    _ => None,
                })
                .collect()
        }

        /// The meshes that draw a texture of their own: the pieces.
        fn images(&self) -> Vec<(egui::TextureId, Rect)> {
            self.meshes()
                .iter()
                .filter(|mesh| mesh.texture_id != egui::TextureId::default())
                .map(|mesh| (mesh.texture_id, mesh.calc_bounds()))
                .collect()
        }

        /// The textures sent whole, of `size` pixels.
        fn uploaded(&self, size: [usize; 2]) -> Vec<egui::TextureId> {
            self.uploads
                .iter()
                .filter(|(_, delta)| delta.pos.is_none() && delta.image.size() == size)
                .map(|(id, _)| *id)
                .collect()
        }

        /// The pixels sent to the texture `texture`.
        fn pixels(&self, texture: egui::TextureId) -> Vec<Color32> {
            let (_, delta) = self
                .uploads
                .iter()
                .rfind(|(id, delta)| *id == texture && delta.pos.is_none())
                .expect("the texture was sent");
            let egui::ImageData::Color(image) = &delta.image;
            image.pixels.clone()
        }
    }

    /// A screen on which a session's floating selection is drawn, frame after frame.
    struct Stage {
        ctx: egui::Context,
        floating: Floating,
        /// The largest texture of the graphics card.
        max_side: u32,
    }

    impl Stage {
        fn new() -> Self {
            Self::with_largest_texture(u32::MAX)
        }

        fn with_largest_texture(max_side: u32) -> Self {
            Self {
                ctx: egui::Context::default(),
                floating: Floating::default(),
                max_side,
            }
        }

        /// One frame, the drawing at the real size of its pixels.
        fn frame(&mut self, session: &mut Session, transparency: bool) -> Frame {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(3000.0, 400.0))),
                ..egui::RawInput::default()
            };
            let (floating, max_side) = (&mut self.floating, self.max_side);
            let mut output = self.ctx.run_ui(input, |ui| {
                floating.sync(session);
                let doc = session.doc();
                let shown = display(doc, doc.cell_shape(), max_side);
                let size = vec2(shown.size.0 as f32, shown.size.1 as f32);
                let image = Rect::from_min_size(ORIGIN, size);
                let options = TextureOptions::NEAREST;
                let ground = Ground {
                    transparency,
                    reference: None,
                };
                floating.paint(ui.painter(), image, session, shown, options, &ground);
            });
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

        /// How many pieces of `size` pixels `frames` frames send to the graphics card.
        fn renders(&mut self, session: &mut Session, frames: usize, size: [usize; 2]) -> usize {
            (0..frames)
                .map(|_| self.frame(session, false).uploaded(size).len())
                .sum()
        }
    }

    /// Paints the brush's glyph in the cell (`x`, `y`).
    fn paint_cell(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    /// Selects the cells from `from` to `to` with the select tool.
    fn select(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.tool = Tool::Select;
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    /// A drawing of 12 x 6 cells with a glyph in its first cell, copied and pasted to float
    /// over cell (4, 2).
    fn floating_cell() -> Session {
        let mut session = Session::new(Document::new(12, 6, default_font()).unwrap());
        paint_cell(&mut session, 0, 0);
        select(&mut session, (0, 0), (0, 0));
        session.copy();
        session.paste(4, 2);
        assert!(session.has_floating_selection());
        session
    }

    #[test]
    fn a_floating_selection_is_rendered_once_until_it_changes() {
        let mut session = floating_cell();
        let mut stage = Stage::new();
        // Its piece of the drawing is the cell it covers: 8 x 8 pixels.
        let size = [8, 8];
        assert_eq!(
            stage.renders(&mut session, 5, size),
            1,
            "five frames of the same selection"
        );
        session.move_selection(1, 0);
        assert_eq!(
            stage.renders(&mut session, 5, size),
            1,
            "one cell further, once more"
        );
        session.set_palette_color(ColorId(1), Rgb::new(9, 9, 9));
        assert!(session.has_floating_selection());
        assert_eq!(
            stage.renders(&mut session, 5, size),
            1,
            "a color of the drawing changed under it"
        );
    }

    #[test]
    fn nothing_is_drawn_without_a_floating_selection() {
        let mut session = floating_cell();
        let mut stage = Stage::new();
        assert!(!stage.frame(&mut session, false).shapes.is_empty());
        session.clear_selection();
        assert!(!session.has_floating_selection());
        assert!(stage.frame(&mut session, false).shapes.is_empty());
    }

    /// The shapes of a frame that shows a floating selection of `w` x `h` cells, pasted in a
    /// drawing of 30 x 12 cells.
    fn shapes_with_a_selection(w: i32, h: i32) -> usize {
        let mut session = Session::new(Document::new(30, 12, default_font()).unwrap());
        for y in 0..h {
            for x in 0..w {
                paint_cell(&mut session, x, y);
            }
        }
        select(&mut session, (0, 0), (w - 1, h - 1));
        session.copy();
        session.paste(5, 3);
        assert!(session.has_floating_selection());
        let mut stage = Stage::new();
        stage.frame(&mut session, false);
        stage.frame(&mut session, false).shapes.len()
    }

    #[test]
    fn the_shapes_of_a_floating_selection_do_not_depend_on_its_size() {
        // A backing and an image.
        assert_eq!(shapes_with_a_selection(2, 1), 2);
        assert_eq!(shapes_with_a_selection(20, 10), 2);
    }

    /// Checks every piece `frame` drew against `committed`, the drawing once the floating
    /// selection of `floating` is placed: the cells that the selection changes are those of the
    /// committed drawing, the others are clear. The pieces are of the cells of the drawing
    /// `floating`, reduced by `step`.
    fn assert_pieces_match(frame: &Frame, floating: &Session, committed: &Session, step: u32) {
        let doc = committed.doc();
        let geometry = CellGeometry::of(&doc.font, doc.cell_shape());
        let (cell_w, cell_h) = (geometry.cell_w, geometry.cell_h);
        for (texture, rect) in frame.images() {
            let cells = CellRect {
                x: ((rect.min.x - ORIGIN.x) / cell_w as f32).round() as u32,
                y: ((rect.min.y - ORIGIN.y) / cell_h as f32).round() as u32,
                w: (rect.width() / cell_w as f32).round() as u32,
                h: (rect.height() / cell_h as f32).round() as u32,
            };
            let (_, _, placed) = render_reduced(doc, 0, cells, doc.cell_shape(), step).unwrap();
            let placed = color_image(&placed).pixels;
            let sent = frame.pixels(texture);
            assert_eq!(sent.len(), placed.len(), "{cells:?}");
            let width = (cells.w * cell_w).div_ceil(step);
            for (index, (got, placed)) in sent.iter().zip(placed).enumerate() {
                let (px, py) = (index as u32 % width, index as u32 / width);
                let x = cells.x + (px * step) / cell_w;
                let y = cells.y + (py * step) / cell_h;
                let changed = floating.selection_preview_at(x as i32, y as i32).is_some();
                let wanted = if changed {
                    placed
                } else {
                    Color32::TRANSPARENT
                };
                assert_eq!(*got, wanted, "pixel ({px}, {py}) of the piece {cells:?}");
            }
        }
    }

    /// `floating` and a copy of it whose selection is placed.
    fn with_its_committed_copy(make: impl Fn() -> Session) -> (Session, Session) {
        let mut committed = make();
        committed.commit_floating();
        (make(), committed)
    }

    /// A drawing of 6 x 4 square cells of the 8 x 16 font, a glyph in its first cell, copied
    /// whole and pasted to float from cell (1, 1).
    fn floating_square_drawing() -> Session {
        let font = crate::test_fonts::tall_font();
        let mut session = Session::new(Document::new(6, 4, font).unwrap());
        paint_cell(&mut session, 0, 0);
        session.set_cell_shape(CellShape::Square);
        session.select_all();
        session.copy();
        session.paste(1, 1);
        assert!(session.has_floating_selection());
        session
    }

    #[test]
    fn a_floating_selection_puts_its_glyphs_where_the_render_does() {
        let (mut floating, committed) = with_its_committed_copy(floating_square_drawing);
        let frame = Stage::new().frame(&mut floating, false);
        assert_eq!(frame.images().len(), 1);
        assert_pieces_match(&frame, &floating, &committed, 1);
        // The 5 x 3 cells from (1, 1) that the canvas holds of the paste, as squares of 16.
        let (_, rect) = frame.images()[0];
        assert_eq!(rect.min, ORIGIN + vec2(16.0, 16.0));
        assert_eq!(rect.size(), vec2(5.0 * 16.0, 3.0 * 16.0));
    }

    /// A drawing of 12 x 6 cells with a slash in its first cell, the two cells from there copied
    /// and pasted to float from cell (4, 2).
    fn floating_slash() -> Session {
        let mut session = Session::new(Document::new(12, 6, default_font()).unwrap());
        let slash = session.doc().font.by_char('/').unwrap();
        session.brush.glyph = Some(slash);
        paint_cell(&mut session, 0, 0);
        select(&mut session, (0, 0), (1, 0));
        session.copy();
        session.paste(4, 2);
        assert!(session.has_floating_selection());
        session
    }

    #[test]
    fn turning_a_floating_selection_draws_it_again_as_the_turn_lays_it() {
        let mut floating = floating_slash();
        let mut committed = floating_slash();
        let mut stage = Stage::new();
        // Two cells of 8 x 8 pixels, the glyph in the left one.
        let size = [16, 8];
        assert_eq!(stage.renders(&mut floating, 3, size), 1);
        floating.turn_selection(Turn::FlipHorizontal);
        committed.turn_selection(Turn::FlipHorizontal);
        committed.commit_floating();
        assert!(
            floating.has_floating_selection(),
            "the turn leaves it floating"
        );
        let frame = stage.frame(&mut floating, false);
        assert_eq!(frame.uploaded(size).len(), 1, "drawn again after the flip");
        assert_pieces_match(&frame, &floating, &committed, 1);
        assert_eq!(stage.renders(&mut floating, 3, size), 0, "and then kept");
    }

    /// A drawing of 12 x 6 cells with glyphs in (1, 1), (2, 1) and (1, 2), and the 2 x 2 cells
    /// from (1, 1) lifted by a click inside them and dragged to `to`, the button still down.
    fn lifted_selection(to: (i32, i32)) -> Session {
        let mut session = Session::new(Document::new(12, 6, default_font()).unwrap());
        for (x, y) in [(1, 1), (2, 1), (1, 2)] {
            paint_cell(&mut session, x, y);
        }
        select(&mut session, (1, 1), (2, 2));
        session.pointer_down(1, 1);
        session.pointer_drag(to.0, to.1);
        assert!(session.has_floating_selection());
        assert!(session.selection_source_outline().is_some());
        session
    }

    #[test]
    fn a_moved_selection_draws_the_cells_it_leaves_and_the_cells_it_covers() {
        // One cell right, over its own source; and far from it, over a source of its own.
        for to in [(2, 1), (8, 4)] {
            let (mut floating, mut committed) = (lifted_selection(to), lifted_selection(to));
            committed.pointer_up(to.0, to.1);
            assert!(!committed.has_floating_selection());
            let frame = Stage::new().frame(&mut floating, false);
            assert_eq!(
                frame.images().len(),
                2,
                "the destination and the source: {to:?}"
            );
            assert_pieces_match(&frame, &floating, &committed, 1);
        }
    }

    #[test]
    fn a_reduced_canvas_draws_the_selection_in_the_blocks_of_the_canvas() {
        // 257 columns of 8 pixels are wider than the 2048 pixels a texture is assumed to hold:
        // the canvas is shown reduced by 2.
        let make = || {
            let mut session = Session::new(Document::new(257, 4, default_font()).unwrap());
            paint_cell(&mut session, 0, 0);
            select(&mut session, (0, 0), (0, 0));
            session.copy();
            session.paste(101, 1);
            session
        };
        let (mut floating, committed) = with_its_committed_copy(make);
        let mut stage = Stage::with_largest_texture(2048);
        let frame = stage.frame(&mut floating, false);
        // The cell is in the middle of a block of 2 by 2 cells: the piece takes the whole block,
        // so that its pixels are those the canvas has there.
        let [(_, rect)] = frame.images().try_into().expect("one piece");
        assert_eq!(rect.min, ORIGIN + vec2(800.0, 0.0));
        assert_eq!(rect.size(), vec2(16.0, 16.0));
        assert_pieces_match(&frame, &floating, &committed, 2);
    }

    /// Whether the meshes cover `point`. Their rectangles are upright.
    fn covers(meshes: &[Arc<Mesh>], point: Pos2) -> bool {
        meshes.iter().any(|mesh| {
            mesh.indices.chunks(3).any(|triangle| {
                let corners: Vec<_> = triangle
                    .iter()
                    .map(|&corner| mesh.vertices[corner as usize].pos)
                    .collect();
                Rect::from_points(&corners).contains(point)
            })
        })
    }

    /// The middle of cell (`x`, `y`) of the 8 x 8 cells of these tests.
    fn middle_of(x: i32, y: i32) -> Pos2 {
        ORIGIN + vec2(x as f32 * 8.0 + 4.0, y as f32 * 8.0 + 4.0)
    }

    /// A clip of three cells in a row, with a glyph in the first, none in the second and a
    /// glyph on a background in the third, pasted to float from cell (4, 2), over a glyph of the
    /// drawing in the middle cell.
    fn sparse_selection() -> Session {
        let mut session = Session::new(Document::new(12, 6, default_font()).unwrap());
        paint_cell(&mut session, 0, 0);
        paint_cell(&mut session, 5, 2);
        session.brush.bg = Some(ColorId(3));
        paint_cell(&mut session, 2, 0);
        select(&mut session, (0, 0), (2, 0));
        session.copy();
        session.paste(4, 2);
        session
    }

    #[test]
    fn the_selection_covers_only_the_cells_it_changes() {
        let mut session = sparse_selection();
        let frame = Stage::new().frame(&mut session, false);
        let [(texture, rect)] = frame.images().try_into().expect("one piece");
        // The piece is a box of the three cells: the onion skin shows through the middle one.
        assert_eq!(
            rect,
            Rect::from_min_size(middle_of(4, 2) - vec2(4.0, 4.0), vec2(24.0, 8.0))
        );
        let pixels = frame.pixels(texture);
        let opaque = |cell: usize| {
            (0..8)
                .flat_map(|row| (0..8).map(move |column| row * 24 + cell * 8 + column))
                .filter(|&index| pixels[index].a() == 255)
                .count()
        };
        assert!(opaque(0) > 0, "the glyph of the first");
        assert_eq!(
            opaque(1),
            0,
            "nothing of the glyph that the selection leaves where it is"
        );
        assert_eq!(opaque(2), 64, "the background of the third");
        // The ground, under what is transparent of the first only.
        let meshes = frame.meshes();
        let [ground, _] = meshes.as_slice() else {
            panic!("a backing and an image");
        };
        let ground = std::slice::from_ref(ground);
        assert!(covers(ground, middle_of(4, 2)));
        assert!(!covers(ground, middle_of(5, 2)), "the cell it leaves alone");
        assert!(
            !covers(ground, middle_of(6, 2)),
            "a background covers by itself"
        );
    }

    #[test]
    fn the_ground_is_drawn_before_the_piece_that_it_lies_under() {
        let mut session = sparse_selection();
        let mut stage = Stage::new();
        for transparency in [false, true] {
            let frame = stage.frame(&mut session, transparency);
            let meshes = frame.meshes();
            let [ground, piece] = meshes.as_slice() else {
                panic!("a backing, then an image");
            };
            assert_ne!(piece.texture_id, egui::TextureId::default());
            if transparency {
                let [checker] = frame.uploaded([2, 2]).try_into().expect("the checkerboard");
                assert_eq!(ground.texture_id, checker);
            } else {
                assert_eq!(ground.texture_id, egui::TextureId::default());
                assert!(
                    ground
                        .vertices
                        .iter()
                        .all(|vertex| vertex.color == theme::CARD)
                );
            }
        }
    }

    #[test]
    fn big_letters_show_a_free_brush_color_before_it_joins_the_palette() {
        let free = Rgb::new(3, 251, 17);
        let mut session = Session::new(Document::new(12, 6, default_font()).unwrap());
        session.set_tool(Tool::Text);
        session.set_text_shape(TextShape::Big);
        session.set_free_color(Well::Glyph, free);
        let colors = session.doc().palette.len();
        paint_cell(&mut session, 2, 1);
        session.preview_big_text(&["#".to_owned()]);
        let frame = Stage::new().frame(&mut session, false);
        let [(texture, _)] = frame.images().try_into().expect("one piece");
        let lit = Color32::from_rgb(free.r, free.g, free.b);
        assert!(frame.pixels(texture).contains(&lit), "the free color shows");
        assert_eq!(session.doc().palette.len(), colors, "and waits for Place");
    }

    #[test]
    fn the_transparency_swaps_the_ground_and_draws_no_piece_again() {
        let mut session = sparse_selection();
        let mut stage = Stage::new();
        let ground_of = |frame: &Frame| frame.meshes()[0].texture_id;
        let first = stage.frame(&mut session, false);
        assert_eq!(first.uploaded([24, 8]).len(), 1);
        assert_eq!(ground_of(&first), egui::TextureId::default());
        let on = stage.frame(&mut session, true);
        assert_eq!(on.uploaded([24, 8]).len(), 0, "the piece stays as it was");
        let [checker] = on.uploaded([2, 2]).try_into().expect("the checkerboard");
        assert_eq!(ground_of(&on), checker);
        let off = stage.frame(&mut session, false);
        assert_eq!(off.uploaded([24, 8]).len(), 0);
        assert_eq!(ground_of(&off), egui::TextureId::default());
        let again = stage.frame(&mut session, true);
        assert_eq!(again.uploaded([2, 2]).len(), 0, "the checkerboard is kept");
        assert_eq!(ground_of(&again), checker);
    }
}
