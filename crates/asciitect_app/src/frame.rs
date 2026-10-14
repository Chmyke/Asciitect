//! What to send to the screen after an edit: the whole frame, or only what changed.

use asciitect_core::{Dirty, Document};
use asciitect_render::{Image, MAX_PIXELS, render_frame, render_region};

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

/// Size of a frame in pixels at scale 1, or `None` when it cannot be shown: more
/// pixels than the renderer allows, or a side longer than the largest texture.
pub fn frame_size(doc: &Document, max_side: u32) -> Option<(u32, u32)> {
    let width = u64::from(doc.cols()) * u64::from(doc.font.cell_w());
    let height = u64::from(doc.rows()) * u64::from(doc.font.cell_h());
    let fits = width <= u64::from(max_side)
        && height <= u64::from(max_side)
        && width * height <= MAX_PIXELS;
    fits.then_some((width as u32, height as u32))
}

/// The pixels to refresh for `dirty`, or `None` when the frame cannot be rendered.
pub fn update_for(doc: &Document, frame: usize, dirty: Dirty) -> Option<Update> {
    match dirty {
        Dirty::None => Some(Update::Nothing),
        Dirty::All => render_frame(doc, frame, 1).ok().map(Update::Full),
        Dirty::Cells(rect) => Some(Update::Patch {
            x: rect.x * doc.font.cell_w(),
            y: rect.y * doc.font.cell_h(),
            image: render_region(doc, frame, rect, 1).ok()?,
        }),
        Dirty::Tiles(_) => {
            let patches = dirty
                .regions(doc.cols(), doc.rows())
                .map(|rect| {
                    Some(Patch {
                        x: rect.x * doc.font.cell_w(),
                        y: rect.y * doc.font.cell_h(),
                        image: render_region(doc, frame, rect, 1).ok()?,
                    })
                })
                .collect::<Option<Vec<_>>>()?;
            Some(Update::Patches(patches))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{ColorId, Font, Rgb, Session, Tool};
    use asciitect_io::default_font;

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
        let update = update_for(session.doc(), session.frame(), dirty).unwrap();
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
        s.tool = Tool::Line;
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
        let update = update_for(s.doc(), 0, dirty).unwrap();
        let Update::Patch { x, y, image } = update else {
            panic!("expected a patch, got {update:?}");
        };
        assert_eq!((x, y, image.width, image.height), (16, 8, 8, 8));
    }

    #[test]
    fn frames_too_large_to_show_are_refused() {
        let small = Document::new(6, 4, default_font()).unwrap();
        assert_eq!(frame_size(&small, 8192), Some((48, 32)));
        assert_eq!(
            frame_size(&small, 40),
            None,
            "wider than the largest texture"
        );
        let largest = Document::new(1024, 1024, default_font()).unwrap();
        assert_eq!(frame_size(&largest, 8192), Some((8192, 8192)));
        let coarse = Document::new(1024, 1024, Font::new(16, 16).unwrap()).unwrap();
        assert_eq!(
            frame_size(&coarse, u32::MAX),
            None,
            "more pixels than allowed"
        );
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
        session.tool = Tool::Line;
        stroke(&mut session, (0, 0), (1023, 1023));
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), 0, dirty).unwrap();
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
        let update = update_for(session.doc(), 0, dirty).unwrap();
        assert!(updated_pixels(&update) < 73 * 59 * 64 / 2);
        apply(&mut screen, update);
        assert_eq!(screen, render_frame(session.doc(), 0, 1).unwrap());
    }
}
