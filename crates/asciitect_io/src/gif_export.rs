//! ROLE: Encode exact document animations with bounded memory, one image at a time.
//! INVARIANTS: No quantization; delays describe the encoded playback, not the document.

use std::fmt;
use std::io::{self, Write};
use std::sync::Arc;

use asciitect_core::Document;
use asciitect_core::effects::MotionCache;
use asciitect_render::{Image, MAX_PIXELS, MAX_SCALE, RenderError, render_frame_cached};
use asciitect_text::{ErrorText, GifDefect};

use crate::job::{Job, Progress, Step};

mod decode;
mod frames;
mod palette;
pub use decode::GifPlayback;
use palette::Colors;

// PERF: Leave room for composition, indices, compression and the previous image.
pub const MAX_GIF_PIXELS: u64 = MAX_PIXELS / 4;
const MAX_GIF_BYTES: usize = MAX_PIXELS as usize * 4;

/// How a GIF is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GifOptions {
    /// Side of each font pixel, in GIF pixels: 1 to `asciitect_render::MAX_SCALE`.
    pub scale: u32,
    /// Whether players repeat the animation forever.
    pub looping: bool,
}

impl Default for GifOptions {
    /// The settings the export dialog opens with and the command line uses unless told otherwise:
    /// scale 4, looping.
    fn default() -> Self {
        Self {
            scale: 4,
            looping: true,
        }
    }
}

/// A finished GIF.
#[derive(Debug)]
pub struct GifExport {
    /// The GIF file.
    pub bytes: Vec<u8>,
    /// Whether the duration of an image (identical frames in a row merged) had to change: GIF
    /// delays are multiples of 10 ms, and none is under 20 ms.
    pub timing_adjusted: bool,
}

/// Why a GIF export or playback failed. Each says, in its message, what to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GifError {
    /// The scale is outside 1 to `asciitect_render::MAX_SCALE`.
    BadScale,
    /// The image would be wider or taller than a GIF allows, or exceed `MAX_GIF_PIXELS`.
    TooLarge,
    /// An image has more colors than one GIF table holds; one entry fewer when `transparent`.
    TooManyColors { transparent: bool },
    /// The file would exceed `MAX_GIF_BYTES`.
    FileTooLarge,
    /// The system could not provide the memory for an image of the animation.
    OutOfMemory,
    /// A file to play holds more than `MAX_GIF_BYTES`.
    PlaybackTooLarge,
    /// A file to play has an empty image, or one of more than `MAX_GIF_PIXELS`.
    PlaybackSize,
    /// A file to play has no images.
    NoImages,
    /// A file to play keeps images in a way an Asciitect export never writes.
    UnsupportedDisposal,
    /// A file to play draws an image outside its canvas.
    OutsideCanvas,
    /// A step was asked of an export that already ended.
    Finished,
    /// The encoder or the decoder failed, with its message.
    Codec(String),
    /// What the export relies on did not hold: a defect, named by what was missing.
    Internal(GifDefect),
}

impl GifError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::BadScale => ErrorText::GifBadScale { max: MAX_SCALE },
            Self::TooLarge => ErrorText::GifTooLarge,
            Self::TooManyColors { transparent: true } => ErrorText::GifTooManyColorsTransparent,
            Self::TooManyColors { transparent: false } => ErrorText::GifTooManyColors,
            Self::FileTooLarge => ErrorText::GifFileTooLarge,
            Self::OutOfMemory => ErrorText::GifOutOfMemory,
            Self::PlaybackTooLarge => ErrorText::GifPlaybackTooLarge,
            Self::PlaybackSize => ErrorText::GifPlaybackSize,
            Self::NoImages => ErrorText::GifNoImages,
            Self::UnsupportedDisposal => ErrorText::GifUnsupportedDisposal,
            Self::OutsideCanvas => ErrorText::GifOutsideCanvas,
            Self::Finished => ErrorText::GifFinished,
            Self::Codec(message) => ErrorText::GifCodec {
                message: message.clone(),
            },
            Self::Internal(what) => ErrorText::GifInternal { what: *what },
        }
    }
}

impl fmt::Display for GifError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for GifError {}

/// What the bounded writer says when the file would outgrow `MAX_GIF_BYTES`.
#[derive(Debug)]
struct Overflow;

impl Overflow {
    /// The message of this error.
    fn text(&self) -> ErrorText {
        ErrorText::Overflow
    }
}

impl fmt::Display for Overflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for Overflow {}

/// An error of the encoder; the bounded writer refusing more bytes is `FileTooLarge`.
fn encoding(error: gif::EncodingError) -> GifError {
    match &error {
        gif::EncodingError::Io(io) if io.get_ref().is_some_and(|inner| inner.is::<Overflow>()) => {
            GifError::FileTooLarge
        }
        _ => GifError::Codec(error.to_string()),
    }
}

/// Encodes the whole animation at once: a loop over [`GifJob`].
pub fn export_gif(doc: &Document, options: GifOptions) -> Result<GifExport, GifError> {
    let mut job = GifJob::new(Arc::new(doc.clone()), options)?;
    loop {
        if let Step::Done { output, .. } = job.step()? {
            return Ok(output);
        }
    }
}

/// An export that advances one piece at a time: a scan of each image for its colors, then an
/// encoding of each image, then the last write: 2 N + 1 steps for N images, known from the start.
/// Dropping the job cancels it.
pub struct GifJob {
    doc: Arc<Document>,
    /// The grids the Trails read at earlier frames, kept from one image to the next: each pass
    /// goes through the frames in order, so each moving layer is evaluated once per image.
    motion: MotionCache,
    options: GifOptions,
    width: u16,
    height: u16,
    state: State,
    progress: Progress,
}

enum State {
    Scan(Box<Scan>),
    Encode(Box<Encode>),
    Finished,
}

/// First pass: the global palette must be known before the first byte is written.
struct Scan {
    next: usize,
    colors: Option<Colors>,
    transparent: bool,
}

/// Second pass: an image is written once the next one is known to differ from it.
struct Encode {
    encoder: gif::Encoder<BoundedWriter>,
    colors: Option<Colors>,
    transparent: bool,
    next: usize,
    previous: Option<Image>,
    pending: Option<Image>,
    /// The milliseconds of the pending image and of the identical ones merged into it.
    delay_ms: u64,
    /// The document's milliseconds already written, and the ticks they were written as: each
    /// image ends on the tick nearest to where it ends in the document, so no rounding adds up.
    written_ms: u64,
    written_ticks: u64,
    timing_adjusted: bool,
}

/// Cost of a step is counted in pixels: one per drawn pixel rendered or scanned, and for a
/// write this many per drawn pixel plus one per pixel of the file. Measured on the desktop
/// (release), a million units take about 7 to 10 ms, from a 2 Mpx animation to a 16 Mpx one.
const WRITE_PER_DRAWN_PIXEL: u64 = 3;

impl GifJob {
    /// Checks the size now, so a doomed export never starts.
    pub fn new(doc: Arc<Document>, options: GifOptions) -> Result<Self, GifError> {
        let (width, height) = dimensions(&doc, options.scale)?;
        let steps = u32::try_from(2 * doc.frames().len() + 1).unwrap_or(u32::MAX);
        Ok(Self {
            doc,
            motion: MotionCache::default(),
            options,
            width,
            height,
            state: State::Scan(Box::new(Scan {
                next: 0,
                colors: Some(Colors::default()),
                transparent: false,
            })),
            progress: Progress {
                done: 0,
                total: steps,
            },
        })
    }

    fn step_state(&mut self) -> Result<Step<GifExport>, GifError> {
        let frames = self.doc.frames().len();
        let scaled = u64::from(self.width) * u64::from(self.height);
        let drawn = scaled / u64::from(self.options.scale).pow(2);
        // Writing an image looks every drawn pixel up (twice over) and compresses every scaled one.
        let write_cost = WRITE_PER_DRAWN_PIXEL * drawn + scaled;
        match &mut self.state {
            State::Scan(scan) => {
                let image = render(&self.doc, scan.next, &self.motion)?;
                let cost = image_pixels(&image);
                scan.transparent |= image
                    .rgba
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|pixel| pixel[3] == 0);
                if let Some(table) = &mut scan.colors
                    && !table.include(&image)
                {
                    scan.colors = None;
                }
                scan.next += 1;
                if scan.next == frames {
                    let mut colors = scan.colors.take();
                    if let Some(table) = &mut colors
                        && !table.finish(scan.transparent)
                    {
                        colors = None;
                    }
                    let table = colors
                        .as_ref()
                        .map_or(&[][..], |table| table.bytes.as_slice());
                    let writer = BoundedWriter { bytes: Vec::new() };
                    let mut encoder = gif::Encoder::new(writer, self.width, self.height, table)
                        .map_err(encoding)?;
                    if self.options.looping {
                        encoder
                            .set_repeat(gif::Repeat::Infinite)
                            .map_err(encoding)?;
                    }
                    self.state = State::Encode(Box::new(Encode {
                        encoder,
                        colors,
                        transparent: scan.transparent,
                        next: 0,
                        previous: None,
                        pending: None,
                        delay_ms: 0,
                        written_ms: 0,
                        written_ticks: 0,
                        timing_adjusted: false,
                    }));
                }
                Ok(Step::Pending { cost })
            }
            State::Encode(encode) => {
                let scale = self.options.scale;
                if encode.next == frames {
                    // The last image waits for no successor.
                    let mut cost = 0;
                    if let Some(current) = encode.pending.take() {
                        encode.write(&current, scale)?;
                        cost = write_cost;
                    }
                    let State::Encode(encode) = std::mem::replace(&mut self.state, State::Finished)
                    else {
                        return Err(GifError::Internal(GifDefect::LostState));
                    };
                    let encode = *encode;
                    let timing_adjusted = encode.timing_adjusted;
                    let bytes = encode.encoder.into_inner().map_err(encoding)?.bytes;
                    return Ok(Step::Done {
                        cost,
                        output: GifExport {
                            bytes,
                            timing_adjusted,
                        },
                    });
                }
                let source = &self.doc.frames()[encode.next];
                let image = render(&self.doc, encode.next, &self.motion)?;
                let mut cost = image_pixels(&image);
                if encode.pending.as_ref().is_some_and(|p| p != &image) {
                    let current = encode
                        .pending
                        .take()
                        .ok_or(GifError::Internal(GifDefect::MissingFrame))?;
                    encode.write(&current, scale)?;
                    encode.previous = Some(current);
                    encode.delay_ms = 0;
                    cost += write_cost;
                }
                encode.pending = Some(image);
                encode.delay_ms += u64::from(source.duration_ms);
                encode.next += 1;
                Ok(Step::Pending { cost })
            }
            State::Finished => Err(GifError::Finished),
        }
    }
}

impl Job for GifJob {
    type Output = GifExport;
    type Error = GifError;

    /// One image: scanned for colors, or compared and encoded. A failure ends the job.
    fn step(&mut self) -> Result<Step<GifExport>, GifError> {
        let step = self.step_state();
        match &step {
            Ok(_) => self.progress.done += 1,
            Err(_) => self.state = State::Finished,
        }
        step
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

impl Encode {
    /// Writes `current` for the milliseconds gathered so far, so that it ends on the 10 ms
    /// nearest to its end in the document, and lasts at least `MIN_DELAY_TICKS`: identical
    /// frames merged keep their total duration, and rounding never adds up from image to image.
    fn write(&mut self, current: &Image, scale: u32) -> Result<(), GifError> {
        self.written_ms += self.delay_ms;
        let end = (self.written_ms + 5) / 10;
        let ticks = end
            .saturating_sub(self.written_ticks)
            .max(frames::MIN_DELAY_TICKS);
        self.written_ticks += ticks;
        self.timing_adjusted |= ticks * 10 != self.delay_ms;
        frames::write(
            &mut self.encoder,
            current,
            self.previous.as_ref(),
            ticks,
            frames::Encoding {
                scale,
                colors: self.colors.as_ref(),
                transparent: self.transparent,
            },
        )
    }
}

fn image_pixels(image: &Image) -> u64 {
    u64::from(image.width) * u64::from(image.height)
}

/// The GIF's width and height in pixels at `scale`, or the error `GifJob::new` would return for
/// that scale.
pub fn gif_dimensions(doc: &Document, scale: u32) -> Result<(u32, u32), GifError> {
    dimensions(doc, scale).map(|(w, h)| (u32::from(w), u32::from(h)))
}

fn dimensions(doc: &Document, scale: u32) -> Result<(u16, u16), GifError> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(GifError::BadScale);
    }
    let (width, height) = doc.geometry().image_size(doc.cols(), doc.rows());
    let (width, height) = (width * u64::from(scale), height * u64::from(scale));
    if width > u64::from(u16::MAX)
        || height > u64::from(u16::MAX)
        || width * height > MAX_GIF_PIXELS
    {
        return Err(GifError::TooLarge);
    }
    Ok((width as u16, height as u16))
}

fn render(doc: &Document, index: usize, motion: &MotionCache) -> Result<Image, GifError> {
    render_frame_cached(doc, index, 1, motion).map_err(render_error)
}

/// A frame that cannot be allocated is the user's to solve; any other failure of a frame the
/// export itself sized is a defect.
fn render_error(error: RenderError) -> GifError {
    match error {
        RenderError::OutOfMemory => GifError::OutOfMemory,
        _ => GifError::Internal(GifDefect::RenderFailed),
    }
}

struct BoundedWriter {
    bytes: Vec<u8>,
}

impl Write for BoundedWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_GIF_BYTES.saturating_sub(self.bytes.len()) {
            return Err(io::Error::other(Overflow));
        }
        self.bytes.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_that_cannot_be_allocated_says_so_and_any_other_render_failure_is_a_defect() {
        assert_eq!(
            render_error(RenderError::OutOfMemory),
            GifError::OutOfMemory
        );
        for other in [
            RenderError::NoSuchFrame,
            RenderError::BadScale,
            RenderError::OutsideCanvas,
            RenderError::Empty,
            RenderError::TooLarge,
        ] {
            assert_eq!(
                render_error(other),
                GifError::Internal(GifDefect::RenderFailed),
                "{other}"
            );
        }
    }

    #[test]
    fn running_out_of_memory_says_what_to_change_like_the_other_limits() {
        assert_eq!(
            GifError::OutOfMemory.to_string(),
            "GIF: not enough memory; reduce the scale or canvas size"
        );
    }
}
