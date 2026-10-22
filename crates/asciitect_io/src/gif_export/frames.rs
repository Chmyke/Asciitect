use std::borrow::Cow;
use std::io::Write;

use asciitect_render::Image;
use asciitect_text::GifDefect;

use super::{GifError, encoding, palette::Colors};

pub(super) struct Encoding<'a> {
    pub scale: u32,
    pub colors: Option<&'a Colors>,
    pub transparent: bool,
}

/// The shortest delay written, in 10 ms ticks. Chromium, Firefox and Safari play any delay of
/// 10 ms or less as 100 ms; 20 ms plays as written everywhere.
pub(super) const MIN_DELAY_TICKS: u64 = 2;

pub(super) fn write(
    encoder: &mut gif::Encoder<impl Write>,
    image: &Image,
    previous: Option<&Image>,
    mut delay: u64,
    settings: Encoding<'_>,
) -> Result<(), GifError> {
    let Encoding {
        scale,
        colors: global,
        transparent,
    } = settings;
    let local;
    let colors = match global {
        Some(colors) => colors,
        None => {
            // An image without a transparent pixel needs no entry for it, and may use all 256.
            let needs_transparency = transparent
                && image
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] == 0);
            local = Colors::for_image(image, needs_transparency)?;
            &local
        }
    };
    let settings = Encoding {
        scale,
        colors: Some(colors),
        transparent,
    };
    let encoded = |rect| -> Result<gif::Frame<'static>, GifError> {
        let mut encoded = frame(image, rect, &settings)?;
        if global.is_none() {
            encoded.palette = Some(colors.bytes.clone());
        }
        encoded.make_lzw_pre_encoded();
        Ok(encoded)
    };
    let whole = (0, 0, image.width, image.height);
    let region = bounds(
        image,
        if transparent { None } else { previous },
        transparent,
    );
    let mut chosen = encoded(region)?;
    // PERF: Encoding the whole image as well compresses most of it a second time, for a chance
    // to win that only a change covering half of the image or more has.
    if worth_trying_whole(region, whole) {
        let full = encoded(whole)?;
        if chosen.buffer.len() >= full.buffer.len() {
            chosen = full;
        }
    }
    while delay > 0 {
        // A last block under the minimum would play slow: the one before it leaves it enough.
        let block = if delay > u64::from(u16::MAX) {
            (delay - MIN_DELAY_TICKS).min(u64::from(u16::MAX))
        } else {
            delay
        };
        chosen.delay = block as u16;
        encoder
            .write_lzw_pre_encoded_frame(&chosen)
            .map_err(encoding)?;
        delay -= u64::from(chosen.delay);
    }
    Ok(())
}

/// Whether the whole image is worth encoding as well as `region` (the area that changed), to keep
/// the smaller of the two. The half cut is a heuristic, not a proof: a region under half of the
/// image has far fewer pixels to compress and compresses smaller almost always, but compression
/// is not strictly monotone, so it is not certain. From half of the image the whole one can win,
/// so both are tried. A region that is the whole image is encoded once.
fn worth_trying_whole(region: (u32, u32, u32, u32), whole: (u32, u32, u32, u32)) -> bool {
    let area = |(_, _, width, height): (u32, u32, u32, u32)| u64::from(width) * u64::from(height);
    let (region, whole) = (area(region), area(whole));
    region < whole && 2 * region >= whole
}

fn bounds(image: &Image, previous: Option<&Image>, transparent: bool) -> (u32, u32, u32, u32) {
    if previous.is_none() && !transparent {
        return (0, 0, image.width, image.height);
    }
    let (mut left, mut top, mut right, mut bottom) = (image.width, image.height, 0, 0);
    for (index, pixel) in image.rgba.as_chunks::<4>().0.iter().enumerate() {
        let changed = match previous {
            Some(previous) => pixel != &previous.rgba[index * 4..index * 4 + 4],
            None => pixel[3] != 0,
        };
        if changed {
            let x = index as u32 % image.width;
            let y = index as u32 / image.width;
            left = left.min(x);
            top = top.min(y);
            right = right.max(x + 1);
            bottom = bottom.max(y + 1);
        }
    }
    if right == 0 {
        (0, 0, 1, 1)
    } else {
        (left, top, right - left, bottom - top)
    }
}

fn frame(
    image: &Image,
    rect: (u32, u32, u32, u32),
    settings: &Encoding<'_>,
) -> Result<gif::Frame<'static>, GifError> {
    let (left, top, width, height) = rect;
    let scale = settings.scale;
    let colors = settings
        .colors
        .ok_or(GifError::Internal(GifDefect::MissingPalette))?;
    let mut indices = Vec::with_capacity((width * height * scale * scale) as usize);
    for y in top..top + height {
        let start = indices.len();
        for x in left..left + width {
            let offset = ((y * image.width + x) * 4) as usize;
            let index = colors.index(&image.rgba[offset..offset + 4])?;
            indices.extend(std::iter::repeat_n(index, scale as usize));
        }
        let end = indices.len();
        for _ in 1..scale {
            indices.extend_from_within(start..end);
        }
    }
    Ok(gif::Frame {
        left: (left * scale) as u16,
        top: (top * scale) as u16,
        width: (width * scale) as u16,
        height: (height * scale) as u16,
        transparent: colors.transparent,
        dispose: if settings.transparent {
            gif::DisposalMethod::Background
        } else {
            gif::DisposalMethod::Keep
        },
        buffer: Cow::Owned(indices),
        ..gif::Frame::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_image_is_tried_when_the_change_covers_half_of_it_or_more() {
        let whole = (0, 0, 10, 4);
        // Exactly half of the 40 pixels, wherever it lies and however it is cut.
        assert!(worth_trying_whole((0, 0, 5, 4), whole));
        assert!(worth_trying_whole((5, 0, 5, 4), whole));
        assert!(worth_trying_whole((0, 2, 10, 2), whole));
        // More than half.
        assert!(worth_trying_whole((0, 0, 7, 3), whole));
        assert!(worth_trying_whole((1, 1, 9, 3), whole));
        // Far less than half.
        assert!(!worth_trying_whole((3, 2, 1, 1), whole));
        // Of 20 pixels, 10 are half and 9 are one pixel less than half.
        let small = (0, 0, 5, 4);
        assert!(worth_trying_whole((0, 1, 5, 2), small));
        assert!(!worth_trying_whole((1, 1, 3, 3), small));
        // Of 25 pixels, 12 are the last area under half and 15 the first rectangle over it.
        let odd = (0, 0, 5, 5);
        assert!(!worth_trying_whole((0, 0, 4, 3), odd));
        assert!(worth_trying_whole((0, 0, 5, 3), odd));
        // The change is the whole image: it is encoded once, there is nothing to try beside it.
        assert!(!worth_trying_whole(whole, whole));
    }

    #[test]
    fn areas_are_compared_without_overflowing_even_for_the_largest_image() {
        let whole = (0, 0, u32::from(u16::MAX), u32::from(u16::MAX));
        assert!(worth_trying_whole(
            (0, 0, u32::from(u16::MAX), 40_000),
            whole
        ));
        // The image has an odd number of pixels: one row less than half, then one row more.
        assert!(!worth_trying_whole(
            (0, 0, u32::from(u16::MAX), 32_767),
            whole
        ));
        assert!(worth_trying_whole(
            (0, 0, u32::from(u16::MAX), 32_768),
            whole
        ));
        assert!(!worth_trying_whole(whole, whole));
    }
}
