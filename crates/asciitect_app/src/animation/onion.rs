//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::{CellRect, Document};
use asciitect_render::{Image, render_reduced};

/// The overlay of the whole frame, reduced by `step` like the canvas texture.
pub fn onion_image(doc: &Document, frame: usize, step: u32) -> Option<Image> {
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    onion_region(doc, frame, whole, step).map(|(_, _, image)| image)
}

/// The overlay of `rect`, reduced by `step`, and where it starts in the overlay: a tint where
/// the frame before (blue) or after (orange) shows a pixel the current frame does not. It
/// depends on those three frames only, so a change inside `rect` of any of them is mended by
/// this region alone.
pub fn onion_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    step: u32,
) -> Option<(u32, u32, Image)> {
    let (x, y, current) = render_reduced(doc, frame, rect, doc.cell_shape(), step).ok()?;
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
            let (_, _, neighbor) = render_reduced(doc, index, rect, doc.cell_shape(), step).ok()?;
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
