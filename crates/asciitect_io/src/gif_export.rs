//! ROLE: Encode exact document animations with bounded memory and cancellable work.
//! INVARIANTS: No quantization; delays describe the encoded playback, not the document.

use std::fmt;
use std::io::{self, Write};

use asciitect_core::Document;
use asciitect_render::{Image, MAX_PIXELS, MAX_SCALE, render_frame};

mod decode;
mod frames;
mod palette;
pub use decode::GifPlayback;
use palette::Colors;

// PERF: Leave room for composition, indices, compression and the previous image.
pub const MAX_GIF_PIXELS: u64 = MAX_PIXELS / 4;
const MAX_GIF_BYTES: usize = MAX_PIXELS as usize * 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifOptions {
    pub scale: u32,
    pub looping: bool,
}

#[derive(Debug)]
pub struct GifExport {
    pub bytes: Vec<u8>,
    pub timing_adjusted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GifError(pub String);

impl fmt::Display for GifError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GifError {}

fn codec(error: impl fmt::Display) -> GifError {
    GifError(format!("GIF: {error}"))
}

pub fn export_gif(doc: &Document, options: GifOptions) -> Result<GifExport, GifError> {
    export_gif_cancellable(doc, options, || false)
}

/// Cancellation is checked between frames and while writing compressed data.
pub fn export_gif_cancellable(
    doc: &Document,
    options: GifOptions,
    cancelled: impl Fn() -> bool,
) -> Result<GifExport, GifError> {
    let (width, height) = dimensions(doc, options.scale)?;
    let mut colors = Some(Colors::default());
    let mut transparent = false;
    for index in 0..doc.frames().len() {
        check_cancel(&cancelled)?;
        let image = render(doc, index)?;
        transparent |= image
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| pixel[3] == 0);
        if let Some(table) = &mut colors
            && !table.include(&image)
        {
            colors = None;
        }
    }
    if let Some(table) = &mut colors
        && !table.finish(transparent)
    {
        colors = None;
    }
    let table = colors
        .as_ref()
        .map_or(&[][..], |table| table.bytes.as_slice());
    let writer = BoundedWriter {
        bytes: Vec::new(),
        cancelled: &cancelled,
    };
    let mut encoder = gif::Encoder::new(writer, width, height, table).map_err(codec)?;
    if options.looping {
        encoder.set_repeat(gif::Repeat::Infinite).map_err(codec)?;
    }
    let mut previous = None;
    let mut pending: Option<Image> = None;
    let mut delay = 0u64;
    let mut timing_adjusted = false;
    for (index, source) in doc.frames().iter().enumerate() {
        check_cancel(&cancelled)?;
        let image = render(doc, index)?;
        let ticks = ((u64::from(source.duration_ms) + 5) / 10).max(1);
        timing_adjusted |= ticks * 10 != u64::from(source.duration_ms);
        if pending.as_ref().is_some_and(|p| p != &image) {
            let current = pending.take().ok_or_else(|| codec("missing frame"))?;
            frames::write(
                &mut encoder,
                &current,
                previous.as_ref(),
                delay,
                frames::Encoding {
                    scale: options.scale,
                    colors: colors.as_ref(),
                    transparent,
                },
            )?;
            previous = Some(current);
            delay = 0;
        }
        pending = Some(image);
        delay += ticks;
    }
    if let Some(current) = pending {
        frames::write(
            &mut encoder,
            &current,
            previous.as_ref(),
            delay,
            frames::Encoding {
                scale: options.scale,
                colors: colors.as_ref(),
                transparent,
            },
        )?;
    }
    let bytes = encoder.into_inner().map_err(codec)?.bytes;
    Ok(GifExport {
        bytes,
        timing_adjusted,
    })
}

pub fn gif_dimensions(doc: &Document, scale: u32) -> Result<(u32, u32), GifError> {
    dimensions(doc, scale).map(|(w, h)| (u32::from(w), u32::from(h)))
}

fn dimensions(doc: &Document, scale: u32) -> Result<(u16, u16), GifError> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(codec(format!("scale must be 1 to {MAX_SCALE}")));
    }
    let width = u64::from(doc.cols()) * u64::from(doc.font.cell_w()) * u64::from(scale);
    let height = u64::from(doc.rows()) * u64::from(doc.font.cell_h()) * u64::from(scale);
    if width > u64::from(u16::MAX)
        || height > u64::from(u16::MAX)
        || width * height > MAX_GIF_PIXELS
    {
        return Err(codec("image too large; reduce the scale or canvas size"));
    }
    Ok((width as u16, height as u16))
}

fn render(doc: &Document, index: usize) -> Result<Image, GifError> {
    render_frame(doc, index, 1).ok_or_else(|| codec("could not render frame"))
}

fn check_cancel(cancelled: &impl Fn() -> bool) -> Result<(), GifError> {
    if cancelled() {
        Err(codec("export cancelled"))
    } else {
        Ok(())
    }
}

struct BoundedWriter<'a, F> {
    bytes: Vec<u8>,
    cancelled: &'a F,
}

impl<F: Fn() -> bool> Write for BoundedWriter<'_, F> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if (self.cancelled)() {
            return Err(io::Error::other("export cancelled"));
        }
        if bytes.len() > MAX_GIF_BYTES.saturating_sub(self.bytes.len()) {
            return Err(io::Error::other(
                "file too large; reduce the scale or animation length",
            ));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
