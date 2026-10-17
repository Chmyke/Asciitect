//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::{CellRect, Document};
use asciitect_render::{Image, render_reduced};

/// How many frames the onion skin shows before the current one and after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OnionSpan {
    pub before: u8,
    pub after: u8,
}

impl OnionSpan {
    /// The most frames the onion skin shows on either side: farther ones would be too faint
    /// to read, each step being paler than the one before.
    pub const MAX: u8 = 5;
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

/// The opacity of the tint of a frame `distance` frames away, from 1 to `OnionSpan::MAX`.
const ALPHAS: [u8; OnionSpan::MAX as usize] = [88, 72, 56, 40, 24];

/// The tint of the frames before the current one.
const BEFORE: [u8; 3] = [88, 166, 255];

/// The tint of the frames after it.
const AFTER: [u8; 3] = [255, 180, 84];

/// The overlay of the whole frame, reduced by `step` like the canvas texture.
pub fn onion_image(doc: &Document, frame: usize, step: u32, span: OnionSpan) -> Option<Image> {
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    onion_region(doc, frame, whole, step, span).map(|(_, _, image)| image)
}

/// The overlay of `rect`, reduced by `step`, and where it starts in the overlay: a tint where
/// a frame of `span` before (blue) or after (orange) shows a pixel the current frame does not,
/// paler the farther the frame. The nearest frame wins a pixel; at the same distance, the one
/// after. It depends on those frames only, so a change inside `rect` of any of them is mended
/// by this region alone.
pub fn onion_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    step: u32,
    span: OnionSpan,
) -> Option<(u32, u32, Image)> {
    let (x, y, current) = render_reduced(doc, frame, rect, step).ok()?;
    let mut overlay = Image {
        width: current.width,
        height: current.height,
        rgba: vec![0; current.rgba.len()],
    };
    let farthest = span.before.max(span.after).min(OnionSpan::MAX) as usize;
    // The farthest frames first, so the nearer ones paint over them.
    for distance in (1..=farthest).rev() {
        let alpha = ALPHAS[distance - 1];
        let before = (distance <= span.before as usize)
            .then(|| frame.checked_sub(distance))
            .flatten();
        let after = (distance <= span.after as usize && frame + distance < doc.frames().len())
            .then_some(frame + distance);
        for (index, [r, g, b]) in [(before, BEFORE), (after, AFTER)] {
            let Some(index) = index else {
                continue;
            };
            let tint = [r, g, b, alpha];
            let (_, _, neighbor) = render_reduced(doc, index, rect, step).ok()?;
            for ((out, pixel), now) in overlay
                .rgba
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(neighbor.rgba.as_chunks::<4>().0)
                .zip(current.rgba.as_chunks::<4>().0)
            {
                if pixel[3] != 0 && pixel != now {
                    out.copy_from_slice(&tint);
                }
            }
        }
    }
    Some((x, y, overlay))
}
