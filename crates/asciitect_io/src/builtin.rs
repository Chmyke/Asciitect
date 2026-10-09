use asciitect_core::Font;

use crate::fontfile::read_font_file;

const DEFAULT_FONT: &str = include_str!("../assets/default.asciifont");

/// Where the built-in font comes from, as the window shows it.
pub const DEFAULT_FONT_CREDIT: &str = "The built-in 8×8 font comes from font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of Marcel Sondaar. Its glyphs are in the public domain.";

/// The font every new document starts with: 8x8, printable ASCII.
pub fn default_font() -> Font {
    read_font_file(DEFAULT_FONT).expect("the built-in font is valid")
}

pub fn builtin_fonts() -> Vec<(&'static str, Font)> {
    let original = default_font();
    let mut tall = Font::new(8, 16).expect("the built-in cell dimensions are valid");
    for glyph in original.glyphs() {
        let bits = glyph
            .bits()
            .as_chunks::<8>()
            .0
            .iter()
            .flat_map(|row| row.iter().chain(row))
            .copied()
            .collect();
        tall.insert(glyph.id(), glyph.ch(), bits)
            .expect("the built-in glyphs are valid");
    }
    vec![("Font8x8 8×8", original), ("Font8x8 Tall 8×16", tall)]
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::*;
    use asciitect_core::GlyphId;

    #[test]
    fn the_credit_names_the_source_of_the_font() {
        assert!(DEFAULT_FONT_CREDIT.contains("font8x8"));
        assert!(DEFAULT_FONT_CREDIT.contains("public domain"));
    }

    #[test]
    fn library_contains_original_and_explicitly_named_tall_derivative() {
        let library = builtin_fonts();
        assert_eq!(library.len(), 2);
        let original = &library[0].1;
        let tall = &library[1].1;
        assert_eq!(original, &default_font());
        assert!(library[1].0.contains("Tall"));
        assert_eq!((tall.cell_w(), tall.cell_h()), (8, 16));
        for glyph in original.glyphs() {
            let stretched = tall.get(glyph.id()).unwrap();
            assert_eq!(stretched.ch(), glyph.ch());
            for y in 0..16 {
                for x in 0..8 {
                    assert_eq!(
                        tall.pixel(glyph.id(), x, y),
                        original.pixel(glyph.id(), x, y / 2)
                    );
                }
            }
        }
    }

    #[test]
    fn covers_printable_ascii_with_ids_equal_to_codes() {
        let font = default_font();
        assert_eq!((font.cell_w(), font.cell_h()), (8, 8));
        assert_eq!(font.glyphs().len(), 95);
        for code in 0x20u8..=0x7e {
            assert_eq!(font.by_char(code as char), Some(GlyphId(u32::from(code))));
        }
    }

    #[test]
    fn glyphs_are_upright_and_not_mirrored() {
        let font = default_font();
        let lit = |ch: char, xs: Range<u32>, ys: Range<u32>| {
            let id = font.by_char(ch).unwrap();
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        assert!(
            lit('L', 0..4, 0..8) > lit('L', 4..8, 0..8),
            "L is heavier on its left"
        );
        assert!(
            lit('_', 0..8, 4..8) > 0,
            "underscore sits in the bottom half"
        );
        assert_eq!(lit('_', 0..8, 0..4), 0);
        assert_eq!(lit(' ', 0..8, 0..8), 0);
    }
}
