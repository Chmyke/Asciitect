//! Onion skin is a disposable overlay, never part of the document or export.
use asciitect_core::Document;
use asciitect_render::{Image, render_frame};

pub fn onion_image(doc: &Document, frame: usize) -> Option<Image> {
    let current = render_frame(doc, frame, 1).ok()?;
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
            let neighbor = render_frame(doc, index, 1).ok()?;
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
