//! Importing a picture: the three kinds of file a user may pick, whatever way each is encoded,
//! and what is refused before it can cost anything.

use std::borrow::Cow;
use std::io::Write;

use asciitect_core::Picture;
use asciitect_io::{
    AnimationFrame, ImageError, MAX_ANIMATION_FRAMES, MAX_DECODED_PIXELS, MAX_IMAGE_FILE_BYTES,
    MAX_PICTURE_PNG_BYTES, MAX_PICTURE_SIDE, decode_animation, import_picture, import_rgba,
};
use asciitect_text::ErrorText;

const PLAIN_JPEG: &[u8] = include_bytes!("data/plain.jpg");
const ORIENT6_JPEG: &[u8] = include_bytes!("data/orient6.jpg");
const GRAY_JPEG: &[u8] = include_bytes!("data/gray.jpg");
const CMYK_JPEG: &[u8] = include_bytes!("data/cmyk.jpg");

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// What an image of more than `MAX_DECODED_PIXELS` pixels is refused with.
fn too_many_pixels() -> ImageError {
    ImageError::TooManyPixels
}

/// A PNG written by the encoder, of `data` in the given color type and depth.
fn encoded_png(
    (width, height): (u32, u32),
    color: png::ColorType,
    depth: png::BitDepth,
    palette: Option<(&[u8], &[u8])>,
    data: &[u8],
) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(depth);
    encoder.set_compression(png::Compression::NoCompression);
    if let Some((colors, alphas)) = palette {
        encoder.set_palette(colors.to_vec());
        encoder.set_trns(alphas.to_vec());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    out
}

fn rgba_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    encoded_png(
        (width, height),
        png::ColorType::Rgba,
        png::BitDepth::Eight,
        None,
        rgba,
    )
}

/// A chunk of a PNG file: length, type, data, CRC.
fn chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = flate2::Crc::new();
    crc.update(kind);
    crc.update(data);
    let mut out = (data.len() as u32).to_be_bytes().to_vec();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&crc.sum().to_be_bytes());
    out
}

/// The header chunk of a non-interlaced 8-bit RGBA PNG of the given size.
fn header_chunk(width: u32, height: u32, interlace: u8) -> Vec<u8> {
    let mut data = width.to_be_bytes().to_vec();
    data.extend_from_slice(&height.to_be_bytes());
    data.extend_from_slice(&[8, 6, 0, 0, interlace]);
    chunk(b"IHDR", &data)
}

/// The Adam7 passes: first column, first row, column step, row step.
const ADAM7: [(usize, usize, usize, usize); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

/// An interlaced 8-bit RGBA PNG of `rgba`, which the encoder cannot write: each pass holds its
/// own rows of pixels, each row preceded by the filter byte 0.
fn interlaced_png(width: usize, height: usize, rgba: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for (x0, y0, dx, dy) in ADAM7 {
        // A pass with no column or no row is not in the stream at all.
        if x0 >= width || y0 >= height {
            continue;
        }
        for y in (y0..height).step_by(dy) {
            raw.push(0);
            for x in (x0..width).step_by(dx) {
                raw.extend_from_slice(&rgba[(y * width + x) * 4..][..4]);
            }
        }
    }
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    zlib.write_all(&raw).unwrap();
    let mut file = SIGNATURE.to_vec();
    file.extend(header_chunk(width as u32, height as u32, 1));
    file.extend(chunk(b"IDAT", &zlib.finish().unwrap()));
    file.extend(chunk(b"IEND", &[]));
    file
}

/// A PNG that is nothing but a signature and a header: enough for what is refused by its size.
fn header_only_png(width: u32, height: u32) -> Vec<u8> {
    let mut file = SIGNATURE.to_vec();
    file.extend(header_chunk(width, height, 0));
    file
}

fn imported(bytes: &[u8]) -> Picture {
    let imported = import_picture(bytes).unwrap();
    assert_eq!(imported.reduced_from, None, "nothing was reduced");
    imported.picture
}

/// The straight RGBA of the pixel at (`x`, `y`).
fn pixel(picture: &Picture, x: u32, y: u32) -> [u8; 4] {
    let at = (y as usize * picture.width() as usize + x as usize) * 4;
    picture.rgba()[at..at + 4].try_into().unwrap()
}

/// Whether every pixel of a picture is fully opaque.
fn is_opaque(picture: &Picture) -> bool {
    picture
        .rgba()
        .as_chunks::<4>()
        .0
        .iter()
        .all(|pixel| pixel[3] == 255)
}

/// Whether a pixel is within `by` of `expected` on each channel.
fn near(pixel: [u8; 4], expected: [u8; 4], by: u8) -> bool {
    pixel
        .iter()
        .zip(expected)
        .all(|(&a, b)| a.abs_diff(b) <= by)
}

/// A GIF whose screen is 4 x 3 pixels. Its first image is 2 x 2 at (1, 1) in four colors, the
/// third of which is clear; a second image, which must not be read, covers the whole screen.
fn gif_of_two_images() -> Vec<u8> {
    let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255, 9, 9, 9];
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, 4, 3, &[]).unwrap();
        let first = gif::Frame {
            left: 1,
            top: 1,
            width: 2,
            height: 2,
            buffer: Cow::Borrowed(&[0, 1, 2, 3]),
            palette: Some(palette.to_vec()),
            transparent: Some(2),
            ..gif::Frame::default()
        };
        encoder.write_frame(&first).unwrap();
        let second = gif::Frame {
            width: 4,
            height: 3,
            buffer: Cow::Owned(vec![1; 12]),
            palette: Some(palette.to_vec()),
            ..gif::Frame::default()
        };
        encoder.write_frame(&second).unwrap();
    }
    out
}

#[test]
fn a_png_of_every_kind_becomes_rgba() {
    use png::{BitDepth::*, ColorType::*};
    let cases = [
        (
            "gray, 8 bits",
            encoded_png((2, 2), Grayscale, Eight, None, &[0, 85, 170, 255]),
            vec![
                0, 0, 0, 255, 85, 85, 85, 255, 170, 170, 170, 255, 255, 255, 255, 255,
            ],
        ),
        (
            "gray, 1 bit",
            encoded_png((4, 1), Grayscale, One, None, &[0b1010_0000]),
            vec![
                255, 255, 255, 255, 0, 0, 0, 255, 255, 255, 255, 255, 0, 0, 0, 255,
            ],
        ),
        (
            "gray and alpha, 8 bits",
            encoded_png((2, 1), GrayscaleAlpha, Eight, None, &[10, 200, 250, 0]),
            vec![10, 10, 10, 200, 250, 250, 250, 0],
        ),
        (
            "palette with transparency",
            encoded_png(
                (2, 2),
                Indexed,
                Eight,
                Some((&[255, 0, 0, 0, 255, 0, 0, 0, 255], &[128, 0])),
                &[0, 1, 2, 0],
            ),
            vec![255, 0, 0, 128, 0, 255, 0, 0, 0, 0, 255, 255, 255, 0, 0, 128],
        ),
        (
            "RGB, 16 bits",
            encoded_png(
                (2, 1),
                Rgb,
                Sixteen,
                None,
                &[
                    0xFF, 0xFF, 0x00, 0x00, 0x80, 0x00, 0x12, 0x34, 0xAB, 0xCD, 0x00, 0xFF,
                ],
            ),
            vec![255, 0, 128, 255, 0x12, 0xAB, 0x00, 255],
        ),
        (
            "RGBA, 8 bits",
            rgba_png(2, 1, &[1, 2, 3, 4, 5, 6, 7, 8]),
            vec![1, 2, 3, 4, 5, 6, 7, 8],
        ),
    ];
    for (name, bytes, expected) in cases {
        let picture = imported(&bytes);
        assert_eq!(&picture.rgba()[..], &expected[..], "{name}");
        assert_eq!(
            picture.rgba().len(),
            (picture.width() * picture.height() * 4) as usize
        );
        assert_eq!(&picture.png()[..8], &SIGNATURE, "{name}");
    }
}

#[test]
fn an_interlaced_png_is_put_back_in_order() {
    // 5 x 4 pixels fill six of the seven passes of Adam7 and leave the third without a row,
    // which is then not in the stream: the decoder must not wait for it.
    let rgba: Vec<u8> = (0..5 * 4 * 4).map(|n| (n * 3 + 1) as u8).collect();
    let picture = imported(&interlaced_png(5, 4, &rgba));
    assert_eq!((picture.width(), picture.height()), (5, 4));
    assert_eq!(&picture.rgba()[..], &rgba[..]);
}

#[test]
fn a_jpeg_is_read() {
    let picture = imported(PLAIN_JPEG);
    assert_eq!((picture.width(), picture.height()), (16, 8));
    assert!(near(pixel(&picture, 1, 1), [255, 0, 0, 255], 24));
    assert!(near(pixel(&picture, 12, 5), [255, 255, 255, 255], 24));
    assert!(is_opaque(&picture));
}

#[test]
fn a_jpeg_of_another_kind_than_ycbcr_is_read_in_color() {
    // One component, and four (CMYK, which some decoders cannot give as RGBA at all).
    for (name, bytes, square) in [
        ("gray", GRAY_JPEG, [0, 0, 0, 255]),
        ("CMYK", CMYK_JPEG, [255, 0, 0, 255]),
    ] {
        let picture = imported(bytes);
        assert_eq!((picture.width(), picture.height()), (16, 8), "{name}");
        assert!(
            near(pixel(&picture, 1, 1), square, 24),
            "{name}: the square"
        );
        assert!(
            near(pixel(&picture, 12, 5), [255, 255, 255, 255], 24),
            "{name}: the ground"
        );
        assert!(is_opaque(&picture));
    }
}

#[test]
fn a_jpeg_is_turned_as_its_exif_says() {
    let picture = imported(ORIENT6_JPEG);
    // Stored 16 x 8 with a red square in its top-left corner; the orientation 6 is a quarter
    // turn clockwise, which stands it upright as 8 x 16 with the square in the top-right corner.
    assert_eq!((picture.width(), picture.height()), (8, 16));
    assert!(near(pixel(&picture, 6, 1), [255, 0, 0, 255], 24));
    for (x, y) in [(1, 1), (1, 14), (6, 14), (3, 8)] {
        assert!(
            near(pixel(&picture, x, y), [255, 255, 255, 255], 24),
            "({x}, {y}) is white"
        );
    }
}

#[test]
fn a_gif_gives_its_first_image_on_its_logical_screen() {
    let picture = imported(&gif_of_two_images());
    assert_eq!((picture.width(), picture.height()), (4, 3));
    let clear = [0, 0, 0, 0];
    let expected: [[u8; 4]; 12] = [
        clear,
        clear,
        clear,
        clear, //
        clear,
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        clear, //
        clear,
        [0, 0, 0, 0],
        [9, 9, 9, 255],
        clear,
    ];
    for (index, expected) in expected.iter().enumerate() {
        let (x, y) = (index as u32 % 4, index as u32 / 4);
        let got = pixel(&picture, x, y);
        if expected[3] == 0 {
            assert_eq!(got[3], 0, "({x}, {y}) is clear");
        } else {
            assert_eq!(&got, expected, "({x}, {y})");
        }
    }
}

#[test]
fn a_gif_image_that_passes_its_screen_is_cut_at_the_screen() {
    // A screen of 2 x 2 pixels and an image of 3 x 3 at (1, 1): only its first pixel shows.
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, 2, 2, &[255, 0, 0, 0, 255, 0]).unwrap();
        let frame = gif::Frame {
            left: 1,
            top: 1,
            width: 3,
            height: 3,
            buffer: Cow::Owned(vec![1, 0, 0, 0, 0, 0, 0, 0, 0]),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).unwrap();
    }
    let picture = imported(&out);
    assert_eq!((picture.width(), picture.height()), (2, 2));
    assert_eq!(
        &picture.rgba()[..],
        &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255, 0, 255][..]
    );
}

/// A GIF of the given screen whose only image is one opaque pixel at the given place, which
/// the decoder does not check against the screen.
fn gif_with_a_pixel_at(screen: (u16, u16), (left, top): (u16, u16)) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let palette = [255, 0, 0, 0, 0, 0];
        let mut encoder = gif::Encoder::new(&mut out, screen.0, screen.1, &palette).unwrap();
        let frame = gif::Frame {
            left,
            top,
            width: 1,
            height: 1,
            buffer: Cow::Owned(vec![0]),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).unwrap();
    }
    out
}

#[test]
fn a_gif_image_wholly_outside_its_screen_leaves_it_clear() {
    // A screen of 4 x 3 pixels. Beside the screen, below it, past a corner, far away and just
    // at its edge: the same clear picture, and no panic.
    for place in [
        (5, 2),
        (4, 0),
        (4, 2),
        (10, 0),
        (0, 3),
        (0, 10),
        (3, 3),
        (5, 5),
        (u16::MAX, 0),
        (0, u16::MAX),
        (u16::MAX, u16::MAX),
    ] {
        let picture = imported(&gif_with_a_pixel_at((4, 3), place));
        assert_eq!((picture.width(), picture.height()), (4, 3), "{place:?}");
        assert_eq!(&picture.rgba()[..], &[0; 48][..], "{place:?}");
    }
    // The last pixel of the screen is the one that shows.
    let picture = imported(&gif_with_a_pixel_at((4, 3), (3, 2)));
    assert_eq!(pixel(&picture, 3, 2), [255, 0, 0, 255]);
}

#[test]
fn an_image_too_large_is_reduced_and_says_so() {
    let imported = import_picture(&rgba_png(9000, 10, &vec![0; 9000 * 10 * 4])).unwrap();
    assert_eq!(imported.reduced_from, Some((9000, 10)));
    let picture = imported.picture;
    assert_eq!((picture.width(), picture.height()), (MAX_PICTURE_SIDE, 9));
    assert_eq!(picture.rgba().len(), (MAX_PICTURE_SIDE * 9 * 4) as usize);
}

#[test]
fn pixels_handed_over_whole_are_kept_or_reduced_as_a_file_would_be() {
    let red = [255, 0, 0, 255].repeat(30 * 10);
    let imported = import_rgba(30, 10, red.clone()).unwrap();
    assert_eq!(imported.reduced_from, None);
    assert_eq!(&imported.picture.rgba()[..], &red[..]);
    let wide = import_rgba(9000, 10, vec![0; 9000 * 10 * 4]).unwrap();
    let from_file = import_picture(&rgba_png(9000, 10, &vec![0; 9000 * 10 * 4])).unwrap();
    assert_eq!(wide, from_file, "the same picture, reduced the same way");
    assert_eq!(wide.reduced_from, Some((9000, 10)));
}

#[test]
fn pixels_that_are_not_the_size_they_claim_are_refused() {
    for (width, height, bytes) in [
        (2, 2, 15),
        (2, 2, 17),
        (0, 4, 0),
        (4, 0, 0),
        (u32::MAX, u32::MAX, 4),
    ] {
        assert_eq!(
            import_rgba(width, height, vec![0; bytes]),
            Err(ImageError::Unreadable(ErrorText::ReadPixelBytes {
                bytes,
                width,
                height
            })),
            "{width} x {height}, {bytes} bytes"
        );
    }
}

/// `width` by `height` pixels of noise, which does not compress: its PNG is about as large as
/// its pixels.
fn noise(width: usize, height: usize) -> Vec<u8> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    (0..width * height * 4)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 29) as u8
        })
        .collect()
}

#[test]
fn a_picture_whose_png_is_under_32_mib_is_kept_whole() {
    // At 2200 x 2200 pixels, the PNG of noise is 18 MiB: over what a project kept before
    // 2026-10-22, within the 32 MiB it keeps now.
    let imported = import_picture(&rgba_png(2200, 2200, &noise(2200, 2200))).unwrap();
    assert_eq!(imported.reduced_from, None);
    let png = imported.picture.png().len();
    assert!(
        png > 16 << 20 && png <= MAX_PICTURE_PNG_BYTES,
        "{png} bytes"
    );
    assert_eq!(MAX_PICTURE_PNG_BYTES, 32 << 20);
}

#[test]
fn a_picture_whose_png_would_be_too_large_is_halved_until_it_fits() {
    // At 3200 x 3200 pixels, the PNG of noise is 39 MiB, over the 32 MiB a project may keep,
    // though the picture is within every other limit.
    let imported = import_picture(&rgba_png(3200, 3200, &noise(3200, 3200))).unwrap();
    assert_eq!(imported.reduced_from, Some((3200, 3200)));
    let picture = imported.picture;
    assert_eq!((picture.width(), picture.height()), (1600, 1600));
    assert!(picture.png().len() <= MAX_PICTURE_PNG_BYTES);
}

#[test]
fn a_file_that_is_no_image_is_refused() {
    assert_eq!(import_picture(b"hello"), Err(ImageError::NotAnImage));
    assert_eq!(import_picture(b""), Err(ImageError::NotAnImage));
    // Looks like a PNG by its name, not by its first bytes.
    assert_eq!(
        import_picture(b"RIFF....WEBPVP8 "),
        Err(ImageError::NotAnImage)
    );
    assert_eq!(import_picture(b"GIF88a"), Err(ImageError::NotAnImage));
    let png = rgba_png(40, 30, &vec![200; 40 * 30 * 4]);
    for (name, bytes) in [
        ("a PNG cut short", png[..png.len() / 2].to_vec()),
        (
            "a JPEG cut short",
            PLAIN_JPEG[..PLAIN_JPEG.len() / 2].to_vec(),
        ),
        ("a PNG cut after its signature", SIGNATURE.to_vec()),
        (
            "a JPEG that is no JPEG",
            [&[0xFF, 0xD8, 0xFF][..], b"junk"].concat(),
        ),
        ("a GIF that is no GIF", b"GIF89a junk".to_vec()),
    ] {
        match import_picture(&bytes) {
            Err(error @ ImageError::Unreadable(_)) => {
                assert!(
                    error
                        .to_string()
                        .starts_with("The image could not be read: "),
                    "{name}: {error}"
                );
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn a_file_that_ends_too_soon_says_so_whatever_its_kind() {
    let png = rgba_png(40, 30, &vec![200; 40 * 30 * 4]);
    for (name, bytes) in [
        ("PNG", &png[..png.len() / 2]),
        ("JPEG", &PLAIN_JPEG[..PLAIN_JPEG.len() / 2]),
    ] {
        // The PNG decoder's own words and the JPEG key read the same.
        let error = import_picture(bytes).unwrap_err();
        assert_eq!(
            error.to_string(),
            ImageError::Unreadable(ErrorText::ReadCutShort).to_string(),
            "{name}"
        );
    }
}

#[test]
fn a_damaged_jpeg_says_so_in_plain_words() {
    // The frame header: marker, length, precision, then height, width and components.
    let frame = PLAIN_JPEG
        .windows(2)
        .position(|marker| marker == [0xFF, 0xC0])
        .expect("a baseline frame header");
    // A quantization table: marker, length, then precision and number.
    let dqt = PLAIN_JPEG
        .windows(2)
        .position(|marker| marker == [0xFF, 0xDB])
        .expect("a quantization table");
    let changed = |at: usize, value: u8| {
        let mut bytes = PLAIN_JPEG.to_vec();
        bytes[at] = value;
        bytes
    };
    // WHY: the decoder's own words name its segments and its library; the person reads what
    // is wrong with the file.
    for (name, bytes) in [
        ("a precision of 7 bits", changed(frame + 4, 7)),
        ("no component", changed(frame + 9, 0)),
        ("a quantization table of 9 bits", changed(dqt + 4, 0x90)),
    ] {
        assert_eq!(
            import_picture(&bytes),
            Err(ImageError::Unreadable(ErrorText::ReadJpegDamaged)),
            "{name}"
        );
    }
}

#[test]
fn a_file_over_the_import_limit_is_refused_before_decoding() {
    let mut bytes = vec![0; MAX_IMAGE_FILE_BYTES + 1];
    bytes[..4].copy_from_slice(&SIGNATURE[..4]);
    assert_eq!(
        import_picture(&bytes),
        Err(ImageError::Unreadable(ErrorText::ReadTooBig { mib: 64 }))
    );
}

#[test]
fn an_image_that_claims_too_many_pixels_is_refused_by_its_header() {
    // 9000 x 9000 pixels would take 324 MB to decode: the header alone is enough to refuse it,
    // and there is no data behind it.
    assert_eq!(
        import_picture(&header_only_png(9000, 9000)),
        Err(too_many_pixels())
    );
    assert_eq!(
        import_picture(&header_only_png(u32::MAX >> 1, u32::MAX >> 1)),
        Err(too_many_pixels())
    );
    // The file is readable: the message says what to do, not that it could not be read.
    assert_eq!(
        too_many_pixels().to_string(),
        "The image is too large: it has more than 67 million pixels. Reduce it first."
    );
}

/// The refused size above is really over the cap, and the largest picture is really under it.
const _: () = assert!(MAX_DECODED_PIXELS < 9000 * 9000 && MAX_DECODED_PIXELS >= 8192 * 8192);

#[test]
fn a_jpeg_that_claims_too_many_pixels_is_refused_by_its_header() {
    // The same file with the size its frame header gives set to 60 000 x 60 000 pixels.
    let mut bytes = PLAIN_JPEG.to_vec();
    let frame = bytes
        .windows(2)
        .position(|marker| marker == [0xFF, 0xC0])
        .expect("a baseline frame header");
    // Marker, length, precision, then height and width.
    bytes[frame + 5..frame + 9].copy_from_slice(&[0xEA, 0x60, 0xEA, 0x60]);
    assert_eq!(import_picture(&bytes), Err(too_many_pixels()));
}

/// A GIF of the given screen with a palette, a comment and no image at all. WHY: the decoder
/// gives the screen once it has met a block that comes after the header, whatever it is.
fn gif_without_image(width: u16, height: u16) -> Vec<u8> {
    let mut out = Vec::new();
    gif::Encoder::new(&mut out, width, height, &[0, 0, 0, 255, 255, 255]).unwrap();
    let trailer = out.len() - 1;
    out.splice(trailer..trailer, [0x21, 0xFE, 1, b'x', 0]);
    out
}

#[test]
fn a_gif_that_claims_too_many_pixels_is_refused_by_its_screen() {
    assert_eq!(
        import_picture(&gif_without_image(60_000, 60_000)),
        Err(too_many_pixels())
    );
}

#[test]
fn a_gif_without_any_image_is_refused() {
    assert_eq!(
        import_picture(&gif_without_image(4, 3)),
        Err(ImageError::Unreadable(ErrorText::ReadNoImage))
    );
    assert_eq!(
        import_picture(&gif_without_image(0, 3)),
        Err(ImageError::Unreadable(ErrorText::ReadNoScreen))
    );
}

/// An image of an animated GIF: its (left, top, width, height), palette indices, disposal
/// method and delay in hundredths of a second.
type GifImage<'a> = ((u16, u16, u16, u16), &'a [u8], gif::DisposalMethod, u16);

/// A GIF of `screen` size and the palette red, green, blue, made of `images`.
fn animated_gif(screen: (u16, u16), images: &[GifImage]) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(
            &mut out,
            screen.0,
            screen.1,
            &[255, 0, 0, 0, 255, 0, 0, 0, 255],
        )
        .unwrap();
        for &((left, top, width, height), indices, dispose, delay) in images {
            let frame = gif::Frame {
                left,
                top,
                width,
                height,
                buffer: Cow::Borrowed(indices),
                dispose,
                delay,
                ..gif::Frame::default()
            };
            encoder.write_frame(&frame).unwrap();
        }
    }
    out
}

/// The pixels of an animation frame, as `[r, g, b, a]` each.
fn pixels_of(frame: &AnimationFrame) -> Vec<[u8; 4]> {
    assert_eq!(
        frame.rgba.len(),
        frame.width as usize * frame.height as usize * 4
    );
    frame.rgba.as_chunks::<4>().0.to_vec()
}

#[test]
fn a_gif_gives_every_image_with_its_duration() {
    use gif::DisposalMethod::Keep;
    let bytes = animated_gif(
        (2, 1),
        &[
            ((0, 0, 2, 1), &[0, 1], Keep, 0),
            ((0, 0, 2, 1), &[1, 2], Keep, 5),
            ((0, 0, 2, 1), &[2, 0], Keep, 20),
        ],
    );
    let frames = decode_animation(&bytes).unwrap();
    // A delay of 0 (and 1) plays as 100 ms in the browsers: so it does here.
    let durations: Vec<u32> = frames.iter().map(|frame| frame.duration_ms).collect();
    assert_eq!(durations, [100, 50, 200]);
    let red = [255, 0, 0, 255];
    let green = [0, 255, 0, 255];
    let blue = [0, 0, 255, 255];
    assert_eq!(pixels_of(&frames[0]), [red, green]);
    assert_eq!(pixels_of(&frames[1]), [green, blue]);
    assert_eq!(pixels_of(&frames[2]), [blue, red]);
    for frame in &frames {
        assert_eq!((frame.width, frame.height), (2, 1));
    }
    // A delay of one hundredth plays as 100 ms too; two hundredths as 20.
    let ones = animated_gif(
        (1, 1),
        &[((0, 0, 1, 1), &[0], Keep, 1), ((0, 0, 1, 1), &[0], Keep, 2)],
    );
    let durations: Vec<u32> = decode_animation(&ones)
        .unwrap()
        .iter()
        .map(|frame| frame.duration_ms)
        .collect();
    assert_eq!(durations, [100, 20]);
}

#[test]
fn disposal_methods_compose_the_images_as_browsers_do() {
    use gif::DisposalMethod::{Background, Keep, Previous};
    let bytes = animated_gif(
        (2, 1),
        &[
            // The whole screen red, kept.
            ((0, 0, 2, 1), &[0, 0], Keep, 10),
            // Green over the left pixel; the image is cleared before the next one.
            ((0, 0, 1, 1), &[1], Background, 10),
            // Blue on the right pixel, the left one clear; this image is then taken back.
            ((1, 0, 1, 1), &[2], Previous, 10),
            // Green on the left: the right pixel is red again, not blue.
            ((0, 0, 1, 1), &[1], Keep, 10),
        ],
    );
    let frames = decode_animation(&bytes).unwrap();
    let red = [255, 0, 0, 255];
    let green = [0, 255, 0, 255];
    let blue = [0, 0, 255, 255];
    assert_eq!(frames.len(), 4);
    assert_eq!(pixels_of(&frames[0]), [red, red]);
    assert_eq!(pixels_of(&frames[1]), [green, red]);
    let third = pixels_of(&frames[2]);
    assert_eq!(third[0][3], 0, "Background left the pixel clear");
    assert_eq!(third[1], blue);
    assert_eq!(pixels_of(&frames[3]), [green, red]);
}

#[test]
fn a_transparent_pixel_of_an_image_leaves_what_is_below() {
    use gif::DisposalMethod::Keep;
    let mut out = Vec::new();
    {
        let mut encoder = gif::Encoder::new(&mut out, 2, 1, &[255, 0, 0, 0, 255, 0]).unwrap();
        let red = gif::Frame {
            width: 2,
            height: 1,
            buffer: Cow::Borrowed(&[0, 0]),
            dispose: Keep,
            ..gif::Frame::default()
        };
        encoder.write_frame(&red).unwrap();
        let hole = gif::Frame {
            width: 2,
            height: 1,
            buffer: Cow::Borrowed(&[1, 0]),
            transparent: Some(1),
            dispose: Keep,
            ..gif::Frame::default()
        };
        encoder.write_frame(&hole).unwrap();
    }
    let frames = decode_animation(&out).unwrap();
    let red = [255, 0, 0, 255];
    assert_eq!(pixels_of(&frames[1]), [red, red]);
}

#[test]
fn a_gif_with_too_many_images_is_refused() {
    use gif::DisposalMethod::Keep;
    let one: GifImage = ((0, 0, 1, 1), &[0u8][..], Keep, 1);
    let images = vec![one; MAX_ANIMATION_FRAMES + 1];
    let error = decode_animation(&animated_gif((1, 1), &images)).unwrap_err();
    assert_eq!(error, ImageError::TooManyFrames);
    assert_eq!(
        error.to_string(),
        "This GIF has too many images to convert (at most 1000)."
    );
    // The most there may be is read.
    let frames = decode_animation(&animated_gif((1, 1), &images[..MAX_ANIMATION_FRAMES])).unwrap();
    assert_eq!(frames.len(), MAX_ANIMATION_FRAMES);
}

#[test]
fn a_png_or_a_jpeg_gives_one_image_of_a_tenth_of_a_second() {
    let png = rgba_png(2, 1, &[1, 2, 3, 4, 5, 6, 7, 8]);
    for bytes in [png.as_slice(), PLAIN_JPEG] {
        let frames = decode_animation(bytes).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].duration_ms, 100);
    }
    let frames = decode_animation(&png).unwrap();
    assert_eq!((frames[0].width, frames[0].height), (2, 1));
    assert_eq!(&frames[0].rgba[..], &[1, 2, 3, 4, 5, 6, 7, 8]);
    // The photograph is turned as its EXIF says, as an import turns it.
    let turned = decode_animation(ORIENT6_JPEG).unwrap();
    let picture = imported(ORIENT6_JPEG);
    assert_eq!(
        (turned[0].width, turned[0].height),
        (picture.width(), picture.height())
    );
    assert_eq!(&turned[0].rgba[..], &picture.rgba()[..]);
}

#[test]
fn what_is_no_image_is_refused_as_an_import_refuses_it() {
    assert_eq!(decode_animation(b"hello"), Err(ImageError::NotAnImage));
    assert_eq!(
        decode_animation(&gif_without_image(4, 3)),
        Err(ImageError::Unreadable(ErrorText::ReadNoImage))
    );
    assert_eq!(
        decode_animation(&gif_without_image(60_000, 60_000)),
        Err(ImageError::TooManyPixels)
    );
}
