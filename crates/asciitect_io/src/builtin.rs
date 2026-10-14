use asciitect_core::Font;

use crate::fontfile::read_font_file;

const DEFAULT_FONT: &str = include_str!("../assets/default.asciifont");

/// Where the built-in font comes from, as the window shows it.
pub const DEFAULT_FONT_CREDIT: &str = "The built-in 8×8 font comes from font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of Marcel Sondaar. Its glyphs are in the public domain.";

/// The font every new document starts with: 8x8, ASCII with Latin-1, box drawing and blocks.
pub fn default_font() -> Font {
    read_font_file(DEFAULT_FONT).expect("the built-in font is valid")
}

/// The fonts offered without a file, each with its display name: the default 8×8 font and an 8×16
/// copy with every row doubled.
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
    use crate::{read_project, write_project};
    use asciitect_core::{Cell, ColorId, Document, GlyphId, Ink, Session, cell_char};

    /// A drawing made before the font grew: printable ASCII only, with an `A` in its first cell.
    fn older_drawing() -> Document {
        let mut older = Font::new(8, 8).unwrap();
        for glyph in default_font().glyphs().iter().filter(|g| g.id().0 <= 0x7e) {
            older
                .insert(glyph.id(), glyph.ch(), glyph.bits().to_vec())
                .unwrap();
        }
        assert_eq!(older.glyphs().len(), 95);
        let a = older.by_char('A').unwrap();
        let mut doc = Document::new(4, 1, older).unwrap();
        let cell = Cell {
            ink: Some(Ink {
                glyph: a,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
        doc
    }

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
    fn covers_ascii_latin_box_and_block_with_ids_equal_to_codes() {
        let font = default_font();
        assert_eq!((font.cell_w(), font.cell_h()), (8, 8));
        let ranges = [
            0x20..=0x7eu32,
            0xa0..=0xff,
            0x2500..=0x257f,
            0x2580..=0x259f,
        ];
        let expected: usize = ranges.iter().map(|range| range.clone().count()).sum();
        assert_eq!(font.glyphs().len(), expected, "351 glyphs");
        for code in ranges.into_iter().flatten() {
            let ch = char::from_u32(code).unwrap();
            assert_eq!(font.by_char(ch), Some(GlyphId(code)), "U+{code:04X}");
        }
    }

    #[test]
    fn the_drawing_glyphs_look_like_what_they_name() {
        let font = default_font();
        let lit_in = |ch: char, xs: Range<u32>, ys: Range<u32>| {
            let id = font.by_char(ch).unwrap();
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        let lit = |ch: char| lit_in(ch, 0..8, 0..8);
        assert_eq!(lit('█'), 64, "full block");
        assert_eq!(lit('▀'), 32, "upper half block");
        assert_eq!(
            lit_in('▀', 0..8, 0..4),
            32,
            "the upper half is the top rows"
        );
        assert_eq!(lit_in('▀', 0..8, 4..8), 0);
        assert_eq!(
            lit_in('▌', 0..4, 0..8),
            32,
            "the left half is the left columns"
        );
        assert_eq!(lit_in('▌', 4..8, 0..8), 0);
        assert!(
            lit('░') < lit('▒') && lit('▒') < lit('▓'),
            "shades get denser"
        );
        let line = font.by_char('─').unwrap();
        assert!(
            (0..8).all(|x| (0..8).any(|y| font.pixel(line, x, y))),
            "a horizontal line spans the cell"
        );
        let accent = |ch: char| {
            let id = font.by_char(ch).unwrap();
            (0..2).any(|y| (0..8).any(|x| font.pixel(id, x, y)))
        };
        assert!(
            accent('é') && !accent('e'),
            "the accent sits in the top rows"
        );
    }

    #[test]
    fn reapplying_the_built_in_font_keeps_the_letters_of_an_older_drawing() {
        let mut session = Session::new(older_drawing());
        session.use_font(default_font()).unwrap();
        let doc = session.doc();
        let relit = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, relit), Some('A'));
        assert!(
            doc.font.by_char('█').is_some(),
            "the blocks are now available"
        );
    }

    #[test]
    fn an_older_project_opens_with_the_font_it_carries() {
        let doc = read_project(&write_project(&older_drawing())).unwrap();
        assert_eq!(
            doc.font.glyphs().len(),
            95,
            "the built-in font does not leak in"
        );
        assert!(doc.font.by_char('█').is_none());
        let cell = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, cell), Some('A'));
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
