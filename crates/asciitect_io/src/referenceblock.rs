//! ROLE: The reference block that ends a format 3 project file: where the picture lies, how it
//! shows, and the PNG it is stored as, in base64 lines.
//! INVARIANTS: The block is written from the PNG the picture already holds, never encoded
//! again; a fault of the picture is reported on the line of `png`, wherever the reading was
//! paused, and a line that cannot hold what the `png` line promised is refused before it is
//! decoded.

use std::fmt::Write as _;
use std::sync::Arc;

use asciitect_core::{MAX_REFERENCE_OFFSET, MAX_REFERENCE_WIDTH, Placement, Reference};

use crate::base64;
use crate::picture::{ImageError, MAX_PICTURE_PNG_BYTES, StoredPng};
use crate::text::{FormatError, Lines};

/// Bytes of the PNG a line of base64 holds: 1024 characters.
const BYTES_PER_LINE: usize = 768;

/// Writes the `reference` and `png` lines, then the picture's PNG as base64 lines of two
/// spaces and at most 1024 characters, the last one the shortest.
pub(crate) fn write_reference(out: &mut String, reference: &Reference) {
    let Placement {
        x,
        y,
        width,
        opacity,
        visible,
    } = reference.placement;
    let shown = if visible { "visible" } else { "hidden" };
    let png = reference.picture.png();
    let _ = writeln!(out, "reference {x} {y} {width} {opacity} {shown}");
    let _ = writeln!(out, "png {}", png.len());
    // WHY: 768 bytes make exactly 1024 characters, so cutting the bytes cuts the text where
    // cutting the whole text would, and no copy of it as long as the picture is made.
    for chunk in png.chunks(BYTES_PER_LINE) {
        out.push_str("  ");
        out.push_str(&base64::encode(chunk));
        out.push('\n');
    }
}

/// A reference block being read: the placement and the `png` line first, then the base64
/// lines a slice at a time, then the rows of the PNG a few at a time.
pub(crate) struct ReferenceRead {
    placement: Placement,
    /// The line of `png`, one-based: where a fault of the picture is reported.
    png_line: usize,
    /// The bytes of PNG the `png` line promises.
    len: usize,
    state: State,
}

enum State {
    /// The PNG as far as the lines read so far spell it.
    Text(Vec<u8>),
    /// The PNG, read, its rows being decoded.
    Rows(Box<StoredPng>),
}

impl ReferenceRead {
    /// Reads the `reference` and `png` lines.
    pub(crate) fn begin(lines: &mut Lines) -> Result<Self, FormatError> {
        let fields = lines.fields("reference", 5)?;
        let x: i32 = lines.number(fields[0])?;
        let y: i32 = lines.number(fields[1])?;
        let width: u32 = lines.number(fields[2])?;
        let opacity: u32 = lines.number(fields[3])?;
        let visible = match fields[4] {
            "visible" => true,
            "hidden" => false,
            other => {
                return Err(lines.error(format!(
                    "unknown visibility \"{other}\": expected visible or hidden"
                )));
            }
        };
        // The limits of a placement, as `Document::with_reference` holds them, said here on the
        // line that breaks them.
        let offsets = -MAX_REFERENCE_OFFSET..=MAX_REFERENCE_OFFSET;
        if opacity > 100 {
            return Err(lines.error("the opacity of the reference is 0 to 100"));
        }
        if !(1..=MAX_REFERENCE_WIDTH).contains(&width) {
            return Err(lines.error(format!(
                "the width of the reference is 1 to {MAX_REFERENCE_WIDTH} pixels"
            )));
        }
        if !offsets.contains(&x) || !offsets.contains(&y) {
            return Err(lines.error(format!(
                "the position of the reference is within {MAX_REFERENCE_OFFSET} pixels of the \
                 corner"
            )));
        }
        let placement = Placement {
            x,
            y,
            width,
            // WHY: at most 100, as checked.
            opacity: opacity as u8,
            visible,
        };

        let fields = lines.fields("png", 1)?;
        let png_line = lines.position();
        let len: usize = lines.number(fields[0])?;
        if len > MAX_PICTURE_PNG_BYTES {
            return Err(lines.error(ImageError::TooLarge.to_string()));
        }
        Ok(Self {
            placement,
            png_line,
            len,
            // A hostile `len` costs no more than the limit above, and only as the lines come.
            state: State::Text(Vec::new()),
        })
    }

    /// Reads on: the base64 lines until the PNG is whole, or the text up to byte `until` is; the
    /// call that reads the last of them also parses the header of the PNG; then its rows, one call
    /// apiece. Returns the reference once its last row is decoded. `work` grows by the units the
    /// decoding of rows cost, which the text read, the header and the copy below do not count.
    pub(crate) fn read(
        &mut self,
        lines: &mut Lines,
        until: usize,
        work: &mut u64,
    ) -> Result<Option<Reference>, FormatError> {
        let png_line = self.png_line;
        let fault = |message: String| FormatError {
            line: png_line,
            message,
        };
        match &mut self.state {
            State::Text(bytes) => {
                while bytes.len() < self.len && lines.offset() < until {
                    read_line(lines, bytes, self.len)?;
                }
                if bytes.len() < self.len {
                    return Ok(None);
                }
                // The bytes are copied into an `Arc` and the header parsed in this very call, the
                // one that read the last text, uncounted; the rows are the next calls' work.
                let png: Arc<[u8]> = std::mem::take(bytes).into();
                let stored = StoredPng::begin(png).map_err(fault)?;
                self.state = State::Rows(Box::new(stored));
                Ok(None)
            }
            State::Rows(stored) => {
                let step = stored.step().map_err(fault)?;
                *work += step.cost;
                Ok(step.picture.map(|picture| Reference {
                    picture,
                    placement: self.placement,
                }))
            }
        }
    }
}

/// Reads one base64 line of the PNG into `bytes`, which are `len` in all.
fn read_line(lines: &mut Lines, bytes: &mut Vec<u8>, len: usize) -> Result<(), FormatError> {
    let line = lines.next_line()?.trim();
    let room = len - bytes.len();
    // WHY: a line that cannot fit is refused before it is decoded, so that a line of a
    // gigabyte costs no memory: four characters hold three bytes, less the padding.
    if (line.len() / 4 * 3).saturating_sub(2) > room {
        return Err(lines.error("the image is longer than the `png` line says"));
    }
    let chunk = match base64::decode(line) {
        Some(chunk) if !chunk.is_empty() => chunk,
        _ => return Err(lines.error("expected a line of base64 text")),
    };
    if chunk.len() > room {
        return Err(lines.error("the image is longer than the `png` line says"));
    }
    // The writer pads only where the picture ends.
    if line.ends_with('=') && chunk.len() != room {
        return Err(lines.error("`=` ends the image: only its last line is padded"));
    }
    bytes.extend_from_slice(&chunk);
    Ok(())
}
