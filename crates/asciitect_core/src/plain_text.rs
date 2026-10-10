//! Cells read as plain characters, for the clipboard and the text export.

use crate::{Cell, Font};

/// Written in place of a glyph that has no usable character.
pub const NO_CHARACTER: char = '?';

/// The character a cell reads as: a space without ink, otherwise its glyph's character.
/// `None` when the glyph has no character, or one that would break a line of text.
pub fn cell_char(font: &Font, cell: Cell) -> Option<char> {
    let Some(ink) = cell.ink else {
        return Some(' ');
    };
    font.get(ink.glyph)?.ch().filter(|ch| !ch.is_control())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorId, GlyphId, Ink};

    fn inked(glyph: GlyphId) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(0),
            }),
            bg: None,
        }
    }

    #[test]
    fn a_cell_reads_as_a_space_its_character_or_nothing() {
        let mut font = Font::new(1, 1).unwrap();
        let a = font.push(Some('A'), vec![true]).unwrap();
        let invented = font.push(None, vec![true]).unwrap();
        assert_eq!(cell_char(&font, Cell::EMPTY), Some(' '));
        assert_eq!(cell_char(&font, inked(a)), Some('A'));
        assert_eq!(cell_char(&font, inked(invented)), None);
        assert_eq!(
            cell_char(&font, inked(GlyphId(99))),
            None,
            "not in the font"
        );
    }

    #[test]
    fn a_background_alone_reads_as_a_space() {
        let font = Font::new(1, 1).unwrap();
        let cell = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        assert_eq!(cell_char(&font, cell), Some(' '));
    }

    #[test]
    fn a_control_character_counts_as_no_character() {
        let mut font = Font::new(1, 1).unwrap();
        let newline = font.push(Some('\n'), vec![true]).unwrap();
        let tab = font.push(Some('\t'), vec![true]).unwrap();
        assert_eq!(cell_char(&font, inked(newline)), None);
        assert_eq!(cell_char(&font, inked(tab)), None);
    }
}
