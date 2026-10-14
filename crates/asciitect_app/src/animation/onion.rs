//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::{CellRect, Document};
use asciitect_render::{Image, render_region};

/// The overlay of the whole frame.
pub fn onion_image(doc: &Document, frame: usize) -> Option<Image> {
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    onion_region(doc, frame, whole)
}

/// The overlay of `rect`: a tint where the frame before (blue) or after (orange) shows a pixel
/// the current frame does not. It depends on those three frames only, so a change inside
/// `rect` of any of them is mended by this region alone.
pub fn onion_region(doc: &Document, frame: usize, rect: CellRect) -> Option<Image> {
    let current = render_region(doc, frame, rect, 1).ok()?;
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
            let neighbor = render_region(doc, index, rect, 1).ok()?;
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
    Some(overlay)
}
