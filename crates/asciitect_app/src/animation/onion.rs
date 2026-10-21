//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::{CellRect, CellShape, Document};
use asciitect_render::{Image, render_reduced};

/// The overlay of the whole frame with cells of `shape`, reduced by `step` like the canvas
/// texture.
pub fn onion_image(doc: &Document, frame: usize, shape: CellShape, step: u32) -> Option<Image> {
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    onion_region(doc, frame, whole, shape, step).map(|(_, _, image)| image)
}

/// The overlay of `rect` with cells of `shape`, reduced by `step`, and where it starts in the
/// overlay: a tint where the frame before (blue) or after (orange) shows a pixel the current
/// frame does not. It depends on those three frames only, so a change inside `rect` of any of
/// them is mended by this region alone.
pub fn onion_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    step: u32,
) -> Option<(u32, u32, Image)> {
    let (x, y, current) = render_reduced(doc, frame, rect, shape, step).ok()?;
    let mut overlay = Image {
        width: current.width,
        height: current.height,
        rgba: vec![0; current.rgba.len()],
    };
    let neighbors = [
        (frame.checked_sub(1), [88, 166, 255, 88]),
        (
            (frame + 1 < doc.frames().len()).then_some(frame + 1),
            [255, 180, 84, 88],
        ),
    ];
    for (index, tint) in neighbors {
        if let Some(index) = index {
            let (_, _, neighbor) = render_reduced(doc, index, rect, shape, step).ok()?;
            for ((out, before), now) in overlay
                .rgba
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(neighbor.rgba.as_chunks::<4>().0)
                .zip(current.rgba.as_chunks::<4>().0)
            {
                if before[3] != 0 && before != now {
                    out.copy_from_slice(&tint);
                }
            }
        }
    }
    Some((x, y, overlay))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::display;
    use crate::test_fonts::tall_font;
    use asciitect_core::{Cell, ColorId, Ink};

    /// A native drawing of two frames in the 8 x 16 font, a glyph in cell (1, 1) of the first.
    fn two_tall_frames() -> Document {
        let font = tall_font();
        let glyph = font.by_char('#').unwrap();
        let mut doc = Document::new(5, 3, font).unwrap();
        doc.add_frame(100);
        let cell = Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(1),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(1, 1, cell);
        doc
    }

    #[test]
    fn the_onion_skin_follows_the_shown_shape() {
        let doc = two_tall_frames();
        let square = onion_image(&doc, 1, CellShape::Square, 1).unwrap();
        let shown = display(&doc, CellShape::Square, u32::MAX);
        assert_eq!((square.width, square.height), shown.size);
        assert_eq!(shown.size, (80, 48));
        let native = onion_image(&doc, 1, CellShape::Native, 1).unwrap();
        assert_eq!((native.width, native.height), (40, 48));
    }

    #[test]
    fn an_onion_region_starts_where_the_shown_cells_are() {
        let doc = two_tall_frames();
        let rect = CellRect {
            x: 1,
            y: 1,
            w: 2,
            h: 1,
        };
        let (x, y, part) = onion_region(&doc, 1, rect, CellShape::Square, 1).unwrap();
        assert_eq!((x, y, part.width, part.height), (16, 16, 32, 16));
        let (x, y, part) = onion_region(&doc, 1, rect, CellShape::Native, 1).unwrap();
        assert_eq!((x, y, part.width, part.height), (8, 16, 16, 16));
    }

    #[test]
    fn a_ghost_lies_inside_the_glyph_of_a_square_cell() {
        // The glyph of the neighbor frame is 8 pixels wide, in the middle of a 16 pixel cell:
        // the padding on both sides has no ghost.
        let doc = two_tall_frames();
        let ghost = onion_image(&doc, 1, CellShape::Square, 1).unwrap();
        let alpha = |x: usize, y: usize| ghost.rgba[(y * ghost.width as usize + x) * 4 + 3];
        let lit: Vec<usize> = (16..32)
            .filter(|&x| (16..32).any(|y| alpha(x, y) != 0))
            .collect();
        assert!(!lit.is_empty(), "the glyph leaves a ghost");
        assert!(lit.iter().all(|x| (20..28).contains(x)), "{lit:?}");
    }
}
