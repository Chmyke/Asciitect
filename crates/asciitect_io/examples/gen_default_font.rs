//! One-off generator for `assets/default.asciifont`.
//! Glyph data comes from the public-domain font8x8 set (see assets/CREDITS.md).

use asciitect_core::{Font, GlyphId};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: gen_default_font <output path>");
    let mut font = Font::new(8, 8).expect("valid cell size");
    for code in 0x20u32..=0x7e {
        let rows = font8x8::legacy::BASIC_LEGACY[code as usize];
        // In font8x8, bit 0 of each row is the leftmost pixel.
        let bits = rows
            .iter()
            .flat_map(|row| (0..8).map(move |bit| row & (1 << bit) != 0))
            .collect();
        font.insert(GlyphId(code), char::from_u32(code), bits)
            .expect("unique glyph id");
    }
    std::fs::write(&path, asciitect_io::write_font_file(&font)).expect("write the font file");
}
