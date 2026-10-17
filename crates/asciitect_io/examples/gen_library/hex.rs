//! Reader for the `.hex` bitmap format of Unifont and Unscii: one line per glyph, `CODE:BITMAP`,
//! the code point in hexadecimal and the bitmap as hex digits, a byte per row of eight pixels.

use crate::{Converted, assemble, usable_char};

/// Reads a `.hex` font whose glyphs are eight pixels wide and `cell_h` rows high, so a bitmap
/// has `2 * cell_h` hex digits and the most significant bit of a byte is the leftmost pixel.
///
/// `skipped` lists, in file order, the lines that are well formed but cannot be kept: another
/// length (a wider glyph), a control code point, or a value that is no character. A line that is
/// not `CODE:HEXDIGITS` is an error.
pub fn read(text: &str, cell_h: u32) -> Result<Converted, String> {
    let mut kept = Vec::new();
    let mut skipped = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let damaged = |why: &str| format!("line {}: {why}", index + 1);
        let (code, digits) = line
            .split_once(':')
            .ok_or_else(|| damaged("expected CODE:HEXDIGITS"))?;
        let code = u32::from_str_radix(code, 16)
            .map_err(|_| damaged(&format!("`{code}` is not a hexadecimal code point")))?;
        if digits.len() % 2 != 0 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(damaged(&format!(
                "`{digits}` is not whole bytes of hex digits"
            )));
        }
        let character = usable_char(code).filter(|_| digits.len() == 2 * cell_h as usize);
        let Some(character) = character else {
            skipped.push(code);
            continue;
        };
        let bits = (0..digits.len() / 2)
            .map(|row| {
                u8::from_str_radix(&digits[2 * row..2 * row + 2], 16)
                    .expect("the digits were checked")
            })
            .flat_map(|byte| (0..8).map(move |bit| byte & (0x80 >> bit) != 0))
            .collect();
        kept.push((character, bits));
    }
    assemble(8, cell_h, kept, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rows;
    use asciitect_core::GlyphId;

    // 8×8 lines; a 16-pixel-wide line is skipped, controls are skipped.
    #[test]
    fn a_hex_line_is_eight_pixels_per_byte_top_down() {
        let converted = read(
            "0041:183C66667E666600\n4E00:00000000000000000000000000000000\n0007:FF00000000000000\n",
            8,
        )
        .unwrap();
        assert_eq!(rows(&converted.font, 'A')[0], "...##...");
        assert_eq!(converted.skipped, [0x4E00, 0x0007]);
    }

    #[test]
    fn the_most_significant_bit_of_a_byte_is_the_leftmost_pixel() {
        let converted = read(
            "0043:80C0E0F0F8FCFEFF
",
            8,
        )
        .unwrap();
        assert_eq!(
            rows(&converted.font, 'C'),
            [
                "#.......", "##......", "###.....", "####....", "#####...", "######..", "#######.",
                "########"
            ]
        );
    }

    #[test]
    fn the_cell_is_eight_pixels_wide_and_as_high_as_asked() {
        let tall = read("0041:0000183C6666667E6666666666000000\n", 16).unwrap();
        assert_eq!((tall.font.cell_w(), tall.font.cell_h()), (8, 16));
        assert_eq!(rows(&tall.font, 'A')[2], "...##...");
        assert_eq!(rows(&tall.font, 'A')[12], ".##..##.");
        assert_eq!(rows(&tall.font, 'A')[13], "........");
    }

    #[test]
    fn a_code_may_have_five_digits_and_the_file_order_does_not_matter() {
        let converted = read("00042:FF00000000000000\n00041:00FF000000000000\n", 8).unwrap();
        let ids: Vec<GlyphId> = converted.font.glyphs().iter().map(|g| g.id()).collect();
        assert_eq!(ids, [GlyphId(0x41), GlyphId(0x42)]);
        assert_eq!(converted.font.by_char('B'), Some(GlyphId(0x42)));
        assert_eq!(rows(&converted.font, 'B')[0], "########");
    }

    #[test]
    fn a_surrogate_has_no_character_and_is_skipped() {
        let converted = read("D800:FF00000000000000\n0041:FF00000000000000\n", 8).unwrap();
        assert_eq!(converted.skipped, [0xD800]);
        assert_eq!(converted.font.glyphs().len(), 1);
    }

    #[test]
    fn a_damaged_line_is_an_error_naming_its_line() {
        for text in [
            "0041:183C66667E666600\n0042 183C66667E666600\n",
            "0041:183C66667E66660\n",
            "0041:183C66667E6666ZZ\n",
            "XYZ:183C66667E666600\n",
        ] {
            let error = read(text, 8).err().unwrap();
            assert!(error.starts_with("line "), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_code_point_defined_twice_is_an_error() {
        let error = read("0041:FF00000000000000\n0041:00FF000000000000\n", 8)
            .err()
            .unwrap();
        assert!(error.contains("U+0041"), "{error}");
    }
}
