//! Reader for BDF (Glyph Bitmap Distribution Format), the text format of the X11 bitmap fonts.
//!
//! Only what a cell font needs is read: the ascent and the descent, then per glyph its encoding,
//! advance, box and bitmap. Names, resolution and every other property are ignored.

use asciitect_core::MAX_CELL_SIZE;

use crate::{Converted, assemble, usable_char};

/// Reads a fixed-width BDF font into a cell font.
///
/// The cell is `FONT_ASCENT + FONT_DESCENT` pixels high and as wide as the advance (`DWIDTH`)
/// that every printable ASCII glyph shares. A glyph with a box `BBX w h xoff yoff` has its first
/// bitmap row at `FONT_ASCENT - (yoff + h)` and its first column at `xoff`.
///
/// `skipped` lists, in file order, the glyphs that have an encoding and a bitmap but cannot be
/// kept: a control code point or a value that is no character, an advance other than the cell's
/// (a wide glyph), or ink outside the cell. A glyph with `ENCODING -1` has no code point and is
/// ignored. One column of ink past the right edge is not "outside": it is cut (see `Glyph::fit`).
pub fn read(text: &str) -> Result<Converted, String> {
    let mut ascent = None;
    let mut descent = None;
    let mut glyphs = Vec::new();
    let mut ended = false;
    let mut lines = numbered(text);
    while let Some((number, line)) = lines.next() {
        let (keyword, rest) = split(line);
        match keyword {
            "FONT_ASCENT" => ascent = Some(integers::<1>(rest, number)?[0]),
            "FONT_DESCENT" => descent = Some(integers::<1>(rest, number)?[0]),
            "STARTCHAR" => glyphs.extend(glyph(&mut lines, number)?),
            "ENDFONT" => {
                ended = true;
                break;
            }
            _ => {}
        }
    }
    if !ended {
        return Err("the file has no ENDFONT line: is it complete?".to_string());
    }
    let ascent = ascent.ok_or("FONT_ASCENT is missing")?;
    let descent = descent.ok_or("FONT_DESCENT is missing")?;
    let cell_h = ascent + descent;
    let cell_w = ascii_advance(&glyphs)?;
    let sides = 1..=MAX_CELL_SIZE as i32;
    if !sides.contains(&cell_w) || !sides.contains(&cell_h) {
        return Err(format!(
            "the cell is {cell_w}x{cell_h} pixels, each side must be 1 to {MAX_CELL_SIZE}"
        ));
    }

    let mut kept = Vec::new();
    let mut skipped = Vec::new();
    for glyph in &glyphs {
        let placed = usable_char(glyph.code)
            .filter(|_| glyph.advance == cell_w)
            .and_then(|ch| glyph.fit(ascent, cell_w, cell_h).map(|bits| (ch, bits)));
        match placed {
            Some(placed) => kept.push(placed),
            None => skipped.push(glyph.code),
        }
    }
    assemble(cell_w as u32, cell_h as u32, kept, skipped)
}

/// The `COPYRIGHT` property of the font, without its quotes.
pub fn copyright(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .take_while(|line| !line.starts_with("STARTCHAR"))
        .find_map(|line| {
            let (keyword, rest) = split(line);
            (keyword == "COPYRIGHT").then(|| unquote(rest))
        })
}

/// A BDF string value: double quotes around it, a quote inside it written twice.
fn unquote(value: &str) -> String {
    let inner = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value);
    inner.replace("\"\"", "\"")
}

/// A glyph as the file describes it. Coordinates follow the format: `left` and `bottom` are the
/// box's `xoff` and `yoff` (the bottom edge, counted up from the baseline), `lit` holds the
/// column and row, within the box, of every pixel set in the bitmap.
struct Glyph {
    code: u32,
    advance: i32,
    left: i32,
    bottom: i32,
    height: i32,
    lit: Vec<(i32, i32)>,
}

impl Glyph {
    /// The glyph's pixels in a cell of `cell_w` by `cell_h`, row-major, or `None` when ink falls
    /// outside the cell. Ink one column past the right edge is cut instead: Cozette draws its
    /// box-drawing lines, blocks and shapes, and two ASCII letters ('4' and 'q'), one pixel
    /// past the cell, over the first column of the next one. Skipping them would leave that
    /// font without most of its frames and blocks.
    fn fit(&self, ascent: i32, cell_w: i32, cell_h: i32) -> Option<Vec<bool>> {
        let top = ascent - (self.bottom + self.height);
        let mut bits = vec![false; (cell_w * cell_h) as usize];
        for &(column, row) in &self.lit {
            let (x, y) = (self.left + column, top + row);
            if !(0..cell_h).contains(&y) || x < 0 || x > cell_w {
                return None;
            }
            if x < cell_w {
                bits[(y * cell_w + x) as usize] = true;
            }
        }
        Some(bits)
    }
}

/// The advance shared by the printable ASCII glyphs: the width of the cell.
fn ascii_advance(glyphs: &[Glyph]) -> Result<i32, String> {
    let mut advances = glyphs
        .iter()
        .filter(|glyph| (0x20..=0x7E).contains(&glyph.code))
        .map(|glyph| glyph.advance);
    let first = advances
        .next()
        .ok_or("no printable ASCII glyph tells the width of the cell")?;
    match advances.find(|&advance| advance != first) {
        Some(other) => Err(format!(
            "printable ASCII glyphs advance by {first} and by {other} pixels: no single cell width"
        )),
        None => Ok(first),
    }
}

/// Reads a glyph after its `STARTCHAR` line (number `start`), up to `ENDCHAR`. `None` for a
/// glyph with `ENCODING -1`, which has no code point.
fn glyph<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    start: usize,
) -> Result<Option<Glyph>, String> {
    let (mut code, mut advance, mut bounds, mut lit) = (None, None, None, None);
    loop {
        let (number, line) = lines
            .next()
            .ok_or_else(|| format!("line {start}: the file ends inside this glyph"))?;
        let (keyword, rest) = split(line);
        match keyword {
            "ENCODING" => code = Some(integers::<1>(rest, number)?[0]),
            "DWIDTH" => advance = Some(integers::<2>(rest, number)?[0]),
            "BBX" => {
                let bbx = integers::<4>(rest, number)?;
                if bbx[0] < 0 || bbx[1] < 0 {
                    return Err(format!("line {number}: a box cannot have a negative size"));
                }
                bounds = Some(bbx);
            }
            "BITMAP" => {
                let [width, height, ..] =
                    bounds.ok_or_else(|| format!("line {number}: BITMAP comes before BBX"))?;
                let mut pixels = Vec::new();
                for row in 0..height {
                    let (number, line) = lines
                        .next()
                        .ok_or_else(|| format!("line {number}: the file ends inside a bitmap"))?;
                    for column in
                        lit_columns(line, width).map_err(|e| format!("line {number}: {e}"))?
                    {
                        pixels.push((column, row));
                    }
                }
                lit = Some(pixels);
            }
            "ENDCHAR" => break,
            _ => {}
        }
    }
    let missing = |what: &str| format!("line {start}: the glyph has no {what}");
    let code = code.ok_or_else(|| missing("ENCODING"))?;
    let Ok(code) = u32::try_from(code) else {
        return Ok(None);
    };
    let [_, height, left, bottom] = bounds.ok_or_else(|| missing("BBX"))?;
    Ok(Some(Glyph {
        code,
        advance: advance.ok_or_else(|| missing("DWIDTH"))?,
        left,
        bottom,
        height,
        lit: lit.ok_or_else(|| missing("BITMAP"))?,
    }))
}

/// The columns set in one bitmap row: hex digits, two per byte of eight pixels, the most
/// significant bit on the left, the last byte padded.
fn lit_columns(row: &str, width: i32) -> Result<Vec<i32>, String> {
    let bytes = (width as usize).div_ceil(8);
    if row.len() != 2 * bytes || !row.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "`{row}` is not {} hex digits, the row of a {width}-pixel box",
            2 * bytes
        ));
    }
    let byte = |index: usize| {
        u8::from_str_radix(&row[2 * index..2 * index + 2], 16).expect("the digits were checked")
    };
    Ok((0..width)
        .filter(|&column| byte(column as usize / 8) & (0x80 >> (column % 8)) != 0)
        .collect())
}

/// The first `N` whitespace-separated numbers of `fields`.
fn integers<const N: usize>(fields: &str, number: usize) -> Result<[i32; N], String> {
    let mut values = [0; N];
    let mut fields = fields.split_whitespace();
    for value in &mut values {
        let field = fields
            .next()
            .ok_or_else(|| format!("line {number}: {N} numbers expected"))?;
        *value = field
            .parse()
            .map_err(|_| format!("line {number}: `{field}` is not a number"))?;
    }
    Ok(values)
}

/// The lines of the file with their numbers (from 1) and without surrounding blanks.
fn numbered(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim()))
}

/// A line's keyword and what follows it.
fn split(line: &str) -> (&str, &str) {
    line.split_once(char::is_whitespace)
        .map_or((line, ""), |(keyword, rest)| (keyword, rest.trim_start()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows;
    use asciitect_core::GlyphId;

    // A 4×6 font, ascent 5, descent 1. 'A' sits on the baseline, 'g' descends one row, U+4E00
    // has DWIDTH 8 (a wide glyph, not ASCII), and ENCODING -1 marks a glyph with no code point.
    const TINY_BDF: &str = "\
STARTFONT 2.1
COMMENT a 4x6 test font
FONT -test-tiny-medium-r-normal--6-60-75-75-c-40-iso10646-1
SIZE 6 75 75
FONTBOUNDINGBOX 4 6 0 -1
STARTPROPERTIES 3
FONT_ASCENT 5
FONT_DESCENT 1
COPYRIGHT \"Public domain font.  Share and enjoy.\"
ENDPROPERTIES
CHARS 5
STARTCHAR space
ENCODING 32
SWIDTH 666 0
DWIDTH 4 0
BBX 0 0 0 0
BITMAP
ENDCHAR
STARTCHAR A
ENCODING 65
SWIDTH 666 0
DWIDTH 4 0
BBX 4 5 0 0
BITMAP
60
90
F0
90
90
ENDCHAR
STARTCHAR g
ENCODING 103
SWIDTH 666 0
DWIDTH 4 0
BBX 4 4 0 -1
BITMAP
70
90
70
60
ENDCHAR
STARTCHAR uni4E00
ENCODING 19968
SWIDTH 1333 0
DWIDTH 8 0
BBX 8 6 0 -1
BITMAP
FF
FF
FF
FF
FF
FF
ENDCHAR
STARTCHAR unencoded
ENCODING -1
SWIDTH 666 0
DWIDTH 4 0
BBX 4 1 0 0
BITMAP
F0
ENDCHAR
ENDFONT
";

    /// `TINY_BDF` with one more glyph of advance 4.
    fn with_glyph(code: i32, bbx: &str, bitmap: &[&str]) -> String {
        let bitmap: String = bitmap.iter().map(|row| format!("{row}\n")).collect();
        let glyph = format!(
            "STARTCHAR extra\nENCODING {code}\nSWIDTH 666 0\nDWIDTH 4 0\nBBX {bbx}\nBITMAP\n{bitmap}ENDCHAR\n"
        );
        TINY_BDF.replace("ENDFONT\n", &format!("{glyph}ENDFONT\n"))
    }

    #[test]
    fn a_bdf_glyph_is_placed_by_its_box_from_the_ascent() {
        let converted = read(TINY_BDF).unwrap();
        assert_eq!((converted.font.cell_w(), converted.font.cell_h()), (4, 6));
        assert_eq!(
            rows(&converted.font, 'A'),
            [".##.", "#..#", "####", "#..#", "#..#", "...."]
        );
        assert_eq!(rows(&converted.font, 'g')[5], ".##.");
        assert_eq!(converted.skipped, [0x4E00]);
        assert_eq!(converted.font.by_char('A'), Some(GlyphId(0x41)));
    }

    #[test]
    fn the_most_significant_bit_of_a_bitmap_byte_is_the_leftmost_pixel() {
        // 'g' is 70 90 70 60: ".###", "#..#", ".###", ".##." on rows 2 to 5.
        let converted = read(TINY_BDF).unwrap();
        assert_eq!(
            rows(&converted.font, 'g')[2..],
            [".###", "#..#", ".###", ".##."]
        );
    }

    #[test]
    fn a_glyph_without_pixels_is_an_empty_glyph() {
        let converted = read(TINY_BDF).unwrap();
        assert_eq!(
            rows(&converted.font, ' '),
            ["....", "....", "....", "....", "....", "...."]
        );
    }

    #[test]
    fn glyphs_are_inserted_by_ascending_code_point_with_the_code_point_as_id() {
        let converted = read(&with_glyph(0x40, "4 1 0 0", &["F0"])).unwrap();
        let ids: Vec<u32> = converted.font.glyphs().iter().map(|g| g.id().0).collect();
        assert_eq!(ids, [0x20, 0x40, 0x41, 0x67]);
        for glyph in converted.font.glyphs() {
            assert_eq!(glyph.ch(), char::from_u32(glyph.id().0));
        }
    }

    #[test]
    fn a_glyph_may_overhang_the_right_edge_by_one_pixel_which_is_cut() {
        // Five pixels in a four-pixel cell, on row y = 5 - (3 + 1) = 1: the fifth is the overhang
        // some fonts (Cozette) give lines and blocks so that neighbours join.
        let converted = read(&with_glyph(0x2500, "5 1 0 3", &["F8"])).unwrap();
        assert_eq!(
            rows(&converted.font, '─'),
            ["....", "####", "....", "....", "....", "...."]
        );
        assert_eq!(converted.skipped, [0x4E00]);
    }

    #[test]
    fn a_glyph_with_lit_pixels_further_outside_the_cell_is_skipped() {
        for bbx_and_bitmap in [
            ("6 1 0 3", "FC"),  // two columns beyond the right edge
            ("4 1 -1 3", "F0"), // one column beyond the left edge
            ("4 1 0 5", "F0"),  // one row above the cell
            ("4 1 0 -2", "F0"), // one row below the cell
        ] {
            let (bbx, bitmap) = bbx_and_bitmap;
            let converted = read(&with_glyph(0x2500, bbx, &[bitmap])).unwrap();
            assert_eq!(converted.skipped, [0x4E00, 0x2500], "{bbx}");
            assert_eq!(converted.font.by_char('─'), None, "{bbx}");
        }
    }

    #[test]
    fn unlit_pixels_outside_the_cell_cost_nothing() {
        // A nine-pixel box (two bytes per row) whose ink is its first four pixels.
        let converted = read(&with_glyph(0x2500, "9 1 0 3", &["F000"])).unwrap();
        assert_eq!(rows(&converted.font, '─')[1], "####");
        assert_eq!(converted.skipped, [0x4E00]);
    }

    #[test]
    fn a_control_code_point_is_skipped() {
        let converted = read(&with_glyph(0x07, "4 1 0 0", &["F0"])).unwrap();
        assert_eq!(converted.skipped, [0x4E00, 0x07]);
        assert_eq!(converted.font.glyphs().len(), 3);
    }

    #[test]
    fn printable_ascii_of_different_advances_has_no_cell_width() {
        let text = TINY_BDF.replace(
            "ENCODING 103\nSWIDTH 666 0\nDWIDTH 4 0",
            "ENCODING 103\nSWIDTH 666 0\nDWIDTH 5 0",
        );
        let error = read(&text).err().unwrap();
        assert!(error.contains("advance"), "{error}");
    }

    #[test]
    fn a_font_without_ascent_or_ascii_or_end_is_an_error() {
        for (text, expected) in [
            (TINY_BDF.replace("FONT_ASCENT 5\n", ""), "FONT_ASCENT"),
            (TINY_BDF.replace("FONT_DESCENT 1\n", ""), "FONT_DESCENT"),
            (
                TINY_BDF
                    .replace("ENCODING 32\n", "ENCODING 1032\n")
                    .replace("ENCODING 65\n", "ENCODING 1065\n")
                    .replace("ENCODING 103\n", "ENCODING 1103\n"),
                "ASCII",
            ),
            (TINY_BDF.replace("ENDFONT\n", ""), "ENDFONT"),
        ] {
            let error = read(&text).err().unwrap();
            assert!(error.contains(expected), "{expected}: {error}");
        }
    }

    #[test]
    fn a_cell_larger_than_a_font_cell_can_be_is_refused() {
        let error = read(&TINY_BDF.replace("FONT_ASCENT 5", "FONT_ASCENT 100"))
            .err()
            .unwrap();
        assert!(error.contains("1 to 64"), "{error}");
    }

    #[test]
    fn a_damaged_glyph_is_an_error_naming_its_line() {
        for text in [
            TINY_BDF.replace("BBX 4 5 0 0", "BBX 4 5 0"),
            TINY_BDF.replace("90\nF0", "9\nF0"),
            TINY_BDF.replace("F0\n90\n90\nENDCHAR", "F0\n90\nENDCHAR"),
            TINY_BDF.replace("ENCODING 65", "ENCODING sixty-five"),
            TINY_BDF.replace("ENCODING 103", "ENCODING 65"),
        ] {
            let error = read(&text).err().unwrap();
            assert!(
                error.contains("line ") || error.contains("U+0041"),
                "{error}"
            );
        }
    }

    #[test]
    fn the_copyright_property_is_read_without_its_quotes() {
        assert_eq!(
            copyright(TINY_BDF).as_deref(),
            Some("Public domain font.  Share and enjoy.")
        );
        assert_eq!(copyright(&TINY_BDF.replace("COPYRIGHT", "COMMENT")), None);
    }
}
