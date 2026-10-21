//! ROLE: Reads an image file (PNG, JPEG or GIF) into the picture a project keeps as its
//! reference, reducing it when it is too large to be kept.
//! INVARIANTS: The kind of a file is told by its first bytes, never by its name; the size an
//! image claims is checked against `MAX_DECODED_PIXELS` before any buffer of pixels is made, so
//! that a small file cannot ask for gigabytes; a picture made here is within every limit of
//! `picture`; whatever a file holds, the result is straight 8-bit RGBA.

use std::fmt::Display;
use std::io::Cursor;
use std::num::NonZeroU64;

use asciitect_core::Picture;
use zune_jpeg::JpegDecoder;
use zune_jpeg::errors::DecodeErrors;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use crate::picture::{
    ImageError, MAX_DECODED_PIXELS, MAX_IMAGE_FILE_BYTES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE,
    picture_from_rgba, reduced_rgba,
};

/// A picture made from an image file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub picture: Picture,
    /// The size of the image, as it is shown, before it was reduced; `None` if it was not.
    pub reduced_from: Option<(u32, u32)>,
}

/// Reads a PNG, JPEG or GIF (its first image) into a picture that fits the limits.
///
/// A JPEG is turned as its EXIF orientation says; a GIF is drawn on its logical screen, clear
/// where its first image does not reach or is transparent. An image over `MAX_PICTURE_SIDE`,
/// `MAX_PICTURE_PIXELS` or, once stored as a PNG, `MAX_PICTURE_PNG_BYTES` is reduced, its
/// proportions kept: `Imported::reduced_from` tells.
///
/// This is a blocking call: for a large photograph it takes about a second, and a few seconds
/// when its PNG fits only compressed hard, so the application runs it off its interface thread.
pub fn import_picture(bytes: &[u8]) -> Result<Imported, ImageError> {
    let kind = Kind::of(bytes).ok_or(ImageError::NotAnImage)?;
    if bytes.len() > MAX_IMAGE_FILE_BYTES {
        return Err(unreadable(format!(
            "it is larger than {} MiB",
            MAX_IMAGE_FILE_BYTES >> 20
        )));
    }
    let raster = match kind {
        Kind::Png => decode_png(bytes)?,
        Kind::Jpeg => decode_jpeg(bytes)?,
        Kind::Gif => decode_gif(bytes)?,
    };
    import_rgba(raster.width, raster.height, raster.rgba)
}

/// Makes a picture of `width` by `height` straight RGBA pixels, row by row, such as an image the
/// clipboard holds, reduced as `import_picture` reduces the image of a file, and saying so the
/// same way.
///
/// A blocking call too: the reduction and the PNG it stores take about a second for a large
/// photograph, and a few seconds when its PNG fits only compressed hard.
pub fn import_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Imported, ImageError> {
    // WHY: u128 holds the area of any two `u32` sides times four, so a huge claim cannot wrap
    // around into a length that happens to match.
    let wanted = u128::from(width) * u128::from(height) * 4;
    if width == 0 || height == 0 || wanted != rgba.len() as u128 {
        return Err(unreadable(format!(
            "{} bytes of pixels are not an image of {width} by {height} pixels",
            rgba.len()
        )));
    }
    fit(Raster {
        width,
        height,
        rgba,
    })
}

/// The kinds of file that are read.
enum Kind {
    Png,
    Jpeg,
    Gif,
}

impl Kind {
    /// The kind a file's first bytes announce.
    fn of(bytes: &[u8]) -> Option<Self> {
        if bytes.starts_with(b"\x89PNG") {
            Some(Self::Png)
        } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            Some(Self::Jpeg)
        } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            Some(Self::Gif)
        } else {
            None
        }
    }
}

/// Decoded pixels: straight RGBA, row-major.
struct Raster {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn unreadable(detail: impl Display) -> ImageError {
    ImageError::Unreadable(detail.to_string())
}

/// Refuses an image that claims more pixels than `MAX_DECODED_PIXELS`. WHY: its header is read
/// before its pixels are, and a buffer is made only for an image that passes: a few bytes of
/// header would otherwise ask for as much memory as 65 535 pixels on each side (17 GB).
fn check_size(width: u32, height: u32) -> Result<(), ImageError> {
    if u64::from(width) * u64::from(height) > MAX_DECODED_PIXELS {
        return Err(ImageError::TooManyPixels);
    }
    Ok(())
}

fn out_of_memory() -> ImageError {
    unreadable("there is not enough memory to read it")
}

/// A buffer of `len` zero bytes, or the refusal of an image that needs more memory than there
/// is, instead of the end of the program.
fn zeroed(len: usize) -> Result<Vec<u8>, ImageError> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(len).map_err(|_| out_of_memory())?;
    buffer.resize(len, 0);
    Ok(buffer)
}

/// The pixels of `samples`, `N` bytes each, as RGBA, each made from its bytes by `make`.
fn widened<const N: usize>(
    samples: &[u8],
    make: impl Fn(&[u8; N]) -> [u8; 4],
) -> Result<Vec<u8>, ImageError> {
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(samples.len() / N * 4)
        .map_err(|_| out_of_memory())?;
    for pixel in samples.as_chunks::<N>().0 {
        rgba.extend_from_slice(&make(pixel));
    }
    Ok(rgba)
}

/// Most bytes the PNG decoder may spend on the buffers of one row of an image: as many as a
/// row of `MAX_PICTURE_PIXELS` pixels takes, with 16 bits for each of four channels.
/// WHY: `png` counts only these buffers against its limit, the pixels it fills are ours.
const PNG_BUFFER_BYTES: usize = MAX_PICTURE_PIXELS as usize * 4 * 2;

fn decode_png(bytes: &[u8]) -> Result<Raster, ImageError> {
    use png::{BitDepth::Eight, ColorType};

    let limits = png::Limits {
        bytes: PNG_BUFFER_BYTES,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(bytes), limits);
    // Palettes, grays and tRNS become color, bits above eight go: the result is 8-bit gray,
    // gray and alpha, RGB or RGBA.
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    let header = decoder.read_header_info().map_err(unreadable)?;
    check_size(header.width, header.height)?;
    let mut reader = decoder.read_info().map_err(unreadable)?;
    let mut pixels = zeroed(reader.output_buffer_size().ok_or_else(out_of_memory)?)?;
    let frame = reader.next_frame(&mut pixels).map_err(unreadable)?;
    pixels.truncate(frame.buffer_size());
    let rgba = match (frame.color_type, frame.bit_depth) {
        (ColorType::Rgba, Eight) => pixels,
        (ColorType::Rgb, Eight) => widened(&pixels, |&[r, g, b]| [r, g, b, 255])?,
        (ColorType::Grayscale, Eight) => widened(&pixels, |&[gray]| [gray, gray, gray, 255])?,
        (ColorType::GrayscaleAlpha, Eight) => {
            widened(&pixels, |&[gray, alpha]| [gray, gray, gray, alpha])?
        }
        _ => return Err(unreadable("its colors are of a kind that is not read")),
    };
    Ok(Raster {
        width: frame.width,
        height: frame.height,
        rgba,
    })
}

/// The most pixels a side of a JPEG may be.
const JPEG_MAX_SIDE: usize = u16::MAX as usize;

fn decode_jpeg(bytes: &[u8]) -> Result<Raster, ImageError> {
    // WHY: RGB, not RGBA, whatever the file holds: the decoder turns every kind of JPEG (gray,
    // YCbCr, RGB, CMYK, YCCK) to RGB, but fills the RGBA of a CMYK or YCCK one with garbage and
    // refuses an RGB one. The alpha channel is ours to add.
    let options = DecoderOptions::default()
        .set_max_width(JPEG_MAX_SIDE)
        .set_max_height(JPEG_MAX_SIDE)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().map_err(jpeg_error)?;
    let info = decoder
        .info()
        .ok_or_else(|| unreadable("its header could not be read"))?;
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    check_size(width, height)?;
    let size = decoder.output_buffer_size().ok_or_else(out_of_memory)?;
    let mut rgb = zeroed(size)?;
    decoder.decode_into(&mut rgb).map_err(jpeg_error)?;
    let rgba = widened(&rgb, |&[r, g, b]| [r, g, b, 255])?;
    drop(rgb);
    // WHY: the decoder gives the pixels as they are stored; a phone holds its camera one way
    // and says in the EXIF how to turn the photograph. An unreadable EXIF turns nothing.
    let orientation = decoder.exif().and_then(|exif| exif_orientation(exif));
    oriented(
        Raster {
            width,
            height,
            rgba,
        },
        orientation.unwrap_or(1),
    )
}

/// Why a JPEG could not be decoded, in plain words: those the other formats use when a file ends
/// too soon (the decoder reads from memory, so what it reports as an I/O error is that), and
/// otherwise that its data is damaged. WHY: the decoder's own words name its segments and
/// itself, which tell the person nothing.
fn jpeg_error(error: DecodeErrors) -> ImageError {
    match error {
        DecodeErrors::IoErrors(_) | DecodeErrors::ExhaustedData => {
            unreadable("unexpected end of file")
        }
        _ => unreadable("the JPEG data is damaged"),
    }
}

/// The orientation, from 1 to 8, an EXIF block gives: the block starts at its TIFF header, the
/// byte order mark. `None` if it holds none, or does not make sense, wherever it is cut short.
fn exif_orientation(exif: &[u8]) -> Option<u8> {
    /// The tag of the orientation, in the first directory.
    const ORIENTATION: u16 = 0x0112;
    /// The type of a 16-bit unsigned integer.
    const SHORT: u16 = 3;
    const ENTRY_BYTES: usize = 12;

    let tiff = Tiff {
        bytes: exif,
        big_endian: match exif.get(..2)? {
            b"MM" => true,
            b"II" => false,
            _ => return None,
        },
    };
    if tiff.u16(2)? != 42 {
        return None;
    }
    let directory = usize::try_from(tiff.u32(4)?).ok()?;
    let entries = usize::from(tiff.u16(directory)?);
    for entry in 0..entries {
        let at = directory.checked_add(2 + entry * ENTRY_BYTES)?;
        if tiff.u16(at)? != ORIENTATION {
            continue;
        }
        // One value, held by the entry itself, in its first two bytes.
        if tiff.u16(at + 2)? != SHORT || tiff.u32(at + 4)? != 1 {
            return None;
        }
        return u8::try_from(tiff.u16(at + 8)?)
            .ok()
            .filter(|value| (1..=8).contains(value));
    }
    None
}

/// The numbers of a TIFF block, in the byte order it declares.
struct Tiff<'a> {
    bytes: &'a [u8],
    big_endian: bool,
}

impl Tiff<'_> {
    fn array<const N: usize>(&self, at: usize) -> Option<[u8; N]> {
        self.bytes.get(at..at.checked_add(N)?)?.try_into().ok()
    }

    fn u16(&self, at: usize) -> Option<u16> {
        let bytes = self.array(at)?;
        Some(if self.big_endian {
            u16::from_be_bytes(bytes)
        } else {
            u16::from_le_bytes(bytes)
        })
    }

    fn u32(&self, at: usize) -> Option<u32> {
        let bytes = self.array(at)?;
        Some(if self.big_endian {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        })
    }
}

/// `raster` shown upright, as its EXIF orientation says. 1 is upright already; 2 to 4 mirror it
/// across a vertical axis, turn it half a circle, mirror it across a horizontal axis; 5 to 8 swap
/// its sides: they mirror it across the main diagonal, turn it a quarter circle clockwise, mirror
/// it across the other diagonal, turn it a quarter circle counterclockwise.
fn oriented(raster: Raster, orientation: u8) -> Result<Raster, ImageError> {
    if !(2..=8).contains(&orientation) {
        return Ok(raster);
    }
    let (width, height) = (raster.width as usize, raster.height as usize);
    let (to_width, to_height) = if orientation >= 5 {
        (height, width)
    } else {
        (width, height)
    };
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(raster.rgba.len())
        .map_err(|_| out_of_memory())?;
    for y in 0..to_height {
        for x in 0..to_width {
            // Where the pixel at (x, y) of the result comes from in the source.
            let (from_x, from_y) = match orientation {
                2 => (width - 1 - x, y),
                3 => (width - 1 - x, height - 1 - y),
                4 => (x, height - 1 - y),
                5 => (y, x),
                6 => (y, height - 1 - x),
                7 => (width - 1 - y, height - 1 - x),
                _ => (width - 1 - y, x),
            };
            let at = (from_y * width + from_x) * 4;
            rgba.extend_from_slice(&raster.rgba[at..at + 4]);
        }
    }
    Ok(Raster {
        width: to_width as u32,
        height: to_height as u32,
        rgba,
    })
}

/// A GIF's first image drawn on its logical screen, clear everywhere else.
fn decode_gif(bytes: &[u8]) -> Result<Raster, ImageError> {
    // The most memory the decoder may use for one image: what a screen of the largest size
    // takes, so that an image larger than its screen cannot ask for more.
    const IMAGE_BYTES: NonZeroU64 = NonZeroU64::new(MAX_DECODED_PIXELS * 4).unwrap();

    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    options.set_memory_limit(gif::MemoryLimit::Bytes(IMAGE_BYTES));
    let mut decoder = options.read_info(Cursor::new(bytes)).map_err(unreadable)?;
    let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    check_size(width, height)?;
    if width == 0 || height == 0 {
        return Err(unreadable("its screen has no size"));
    }
    let (screen_width, screen_height) = (width as usize, height as usize);
    let frame = decoder
        .read_next_frame()
        .map_err(unreadable)?
        .ok_or_else(|| unreadable("it holds no image"))?;
    let mut rgba = zeroed(screen_width * screen_height * 4)?;
    // The image is cut where it passes the screen, as a browser shows it.
    let (left, top) = (usize::from(frame.left), usize::from(frame.top));
    let (frame_width, frame_height) = (usize::from(frame.width), usize::from(frame.height));
    let columns = frame_width.min(screen_width.saturating_sub(left));
    let rows = frame_height.min(screen_height.saturating_sub(top));
    // WHY: the decoder does not check where the image lies, so it may lie wholly beside the
    // screen: there is nothing to copy then, and the start of a row would point past the pixels.
    if columns > 0 {
        for row in 0..rows {
            let from = row * frame_width * 4;
            let to = ((top + row) * screen_width + left) * 4;
            rgba[to..to + columns * 4].copy_from_slice(&frame.buffer[from..from + columns * 4]);
        }
    }
    Ok(Raster {
        width,
        height,
        rgba,
    })
}

/// The picture of `raster` once it is within every limit, and the size it was if it had to be
/// reduced to get there.
fn fit(raster: Raster) -> Result<Imported, ImageError> {
    let original = (raster.width, raster.height);
    let (mut width, mut height, mut rgba) = reduced_rgba(
        raster.width,
        raster.height,
        &raster.rgba,
        MAX_PICTURE_SIDE,
        MAX_PICTURE_PIXELS,
    );
    drop(raster);
    loop {
        // WHY: the picture takes its pixels, and an attempt that is refused must leave them.
        match picture_from_rgba(width, height, rgba.clone()) {
            Ok(picture) => {
                return Ok(Imported {
                    picture,
                    reduced_from: ((width, height) != original).then_some(original),
                });
            }
            // Its PNG is larger than a project may keep: half the longer side, and again.
            Err(ImageError::TooLarge) if width.max(height) > 1 => {
                (width, height, rgba) = reduced_rgba(
                    width,
                    height,
                    &rgba,
                    width.max(height) / 2,
                    MAX_PICTURE_PIXELS,
                );
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pixels `a b c / d e f`, each of its own value in every channel.
    fn letters() -> Raster {
        Raster {
            width: 3,
            height: 2,
            rgba: (b'a'..=b'f').flat_map(|letter| [letter; 4]).collect(),
        }
    }

    /// The letters of a raster, row by row, as `"ab/cd"`.
    fn spelled(raster: &Raster) -> String {
        let rows = raster.rgba.chunks_exact(raster.width as usize * 4);
        let rows: Vec<String> = rows
            .map(|row| {
                row.as_chunks::<4>()
                    .0
                    .iter()
                    .map(|pixel| pixel[0] as char)
                    .collect()
            })
            .collect();
        rows.join("/")
    }

    #[test]
    fn each_orientation_stands_the_picture_upright() {
        // What the EXIF standard says each of the eight does to
        //   a b c
        //   d e f
        let cases = [
            (1, "abc/def"),
            (2, "cba/fed"),
            (3, "fed/cba"),
            (4, "def/abc"),
            (5, "ad/be/cf"),
            (6, "da/eb/fc"),
            (7, "fc/eb/da"),
            (8, "cf/be/ad"),
        ];
        for (orientation, expected) in cases {
            let raster = oriented(letters(), orientation).unwrap();
            assert_eq!(spelled(&raster), expected, "orientation {orientation}");
            assert_eq!(
                raster.rgba.len(),
                raster.width as usize * raster.height as usize * 4
            );
        }
    }

    #[test]
    fn a_value_that_is_no_orientation_turns_nothing() {
        for orientation in [0, 9, 255] {
            let raster = oriented(letters(), orientation).unwrap();
            assert_eq!(spelled(&raster), "abc/def", "orientation {orientation}");
        }
    }

    /// An EXIF block from its TIFF header on, holding `entries` (tag, type, count, value) in one
    /// directory placed right after the header.
    fn exif(big_endian: bool, entries: &[(u16, u16, u32, [u8; 4])]) -> Vec<u8> {
        let u16s = |value: u16| {
            if big_endian {
                value.to_be_bytes()
            } else {
                value.to_le_bytes()
            }
        };
        let u32s = |value: u32| {
            if big_endian {
                value.to_be_bytes()
            } else {
                value.to_le_bytes()
            }
        };
        let mut block = if big_endian { b"MM" } else { b"II" }.to_vec();
        block.extend(u16s(42));
        block.extend(u32s(8));
        block.extend(u16s(entries.len() as u16));
        for &(tag, kind, count, value) in entries {
            block.extend(u16s(tag));
            block.extend(u16s(kind));
            block.extend(u32s(count));
            block.extend(value);
        }
        block.extend(u32s(0));
        block
    }

    /// The four bytes of an entry that holds the SHORT `value`, as the file orders them.
    fn short(big_endian: bool, value: u16) -> [u8; 4] {
        let bytes = if big_endian {
            value.to_be_bytes()
        } else {
            value.to_le_bytes()
        };
        [bytes[0], bytes[1], 0, 0]
    }

    #[test]
    fn the_orientation_is_read_in_either_byte_order() {
        for big_endian in [true, false] {
            for orientation in 1..=8 {
                let block = exif(
                    big_endian,
                    &[(0x0112, 3, 1, short(big_endian, orientation))],
                );
                assert_eq!(
                    exif_orientation(&block),
                    Some(orientation as u8),
                    "big endian: {big_endian}"
                );
            }
        }
    }

    #[test]
    fn the_orientation_is_found_among_other_entries() {
        for big_endian in [true, false] {
            let block = exif(
                big_endian,
                &[
                    (0x010F, 2, 4, *b"Acme"),
                    (0x0110, 2, 4, *b"Cam\0"),
                    (0x0112, 3, 1, short(big_endian, 8)),
                    (0x0132, 2, 4, *b"2026"),
                ],
            );
            assert_eq!(exif_orientation(&block), Some(8));
        }
    }

    #[test]
    fn an_exif_that_gives_no_orientation_gives_none() {
        let other = exif(true, &[(0x010F, 2, 4, *b"Acme")]);
        assert_eq!(exif_orientation(&other), None);
        for (name, block) in [
            ("none at all", exif(false, &[])),
            ("0", exif(false, &[(0x0112, 3, 1, short(false, 0))])),
            ("9", exif(false, &[(0x0112, 3, 1, short(false, 9))])),
            ("not a short", exif(false, &[(0x0112, 4, 1, [6, 0, 0, 0])])),
            (
                "two values",
                exif(false, &[(0x0112, 3, 2, short(false, 6))]),
            ),
            ("empty", Vec::new()),
            ("a byte order mark only", b"MM".to_vec()),
            ("another byte order", b"XX\0*\0\0\0\x08".to_vec()),
        ] {
            assert_eq!(exif_orientation(&block), None, "{name}");
        }
        // Not the number 42 that tells a TIFF header.
        let mut wrong_magic = exif(true, &[(0x0112, 3, 1, short(true, 6))]);
        wrong_magic[3] = 43;
        assert_eq!(exif_orientation(&wrong_magic), None);
    }

    #[test]
    fn an_exif_cut_short_or_pointing_nowhere_gives_none_and_never_panics() {
        let whole = exif(true, &[(0x0112, 3, 1, short(true, 6))]);
        assert_eq!(exif_orientation(&whole), Some(6));
        // Cut at every length short of the end of the value.
        for length in 0..whole.len() - 6 {
            assert_eq!(exif_orientation(&whole[..length]), None, "cut at {length}");
        }
        // A directory far past the end, even past what a 32-bit address can add to.
        for directory in [whole.len() as u32, 0x7FFF_FFFF, u32::MAX] {
            let mut pointing = whole.clone();
            pointing[4..8].copy_from_slice(&directory.to_be_bytes());
            assert_eq!(
                exif_orientation(&pointing),
                None,
                "directory at {directory}"
            );
        }
        // More entries than the block holds.
        let mut many = whole.clone();
        many[8..10].copy_from_slice(&u16::MAX.to_be_bytes());
        many[10..12].copy_from_slice(&0x0001u16.to_be_bytes());
        assert_eq!(exif_orientation(&many), None);
    }
}
