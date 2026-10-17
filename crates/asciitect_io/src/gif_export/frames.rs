use std::borrow::Cow;
use std::io::Write;

use asciitect_render::Image;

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
    let full = encoded(whole)?;
    // PERF: A crop covering the whole image would encode the same bytes again, and lose.
    let mut chosen = if region == whole {
        full
    } else {
        let cropped = encoded(region)?;
        if cropped.buffer.len() < full.buffer.len() {
            cropped
        } else {
            full
        }
    };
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
        .ok_or(GifError::Internal("missing palette"))?;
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
