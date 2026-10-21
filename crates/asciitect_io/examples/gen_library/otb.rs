//! Reader for bitmap OpenType fonts (`.otb`): a font file whose glyphs are one-bit pictures in the
//! `EBLC` and `EBDT` tables instead of outlines. It is the form in which the Ultimate Oldschool
//! PC Font Pack of VileR offers its bitmap fonts to Linux.
//!
//! `ttf-parser` finds the picture of each glyph; this module places it in the cell and builds the
//! font. A picture is never altered: one that does not fit the cell is dropped whole, not cut,
//! because a retouched glyph of these CC BY-SA fonts would be an adaptation of them (a change of
//! format is not). None of the four fonts of the pack that the library uses has such a glyph.

use std::collections::BTreeSet;

use asciitect_core::MAX_CELL_SIZE;
use ttf_parser::{Face, RasterGlyphImage, RasterImageFormat};

use crate::{Converted, assemble, usable_char};

/// Reads a bitmap OpenType font into a cell font.
///
/// The cell is as wide as the advance that every printable ASCII glyph shares and as high as the
/// `hhea` ascender and descender together, both scaled to the size of the bitmaps. That size is
/// not the cell height: the EGA 8x14 font has 14-row cells in bitmaps of 16 pixels per em. A
/// picture whose top edge is `y + height` pixels above the baseline and whose left edge is `x`
/// pixels from the origin starts at row `ascent - (y + height)` and column `x`.
///
/// `skipped` lists, in ascending order, the code points that cannot be kept: a control or a value
/// that is no character, a glyph without a usable bitmap, or a picture with ink outside the cell.
/// Every Unicode subtable of the `cmap` counts, each code point once.
pub fn read(bytes: &[u8]) -> Result<Converted, String> {
    let face = Face::parse(bytes, 0).map_err(|e| format!("not an OpenType font: {e}"))?;
    let strike = Strike::of(&face)?;

    let mut kept = Vec::new();
    let mut skipped = Vec::new();
    for code in unicode_code_points(&face) {
        let Some(ch) = usable_char(code) else {
            skipped.push(code);
            continue;
        };
        let image = face
            .glyph_index(ch)
            .and_then(|id| face.glyph_raster_image(id, u16::MAX));
        let bits = match image {
            Some(image) => bitmap(code, &image, &strike)?.fit(strike.cell_w, strike.cell_h),
            None => None,
        };
        match bits {
            Some(bits) => kept.push((ch, bits)),
            None => skipped.push(code),
        }
    }
    assemble(strike.cell_w as u32, strike.cell_h as u32, kept, skipped)
}

/// The code points of all the Unicode subtables of the `cmap`, each once: the Windows and the
/// Unicode platform usually list the same ones, and a font cannot hold a glyph twice.
fn unicode_code_points(face: &Face) -> BTreeSet<u32> {
    let mut codes = BTreeSet::new();
    if let Some(cmap) = face.tables().cmap {
        for subtable in cmap.subtables.into_iter().filter(|s| s.is_unicode()) {
            subtable.codepoints(|code| {
                codes.insert(code);
            });
        }
    }
    codes
}

/// What the font says about its cell, in pixels at the size of its bitmaps.
struct Strike {
    /// The size of the bitmaps, in pixels per em.
    ppem: u16,
    cell_w: i32,
    cell_h: i32,
    /// Rows from the top of the cell to the baseline.
    ascent: i32,
}

impl Strike {
    fn of(face: &Face) -> Result<Strike, String> {
        // 'M' is in every text font; any glyph would tell the size of the bitmaps.
        let m = face
            .glyph_index('M')
            .ok_or("the font has no glyph for 'M'")?;
        let ppem = face
            .glyph_raster_image(m, u16::MAX)
            .ok_or("the font has no bitmap for 'M': is it a bitmap font?")?
            .pixels_per_em;
        let units_per_em = i64::from(face.units_per_em());
        let pixels = |what: &str, units: i32| -> Result<i32, String> {
            let scaled = i64::from(units) * i64::from(ppem);
            if scaled % units_per_em != 0 {
                return Err(format!(
                    "{what} is {units} of {units_per_em} units per em: not a whole number of \
                     pixels at {ppem} pixels per em"
                ));
            }
            i32::try_from(scaled / units_per_em).map_err(|_| format!("{what} is too large"))
        };

        let hhea = face.tables().hhea;
        let ascent = pixels("the ascender", i32::from(hhea.ascender))?;
        let descent = pixels("the descender", -i32::from(hhea.descender))?;
        let cell_w = pixels(
            "the width of the printable ASCII glyphs",
            i32::from(ascii_advance(face)?),
        )?;
        let cell_h = ascent + descent;

        let sides = 1..=MAX_CELL_SIZE as i32;
        if !sides.contains(&cell_w) || !sides.contains(&cell_h) {
            return Err(format!(
                "the cell is {cell_w}x{cell_h} pixels, each side must be 1 to {MAX_CELL_SIZE}"
            ));
        }
        Ok(Strike {
            ppem,
            cell_w,
            cell_h,
            ascent,
        })
    }
}

/// The advance, in font units, that the printable ASCII glyphs share.
fn ascii_advance(face: &Face) -> Result<u16, String> {
    let mut shared = None;
    for ch in (0x20_u8..=0x7E).map(char::from) {
        let Some(id) = face.glyph_index(ch) else {
            continue;
        };
        let advance = face
            .glyph_hor_advance(id)
            .ok_or("the font has no advance widths (hmtx table)")?;
        match shared {
            None => shared = Some(advance),
            Some(first) if first != advance => {
                return Err(format!(
                    "printable ASCII glyphs advance by {first} and by {advance} units: \
                     no single cell width"
                ));
            }
            Some(_) => {}
        }
    }
    shared.ok_or_else(|| "no printable ASCII glyph tells the width of the cell".to_string())
}

/// The picture of a glyph and where it sits in the cell. `left` is the column of its left edge
/// and `top` the row of its top edge, both counted from the cell's top left corner.
struct Bitmap<'a> {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    /// Rows follow each other bit after bit (`BitmapMonoPacked`); otherwise each starts on a
    /// byte (`BitmapMono`). In both, the most significant bit is the leftmost pixel and 1 is ink.
    packed: bool,
    data: &'a [u8],
}

/// The bitmap of the glyph with this code point, checked: one bit per pixel, at the size of the
/// strike, with all its data.
fn bitmap<'a>(
    code: u32,
    image: &RasterGlyphImage<'a>,
    strike: &Strike,
) -> Result<Bitmap<'a>, String> {
    let packed = match image.format {
        RasterImageFormat::BitmapMono => false,
        RasterImageFormat::BitmapMonoPacked => true,
        other => {
            return Err(format!(
                "U+{code:04X}: a bitmap of {other:?}, not 1 bit per pixel"
            ));
        }
    };
    if image.pixels_per_em != strike.ppem {
        return Err(format!(
            "U+{code:04X}: a bitmap of {} pixels per em, the font's are {}",
            image.pixels_per_em, strike.ppem
        ));
    }
    let bitmap = Bitmap {
        left: i32::from(image.x),
        // `y` is the bottom edge of the picture, counted up from the baseline.
        top: strike.ascent - (i32::from(image.y) + i32::from(image.height)),
        width: i32::from(image.width),
        height: i32::from(image.height),
        packed,
        data: image.data,
    };
    if bitmap.data.len() < bitmap.byte_count() {
        return Err(format!(
            "U+{code:04X}: the bitmap needs {} bytes and has {}",
            bitmap.byte_count(),
            bitmap.data.len()
        ));
    }
    Ok(bitmap)
}

impl Bitmap<'_> {
    fn row_bits(&self) -> usize {
        let width = self.width as usize;
        if self.packed {
            width
        } else {
            width.div_ceil(8) * 8
        }
    }

    fn byte_count(&self) -> usize {
        (self.row_bits() * self.height as usize).div_ceil(8)
    }

    fn is_lit(&self, column: i32, row: i32) -> bool {
        let bit = row as usize * self.row_bits() + column as usize;
        self.data[bit / 8] & (0x80 >> (bit % 8)) != 0
    }

    /// The pixels in a cell of `cell_w` by `cell_h`, row-major, or `None` when ink falls outside
    /// the cell.
    fn fit(&self, cell_w: i32, cell_h: i32) -> Option<Vec<bool>> {
        let mut bits = vec![false; (cell_w * cell_h) as usize];
        for row in 0..self.height {
            for column in 0..self.width {
                if !self.is_lit(column, row) {
                    continue;
                }
                let (x, y) = (self.left + column, self.top + row);
                if !(0..cell_w).contains(&x) || !(0..cell_h).contains(&y) {
                    return None;
                }
                bits[(y * cell_w + x) as usize] = true;
            }
        }
        Some(bits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{rows, source_path};

    const FONTS: [(&str, u32, u32); 4] = [
        ("BmPlus_IBM_CGAthin.otb", 8, 8),
        ("BmPlus_IBM_EGA_8x14.otb", 8, 14),
        ("BmPlus_IBM_VGA_8x16.otb", 8, 16),
        ("BmPlus_IBM_VGA_9x16.otb", 9, 16),
    ];

    fn viler(file: &str) -> Vec<u8> {
        let path = source_path(&format!("viler/{file}"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// Where the table `tag` is described in the table directory of an sfnt file.
    fn directory_entry(font: &[u8], tag: &[u8; 4]) -> usize {
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        (0..tables)
            .map(|index| 12 + 16 * index)
            .find(|&entry| font[entry..entry + 4] == tag[..])
            .unwrap_or_else(|| panic!("no {} table", String::from_utf8_lossy(tag)))
    }

    /// The font with the table `tag` renamed, so that nothing finds it any more.
    fn without_table(mut font: Vec<u8>, tag: &[u8; 4]) -> Vec<u8> {
        let entry = directory_entry(&font, tag);
        font[entry] = b'_';
        font
    }

    #[test]
    fn the_four_fonts_have_their_cells_and_lose_nothing_but_the_controls() {
        let controls: Vec<u32> = (0..0x20).chain([0x7F]).collect();
        for (file, cell_w, cell_h) in FONTS {
            let converted = read(&viler(file)).unwrap();
            assert_eq!(
                (converted.font.cell_w(), converted.font.cell_h()),
                (cell_w, cell_h),
                "{file}"
            );
            assert_eq!(converted.skipped, controls, "{file}");
            assert_eq!(converted.font.glyphs().len(), 754, "{file}");
        }
    }

    #[test]
    fn the_height_of_the_cell_comes_from_the_metrics_not_from_the_size_of_the_bitmaps() {
        // The EGA font draws 14-row cells in bitmaps of 16 pixels per em.
        let face_bytes = viler("BmPlus_IBM_EGA_8x14.otb");
        let face = Face::parse(&face_bytes, 0).unwrap();
        let strike = Strike::of(&face).unwrap();
        assert_eq!(strike.ppem, 16);
        assert_eq!((strike.cell_w, strike.cell_h, strike.ascent), (8, 14, 11));
    }

    #[test]
    fn a_picture_smaller_than_the_cell_is_placed_by_its_bearings() {
        let converted = read(&viler("BmPlus_IBM_VGA_8x16.otb")).unwrap();
        // U+2581 is a 8x2 picture whose top edge is one pixel below the baseline (row 12).
        let lower_eighth = rows(&converted.font, '\u{2581}');
        assert_eq!(lower_eighth[13..15], ["########", "########"]);
        assert_eq!(lower_eighth.iter().filter(|r| r.contains('#')).count(), 2);
    }

    #[test]
    fn a_garbage_file_is_an_error() {
        for bytes in [&b""[..], b"this is not a font file at all, just text"] {
            let error = read(bytes).err().unwrap();
            assert!(error.contains("not an OpenType font"), "{error}");
        }
    }

    #[test]
    fn a_font_without_advance_widths_has_no_cell_width() {
        let font = without_table(viler("BmPlus_IBM_VGA_8x16.otb"), b"hmtx");
        let error = read(&font).err().unwrap();
        assert!(error.contains("no advance widths (hmtx table)"), "{error}");
    }

    #[test]
    fn a_font_without_bitmaps_is_an_error() {
        let font = without_table(viler("BmPlus_IBM_VGA_8x16.otb"), b"EBDT");
        let error = read(&font).err().unwrap();
        assert!(error.contains("no bitmap for 'M'"), "{error}");
    }

    #[test]
    fn bitmaps_of_more_than_one_bit_per_pixel_are_refused() {
        let mut font = viler("BmPlus_IBM_VGA_8x16.otb");
        // The bit depth is the 47th byte of the first 48-byte size record of EBLC, which follows
        // the 8-byte header of the table.
        let eblc = directory_entry(&font, b"EBLC");
        let offset = u32::from_be_bytes(font[eblc + 8..eblc + 12].try_into().unwrap()) as usize;
        assert_eq!(font[offset + 8 + 46], 1);
        font[offset + 8 + 46] = 2;
        let error = read(&font).err().unwrap();
        assert!(error.starts_with("U+0020: a bitmap of Bitmap"), "{error}");
        assert!(error.contains("not 1 bit per pixel"), "{error}");
    }

    fn strike() -> Strike {
        Strike {
            ppem: 8,
            cell_w: 5,
            cell_h: 4,
            ascent: 3,
        }
    }

    /// A 3x2 picture, "#.#" over ".#.", with its left edge at column 1 and its bottom edge one
    /// pixel below the baseline: its top edge is one above, at row 3 - 1 = 2.
    fn image(data: &[u8], format: RasterImageFormat) -> RasterGlyphImage<'_> {
        RasterGlyphImage {
            x: 1,
            y: -1,
            width: 3,
            height: 2,
            pixels_per_em: 8,
            format,
            data,
        }
    }

    fn text(bits: &[bool], cell_w: usize) -> Vec<String> {
        bits.chunks(cell_w)
            .map(|row| row.iter().map(|&b| if b { '#' } else { '.' }).collect())
            .collect()
    }

    const PLACED: [&str; 4] = [".....", ".....", ".#.#.", "..#.."];

    #[test]
    fn a_picture_is_placed_by_its_left_and_bottom_edges() {
        let aligned = image(&[0b1010_0000, 0b0100_0000], RasterImageFormat::BitmapMono);
        let bits = bitmap(0x41, &aligned, &strike())
            .unwrap()
            .fit(5, 4)
            .unwrap();
        assert_eq!(text(&bits, 5), PLACED);
    }

    #[test]
    fn packed_rows_share_their_bytes_where_aligned_rows_do_not() {
        // The same six pixels, 101010 in one byte: the second row starts in the middle of it.
        let packed = image(&[0b1010_1000], RasterImageFormat::BitmapMonoPacked);
        let bits = bitmap(0x41, &packed, &strike()).unwrap().fit(5, 4).unwrap();
        assert_eq!(text(&bits, 5), PLACED);
    }

    #[test]
    fn a_bitmap_of_another_size_or_depth_or_too_short_is_an_error() {
        let mono = RasterImageFormat::BitmapMono;
        let cases = [
            (
                image(&[0xA0, 0x40], RasterImageFormat::BitmapGray2),
                "1 bit per pixel",
            ),
            (
                RasterGlyphImage {
                    pixels_per_em: 16,
                    ..image(&[0xA0, 0x40], mono)
                },
                "16 pixels per em",
            ),
            (image(&[0xA0], mono), "needs 2 bytes and has 1"),
        ];
        for (image, expected) in cases {
            let error = bitmap(0x41, &image, &strike()).err().unwrap();
            assert!(error.starts_with("U+0041: "), "{error}");
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn ink_outside_the_cell_drops_the_glyph_instead_of_cutting_it() {
        // The picture moved so that one lit pixel leaves the 5x4 cell: by the right edge, the
        // left edge, the top, the bottom.
        let data = [0b1010_0000, 0b0100_0000];
        for (x, y) in [(3, -1), (-1, -1), (1, 2), (1, -2)] {
            let image = RasterGlyphImage {
                x,
                y,
                ..image(&data, RasterImageFormat::BitmapMono)
            };
            let bitmap = bitmap(0x41, &image, &strike()).unwrap();
            assert_eq!(bitmap.fit(5, 4), None, "x {x} y {y}");
        }
    }

    #[test]
    fn unlit_pixels_outside_the_cell_cost_nothing() {
        // The left pixel column of the picture is moved out of the cell but has no ink.
        let data = [0b0100_0000, 0b0100_0000];
        let image = RasterGlyphImage {
            x: -1,
            ..image(&data, RasterImageFormat::BitmapMono)
        };
        let bits = bitmap(0x41, &image, &strike()).unwrap().fit(5, 4).unwrap();
        assert_eq!(text(&bits, 5), [".....", ".....", "#....", "#...."]);
    }
}
