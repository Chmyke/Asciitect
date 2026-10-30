//! ROLE: Big letters drawn from the document font: each glyph of a text becomes a block of cells,
//! one lit cell per lit pixel, grouped so the letter looks on screen like the glyph.
//! INVARIANTS: Pixels are grouped along the longer side of the screen cell by the rounded ratio
//! of its sides (at least 1); a grouped cell is lit when any pixel of its group is. Every row of
//! one text line has the same number of cells (trailing blanks are kept as spaces), and each text
//! line is as tall as the font's grouped rows, missing characters included or not.

use crate::{CellGeometry, Font};

/// The rows of `text` drawn in big pixels of `font`: a lit pixel becomes `ink`, an unlit one a
/// space. Characters the font lacks are skipped; letters touch, as in the font; text lines stack.
pub fn big_pixels(font: &Font, geometry: CellGeometry, text: &str, ink: char) -> Vec<String> {
    let (group_x, group_y) = groups(geometry);
    let (glyph_w, glyph_h) = (font.cell_w(), font.cell_h());
    let cols = glyph_w.div_ceil(group_x);
    let rows = glyph_h.div_ceil(group_y);
    let mut out = Vec::new();
    for line in text.lines() {
        let glyphs: Vec<_> = line.chars().filter_map(|ch| font.by_char(ch)).collect();
        for row in 0..rows {
            let mut cells = String::new();
            for &id in &glyphs {
                for col in 0..cols {
                    let lit = (0..group_y).any(|dy| {
                        (0..group_x)
                            .any(|dx| font.pixel(id, col * group_x + dx, row * group_y + dy))
                    });
                    cells.push(if lit { ink } else { ' ' });
                }
            }
            out.push(cells);
        }
    }
    out
}

/// How many glyph pixels one big cell gathers across and down: the longer side of the screen
/// cell gathers the rounded ratio of the sides, the other side one pixel.
fn groups(geometry: CellGeometry) -> (u32, u32) {
    let (w, h) = (geometry.cell_w.max(1), geometry.cell_h.max(1));
    // floor(long / short + 0.5), in integers.
    let ratio = |long: u32, short: u32| ((2 * long + short) / (2 * short)).max(1);
    if h >= w {
        (1, ratio(h, w))
    } else {
        (ratio(w, h), 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CellShape;

    /// A font of `w` by `h` glyphs, each given as rows of `#` (lit) and `.` (unlit).
    fn font(w: u32, h: u32, glyphs: &[(char, &str)]) -> Font {
        let mut font = Font::new(w, h).unwrap();
        for (ch, art) in glyphs {
            let bits = art
                .chars()
                .filter(|c| *c != '\n')
                .map(|c| c == '#')
                .collect();
            font.push(Some(*ch), bits).unwrap();
        }
        font
    }

    fn native(font: &Font) -> CellGeometry {
        CellGeometry::of(font, CellShape::Native)
    }

    const A: &str = ".#.\
                     #.#\
                     ###";
    const B: &str = "##.\
                     ...\
                     .##";

    #[test]
    fn square_glyph_gives_one_cell_per_pixel() {
        let font = font(3, 3, &[('a', A)]);
        assert_eq!(
            big_pixels(&font, native(&font), "a", '#'),
            [" # ", "# #", "###"]
        );
    }

    #[test]
    fn tall_cells_merge_two_pixel_rows_into_one() {
        // 3 x 6 cells: a pixel row is half as tall as a pixel column is wide on screen.
        let tall = "#..\
                    ...\
                    ...\
                    .#.\
                    ...\
                    ..#";
        let font = font(3, 6, &[('a', tall)]);
        assert_eq!(
            big_pixels(&font, native(&font), "a", '@'),
            ["@  ", " @ ", "  @"]
        );
    }

    #[test]
    fn rounded_ratio_and_partial_last_group() {
        // 4 x 10 cells: ratio 2.5 rounds to 3, so rows 0-2, 3-5, 6-8 and the lone row 9.
        let mut art = String::from("....").repeat(9);
        art.push_str("#...");
        let font = font(4, 10, &[('a', &art)]);
        assert_eq!(
            big_pixels(&font, native(&font), "a", '#'),
            ["    ", "    ", "    ", "#   "]
        );
    }

    #[test]
    fn wide_cells_merge_pixel_columns() {
        let wide = "#.....\
                    ..##..\
                    .....#";
        let font = font(6, 3, &[('a', wide)]);
        assert_eq!(
            big_pixels(&font, native(&font), "a", '#'),
            ["#  ", " # ", "  #"]
        );
    }

    #[test]
    fn square_pitch_keeps_one_cell_per_pixel() {
        let tall = "#..\
                    ...\
                    ...\
                    .#.\
                    ...\
                    ..#";
        let font = font(3, 6, &[('a', tall)]);
        let square = CellGeometry::of(&font, CellShape::Square);
        assert_eq!(
            big_pixels(&font, square, "a", '#'),
            ["#  ", "   ", "   ", " # ", "   ", "  #"]
        );
    }

    #[test]
    fn letters_touch() {
        let font = font(3, 3, &[('a', A), ('b', B)]);
        assert_eq!(
            big_pixels(&font, native(&font), "ab", '#'),
            [" # ## ", "# #   ", "### ##"]
        );
    }

    #[test]
    fn missing_characters_are_skipped() {
        let font = font(3, 3, &[('a', A)]);
        assert_eq!(
            big_pixels(&font, native(&font), "zaz", '#'),
            big_pixels(&font, native(&font), "a", '#')
        );
    }

    #[test]
    fn text_lines_stack() {
        let font = font(3, 3, &[('a', A), ('b', B)]);
        assert_eq!(
            big_pixels(&font, native(&font), "ab\nb", '#'),
            [" # ## ", "# #   ", "### ##", "## ", "   ", " ##"]
        );
    }

    #[test]
    fn empty_text_gives_nothing() {
        let font = font(3, 3, &[('a', A)]);
        assert!(big_pixels(&font, native(&font), "", '#').is_empty());
    }
}
