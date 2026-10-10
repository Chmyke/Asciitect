//! One-off generator for `assets/default.asciifont`.
//! Glyph data comes from the public-domain font8x8 set (see assets/CREDITS.md).

use asciitect_core::{Font, GlyphId};
use font8x8::{BLOCK_UNICODE, BOX_UNICODE, FontUnicode, LATIN_UNICODE};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: gen_default_font <output path>");
    let mut font = Font::new(8, 8).expect("valid cell size");
    let ascii = (0x20u32..=0x7e).map(|code| {
        let ch = char::from_u32(code).expect("printable ASCII");
        FontUnicode(ch, font8x8::legacy::BASIC_LEGACY[code as usize])
    });
    // font8x8 0.3.1 labels three consecutive Latin glyphs U+00B2 (they are U+00B2, U+00B3 and
    // U+00B4), so the code points of that table come from the position instead.
    let latin = LATIN_UNICODE
        .into_iter()
        .zip(0xa0u32..)
        .map(|(FontUnicode(_, rows), code)| {
            FontUnicode(char::from_u32(code).expect("Latin-1 code point"), rows)
        });
    // Ascending code points: letters, accented Latin, box drawing, then block elements.
    let sets = ascii.chain(latin).chain(BOX_UNICODE).chain(BLOCK_UNICODE);
    for FontUnicode(ch, rows) in sets {
        // In font8x8, bit 0 of each row is the leftmost pixel.
        let bits = rows
            .iter()
            .flat_map(|row| (0..8).map(move |bit| row & (1 << bit) != 0))
            .collect();
        font.insert(GlyphId(ch as u32), Some(ch), bits)
            .expect("unique glyph id");
    }
    std::fs::write(&path, asciitect_io::write_font_file(&font)).expect("write the font file");
}
