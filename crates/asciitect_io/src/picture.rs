//! ROLE: The picture a project stores as its reference: the limits of one, the PNG it is
//! kept as, how a picture too large is reduced, and how a stored PNG is read back a few rows at
//! a time.
//! INVARIANTS: A picture made here is within every limit; the PNG a project stores is the 8-bit
//! RGBA, non-interlaced one `picture_from_rgba` writes, and the only one the reading accepts;
//! no float, so that a picture reduced on one target is the same on every other.

use std::fmt;
use std::io::Cursor;
use std::sync::Arc;

use asciitect_core::Picture;

use crate::reading::{STEP_BYTES, UNITS_PER_BYTE};

/// The most pixels a picture is across or high.
pub const MAX_PICTURE_SIDE: u32 = 8192;

/// The most pixels a picture holds in all: 64 MiB of RGBA.
pub const MAX_PICTURE_PIXELS: u64 = 16_777_216;

/// The most bytes the PNG of a stored picture may be. WHY: Mickaël's choice of 2026-10-22, so
/// that a photograph of 12 million pixels, whose fast PNG is about 23 MiB, is kept whole and
/// at once; at 16 MiB it was halved, or compressed for seconds. Its base64 takes about 45 MB of
/// a project, which the browser version opens up to 64 MiB.
pub const MAX_PICTURE_PNG_BYTES: usize = 32 * 1024 * 1024;

/// The most bytes an image file may be to be imported: the size of the files the browser
/// version opens (`MAX_FILE_BYTES` of the application).
pub const MAX_IMAGE_FILE_BYTES: usize = 64 * 1024 * 1024;

/// The most pixels an image file may claim in its header to be imported, before it is reduced:
/// 256 MiB of RGBA. WHY: the pixels of an image are made only for an image within it, so that a
/// small file cannot ask for gigabytes.
pub const MAX_DECODED_PIXELS: u64 = 64 * 1024 * 1024;

/// Why an image could not become a picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
    /// The file is none of the formats that are read.
    NotAnImage,
    /// The file is of a format that is read, but it could not be: the reason, in plain words.
    Unreadable(String),
    /// The image's header claims more than `MAX_DECODED_PIXELS` pixels: the file may be sound,
    /// but it is not decoded.
    TooManyPixels,
    /// The PNG a project would store is larger than `MAX_PICTURE_PNG_BYTES`.
    TooLarge,
    /// A GIF holds more images than `MAX_ANIMATION_FRAMES`: it is not decoded to convert it.
    TooManyFrames,
    /// The pixels of a GIF's images, composed, would take more than `MAX_ANIMATION_BYTES`.
    AnimationTooLarge,
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAnImage => write!(f, "This file is not a PNG, JPEG or GIF image."),
            Self::Unreadable(detail) => write!(f, "The image could not be read: {detail}"),
            Self::TooManyPixels => write!(
                f,
                "The image is too large: it has more than {} million pixels. Reduce it first.",
                MAX_DECODED_PIXELS / 1_000_000
            ),
            Self::TooLarge => write!(
                f,
                "the reference image is larger than {} MiB",
                MAX_PICTURE_PNG_BYTES >> 20
            ),
            Self::TooManyFrames => write!(
                f,
                "This GIF has too many images to convert (at most {}).",
                crate::image_import::MAX_ANIMATION_FRAMES
            ),
            Self::AnimationTooLarge => write!(f, "This GIF is too large to convert."),
        }
    }
}

impl std::error::Error for ImageError {}

/// Encodes straight RGBA as the 8-bit RGBA, non-interlaced PNG a project stores. The picture
/// must already be within `MAX_PICTURE_SIDE` and `MAX_PICTURE_PIXELS` (`reduced_rgba` brings
/// it there). The PNG is compressed fast when that fits in `MAX_PICTURE_PNG_BYTES`, and more
/// only when it does not; when even the most compressed would not fit, which a sample of the
/// rows tells before it is made, this is `ImageError::TooLarge`: a smaller picture will do.
pub fn picture_from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Picture, ImageError> {
    let wanted = u128::from(width) * u128::from(height) * 4;
    if width == 0 || height == 0 || wanted != rgba.len() as u128 {
        return Err(ImageError::Unreadable(format!(
            "{} bytes of pixels cannot make a picture of {width} by {height} pixels",
            rgba.len()
        )));
    }
    if width > MAX_PICTURE_SIDE
        || height > MAX_PICTURE_SIDE
        || u64::from(width) * u64::from(height) > MAX_PICTURE_PIXELS
    {
        return Err(ImageError::Unreadable(format!(
            "{width} by {height} pixels is more than {MAX_PICTURE_SIDE} on a side or \
             {MAX_PICTURE_PIXELS} in all"
        )));
    }
    let png = encode_stored(width, height, &rgba, MAX_PICTURE_PNG_BYTES)?;
    Picture::new(width, height, rgba.into(), png.into())
        .map_err(|error| ImageError::Unreadable(error.to_string()))
}

/// The compressions a stored PNG is tried with, the fastest first: the first whose PNG fits is
/// kept. Measured on the desktop (release), for a photograph of 4000 by 3000 pixels, `Fast`
/// (fdeflate) takes 77 ms and `Balanced` (zlib level 6) 3.9 s, for a PNG 29 % smaller.
const COMPRESSIONS: [png::Compression; 2] = [png::Compression::Fast, png::Compression::Balanced];

/// The sample a PNG's size is told from: a band of `SAMPLE_BAND_ROWS` rows in each stretch of
/// `SAMPLE_STRIDE_ROWS`, a sixteenth of a large picture. WHY: the first row of a band is
/// filtered against a row far above it, which compresses less; measured on photographs, bands
/// of 32 rows tell the size within 1 %, bands of 8 rows overstate it by up to 7 %.
const SAMPLE_BAND_ROWS: u32 = 32;
const SAMPLE_STRIDE_ROWS: u32 = 512;

/// How far past the limit an estimate may be, as a fraction of it, one twentieth, and its PNG
/// still be made. WHY: a picture whose PNG would fit must not be reduced on an estimate; the
/// estimates measured are within 1 %.
const ESTIMATE_MARGIN: usize = 20;

/// The PNG of `rgba` compressed as little as will fit in `max_bytes`, or `TooLarge` when even
/// the most compressed would not.
fn encode_stored(
    width: u32,
    height: u32,
    rgba: &[u8],
    max_bytes: usize,
) -> Result<Vec<u8>, ImageError> {
    stored_with(width, height, rgba, max_bytes, encode)
}

/// `encode_stored`, with `encode` making each PNG, so that a test sees which are made.
/// Each compression is first tried on a sample of the rows, and the whole picture is compressed
/// only when the sample says that its PNG can fit. WHY: a large photograph takes seconds to
/// compress well, and its PNG is often too large even so: it is reduced without being made.
fn stored_with(
    width: u32,
    height: u32,
    rgba: &[u8],
    max_bytes: usize,
    mut encode: impl FnMut(u32, u32, &[u8], png::Compression) -> Result<Vec<u8>, ImageError>,
) -> Result<Vec<u8>, ImageError> {
    let sample = Sample::of(width, height, rgba);
    let tolerated = max_bytes.saturating_add(max_bytes / ESTIMATE_MARGIN);
    for compression in COMPRESSIONS {
        if sample.estimate(compression, &mut encode)? > tolerated {
            continue;
        }
        let png = encode(width, height, rgba, compression)?;
        if png.len() <= max_bytes {
            return Ok(png);
        }
    }
    Err(ImageError::TooLarge)
}

/// Bands of rows spread evenly down a picture, to tell from their PNG how large the picture's
/// would be.
struct Sample {
    width: u32,
    height: u32,
    /// The rows the bands hold, in all.
    rows: u32,
    rgba: Vec<u8>,
}

impl Sample {
    fn of(width: u32, height: u32, rgba: &[u8]) -> Self {
        let row_bytes = width as usize * 4;
        let band = SAMPLE_BAND_ROWS.min(height);
        let bands = height.div_ceil(SAMPLE_STRIDE_ROWS);
        let mut pixels = Vec::with_capacity(bands as usize * band as usize * row_bytes);
        for index in 0..bands {
            // Centred on the middle of its stretch, within the picture. WHY: when there are two
            // bands or more, a stretch is more than `SAMPLE_STRIDE_ROWS / 2` rows, far more
            // than a band, so that two bands never overlap.
            let middle = u64::from(height) * (2 * u64::from(index) + 1) / (2 * u64::from(bands));
            let first = (middle as u32).saturating_sub(band / 2).min(height - band) as usize;
            pixels.extend_from_slice(&rgba[first * row_bytes..(first + band as usize) * row_bytes]);
        }
        Self {
            width,
            height,
            rows: bands * band,
            rgba: pixels,
        }
    }

    /// How large the PNG of the whole picture would be, compressed as `compression` says: that
    /// of the sample, `encode` making it, scaled to the rows of the picture.
    fn estimate(
        &self,
        compression: png::Compression,
        encode: &mut impl FnMut(u32, u32, &[u8], png::Compression) -> Result<Vec<u8>, ImageError>,
    ) -> Result<usize, ImageError> {
        let png = encode(self.width, self.rows, &self.rgba, compression)?;
        let whole = png.len() as u128 * u128::from(self.height) / u128::from(self.rows);
        Ok(usize::try_from(whole).unwrap_or(usize::MAX))
    }
}

/// `rgba` as the 8-bit RGBA, non-interlaced PNG a project stores, compressed as `compression`
/// says.
/// WHY: made in memory and measured once whole: png 0.18 compresses the whole image before it
/// writes any of it, so a writer that refused to go past a limit would not save the work.
fn encode(
    width: u32,
    height: u32,
    rgba: &[u8],
    compression: png::Compression,
) -> Result<Vec<u8>, ImageError> {
    let mut png = Vec::new();
    let written = (|| {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(compression);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(rgba)?;
        writer.finish()
    })();
    written.map_err(|error| ImageError::Unreadable(error.to_string()))?;
    Ok(png)
}

/// The same picture at most `max_side` wide and high and `max_pixels` in all, by area
/// averaging in straight alpha; the picture itself when it already fits.
///
/// Each pixel of the result is the mean of the area it covers, the pixels a cut leaves in part
/// counting for the part. The colors are weighted by their alpha, so that a clear pixel, whose
/// color means nothing, does not tint the pixels beside it; the alpha is the plain mean.
/// `rgba` must hold `width * height` pixels, `width` and `height` at least 1.
pub fn reduced_rgba(
    width: u32,
    height: u32,
    rgba: &[u8],
    max_side: u32,
    max_pixels: u64,
) -> (u32, u32, Vec<u8>) {
    assert!(
        width >= 1
            && height >= 1
            && u128::from(width) * u128::from(height) * 4 == rgba.len() as u128,
        "{} bytes are not the pixels of a {width} by {height} picture",
        rgba.len()
    );
    let (to_width, to_height) = fitted_size(width, height, max_side, max_pixels);
    if (to_width, to_height) == (width, height) {
        return (width, height, rgba.to_vec());
    }
    let reduced = area_average(rgba, (width, height), (to_width, to_height));
    (to_width, to_height, reduced)
}

/// The size of a picture of `width` by `height` once it fits `max_side` and `max_pixels`: the
/// size itself when it does, else the same proportions, to the nearest pixel, and never larger
/// than the picture.
fn fitted_size(width: u32, height: u32, max_side: u32, max_pixels: u64) -> (u32, u32) {
    let (max_side, max_pixels) = (u128::from(max_side.max(1)), u128::from(max_pixels.max(1)));
    let (mut w, mut h) = (u128::from(width), u128::from(height));
    // The sides first: the longer one becomes the limit, the other follows, rounded.
    let longest = w.max(h);
    if longest > max_side {
        let scaled = |side: u128| ((side * max_side + longest / 2) / longest).max(1);
        (w, h) = (scaled(w), scaled(h));
    }
    // Then the area: both sides shrink by the same factor, that is by the root of the ratio
    // of the areas, rounded down so that the area never passes the limit.
    if w * h > max_pixels {
        (w, h) = (
            (max_pixels * w / h).isqrt().max(1),
            (max_pixels * h / w).isqrt().max(1),
        );
        // A side held at one pixel leaves the other the whole area to grow in.
        if w == 1 {
            h = h.min(max_pixels);
        }
        if h == 1 {
            w = w.min(max_pixels);
        }
    }
    // WHY: both are at most the sides they came from, which are `u32`.
    (w as u32, h as u32)
}

/// One axis of an area average: for each destination index, the source indices it covers and
/// how much of each. Lengths are in units of a source pixel divided by the destination size,
/// so every destination index weighs the source size in all and no fraction is needed.
struct Axis {
    /// The first source index each destination index covers.
    first: Vec<usize>,
    /// Where the weights of each destination index start in `weights`, and one past the last.
    starts: Vec<usize>,
    weights: Vec<u64>,
}

impl Axis {
    fn new(source: u32, destination: u32) -> Self {
        let (source, destination) = (u128::from(source), u128::from(destination));
        let mut axis = Self {
            first: Vec::with_capacity(destination as usize),
            starts: Vec::with_capacity(destination as usize + 1),
            weights: Vec::new(),
        };
        for index in 0..destination {
            // The destination pixel covers [from, to); source pixel `x` covers
            // [x * destination, (x + 1) * destination).
            let (from, to) = (index * source, (index + 1) * source);
            let (first, last) = (from / destination, (to - 1) / destination);
            axis.first.push(first as usize);
            axis.starts.push(axis.weights.len());
            for x in first..=last {
                let overlap = ((x + 1) * destination).min(to) - (x * destination).max(from);
                axis.weights.push(overlap as u64);
            }
        }
        axis.starts.push(axis.weights.len());
        axis
    }

    /// The source indices destination `index` covers and the weight of each.
    fn covers(&self, index: usize) -> impl Iterator<Item = (usize, u64)> + '_ {
        let weights = &self.weights[self.starts[index]..self.starts[index + 1]];
        weights
            .iter()
            .enumerate()
            .map(move |(at, &weight)| (self.first[index] + at, weight))
    }
}

/// `rgba`, of `from` pixels, as a picture of `to` pixels, each the mean of the area it covers.
/// WHY: the sums hold at most 255 * 255 * (the pixels of the source), far from the end of a
/// `u64` for any picture that fits in memory.
fn area_average(rgba: &[u8], from: (u32, u32), to: (u32, u32)) -> Vec<u8> {
    let columns = Axis::new(from.0, to.0);
    let rows = Axis::new(from.1, to.1);
    let total = u64::from(from.0) * u64::from(from.1);
    let stride = from.0 as usize * 4;
    let mut out = Vec::with_capacity(to.0 as usize * to.1 as usize * 4);
    for row in 0..to.1 as usize {
        for column in 0..to.0 as usize {
            // Weighed by alpha, for the colors; plain, for the colors of a clear area.
            let (mut alpha, mut weighed, mut plain) = (0u64, [0u64; 3], [0u64; 3]);
            for (y, row_weight) in rows.covers(row) {
                for (x, column_weight) in columns.covers(column) {
                    let weight = row_weight * column_weight;
                    let at = y * stride + x * 4;
                    let pixel = &rgba[at..at + 4];
                    let by_alpha = u64::from(pixel[3]) * weight;
                    alpha += by_alpha;
                    for channel in 0..3 {
                        weighed[channel] += u64::from(pixel[channel]) * by_alpha;
                        plain[channel] += u64::from(pixel[channel]) * weight;
                    }
                }
            }
            for channel in 0..3 {
                // A clear area has no weights: its colors are the plain mean.
                let mean = (weighed[channel] + alpha / 2)
                    .checked_div(alpha)
                    .unwrap_or_else(|| (plain[channel] + total / 2) / total);
                out.push(mean as u8);
            }
            out.push(((alpha + total / 2) / total) as u8);
        }
    }
    out
}

/// Bytes of decoded pixels that cost one work unit. Measured on the desktop (release), inflating
/// and unfiltering a PNG takes 0.5 to 1.1 ns for each byte of pixels, from a flat picture to a
/// photograph, and a unit is about 9 ns (see `STEP_BYTES`): 8 bytes would be exact for the
/// slowest, 4 leave it a margin of two.
const DECODED_BYTES_PER_UNIT: u64 = 4;

/// The work units the decoding of `bytes` bytes of pixels costs, at least one.
pub(crate) fn decoding_units(bytes: u64) -> u64 {
    bytes.div_ceil(DECODED_BYTES_PER_UNIT).max(1)
}

/// Bytes of pixels that cost one work unit to move into the shared buffer a picture holds.
/// Measured on the desktop (release), 16 MiB take 3 to 5 ms, up to 0.34 ns for each byte: 26
/// bytes per unit of 9 ns, and 16 leave a margin of one half. The move is one copy that cannot
/// be cut in steps: the largest picture, 64 MiB, costs the step that makes it a few steps of
/// text.
const COPIED_BYTES_PER_UNIT: u64 = 16;

/// The work units the move of `bytes` bytes of pixels into a picture costs, at least one.
pub(crate) fn copying_units(bytes: u64) -> u64 {
    bytes.div_ceil(COPIED_BYTES_PER_UNIT).max(1)
}

/// Rows of pixels a step of the reading decodes, at most: as many as cost a step of text for
/// the widest picture, a row of it being `MAX_PICTURE_SIDE` pixels of four bytes. A narrower
/// picture takes the same rows for less, and its steps report the less they cost.
pub(crate) const PNG_ROWS_PER_STEP: u32 = {
    let row_bytes = MAX_PICTURE_SIDE as u64 * 4;
    let rows = STEP_BYTES as u64 * UNITS_PER_BYTE * DECODED_BYTES_PER_UNIT / row_bytes;
    assert!(rows >= 1 && rows <= u32::MAX as u64);
    rows as u32
};

/// Why a PNG that is not the stored kind is refused.
const NOT_RGBA: &str = "the reference image must be an 8-bit RGBA PNG";

/// Why a PNG that is the stored kind cannot be read.
fn damaged(error: impl fmt::Display) -> String {
    format!("the reference image is damaged: {error}")
}

/// What a step of the reading of a stored PNG did.
pub(crate) struct StoredStep {
    /// The work it cost, in the units of the reading of a project.
    pub(crate) cost: u64,
    /// The picture, once the last row is decoded.
    pub(crate) picture: Option<Picture>,
}

/// A stored PNG being decoded, a few rows at a time.
/// WHY: the rows are read one by one and the reading stops after the last: what follows them in
/// the stream (a trailing chunk, the rest of a bomb of data that inflates far past the image)
/// is never read, so that no input costs more than its picture does.
pub(crate) struct StoredPng {
    png: Arc<[u8]>,
    reader: png::Reader<Cursor<Arc<[u8]>>>,
    width: u32,
    height: u32,
    rgba: Vec<u8>,
    rows: u32,
}

impl StoredPng {
    /// Checks the header of `png` and gets ready to decode it. The message of an error is the
    /// one a project file is refused with.
    /// The chunks that come before the first row are read here, all at once: the stored PNG has
    /// none but the header, and a file that has more pays for them in this one call, at most
    /// `MAX_PICTURE_PNG_BYTES` of them.
    pub(crate) fn begin(png: Arc<[u8]>) -> Result<Self, String> {
        let mut decoder = png::Decoder::new(Cursor::new(png.clone()));
        decoder.set_ignore_text_chunk(true);
        decoder.set_ignore_iccp_chunk(true);
        let header = decoder
            .read_header_info()
            .map_err(|_| NOT_RGBA.to_owned())?;
        if header.color_type != png::ColorType::Rgba
            || header.bit_depth != png::BitDepth::Eight
            || header.interlaced
        {
            return Err(NOT_RGBA.to_owned());
        }
        let (width, height) = (header.width, header.height);
        if width > MAX_PICTURE_SIDE
            || height > MAX_PICTURE_SIDE
            || u64::from(width) * u64::from(height) > MAX_PICTURE_PIXELS
        {
            return Err(format!(
                "the reference image is larger than {MAX_PICTURE_SIDE} pixels on a side or \
                 {MAX_PICTURE_PIXELS} pixels in all"
            ));
        }
        let reader = decoder.read_info().map_err(damaged)?;
        if reader.info().animation_control.is_some() {
            return Err(NOT_RGBA.to_owned());
        }
        Ok(Self {
            png,
            reader,
            width,
            height,
            rgba: Vec::with_capacity(width as usize * height as usize * 4),
            rows: 0,
        })
    }

    /// Decodes at most `PNG_ROWS_PER_STEP` more rows; once all are decoded, the step after
    /// gives the picture, for moving its pixels into a buffer that can be shared is a step of
    /// its own.
    pub(crate) fn step(&mut self) -> Result<StoredStep, String> {
        let row_len = self.width as usize * 4;
        if self.rows == self.height {
            return self.finish();
        }
        let rows = (self.height - self.rows).min(PNG_ROWS_PER_STEP);
        for _ in 0..rows {
            let row = self
                .reader
                .next_row()
                .map_err(damaged)?
                .ok_or_else(|| damaged("it ends before its last row"))?;
            if row.data().len() != row_len {
                return Err(damaged("a row is not as wide as the image"));
            }
            self.rgba.extend_from_slice(row.data());
        }
        self.rows += rows;
        Ok(StoredStep {
            cost: decoding_units(u64::from(rows) * row_len as u64),
            picture: None,
        })
    }

    /// The picture, its pixels moved into a buffer that clones share.
    fn finish(&mut self) -> Result<StoredStep, String> {
        let bytes = self.rgba.len() as u64;
        let rgba: Arc<[u8]> = std::mem::take(&mut self.rgba).into();
        let picture = Picture::new(self.width, self.height, rgba, self.png.clone())
            .map_err(|error| error.to_string())?;
        Ok(StoredStep {
            cost: copying_units(bytes),
            picture: Some(picture),
        })
    }
}

#[cfg(test)]
pub(crate) fn noisy_rgba(width: u32, height: u32, seed: u64) -> Vec<u8> {
    let mut state = seed | 1;
    (0..u64::from(width) * u64::from(height) * 4)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 29) as u8
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

    const NOT_RGBA: &str = "the reference image must be an 8-bit RGBA PNG";

    /// Decodes a stored PNG step by step: the picture and the rows each step decoded.
    fn decode_all(png: Arc<[u8]>) -> Result<(Picture, Vec<u32>), String> {
        let mut stored = StoredPng::begin(png)?;
        let mut rows = Vec::new();
        loop {
            let before = stored.rows;
            let step = stored.step()?;
            rows.push(stored.rows - before);
            if let Some(picture) = step.picture {
                return Ok((picture, rows));
            }
            assert!(rows.len() < 100_000, "the decoding never ends");
        }
    }

    /// The bitwise CRC-32 of a chunk, to write the few PNGs these tests cannot ask the encoder
    /// for.
    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = !0u32;
        for &byte in bytes {
            crc ^= u32::from(byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        !crc
    }

    /// A PNG that is nothing but a header: enough for whatever is refused before a pixel is read.
    fn header_only(width: u32, height: u32, depth: u8, color: u8, interlace: u8) -> Arc<[u8]> {
        let mut chunk = b"IHDR".to_vec();
        chunk.extend_from_slice(&width.to_be_bytes());
        chunk.extend_from_slice(&height.to_be_bytes());
        chunk.extend_from_slice(&[depth, color, 0, 0, interlace]);
        let mut png = SIGNATURE.to_vec();
        png.extend_from_slice(&13u32.to_be_bytes());
        png.extend_from_slice(&chunk);
        png.extend_from_slice(&crc32(&chunk).to_be_bytes());
        png.into()
    }

    fn refusal(png: Arc<[u8]>) -> String {
        match StoredPng::begin(png) {
            Ok(_) => panic!("the PNG was accepted"),
            Err(message) => message,
        }
    }

    #[test]
    fn a_picture_round_trips_through_its_png() {
        // A single pixel, a few rows, and more rows than a step decodes, so that the last step
        // is a short one.
        for (width, height) in [(1, 1), (40, 30), (3, 2 * PNG_ROWS_PER_STEP + 5)] {
            let mut rgba = noisy_rgba(width, height, 7);
            // A clear pixel keeps the color it was given.
            rgba[3] = 0;
            let picture = picture_from_rgba(width, height, rgba.clone()).unwrap();
            assert_eq!((picture.width(), picture.height()), (width, height));
            assert_eq!(&picture.rgba()[..], &rgba[..]);
            assert_eq!(&picture.png()[..8], &SIGNATURE);
            let (read, rows) = decode_all(picture.png().clone()).unwrap();
            assert_eq!(read, picture, "{width} x {height}");
            assert_eq!(rows.iter().sum::<u32>(), height);
            assert!(
                rows.iter().all(|&rows| rows <= PNG_ROWS_PER_STEP),
                "{rows:?}"
            );
        }
    }

    #[test]
    fn the_stored_png_is_an_8_bit_rgba_png_that_is_not_interlaced() {
        let picture = picture_from_rgba(3, 2, noisy_rgba(3, 2, 1)).unwrap();
        let decoder = png::Decoder::new(Cursor::new(picture.png().clone()));
        let reader = decoder.read_info().unwrap();
        let info = reader.info();
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert!(!info.interlaced);
        assert!(info.animation_control.is_none());
    }

    #[test]
    fn pixels_that_do_not_match_a_size_within_the_limits_are_refused() {
        let unreadable = |width, height, bytes| {
            matches!(
                picture_from_rgba(width, height, vec![0; bytes]),
                Err(ImageError::Unreadable(_))
            )
        };
        assert!(unreadable(2, 2, 15));
        assert!(unreadable(2, 2, 17));
        assert!(unreadable(0, 3, 0));
        assert!(unreadable(3, 0, 0));
        // A side or the area over its limit is refused before anything is encoded.
        assert!(unreadable(
            MAX_PICTURE_SIDE + 1,
            1,
            4 * (MAX_PICTURE_SIDE as usize + 1)
        ));
        assert!(unreadable(
            1,
            MAX_PICTURE_SIDE + 1,
            4 * (MAX_PICTURE_SIDE as usize + 1)
        ));
        assert!(unreadable(4097, 4097, 4 * 4097 * 4097));
    }

    #[test]
    fn a_png_beyond_its_limit_is_too_large() {
        // The limit is a parameter of the encoding, so that this needs no 32 MiB picture. Noise
        // does not compress, whatever the compression.
        let rgba = noisy_rgba(40, 30, 3);
        let png = encode_stored(40, 30, &rgba, usize::MAX).unwrap();
        assert!(png.len() > 100);
        assert_eq!(encode_stored(40, 30, &rgba, png.len()).unwrap(), png);
        assert_eq!(
            encode_stored(40, 30, &rgba, png.len() / 2),
            Err(ImageError::TooLarge)
        );
        assert_eq!(
            ImageError::TooLarge.to_string(),
            "the reference image is larger than 32 MiB"
        );
    }

    /// `rgba` of a picture each of whose rows repeats a pattern of four pixels of noise: zlib
    /// finds the repeats, fdeflate looks only for runs of zeros, so that the `Fast` PNG is many
    /// times the `Balanced` one. `width` is a multiple of four.
    fn patterned(width: u32, height: u32) -> Vec<u8> {
        noisy_rgba(4, height, 6)
            .as_chunks::<16>()
            .0
            .iter()
            .flat_map(|pattern| pattern.repeat(width as usize / 4))
            .collect()
    }

    /// The PNGs `stored_with` asked for: the rows of each, and whether it was the fast one.
    type Asked = Vec<(u32, bool)>;

    /// The result of `stored_with`, and the PNGs it asked for.
    fn stored_and_asked(
        width: u32,
        height: u32,
        rgba: &[u8],
        max_bytes: usize,
    ) -> (Result<Vec<u8>, ImageError>, Asked) {
        let mut asked = Vec::new();
        let stored = stored_with(
            width,
            height,
            rgba,
            max_bytes,
            |w, h, pixels, compression| {
                asked.push((h, matches!(compression, png::Compression::Fast)));
                encode(w, h, pixels, compression)
            },
        );
        (stored, asked)
    }

    #[test]
    fn the_fast_png_is_kept_when_it_fits() {
        let (width, height) = (64, 600);
        let rgba = patterned(width, height);
        let fast = encode(width, height, &rgba, png::Compression::Fast).unwrap();
        for max_bytes in [usize::MAX, fast.len()] {
            let (stored, asked) = stored_and_asked(width, height, &rgba, max_bytes);
            assert_eq!(stored.unwrap(), fast);
            // The sample, two bands of 32 rows, then the whole picture.
            assert_eq!(asked, [(64, true), (height, true)]);
        }
    }

    #[test]
    fn a_png_its_sample_says_is_too_large_is_never_made() {
        let (width, height) = (64, 600);
        let rgba = patterned(width, height);
        let fast = encode(width, height, &rgba, png::Compression::Fast).unwrap();
        let small = encode(width, height, &rgba, png::Compression::Balanced).unwrap();
        assert!(
            small.len() * 4 < fast.len(),
            "{} against {}",
            small.len(),
            fast.len()
        );
        // Between the two: the fast PNG is told too large by its sample, and not made.
        let (stored, asked) = stored_and_asked(width, height, &rgba, small.len() * 2);
        assert_eq!(stored.unwrap(), small);
        assert_eq!(asked, [(64, true), (64, false), (height, false)]);
        // Below both: no PNG of the whole picture is made at all.
        let (stored, asked) = stored_and_asked(width, height, &rgba, small.len() / 4);
        assert_eq!(stored, Err(ImageError::TooLarge));
        assert_eq!(asked, [(64, true), (64, false)]);
    }

    #[test]
    fn a_png_made_over_the_limit_leads_to_the_next_compression() {
        // 32 rows: the sample is the whole picture, and its estimate the very size of the PNG.
        let (width, height) = (64, 32);
        let rgba = patterned(width, height);
        let fast = encode(width, height, &rgba, png::Compression::Fast).unwrap();
        let small = encode(width, height, &rgba, png::Compression::Balanced).unwrap();
        // One byte short of the fast PNG is within the margin of an estimate: the PNG is made,
        // found too large, and the next compression tried.
        let (stored, asked) = stored_and_asked(width, height, &rgba, fast.len() - 1);
        assert_eq!(stored.unwrap(), small);
        assert_eq!(asked, [(32, true), (32, true), (32, false), (32, false)]);
    }

    #[test]
    fn the_sample_is_bands_of_whole_rows_spread_down_the_picture() {
        for height in [1, 31, 32, 33, 511, 512, 513, 1000, 1536, 4097] {
            // A picture one pixel wide whose every pixel is the number of its row.
            let rgba: Vec<u8> = (0..height).flat_map(u32::to_be_bytes).collect();
            let sample = Sample::of(1, height, &rgba);
            let rows: Vec<u32> = sample
                .rgba
                .as_chunks::<4>()
                .0
                .iter()
                .map(|&pixel| u32::from_be_bytes(pixel))
                .collect();
            let band = SAMPLE_BAND_ROWS.min(height);
            let bands = height.div_ceil(SAMPLE_STRIDE_ROWS);
            assert_eq!(sample.rows, band * bands, "{height}");
            assert_eq!(rows.len() as u32, sample.rows, "{height}");
            // Whole rows, each band of rows that follow one another, one band below the other.
            for chunk in rows.chunks(band as usize) {
                assert!(
                    chunk.windows(2).all(|pair| pair[1] == pair[0] + 1),
                    "{height}: {chunk:?}"
                );
            }
            assert!(rows.windows(2).all(|pair| pair[1] > pair[0]), "{height}");
            // From the first stretch of the picture to the last.
            let stretch = height / bands;
            assert!(rows[0] < stretch.max(1), "{height}: {rows:?}");
            assert!(
                *rows.last().unwrap() >= height - stretch.max(1),
                "{height}: {rows:?}"
            );
        }
    }

    /// `rgba` of a photo-like picture: smooth gradients and a little noise.
    fn photo_like(width: u32, height: u32) -> Vec<u8> {
        let noise = noisy_rgba(width, height, 8);
        let mut rgba = Vec::with_capacity(noise.len());
        for y in 0..height {
            for x in 0..width {
                let at = (y * width + x) as usize * 4;
                let smooth = [
                    x * 200 / width + 20,
                    y * 180 / height + 30,
                    (x + y) * 100 / (width + height) + 80,
                ];
                for (channel, smooth) in smooth.into_iter().enumerate() {
                    // From 6 below the gradient to 6 above.
                    rgba.push((smooth + u32::from(noise[at + channel] % 13) - 6) as u8);
                }
                rgba.push(255);
            }
        }
        rgba
    }

    #[test]
    fn the_sample_tells_the_size_of_a_photograph_s_png_within_the_margin() {
        let (width, height) = (256, 1536);
        let rgba = photo_like(width, height);
        let sample = Sample::of(width, height, &rgba);
        assert_eq!(sample.rows * 16, height, "a sixteenth of the rows");
        for compression in COMPRESSIONS {
            let estimate = sample.estimate(compression, &mut encode).unwrap();
            let png = encode(width, height, &rgba, compression).unwrap().len();
            assert!(
                estimate.abs_diff(png) * ESTIMATE_MARGIN <= png,
                "{compression:?}: {estimate} told for {png}"
            );
        }
    }

    #[test]
    fn the_errors_of_an_image_explain_themselves() {
        assert_eq!(
            ImageError::NotAnImage.to_string(),
            "This file is not a PNG, JPEG or GIF image."
        );
        assert_eq!(
            ImageError::Unreadable("it is cut short".to_owned()).to_string(),
            "The image could not be read: it is cut short"
        );
    }

    #[test]
    fn a_png_that_is_not_the_stored_kind_is_refused() {
        let cases = [
            ("gray", header_only(4, 4, 8, 0, 0)),
            ("palette", header_only(4, 4, 8, 3, 0)),
            ("rgb", header_only(4, 4, 8, 2, 0)),
            ("16 bits", header_only(4, 4, 16, 6, 0)),
            ("interlaced", header_only(4, 4, 8, 6, 1)),
            ("not a PNG", Arc::from(&b"GIF89a, nothing like a PNG"[..])),
            ("empty", Arc::from(&[][..])),
            ("cut in its signature", Arc::from(&SIGNATURE[..5])),
        ];
        for (name, png) in cases {
            assert_eq!(refusal(png), NOT_RGBA, "{name}");
        }
    }

    #[test]
    fn a_png_beyond_a_limit_of_a_picture_is_refused_by_its_header() {
        for (name, width, height) in [
            ("too wide", MAX_PICTURE_SIDE + 1, 1),
            ("too high", 1, MAX_PICTURE_SIDE + 1),
            ("too many pixels", 4097, 4097),
            ("absurd", u32::MAX >> 1, u32::MAX >> 1),
        ] {
            let message = refusal(header_only(width, height, 8, 6, 0));
            assert!(message.contains("larger than"), "{name}: {message}");
            assert!(message.contains("8192"), "{name}: {message}");
        }
        // Exactly at the limits, the header is accepted: it is the pixels that are missing.
        for (width, height) in [
            (MAX_PICTURE_SIDE, 2048),
            (2048, MAX_PICTURE_SIDE),
            (4096, 4096),
        ] {
            let message = refusal(header_only(width, height, 8, 6, 0));
            assert!(
                message.starts_with("the reference image is damaged: "),
                "{message}"
            );
        }
    }

    #[test]
    fn a_cut_png_is_damaged_not_refused_as_a_kind() {
        let picture = picture_from_rgba(40, 30, noisy_rgba(40, 30, 9)).unwrap();
        let png = picture.png();
        let cut: Arc<[u8]> = Arc::from(&png[..png.len() / 2]);
        let message = decode_all(cut).unwrap_err();
        assert!(
            message.starts_with("the reference image is damaged: "),
            "{message}"
        );
    }

    #[test]
    fn a_stored_png_is_decoded_a_few_rows_at_a_time() {
        let height = 3 * PNG_ROWS_PER_STEP + 1;
        let picture = picture_from_rgba(5, height, noisy_rgba(5, height, 4)).unwrap();
        let (_, rows) = decode_all(picture.png().clone()).unwrap();
        // The step after the last row decodes none: it gives the picture.
        assert_eq!(
            rows,
            [
                PNG_ROWS_PER_STEP,
                PNG_ROWS_PER_STEP,
                PNG_ROWS_PER_STEP,
                1,
                0
            ]
        );
    }

    #[test]
    fn a_step_costs_the_pixels_it_decodes_and_never_more_than_a_step_of_text() {
        let height = PNG_ROWS_PER_STEP + 10;
        let mut stored = StoredPng::begin(
            picture_from_rgba(7, height, noisy_rgba(7, height, 5))
                .unwrap()
                .png()
                .clone(),
        )
        .unwrap();
        let step = stored.step().unwrap();
        assert_eq!(stored.rows, PNG_ROWS_PER_STEP);
        assert_eq!(step.cost, decoding_units(u64::from(stored.rows) * 7 * 4));
        // The widest picture, at the most rows a step decodes, is as dear as the text a step reads.
        let row = u64::from(MAX_PICTURE_SIDE) * 4;
        let budget = STEP_BYTES as u64 * UNITS_PER_BYTE;
        assert!(decoding_units(u64::from(PNG_ROWS_PER_STEP) * row) <= budget);
        assert!(
            decoding_units((u64::from(PNG_ROWS_PER_STEP) + 1) * row) > budget,
            "one more row would not fit: the constant is the largest that does"
        );
        let last = loop {
            let step = stored.step().unwrap();
            if step.picture.is_some() {
                break step;
            }
        };
        assert_eq!(last.cost, copying_units(7 * u64::from(height) * 4));
    }

    #[test]
    fn a_stored_png_decodes_on_another_thread() {
        fn is_send<T: Send>() {}
        is_send::<StoredPng>();
    }

    /// `rgba` of a picture all of one pixel.
    fn uniform(width: u32, height: u32, pixel: [u8; 4]) -> Vec<u8> {
        pixel.repeat(width as usize * height as usize)
    }

    #[test]
    fn a_picture_that_fits_is_returned_as_it_is() {
        let rgba = noisy_rgba(9, 5, 2);
        let (width, height, same) = reduced_rgba(9, 5, &rgba, 9, 45);
        assert_eq!((width, height), (9, 5));
        assert_eq!(same, rgba);
    }

    #[test]
    fn a_reduced_picture_fits_and_keeps_its_proportions() {
        // The two shapes of the limits (10 000 by 2 000 is too wide, 5 000 by 5 000 has too many
        // pixels), at a tenth of their size: a debug build takes seconds to average the 45
        // million pixels of the real ones. The sizes at the real limits are those the test of
        // `fitted_size` below gives.
        let (max_side, max_pixels) = (MAX_PICTURE_SIDE / 10, MAX_PICTURE_PIXELS / 100);
        let (width, height, rgba) =
            reduced_rgba(1_000, 200, &vec![0; 1_000 * 200 * 4], max_side, max_pixels);
        assert!(width <= max_side && height <= max_side);
        assert_eq!(rgba.len(), width as usize * height as usize * 4);
        // Proportions to a pixel: the height is within one pixel of the width times 200 / 1000.
        assert!(
            (i64::from(height) * 1_000 - 200 * i64::from(width)).abs() <= 1_000,
            "{width} x {height}"
        );
        let (width, height, rgba) =
            reduced_rgba(500, 500, &vec![0; 500 * 500 * 4], max_side, max_pixels);
        assert!(u64::from(width) * u64::from(height) <= max_pixels);
        assert_eq!(width, height);
        assert_eq!(rgba.len(), width as usize * height as usize * 4);
    }

    #[test]
    fn the_size_of_a_reduced_picture_obeys_both_limits_for_any_shape() {
        let (max_side, max_pixels) = (17, 120);
        for width in 1..=60u32 {
            for height in 1..=60u32 {
                let (w, h) = fitted_size(width, height, max_side, max_pixels);
                let name = format!("{width} x {height} became {w} x {h}");
                if width <= max_side
                    && height <= max_side
                    && u64::from(width) * u64::from(height) <= max_pixels
                {
                    assert_eq!((w, h), (width, height), "{name}");
                    continue;
                }
                assert!(w >= 1 && h >= 1, "{name}");
                assert!(w <= max_side && h <= max_side, "{name}");
                assert!(u64::from(w) * u64::from(h) <= max_pixels, "{name}");
                assert!(w <= width && h <= height, "never enlarged: {name}");
                // The proportions hold to a pixel on each axis: a size is cut down to the pixel
                // below, or up to the one pixel a side cannot be less than.
                let off =
                    (i64::from(h) * i64::from(width) - i64::from(height) * i64::from(w)).abs();
                assert!(off <= i64::from(width + height), "{name}");
            }
        }
        // The shapes of the limits themselves, and the extremes, without a buffer.
        assert_eq!(
            fitted_size(10_000, 2_000, MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS),
            (8192, 1638)
        );
        assert_eq!(
            fitted_size(5_000, 5_000, MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS),
            (4096, 4096)
        );
        assert_eq!(
            fitted_size(u32::MAX, 1, MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS),
            (8192, 1)
        );
        assert_eq!(
            fitted_size(1, u32::MAX, MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS),
            (1, 8192)
        );
        assert_eq!(
            fitted_size(u32::MAX, u32::MAX, MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS),
            (4096, 4096)
        );
    }

    #[test]
    fn averaging_a_uniform_picture_keeps_its_color() {
        // Whatever the alpha, even a clear or a nearly clear pixel, and for a ratio that cuts
        // pixels into parts.
        for pixel in [
            [200, 100, 50, 255],
            [200, 100, 50, 128],
            [200, 100, 50, 1],
            [200, 100, 50, 0],
            [0, 0, 0, 255],
            [255, 255, 255, 254],
        ] {
            for (width, height, max_side) in [(10, 7, 3), (7, 10, 4), (13, 1, 5), (9, 9, 2)] {
                let rgba = uniform(width, height, pixel);
                let (w, h, reduced) = reduced_rgba(width, height, &rgba, max_side, u64::MAX);
                assert!(w <= max_side && h <= max_side && w.max(h) == max_side);
                assert_eq!(
                    reduced,
                    uniform(w, h, pixel),
                    "{pixel:?} {width} x {height}"
                );
            }
        }
    }

    #[test]
    fn averaging_blocks_gives_their_mean() {
        // Four pixels to two: each is the mean of a pair.
        let gray = |value: u8| [value, value, value, 255];
        let rgba: Vec<u8> = [0, 100, 200, 100].into_iter().flat_map(gray).collect();
        let (w, h, reduced) = reduced_rgba(4, 1, &rgba, 2, u64::MAX);
        assert_eq!((w, h), (2, 1));
        let expected: Vec<u8> = [50, 150].into_iter().flat_map(gray).collect();
        assert_eq!(reduced, expected);
    }

    #[test]
    fn averaging_weighs_the_pixels_a_cut_leaves_in_part() {
        // Three pixels to two: the middle one is shared, half and half.
        let gray = |value: u8| [value, value, value, 255];
        let rgba: Vec<u8> = [0, 30, 60].into_iter().flat_map(gray).collect();
        let (w, h, reduced) = reduced_rgba(3, 1, &rgba, 2, u64::MAX);
        assert_eq!((w, h), (2, 1));
        // (0 * 2 + 30 * 1) / 3 and (30 * 1 + 60 * 2) / 3
        let expected: Vec<u8> = [10, 50].into_iter().flat_map(gray).collect();
        assert_eq!(reduced, expected);
    }

    #[test]
    fn a_clear_pixel_does_not_tint_its_neighbours() {
        // Red and, beside it, nothing at all: half as opaque, and still red, not a dull red.
        let rgba = [255, 0, 0, 255, 0, 0, 0, 0];
        let (w, h, reduced) = reduced_rgba(2, 1, &rgba, 1, u64::MAX);
        assert_eq!((w, h), (1, 1));
        assert_eq!(reduced, [255, 0, 0, 128]);
    }

    #[test]
    fn the_colors_of_a_wholly_clear_area_are_kept_as_a_plain_mean() {
        let rgba = [10, 20, 30, 0, 30, 40, 50, 0];
        let (_, _, reduced) = reduced_rgba(2, 1, &rgba, 1, u64::MAX);
        assert_eq!(reduced, [20, 30, 40, 0]);
    }

    #[test]
    fn a_reduction_to_the_pixel_limit_averages_in_both_directions() {
        // 4 x 4 to at most 4 pixels: 2 x 2, each the mean of a block of four.
        let mut rgba = Vec::new();
        for y in 0..4u8 {
            for x in 0..4u8 {
                let block = (y / 2) * 2 + x / 2;
                rgba.extend_from_slice(&[block * 10, 0, 0, 255]);
            }
        }
        let (w, h, reduced) = reduced_rgba(4, 4, &rgba, 8, 4);
        assert_eq!((w, h), (2, 2));
        assert_eq!(
            reduced,
            [0, 0, 0, 255, 10, 0, 0, 255, 20, 0, 0, 255, 30, 0, 0, 255]
        );
    }
}
