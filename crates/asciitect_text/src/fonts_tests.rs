//! The texts of the font screens that vary with their values: plurals, decimals, code points.

use super::*;

fn lacks(characters: usize, cells: usize) -> String {
    FontsText::LacksCharacters { characters, cells }.to_string()
}

#[test]
fn lacking_texts_are_singular_for_one_and_plural_otherwise() {
    assert_eq!(
        lacks(1, 1),
        "This font lacks 1 character of the drawing (1 cell)."
    );
    assert_eq!(
        lacks(3, 12),
        "This font lacks 3 characters of the drawing (12 cells)."
    );
    assert_eq!(
        lacks(1, 5),
        "This font lacks 1 character of the drawing (5 cells)."
    );
    assert_eq!(
        lacks(2, 1),
        "This font lacks 2 characters of the drawing (1 cell)."
    );
}

#[test]
fn sizes_in_pixels_write_their_number_as_the_screen_did() {
    assert_eq!(FontsText::Pixels { value: 64 }.to_string(), "64 px");
    assert_eq!(FontsText::PixelsSuffix.to_string(), " px");
    assert_eq!(
        FontsText::TypeSizePixels { value: 14.0 }.to_string(),
        "14.00 px"
    );
    assert_eq!(
        FontsText::TypeSizePixels { value: 99.5 }.to_string(),
        "99.50 px"
    );
}

#[test]
fn summaries_name_their_values_in_order() {
    assert_eq!(
        FontsText::LibraryRowSummary {
            width: 8,
            height: 16,
            glyphs: 95
        }
        .to_string(),
        "8×16 · 95"
    );
    // The glyphs of a large font are grouped by thousands.
    assert_eq!(
        FontsText::LibraryRowSummary {
            width: 8,
            height: 16,
            glyphs: 2511
        }
        .to_string(),
        "8×16 · 2,511"
    );
    assert_eq!(
        FontsText::GlyphsHeading {
            tab: "Letters".into(),
            count: 95,
            width: 8,
            height: 16
        }
        .to_string(),
        "Letters · 95 · 8×16"
    );
}

#[test]
fn a_glyph_code_is_four_hexadecimal_digits_at_least() {
    assert_eq!(FontsText::GlyphCode { ch: 'A' }.to_string(), "A · U+0041");
    assert_eq!(FontsText::GlyphCode { ch: '█' }.to_string(), "█ · U+2588");
    assert_eq!(
        FontsText::GlyphCode { ch: '\u{1F600}' }.to_string(),
        "\u{1F600} · U+1F600"
    );
}

#[test]
fn the_texts_of_the_font_list_name_their_values() {
    assert_eq!(
        FontsText::FromFile {
            file: "Consolas.ttf".into()
        }
        .to_string(),
        "From Consolas.ttf"
    );
    assert_eq!(
        FontsText::ConfirmDelete {
            name: "Consolas".into()
        }
        .to_string(),
        "Delete the font Consolas from your fonts? Drawings that use it keep their copy."
    );
}
