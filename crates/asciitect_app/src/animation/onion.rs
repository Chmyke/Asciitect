//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::effects::{MAX_ONION_SPAN, MotionCache};
use asciitect_core::{CellRect, CellShape, Document};
use asciitect_render::{Image, render_reduced_cached};

/// How many frames the onion skin shows before the current one and after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnionSpan {
    pub before: u8,
    pub after: u8,
}

impl OnionSpan {
    /// The most frames the onion skin shows on either side: farther ones would be too faint
    /// to read, each step being paler than the one before. The motion cache keeps what the
    /// frames this far read (`MAX_ONION_SPAN`, which sets it).
    pub const MAX: u8 = MAX_ONION_SPAN as u8;
}

impl Default for OnionSpan {
    /// One frame on each side, as the onion skin always showed before it could be set.
    fn default() -> Self {
        Self {
            before: 1,
            after: 1,
        }
    }
}

/// The opacity of the tint of a frame `distance` frames away, from 1 to `OnionSpan::MAX`:
/// about 50, 35, 22, 12 and 6 %, each step clearly paler than the one before, so that the
/// distance reads at a glance while the color tells before from after.
const ALPHAS: [u8; OnionSpan::MAX as usize] = [128, 90, 56, 31, 15];

/// The tint of the frames before the current one.
const BEFORE: [u8; 3] = [88, 166, 255];

/// The tint of the frames after it.
const AFTER: [u8; 3] = [255, 180, 84];

/// The overlay of the whole frame with cells of `shape`, reduced by `step` like the canvas
/// texture.
pub fn onion_image(
    doc: &Document,
    frame: usize,
    shape: CellShape,
    step: u32,
    span: OnionSpan,
    only: Option<usize>,
) -> Option<Image> {
    onion_image_cached(doc, frame, (shape, step), span, only, None)
}

/// `onion_image` (`look` is its `shape` and `step`), the earlier frames the Trails read coming
/// from `cache` when there is one: the same image.
pub fn onion_image_cached(
    doc: &Document,
    frame: usize,
    look: (CellShape, u32),
    span: OnionSpan,
    only: Option<usize>,
    cache: Option<&MotionCache>,
) -> Option<Image> {
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    onion_region_cached(doc, frame, whole, look, span, only, cache).map(|(_, _, image)| image)
}

/// The overlay of `rect` with cells of `shape`, reduced by `step`, and where it starts in the overlay: a tint where
/// a frame of `span` before (blue) or after (orange) shows a pixel the current frame does not,
/// paler the farther the frame. The nearest frame wins a pixel; at the same distance, the one
/// after. It depends on what those frames show inside `rect` only, so a change that shows
/// inside `rect` in each of them is mended by this region alone. A drawing that several frames
/// share under different poses shows a change at other cells in each: its edit redraws all
/// (`Op::SetCells`). With `only`, the frames show that layer alone, whatever its eye says.
pub fn onion_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    step: u32,
    span: OnionSpan,
    only: Option<usize>,
) -> Option<(u32, u32, Image)> {
    onion_region_cached(doc, frame, rect, (shape, step), span, only, None)
}

/// `onion_region` (`look` is its `shape` and `step`), the earlier frames the Trails read coming
/// from `cache` when there is one: the same image. The frames are read in order, the current one
/// first, so that a cache serves each Trails' earlier frames from the frame read before.
pub fn onion_region_cached(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    look: (CellShape, u32),
    span: OnionSpan,
    only: Option<usize>,
    cache: Option<&MotionCache>,
) -> Option<(u32, u32, Image)> {
    let (shape, step) = look;
    let render = |index| render_reduced_cached(doc, index, rect, shape, step, (only, None), cache);
    let (x, y, current) = render(frame).ok()?;
    let mut overlay = Image {
        width: current.width,
        height: current.height,
        rgba: vec![0; current.rgba.len()],
    };
    // Which frame holds each pixel: twice its distance, one less after the current frame, so the
    // nearest frame wins and, at the same distance, the one after; `u8::MAX` for none yet.
    let mut held = vec![u8::MAX; current.rgba.len() / 4];
    let farthest = span.before.max(span.after).min(OnionSpan::MAX) as usize;
    let before = (1..=farthest.min(span.before as usize))
        .rev()
        .filter_map(|distance| Some((frame.checked_sub(distance)?, distance, false)));
    let after = (1..=farthest.min(span.after as usize))
        .filter(|distance| frame + distance < doc.frames().len())
        .map(|distance| (frame + distance, distance, true));
    for (index, distance, later) in before.chain(after) {
        let [r, g, b] = if later { AFTER } else { BEFORE };
        let tint = [r, g, b, ALPHAS[distance - 1]];
        let rank = (2 * distance - usize::from(later)) as u8;
        let (_, _, neighbor) = render(index).ok()?;
        for (((out, pixel), now), holder) in overlay
            .rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(neighbor.rgba.as_chunks::<4>().0)
            .zip(current.rgba.as_chunks::<4>().0)
            .zip(held.iter_mut())
        {
            if pixel[3] != 0 && pixel != now && rank < *holder {
                out.copy_from_slice(&tint);
                *holder = rank;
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
    fn the_onion_skin_of_a_moving_drawing_is_the_one_of_its_flattened_frames() {
        use asciitect_core::LiveEffect;
        use asciitect_core::effects::{Effect, ParamValue, at};
        let font = tall_font();
        let glyph = font.by_char('#').unwrap();
        let mut doc = Document::new(9, 5, font.clone()).unwrap();
        let mut flat = Document::new(9, 5, font).unwrap();
        for _ in 1..5 {
            doc.add_frame(100);
            flat.add_frame(100);
        }
        for frame in 0..5 {
            for x in 0..9 {
                let cell = Cell {
                    ink: Some(Ink {
                        glyph,
                        fg: ColorId(1),
                    }),
                    bg: (x % 3 == 0).then_some(ColorId(2)),
                };
                doc.cel_mut(0, frame)
                    .unwrap()
                    .set(x, (x + frame as i32) % 5, cell);
            }
        }
        let mut scatter = LiveEffect::new(Effect::Scatter);
        assert!(scatter.set(at::scatter::DISTANCE, None, ParamValue::Number(2)));
        let mut trails = LiveEffect::new(Effect::Trails);
        assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(2)));
        doc.layer_mut(0).unwrap().motion.effects =
            vec![LiveEffect::new(Effect::Wave), scatter, trails];
        for frame in 0..5 {
            *flat.cel_mut(0, frame).unwrap() = doc.flatten(frame).unwrap();
        }
        assert!((0..5).any(|f| doc.flatten(f) != Some(doc.cel(0, f).unwrap().clone())));
        let span = OnionSpan {
            before: 2,
            after: 2,
        };
        for frame in 0..5 {
            for step in [1, 3] {
                assert_eq!(
                    onion_image(&doc, frame, CellShape::Native, step, span, None),
                    onion_image(&flat, frame, CellShape::Native, step, span, None),
                    "frame {frame}, step {step}"
                );
            }
        }
    }

    #[test]
    fn each_farther_frame_is_clearly_paler() {
        for pair in ALPHAS.windows(2) {
            assert!(
                f32::from(pair[0]) >= 1.4 * f32::from(pair[1]),
                "{pair:?}: too close to tell apart"
            );
        }
    }

    #[test]
    fn the_onion_skin_follows_the_shown_shape() {
        let doc = two_tall_frames();
        let square =
            onion_image(&doc, 1, CellShape::Square, 1, OnionSpan::default(), None).unwrap();
        let shown = display(&doc, CellShape::Square, u32::MAX);
        assert_eq!((square.width, square.height), shown.size);
        assert_eq!(shown.size, (80, 48));
        let native =
            onion_image(&doc, 1, CellShape::Native, 1, OnionSpan::default(), None).unwrap();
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
        let (x, y, part) = onion_region(
            &doc,
            1,
            rect,
            CellShape::Square,
            1,
            OnionSpan::default(),
            None,
        )
        .unwrap();
        assert_eq!((x, y, part.width, part.height), (16, 16, 32, 16));
        let (x, y, part) = onion_region(
            &doc,
            1,
            rect,
            CellShape::Native,
            1,
            OnionSpan::default(),
            None,
        )
        .unwrap();
        assert_eq!((x, y, part.width, part.height), (8, 16, 16, 16));
    }

    #[test]
    fn a_ghost_lies_inside_the_glyph_of_a_square_cell() {
        // The glyph of the neighbor frame is 8 pixels wide, in the middle of a 16 pixel cell:
        // the padding on both sides has no ghost.
        let doc = two_tall_frames();
        let ghost = onion_image(&doc, 1, CellShape::Square, 1, OnionSpan::default(), None).unwrap();
        let alpha = |x: usize, y: usize| ghost.rgba[(y * ghost.width as usize + x) * 4 + 3];
        let lit: Vec<usize> = (16..32)
            .filter(|&x| (16..32).any(|y| alpha(x, y) != 0))
            .collect();
        assert!(!lit.is_empty(), "the glyph leaves a ghost");
        assert!(lit.iter().all(|x| (20..28).contains(x)), "{lit:?}");
    }
}
