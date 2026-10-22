//! Cells read as plain characters, for the clipboard and the text export.

use crate::{Cell, Font};

/// Written in place of a glyph that has no usable character.
pub const NO_CHARACTER: char = '?';

/// The character a cell reads as: a space without ink, otherwise its glyph's character.
/// `None` when the glyph has no character, or one that would not take exactly one place in a
/// line of text (see `stands_alone`).
pub fn cell_char(font: &Font, cell: Cell) -> Option<char> {
    let Some(ink) = cell.ink else {
        return Some(' ');
    };
    font.get(ink.glyph)?.ch().filter(|&ch| stands_alone(ch))
}

/// Whether `ch` stands alone on its line: written by itself, it shows as one character. Not so
/// for a control character, a line or paragraph separator, a character that is invisible or
/// only steers the text around it (soft hyphen, zero-width spaces and joiners, direction
/// marks, the byte order mark, fillers, variation selectors, tags), nor for a mark that
/// combines with the character before it: the combining accent blocks, and the marks of
/// Hebrew, Arabic, Thai and kana. Without a table of Unicode categories (a dependency), the
/// vowel signs of the Indic scripts are not recognised. A wide character (`中`) stands alone,
/// though many editors give it two columns.
pub(crate) fn stands_alone(ch: char) -> bool {
    let invisible = matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    );
    let combining = matches!(
        ch,
        '\u{0300}'..='\u{036F}'
            | '\u{0591}'..='\u{05BD}'
            | '\u{05BF}'
            | '\u{05C1}'..='\u{05C2}'
            | '\u{05C4}'..='\u{05C5}'
            | '\u{05C7}'
            | '\u{0610}'..='\u{061A}'
            | '\u{064B}'..='\u{065F}'
            | '\u{0670}'
            | '\u{06D6}'..='\u{06DC}'
            | '\u{06DF}'..='\u{06E4}'
            | '\u{06E7}'..='\u{06E8}'
            | '\u{06EA}'..='\u{06ED}'
            | '\u{0E31}'
            | '\u{0E34}'..='\u{0E3A}'
            | '\u{0E47}'..='\u{0E4E}'
            | '\u{1AB0}'..='\u{1AFF}'
            | '\u{1DC0}'..='\u{1DFF}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{3099}'..='\u{309A}'
            | '\u{FE20}'..='\u{FE2F}'
    );
    !ch.is_control() && !invisible && !combining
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
    fn an_invisible_or_combining_character_counts_as_no_character() {
        let mut font = Font::new(1, 1).unwrap();
        for ch in [
            '\u{00AD}',
            '\u{200B}',
            '\u{200D}',
            '\u{200E}',
            '\u{2028}',
            '\u{2029}',
            '\u{202E}',
            '\u{2060}',
            '\u{2066}',
            '\u{FE0F}',
            '\u{FEFF}',
            '\u{0301}',
            '\u{05B8}',
            '\u{064E}',
            '\u{0E31}',
            '\u{3099}',
            '\u{3164}',
            '\u{1D173}',
            '\u{20DD}',
            '\u{E0041}',
        ] {
            let glyph = font.push(Some(ch), vec![true]).unwrap();
            assert_eq!(cell_char(&font, inked(glyph)), None, "{:04X}", ch as u32);
        }
        for ch in [
            'é', '\u{00A0}', '\u{2030}', '█', '中', '\u{FFFD}',
            '\u{2014}', // dash-ok: input data
        ] {
            let glyph = font.push(Some(ch), vec![true]).unwrap();
            assert_eq!(
                cell_char(&font, inked(glyph)),
                Some(ch),
                "{:04X}",
                ch as u32
            );
        }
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
