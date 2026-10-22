//! The application icon: an A made of blocks, described once and drawn at any size.

use asciitect_render::Image;

/// The sizes a Windows icon file carries, in pixels.
pub const SIZES: [u32; 5] = [16, 24, 32, 48, 256];

/// The letter on a 10 x 10 grid: `X` is the letter, `B` its bar.
const LETTER: [&[u8; 10]; 10] = [
    b"...XXXX...", // text-ok: pixels, not text
    b"..XXXXXX..", // text-ok: pixels, not text
    b".XXX..XXX.", // text-ok: pixels, not text
    b".XX....XX.", // text-ok: pixels, not text
    b".XX....XX.", // text-ok: pixels, not text
    b".BBBBBBBB.", // text-ok: pixels, not text
    b".BBBBBBBB.", // text-ok: pixels, not text
    b".XX....XX.", // text-ok: pixels, not text
    b".XX....XX.", // text-ok: pixels, not text
    b".XX....XX.", // text-ok: pixels, not text
];

/// The design is 16 units wide; the letter starts 3 units from the top-left corner.
const UNITS: f64 = 16.0;
const LETTER_AT: f64 = 3.0;
const CORNER: f64 = 3.0;

const BACKGROUND: [u8; 4] = [0x0d, 0x11, 0x17, 255];
const BORDER: [u8; 4] = [0x28, 0x30, 0x39, 255];
const TEXT: [u8; 4] = [0xe6, 0xed, 0xf3, 255];
const BAR: [u8; 4] = [0x58, 0xa6, 0xff, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// Whether (`u`, `v`) is inside the square inset by `inset` units, its corners rounded
/// with `radius`.
fn inside(u: f64, v: f64, inset: f64, radius: f64) -> bool {
    let (low, high) = (inset, UNITS - inset);
    if u < low || u > high || v < low || v > high {
        return false;
    }
    // Distance to the nearest corner center, only where a corner is cut.
    let du = (low + radius - u).max(u - (high - radius)).max(0.0);
    let dv = (low + radius - v).max(v - (high - radius)).max(0.0);
    du * du + dv * dv <= radius * radius
}

fn color_at(u: f64, v: f64) -> [u8; 4] {
    if !inside(u, v, 0.0, CORNER) {
        return CLEAR;
    }
    if !inside(u, v, 1.0, CORNER - 1.0) {
        return BORDER;
    }
    let (column, row) = ((u - LETTER_AT).floor(), (v - LETTER_AT).floor());
    if (0.0..10.0).contains(&column) && (0.0..10.0).contains(&row) {
        match LETTER[row as usize][column as usize] {
            b'X' => return TEXT,
            b'B' => return BAR,
            _ => {}
        }
    }
    BACKGROUND
}

/// The icon as `size` x `size` RGBA pixels: each pixel takes the color under its center,
/// so the blocks stay sharp at every size.
pub fn rgba(size: u32) -> Vec<u8> {
    let unit = |p: u32| (f64::from(p) + 0.5) * UNITS / f64::from(size);
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            pixels.extend_from_slice(&color_at(unit(x), unit(y)));
        }
    }
    pixels
}

/// A small icon as an `.ico` image: a bitmap header, BGRA pixels from the bottom row up,
/// then an all-zero transparency mask (the alpha channel does the work).
fn dib(size: u32) -> Vec<u8> {
    let mut image = Vec::new();
    image.extend_from_slice(&40u32.to_le_bytes());
    image.extend_from_slice(&size.to_le_bytes());
    // The height counts the pixels and the mask.
    image.extend_from_slice(&(size * 2).to_le_bytes());
    image.extend_from_slice(&1u16.to_le_bytes());
    image.extend_from_slice(&32u16.to_le_bytes());
    image.extend_from_slice(&[0; 24]);
    let pixels = rgba(size);
    for row in pixels.chunks_exact((size * 4) as usize).rev() {
        for pixel in row.as_chunks::<4>().0 {
            image.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    image.resize(image.len() + (size.div_ceil(32) * 4 * size) as usize, 0);
    image
}

/// The complete `.ico` file: every size of [`SIZES`], the largest stored as a PNG.
pub fn ico() -> Vec<u8> {
    let images: Vec<Vec<u8>> = SIZES
        .iter()
        .map(|&size| {
            if size == 256 {
                let image = Image {
                    width: size,
                    height: size,
                    rgba: rgba(size),
                };
                asciitect_io::encode_png(&image).expect("a 256 pixel icon encodes")
            } else {
                dib(size)
            }
        })
        .collect();
    let mut file = vec![0, 0, 1, 0, SIZES.len() as u8, 0];
    let mut offset = 6 + 16 * SIZES.len();
    for (&size, image) in SIZES.iter().zip(&images) {
        // A width or height of 0 stands for 256.
        let side = if size == 256 { 0 } else { size as u8 };
        file.extend_from_slice(&[side, side, 0, 0, 1, 0, 32, 0]);
        file.extend_from_slice(&(image.len() as u32).to_le_bytes());
        file.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += image.len();
    }
    for image in &images {
        file.extend_from_slice(image);
    }
    file
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The color at the center of a unit of the 16 x 16 design, at any size.
    fn unit(pixels: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let at = |v: u32| (v * size + size / 2) / 16;
        let index = ((at(y) * size + at(x)) * 4) as usize;
        pixels[index..index + 4].try_into().unwrap()
    }

    #[test]
    fn the_design_reads_the_same_at_every_size() {
        for size in SIZES {
            let pixels = rgba(size);
            assert_eq!(pixels.len(), (size * size * 4) as usize);
            assert_eq!(pixels[3], 0, "the corner is transparent at {size}");
            assert_eq!(
                unit(&pixels, size, 7, 3),
                [0xe6, 0xed, 0xf3, 255],
                "top of the A at {size}"
            );
            assert_eq!(
                unit(&pixels, size, 4, 8),
                [0x58, 0xa6, 0xff, 255],
                "bar of the A at {size}"
            );
            assert_eq!(
                unit(&pixels, size, 8, 7),
                [0x0d, 0x11, 0x17, 255],
                "inside the A at {size}"
            );
            assert_eq!(
                unit(&pixels, size, 8, 0),
                [0x28, 0x30, 0x39, 255],
                "border at {size}"
            );
            assert_eq!(
                unit(&pixels, size, 8, 14),
                [0x0d, 0x11, 0x17, 255],
                "under the A at {size}"
            );
        }
    }

    #[test]
    fn the_ico_lists_every_size() {
        let bytes = ico();
        assert_eq!(&bytes[..6], &[0, 0, 1, 0, 5, 0]);
        let widths: Vec<u8> = (0..5).map(|i| bytes[6 + i * 16]).collect();
        assert_eq!(widths, vec![16, 24, 32, 48, 0], "0 stands for 256");
        for entry in 0..5 {
            let at = 6 + entry * 16;
            let len = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(bytes[at + 12..at + 16].try_into().unwrap()) as usize;
            assert!(offset + len <= bytes.len(), "entry {entry} fits the file");
        }
    }

    /// The image stored in the entry of the `.ico` file that is `size` pixels wide.
    fn stored(bytes: &[u8], size: u32) -> &[u8] {
        let entry = SIZES.iter().position(|&s| s == size).unwrap();
        let at = 6 + entry * 16;
        let len = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap()) as usize;
        let offset = u32::from_le_bytes(bytes[at + 12..at + 16].try_into().unwrap()) as usize;
        &bytes[offset..offset + len]
    }

    #[test]
    fn the_16_pixel_entry_is_the_design_as_bottom_up_bgra() {
        let bytes = ico();
        let image = stored(&bytes, 16);
        let header = |at: usize, len: usize| {
            let mut field = [0u8; 4];
            field[..len].copy_from_slice(&image[at..at + len]);
            u32::from_le_bytes(field)
        };
        assert_eq!(header(0, 4), 40, "bitmap header size");
        assert_eq!(header(4, 4), 16, "width");
        assert_eq!(header(8, 4), 32, "height counts the pixels and the mask");
        assert_eq!(header(12, 2), 1, "planes");
        assert_eq!(header(14, 2), 32, "bits per pixel");
        let (pixels, mask) = image[40..].split_at(16 * 16 * 4);
        assert!(mask.iter().all(|&byte| byte == 0), "the mask hides nothing");
        assert_eq!(mask.len(), 4 * 16, "one 32-bit mask row per pixel row");
        let expected = rgba(16);
        for y in 0..16 {
            for x in 0..16 {
                // The last row of the picture comes first.
                let at = ((15 - y) * 16 + x) * 4;
                let [b, g, r, a] = <[u8; 4]>::try_from(&pixels[at..at + 4]).unwrap();
                let want = &expected[(y * 16 + x) * 4..][..4];
                assert_eq!([r, g, b, a], want, "pixel ({x}, {y})");
            }
        }
    }

    #[test]
    fn the_256_pixel_entry_is_a_png_of_the_design() {
        let bytes = ico();
        let mut reader = png::Decoder::new(std::io::Cursor::new(stored(&bytes, 256)))
            .read_info()
            .unwrap();
        let mut decoded = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut decoded).unwrap();
        assert_eq!((frame.width, frame.height), (256, 256));
        assert_eq!(frame.color_type, png::ColorType::Rgba);
        assert_eq!(frame.bit_depth, png::BitDepth::Eight);
        assert!(decoded[..frame.buffer_size()] == rgba(256)[..]);
    }

    #[test]
    fn the_versioned_icon_is_the_generated_one() {
        let versioned: &[u8] = include_bytes!("../assets/asciitect.ico");
        assert!(
            versioned == ico().as_slice(),
            "assets/asciitect.ico is stale: run `cargo run -p asciitect_app --example gen_icon`"
        );
    }
}
