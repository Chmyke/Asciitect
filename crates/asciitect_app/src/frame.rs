//! What to send to the screen after an edit: the whole frame, or only what changed.

use asciitect_core::{CellGeometry, CellRect, CellShape, Dirty, Document};
use asciitect_render::{Image, render_reduced_only, render_region_only};
use eframe::egui::ColorImage;

/// `image` as a graphics card gets it.
pub fn color_image(image: &Image) -> ColorImage {
    let size = [image.width as usize, image.height as usize];
    ColorImage::from_rgba_unmultiplied(size, &image.rgba)
}

#[derive(Debug, PartialEq, Eq)]
pub enum Update {
    Nothing,
    /// Replaces the whole image.
    Full(Image),
    /// Replaces the pixels whose top-left corner is at `(x, y)`.
    Patch {
        x: u32,
        y: u32,
        image: Image,
    },
    /// Replaces several disjoint regions in the existing image.
    Patches(Vec<Patch>),
}

#[derive(Debug, PartialEq, Eq)]
pub struct Patch {
    pub x: u32,
    pub y: u32,
    pub image: Image,
}

/// Most pixels a texture of the drawing holds (128 MiB): past it the canvas, the onion skin and
/// the preview show the drawing reduced, so that a large canvas does not exhaust the graphics
/// memory of a page.
pub const DISPLAY_PIXELS: u64 = 1 << 25;

/// How a frame is shown: the shape of its cells, its size in pixels at scale 1, which the canvas
/// lays out, and the reduction of its texture, one texture pixel per `step` by `step` of them.
/// A texture drawn for one `Display` is drawn again for any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Display {
    pub shape: CellShape,
    pub size: (u32, u32),
    pub step: u32,
}

impl Display {
    /// The texture's size in pixels.
    pub fn texture(self) -> (u32, u32) {
        (
            self.size.0.div_ceil(self.step),
            self.size.1.div_ceil(self.step),
        )
    }
}

/// How `doc` is shown with cells of `shape`: whole when it fits `DISPLAY_PIXELS` and a texture
/// side of `max_side`, reduced by the smallest step that makes it fit otherwise.
pub fn display(doc: &Document, shape: CellShape, max_side: u32) -> Display {
    let (width, height) = CellGeometry::of(&doc.font, shape).image_size(doc.cols(), doc.rows());
    // At most 1024 cells of 64 pixels a side: it fits.
    let size = (width as u32, height as u32);
    let max_side = max_side.max(1);
    let mut display = Display {
        shape,
        size,
        step: 1,
    };
    loop {
        let (w, h) = display.texture();
        if w <= max_side && h <= max_side && u64::from(w) * u64::from(h) <= DISPLAY_PIXELS {
            return display;
        }
        display.step += 1;
    }
}

/// The pixels to refresh for `dirty` in a texture of cells of `shape`, reduced by `step`, or
/// `None` when the frame cannot be rendered.
pub fn update_for(
    doc: &Document,
    shape: CellShape,
    frame: usize,
    dirty: Dirty,
    step: u32,
) -> Option<Update> {
    update_for_only(doc, shape, frame, dirty, step, None, None)
}

/// `update_for` with the layer `only` alone when it is `Some`, whatever its eye says: what the
/// canvas shows of a layer in solo; and layer `still` without its motion effects, as the canvas
/// shows the current layer under a gesture. Only the cells of `dirty` are read, and nothing is
/// copied.
pub fn update_for_only(
    doc: &Document,
    shape: CellShape,
    frame: usize,
    dirty: Dirty,
    step: u32,
    only: Option<usize>,
    still: Option<usize>,
) -> Option<Update> {
    if step > 1 {
        return reduced_update(doc, shape, frame, dirty, step, only, still);
    }
    let geometry = CellGeometry::of(&doc.font, shape);
    let patch = |rect: CellRect| {
        Some(Patch {
            x: rect.x * geometry.cell_w,
            y: rect.y * geometry.cell_h,
            image: render_region_only(doc, frame, rect, shape, 1, only, still).ok()?,
        })
    };
    match dirty {
        Dirty::None => Some(Update::Nothing),
        Dirty::All => render_region_only(doc, frame, whole(doc), shape, 1, only, still)
            .ok()
            .map(Update::Full),
        Dirty::Cells(rect) => {
            let Patch { x, y, image } = patch(rect)?;
            Some(Update::Patch { x, y, image })
        }
        Dirty::Tiles(_) => {
            let patches = dirty
                .regions(doc.cols(), doc.rows())
                .map(patch)
                .collect::<Option<Vec<_>>>()?;
            Some(Update::Patches(patches))
        }
    }
}

/// `update_for` of a reduced texture: the blocks that touch what changed.
fn reduced_update(
    doc: &Document,
    shape: CellShape,
    frame: usize,
    dirty: Dirty,
    step: u32,
    only: Option<usize>,
    still: Option<usize>,
) -> Option<Update> {
    match dirty {
        Dirty::None => Some(Update::Nothing),
        Dirty::All => render_reduced_only(doc, frame, whole(doc), shape, step, only, still)
            .ok()
            .map(|(_, _, image)| Update::Full(image)),
        Dirty::Cells(_) | Dirty::Tiles(_) => {
            let patches = dirty
                .regions(doc.cols(), doc.rows())
                .map(|rect| {
                    let (x, y, image) =
                        render_reduced_only(doc, frame, rect, shape, step, only, still).ok()?;
                    Some(Patch { x, y, image })
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Update::Patches(patches))
        }
    }
}

/// Every cell of `doc`.
fn whole(doc: &Document) -> CellRect {
    CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_fonts::tall_font;
    use asciitect_core::{CellShape, ColorId, Font, Rgb, Session, Tool};
    use asciitect_io::default_font;
    use asciitect_render::{render_frame, render_reduced, render_region_as};

    fn session() -> Session {
        Session::new(Document::new(6, 4, default_font()).unwrap())
    }

    /// Applies an update to a copy of the screen, the way the texture does.
    fn apply(screen: &mut Image, update: Update) {
        match update {
            Update::Nothing => {}
            Update::Full(image) => *screen = image,
            Update::Patches(patches) => {
                for Patch { x, y, image } in patches {
                    apply(screen, Update::Patch { x, y, image });
                }
            }
            Update::Patch { x, y, image } => {
                let row = image.width as usize * 4;
                for line in 0..image.height as usize {
                    let to = ((y as usize + line) * screen.width as usize + x as usize) * 4;
                    let from = line * row;
                    screen.rgba[to..to + row].copy_from_slice(&image.rgba[from..from + row]);
                }
            }
        }
    }

    /// Sends the session's pending changes to `screen` and checks it against a full render.
    fn refresh(session: &mut Session, screen: &mut Image) {
        let dirty = session.take_dirty();
        let update =
            update_for(session.doc(), CellShape::Native, session.frame(), dirty, 1).unwrap();
        apply(screen, update);
        assert_eq!(*screen, render_frame(session.doc(), 0, 1).unwrap());
    }

    fn stroke(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    #[test]
    fn updates_keep_the_screen_equal_to_a_full_render() {
        let mut s = session();
        let mut screen = Image {
            width: 0,
            height: 0,
            rgba: Vec::new(),
        };
        refresh(&mut s, &mut screen);
        assert_eq!((screen.width, screen.height), (48, 32));
        stroke(&mut s, (1, 1), (4, 2));
        refresh(&mut s, &mut screen);
        s.tool = Tool::Pencil;
        s.brush.bg = Some(ColorId(1));
        stroke(&mut s, (0, 3), (5, 0));
        refresh(&mut s, &mut screen);
        s.undo();
        refresh(&mut s, &mut screen);
        s.set_palette_color(ColorId(15), Rgb::new(255, 0, 0));
        refresh(&mut s, &mut screen);
        s.tool = Tool::Fill;
        stroke(&mut s, (0, 0), (0, 0));
        refresh(&mut s, &mut screen);
        refresh(&mut s, &mut screen);
    }

    #[test]
    fn a_patch_covers_only_the_touched_cells() {
        let mut s = session();
        s.take_dirty();
        stroke(&mut s, (2, 1), (2, 1));
        let dirty = s.take_dirty();
        let update = update_for(s.doc(), CellShape::Native, 0, dirty, 1).unwrap();
        let Update::Patch { x, y, image } = update else {
            panic!("expected a patch, got {update:?}");
        };
        assert_eq!((x, y, image.width, image.height), (16, 8, 8, 8));
    }

    /// An empty 6 x 4 drawing in the built-in 8 x 16 font, its cells of `shape`.
    fn tall_drawing(shape: CellShape) -> Session {
        let mut session = Session::new(Document::new(6, 4, tall_font()).unwrap());
        session.brush.bg = Some(ColorId(1));
        session.set_cell_shape(shape);
        session.take_dirty();
        session
    }

    #[test]
    fn a_square_drawing_is_shown_with_square_cells() {
        let mut session = tall_drawing(CellShape::Square);
        stroke(&mut session, (1, 1), (1, 1));
        let shown = display(session.doc(), CellShape::Square, u32::MAX);
        assert_eq!((shown.size, shown.step), ((96, 64), 1));
        let update = update_for(session.doc(), CellShape::Square, 0, Dirty::All, 1).unwrap();
        let Update::Full(image) = update else {
            panic!("expected the whole image");
        };
        let expected = render_frame(session.doc(), 0, 1).unwrap();
        assert_eq!((image.width, image.height), (96, 64));
        assert!(
            image.rgba.iter().any(|&byte| byte != 0),
            "something is drawn"
        );
        assert!(image == expected, "the frame as the drawing renders it");
    }

    #[test]
    fn a_patch_lands_on_square_cells() {
        let mut session = tall_drawing(CellShape::Square);
        stroke(&mut session, (1, 1), (1, 1));
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), CellShape::Square, 0, dirty, 1).unwrap();
        let Update::Patch { x, y, image } = update else {
            panic!("expected a patch");
        };
        assert_eq!((x, y, image.width, image.height), (16, 16, 16, 16));
    }

    #[test]
    fn the_shown_shape_can_differ_from_the_drawing() {
        let mut session = tall_drawing(CellShape::Native);
        stroke(&mut session, (1, 1), (1, 1));
        let dirty = session.take_dirty();
        let doc = session.doc();
        assert_eq!(display(doc, CellShape::Native, u32::MAX).size, (48, 64));
        let shown = display(doc, CellShape::Square, u32::MAX);
        assert_eq!(shown.size, (96, 64));
        assert_eq!(shown.shape, CellShape::Square);
        let update = update_for(doc, CellShape::Square, 0, Dirty::All, 1).unwrap();
        let Update::Full(image) = update else {
            panic!("expected the whole image");
        };
        let whole = CellRect {
            x: 0,
            y: 0,
            w: 6,
            h: 4,
        };
        let expected = render_region_as(doc, 0, whole, CellShape::Square, 1).unwrap();
        assert!(
            image == expected,
            "the drawing as square cells would show it"
        );
        assert!(
            image != render_frame(doc, 0, 1).unwrap(),
            "not the drawing as it is"
        );
        // An edit of the drawing lands where the shown cells are.
        let update = update_for(doc, CellShape::Square, 0, dirty, 1).unwrap();
        let Update::Patch { x, y, image } = update else {
            panic!("expected a patch");
        };
        assert_eq!((x, y, image.width, image.height), (16, 16, 16, 16));
    }

    #[test]
    fn a_display_tells_its_shape_even_where_the_sizes_agree() {
        // Cells of a square font are the same square in both shapes, but a texture drawn for
        // one is not kept for the other.
        let doc = Document::new(6, 4, default_font()).unwrap();
        let native = display(&doc, CellShape::Native, u32::MAX);
        let square = display(&doc, CellShape::Square, u32::MAX);
        assert_eq!(native.size, square.size);
        assert_ne!(native, square);
    }

    #[test]
    fn a_huge_square_drawing_is_shown_reduced() {
        // 16 384 pixels a side as square cells; as native cells it would be 8192 by 16 384.
        let doc = Document::new(1024, 1024, tall_font()).unwrap();
        let shown = display(&doc, CellShape::Square, 16384);
        assert_eq!(shown.size, (16384, 16384));
        assert!(shown.step > 1);
        let (w, h) = shown.texture();
        assert!(w <= 16384 && h <= 16384);
        assert!(u64::from(w) * u64::from(h) <= DISPLAY_PIXELS);
    }

    #[test]
    fn a_frame_too_large_for_one_texture_is_shown_reduced() {
        let shown = |cols, rows, cell, max| {
            let doc = Document::new(cols, rows, Font::new(cell, cell).unwrap()).unwrap();
            display(&doc, CellShape::Native, max)
        };
        let small = shown(6, 4, 8, 8192);
        assert_eq!((small.size, small.step), ((48, 32), 1));
        assert_eq!(shown(6, 4, 8, 40).step, 2, "wider than the largest texture");
        assert_eq!(shown(6, 4, 8, 40).texture(), (24, 16));
        // 8192 x 4096 pixels is DISPLAY_PIXELS exactly; one more row of cells is not.
        assert_eq!(shown(1024, 512, 8, 8192).step, 1);
        assert_eq!(shown(1024, 513, 8, 8192).step, 2);
        // The largest canvas of the largest cells: 65 536 pixels a side.
        let largest = shown(1024, 1024, 64, 16384);
        assert_eq!(largest.size, (65536, 65536));
        assert_eq!(largest.step, 12);
        let (w, h) = largest.texture();
        assert!(u64::from(w) * u64::from(h) <= DISPLAY_PIXELS);
        assert_eq!(
            shown(3, 2, 4, 0).texture(),
            (1, 1),
            "always something to show"
        );
    }

    /// Draws on a 41 x 23 canvas of `font` and mends a texture reduced by 3, shown with cells of
    /// `shape`, with the patches of the edit: the texture must be the reduced frame again.
    fn mend_a_reduced_texture(font: Font, shape: CellShape) {
        let mut session = Session::new(Document::new(41, 23, font).unwrap());
        let whole = CellRect {
            x: 0,
            y: 0,
            w: 41,
            h: 23,
        };
        let reduced = |s: &Session| render_reduced(s.doc(), 0, whole, shape, 3).unwrap().2;
        let mut screen = reduced(&session);
        session.take_dirty();
        session.tool = Tool::Pencil;
        stroke(&mut session, (0, 0), (40, 22));
        stroke(&mut session, (5, 20), (6, 20));
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), shape, 0, dirty, 3).unwrap();
        assert!(matches!(update, Update::Patches(_)));
        apply(&mut screen, update);
        assert!(screen == reduced(&session), "{shape:?}");
    }

    #[test]
    fn a_reduced_texture_mended_by_patches_is_the_reduced_frame() {
        mend_a_reduced_texture(default_font(), CellShape::Native);
    }

    #[test]
    fn a_reduced_texture_follows_the_shown_shape_when_mended() {
        for shape in [CellShape::Native, CellShape::Square] {
            mend_a_reduced_texture(tall_font(), shape);
        }
    }

    fn updated_pixels(update: &Update) -> u64 {
        match update {
            Update::Nothing => 0,
            Update::Full(image) | Update::Patch { image, .. } => {
                u64::from(image.width) * u64::from(image.height)
            }
            Update::Patches(patches) => patches
                .iter()
                .map(|patch| u64::from(patch.image.width) * u64::from(patch.image.height))
                .sum(),
        }
    }

    #[test]
    fn a_long_diagonal_does_not_redraw_its_whole_bounding_rectangle() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(asciitect_core::GlyphId(1), Some('#'), vec![true])
            .unwrap();
        let mut session = Session::new(Document::new(1024, 1024, font).unwrap());
        let mut screen = render_frame(session.doc(), 0, 1).unwrap();
        session.take_dirty();
        session.tool = Tool::Pencil;
        stroke(&mut session, (0, 0), (1023, 1023));
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), CellShape::Native, 0, dirty, 1).unwrap();
        assert!(
            updated_pixels(&update) < 1024 * 1024 / 4,
            "sparse edit must remain sparse"
        );
        apply(&mut screen, update);
        assert_eq!(screen, render_frame(session.doc(), 0, 1).unwrap());
        refresh(&mut session, &mut screen);
        session.undo();
        refresh(&mut session, &mut screen);
        session.redo();
        refresh(&mut session, &mut screen);
    }

    #[test]
    fn distant_cells_patch_only_nearby_pixels_and_clip_at_the_canvas_edges() {
        let mut session = Session::new(Document::new(73, 59, default_font()).unwrap());
        let mut screen = render_frame(session.doc(), 0, 1).unwrap();
        session.take_dirty();
        stroke(&mut session, (0, 0), (0, 0));
        stroke(&mut session, (72, 58), (72, 58));
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), CellShape::Native, 0, dirty, 1).unwrap();
        assert!(updated_pixels(&update) < 73 * 59 * 64 / 2);
        apply(&mut screen, update);
        assert_eq!(screen, render_frame(session.doc(), 0, 1).unwrap());
    }
}
