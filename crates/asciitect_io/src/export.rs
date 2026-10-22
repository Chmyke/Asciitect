use std::fmt;
use std::io::Write;
use std::sync::{Arc, Mutex};

use asciitect_core::{CellRect, Document};
use asciitect_render::{Image, MAX_PIXELS, MAX_SCALE, render_region};
use asciitect_text::ErrorText;

use crate::{Job, Progress, Step};

/// Why a PNG or text export failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    /// The frame index does not exist.
    NoSuchFrame,
    /// The scale is outside 1 to `asciitect_render::MAX_SCALE`.
    BadScale,
    /// The image would exceed `asciitect_render::MAX_PIXELS`; `even_at_scale_one` when no
    /// scale would do, and only a smaller canvas or font can help.
    TooLarge { even_at_scale_one: bool },
    /// The PNG encoder failed, with its message.
    Encode(String),
    /// A step was asked of an export that already ended.
    Finished,
}

impl ExportError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::NoSuchFrame => ErrorText::NoSuchFrame,
            Self::BadScale => ErrorText::BadScale { max: MAX_SCALE },
            Self::TooLarge {
                even_at_scale_one: true,
            } => ErrorText::ExportTooLargeAtScaleOne,
            Self::TooLarge {
                even_at_scale_one: false,
            } => ErrorText::ExportTooLarge,
            Self::Encode(message) => ErrorText::EncodePng {
                message: message.clone(),
            },
            Self::Finished => ErrorText::ExportFinished,
        }
    }
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for ExportError {}

/// Encodes RGBA pixels as a PNG file.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, ExportError> {
    let encode = |e: png::EncodingError| ExportError::Encode(e.to_string());
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(encode)?;
    writer.write_image_data(&image.rgba).map_err(encode)?;
    writer.finish().map_err(encode)?;
    Ok(bytes)
}

/// Renders one frame, layers merged, as a PNG file. Transparent backgrounds stay transparent.
/// A loop over [`PngJob`].
pub fn export_png(doc: &Document, frame: usize, scale: u32) -> Result<Vec<u8>, ExportError> {
    let mut job = PngJob::new(Arc::new(doc.clone()), frame, scale)?;
    loop {
        if let Step::Done { output, .. } = job.step()? {
            return Ok(output);
        }
    }
}

/// Pixels a step renders and compresses, about: a band of whole rows of cells, at least one.
/// Measured on the desktop (release), a million pixels take about 15 ms: a step of this size
/// takes about 8 ms there.
const BAND_PIXELS: u64 = 1 << 19;

/// A PNG export that advances one band of rows of cells at a time, then a last step that
/// closes the file: the whole image is never held, only one band and the compressed bytes.
/// Dropping the job cancels it.
pub struct PngJob {
    doc: Arc<Document>,
    frame: usize,
    scale: u32,
    /// Rows of cells per band.
    band: u32,
    next_row: u32,
    stream: Option<png::StreamWriter<'static, Bytes>>,
    bytes: Bytes,
    progress: Progress,
}

/// The file being written, shared with the encoder that writes into it.
#[derive(Clone, Default)]
struct Bytes(Arc<Mutex<Vec<u8>>>);

impl Write for Bytes {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| std::io::Error::other("PNG buffer poisoned"))?
            .extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl PngJob {
    /// Checks the frame, the scale and the size now, so a doomed export never starts.
    pub fn new(doc: Arc<Document>, frame: usize, scale: u32) -> Result<Self, ExportError> {
        if frame >= doc.frames().len() {
            return Err(ExportError::NoSuchFrame);
        }
        if !(1..=MAX_SCALE).contains(&scale) {
            return Err(ExportError::BadScale);
        }
        let geometry = doc.geometry();
        let (unscaled_width, unscaled_height) = geometry.image_size(doc.cols(), doc.rows());
        let unscaled = unscaled_width * unscaled_height;
        if unscaled * u64::from(scale).pow(2) > MAX_PIXELS {
            return Err(ExportError::TooLarge {
                even_at_scale_one: unscaled > MAX_PIXELS,
            });
        }
        // Each side is at most `MAX_PIXELS`, as the other is at least one pixel.
        let width = unscaled_width as u32 * scale;
        let height = unscaled_height as u32 * scale;
        let row_pixels = u64::from(width) * u64::from(geometry.cell_h * scale);
        let band = (BAND_PIXELS / row_pixels).clamp(1, u64::from(doc.rows())) as u32;
        let bytes = Bytes::default();
        let mut encoder = png::Encoder::new(bytes.clone(), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let stream = encoder
            .write_header()
            .and_then(png::Writer::into_stream_writer)
            .map_err(encoding)?;
        let steps = doc.rows().div_ceil(band) + 1;
        Ok(Self {
            doc,
            frame,
            scale,
            band,
            next_row: 0,
            stream: Some(stream),
            bytes,
            progress: Progress {
                done: 0,
                total: steps,
            },
        })
    }

    fn step_state(&mut self) -> Result<Step<Vec<u8>>, ExportError> {
        let mut stream = self.stream.take().ok_or(ExportError::Finished)?;
        let rows = self.doc.rows();
        if self.next_row == rows {
            // Closing the stream closes its writer, which ends the file.
            stream.finish().map_err(encoding)?;
            let bytes = std::mem::take(
                &mut *self
                    .bytes
                    .0
                    .lock()
                    .map_err(|_| ExportError::Encode("PNG buffer poisoned".to_owned()))?,
            );
            return Ok(Step::Done {
                cost: 1,
                output: bytes,
            });
        }
        let band = CellRect {
            x: 0,
            y: self.next_row,
            w: self.doc.cols(),
            h: self.band.min(rows - self.next_row),
        };
        // Frame, scale and size were checked when the job was made: only a cel that does not
        // match the canvas (a document built by hand) or a band the system has no memory for
        // is left to fail.
        let image = render_region(&self.doc, self.frame, band, self.scale)
            .map_err(|error| ExportError::Encode(format!("the frame cannot be drawn: {error}")))?;
        stream
            .write_all(&image.rgba)
            .map_err(|error| ExportError::Encode(error.to_string()))?;
        self.next_row += band.h;
        self.stream = Some(stream);
        // One and a half units per pixel: a million units take about 10 ms, as for the other
        // jobs (see `Step`).
        let pixels = u64::from(image.width) * u64::from(image.height);
        Ok(Step::Pending {
            cost: pixels + pixels / 2,
        })
    }
}

impl Job for PngJob {
    type Output = Vec<u8>;
    type Error = ExportError;

    /// One band rendered and compressed, or the file closed. A failure ends the job.
    fn step(&mut self) -> Result<Step<Vec<u8>>, ExportError> {
        let step = self.step_state();
        match &step {
            Ok(_) => self.progress.done += 1,
            Err(_) => self.stream = None,
        }
        step
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

fn encoding(error: png::EncodingError) -> ExportError {
    ExportError::Encode(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::default_font;
    use asciitect_core::{Cell, CellShape, ColorId, Font, GlyphId, Ink, Session};

    fn decode(bytes: &[u8]) -> Image {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
            .read_info()
            .unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        rgba.truncate(info.buffer_size());
        Image {
            width: info.width,
            height: info.height,
            rgba,
        }
    }

    #[test]
    fn a_png_decodes_back_to_the_same_pixels() {
        let image = Image {
            width: 2,
            height: 1,
            rgba: vec![255, 0, 0, 255, 0, 0, 0, 0],
        };
        let bytes = encode_png(&image).unwrap();
        assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
        assert_eq!(decode(&bytes), image);
    }

    #[test]
    fn export_reports_what_cannot_be_rendered() {
        let doc = Document::new(2, 2, default_font()).unwrap();
        assert_eq!(decode(&export_png(&doc, 0, 3).unwrap()).width, 48);
        assert_eq!(
            export_png(&doc, 1, 1).unwrap_err(),
            ExportError::NoSuchFrame
        );
        assert_eq!(export_png(&doc, 0, 0).unwrap_err(), ExportError::BadScale);
        assert_eq!(export_png(&doc, 0, 65).unwrap_err(), ExportError::BadScale);
        let huge = Document::new(1024, 1024, default_font()).unwrap();
        assert_eq!(
            export_png(&huge, 0, 2).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: false
            }
        );
        let huger = Document::new(1024, 1024, asciitect_core::Font::new(64, 64).unwrap()).unwrap();
        assert_eq!(
            export_png(&huger, 0, 1).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: true
            }
        );
        assert_eq!(
            export_png(&huger, 0, 2).unwrap_err(),
            ExportError::TooLarge {
                even_at_scale_one: true
            },
            "a larger scale gets the same advice"
        );
    }

    #[test]
    fn the_job_writes_the_pixels_of_the_frame_band_by_band_at_any_pace() {
        use crate::advance;
        // 300 rows of cells of 8 x 8 at scale 4: 32 x 9 600 pixels a band row, so bands of
        // several rows, the last one shorter.
        let mut doc = Document::new(4, 300, default_font()).unwrap();
        let hash = doc.font.by_char('#').unwrap();
        for y in (0..300).step_by(7) {
            let ink = Some(asciitect_core::Ink {
                glyph: hash,
                fg: asciitect_core::ColorId(y as u32 % 5),
            });
            doc.cel_mut(0, 0)
                .unwrap()
                .set(y % 4, y, asciitect_core::Cell { ink, bg: None });
        }
        let expected = asciitect_render::render_frame(&doc, 0, 4).unwrap();
        let doc = Arc::new(doc);
        let mut job = PngJob::new(doc.clone(), 0, 4).unwrap();
        let total = job.progress().total;
        assert!(total > 2, "several bands");
        let mut steps = 0;
        let bytes = loop {
            steps += 1;
            match job.step().unwrap() {
                Step::Pending { cost } => assert!(cost > 0),
                Step::Done { output, .. } => break output,
            }
        };
        assert_eq!(steps, total);
        assert_eq!(job.progress().done, total);
        assert_eq!(decode(&bytes), expected);
        assert_eq!(job.step().unwrap_err(), ExportError::Finished);
        // Whatever the budget per call, the same file.
        let mut fast = PngJob::new(doc, 0, 4).unwrap();
        let Step::Done { output, .. } = advance(&mut fast, u64::MAX).unwrap() else {
            panic!("one call runs it all");
        };
        assert_eq!(output, bytes);
    }

    /// The document with its cells made square.
    fn squared(doc: Document) -> Document {
        let mut session = Session::new(doc);
        assert!(session.set_cell_shape(CellShape::Square));
        session.doc().clone()
    }

    /// A document of `cols` by `rows` cells of a 2 by 4 font, square, with a glyph on a
    /// background in its corners.
    fn tall_square(cols: u32, rows: u32) -> Document {
        let mut font = Font::new(2, 4).unwrap();
        let bits = vec![true, false, false, true, true, true, false, false];
        font.insert(GlyphId(35), Some('#'), bits).unwrap();
        let mut doc = Document::new(cols, rows, font).unwrap();
        let ink = Some(Ink {
            glyph: GlyphId(35),
            fg: ColorId(1),
        });
        for (x, y) in [(0, 0), (cols as i32 - 1, rows as i32 - 1)] {
            let cell = Cell {
                ink,
                bg: Some(ColorId(2)),
            };
            doc.cel_mut(0, 0).unwrap().set(x, y, cell);
        }
        squared(doc)
    }

    #[test]
    fn a_square_drawing_exports_square_cells() {
        let doc = tall_square(2, 1);
        let image = decode(&export_png(&doc, 0, 3).unwrap());
        assert_eq!((image.width, image.height), (24, 12));
        assert_eq!(image, asciitect_render::render_frame(&doc, 0, 3).unwrap());
    }

    #[test]
    fn a_square_drawing_is_written_band_by_band_like_it_is_rendered() {
        // Cells of 4 x 4 pixels at scale 8: 32 x 300 cells make 1 024 x 9 600 pixels, in several
        // bands of whole rows.
        let doc = Arc::new(tall_square(32, 300));
        let mut job = PngJob::new(doc.clone(), 0, 8).unwrap();
        assert!(job.progress().total > 2, "several bands");
        let bytes = loop {
            if let Step::Done { output, .. } = job.step().unwrap() {
                break output;
            }
        };
        let expected = asciitect_render::render_frame(&doc, 0, 8).unwrap();
        let image = decode(&bytes);
        // Not `assert_eq!`: a difference would print 40 MB of pixels.
        assert_eq!(
            (image.width, image.height),
            (expected.width, expected.height)
        );
        assert!(image == expected, "the bands do not draw the frame");
    }

    #[test]
    fn square_cells_can_make_a_drawing_too_large() {
        // 600 x 512 cells of 8 x 16 pixels fit; of 16 x 16, they outgrow MAX_PIXELS.
        let native = Document::new(600, 512, Font::new(8, 16).unwrap()).unwrap();
        assert!(PngJob::new(Arc::new(native.clone()), 0, 1).is_ok());
        let square = squared(native);
        let too_large = ExportError::TooLarge {
            even_at_scale_one: true,
        };
        assert_eq!(
            PngJob::new(Arc::new(square.clone()), 0, 1).err(),
            Some(too_large.clone())
        );
        assert_eq!(export_png(&square, 0, 1).unwrap_err(), too_large);
    }

    #[test]
    fn a_doomed_job_is_refused_before_its_first_step() {
        let doc = Arc::new(Document::new(2, 2, default_font()).unwrap());
        assert_eq!(
            PngJob::new(doc.clone(), 1, 1).err(),
            Some(ExportError::NoSuchFrame)
        );
        assert_eq!(PngJob::new(doc, 0, 0).err(), Some(ExportError::BadScale));
        let huge = Arc::new(Document::new(1024, 1024, default_font()).unwrap());
        assert_eq!(
            PngJob::new(huge, 0, 2).err(),
            Some(ExportError::TooLarge {
                even_at_scale_one: false
            })
        );
    }

    #[test]
    fn each_export_error_tells_the_user_what_to_change() {
        assert_eq!(ExportError::NoSuchFrame.to_string(), "no such frame");
        assert_eq!(ExportError::BadScale.to_string(), "scale must be 1 to 64");
        assert_eq!(
            ExportError::TooLarge {
                even_at_scale_one: false
            }
            .to_string(),
            "the image would be too large; lower the scale"
        );
        assert_eq!(
            ExportError::TooLarge {
                even_at_scale_one: true
            }
            .to_string(),
            "the image would be too large even at scale 1; use a smaller canvas or font"
        );
    }

    #[test]
    fn pixels_that_do_not_fill_the_image_fail_with_the_message_of_the_encoder() {
        let image = Image {
            width: 2,
            height: 1,
            rgba: vec![0; 4],
        };
        let error = encode_png(&image).unwrap_err();
        assert_eq!(
            error.to_string(),
            "PNG encoding failed: wrong data size, expected 8 got 4"
        );
    }
}
