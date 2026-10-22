//! Sorting the glyphs of a font into the categories the character window offers.

use crate::{Font, GlyphId};

/// A group of glyphs the character window shows on one tab. The variants are in tab order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GlyphCategory {
    /// Alphabetic characters.
    Letters,
    /// Numeric characters.
    Digits,
    /// ASCII and Latin-1 punctuation, and general punctuation.
    Punctuation,
    /// Mathematical operators and a few ASCII and Latin-1 signs.
    Math,
    /// Arrows.
    Arrows,
    /// Box drawing.
    Lines,
    /// Block elements.
    Blocks,
    /// Geometric shapes.
    Geometric,
    /// Braille patterns.
    Braille,
    /// Any character no other category takes.
    Other,
    /// Glyphs without a character, made by the person.
    Mine,
}

/// The category of a glyph with character `ch`; `None` is a glyph without a character. Each
/// glyph has exactly one: the first rule that takes it, from the glyphs without a character to
/// the box drawing ranges, the symbols, then numbers, letters and punctuation.
pub fn category(ch: Option<char>) -> GlyphCategory {
    let Some(ch) = ch else {
        return GlyphCategory::Mine;
    };
    match ch {
        '\u{2500}'..='\u{257F}' => GlyphCategory::Lines,
        '\u{2580}'..='\u{259F}' => GlyphCategory::Blocks,
        '\u{25A0}'..='\u{25FF}' => GlyphCategory::Geometric,
        '\u{2800}'..='\u{28FF}' => GlyphCategory::Braille,
        '\u{2190}'..='\u{21FF}' | '\u{27F0}'..='\u{27FF}' | '\u{2900}'..='\u{297F}' => {
            GlyphCategory::Arrows
        }
        '\u{2200}'..='\u{22FF}'
        | '+'
        | '<'
        | '='
        | '>'
        | '^'
        | '|'
        | '~'
        | '×'
        | '÷'
        | '±'
        | '¬' => GlyphCategory::Math,
        _ if ch.is_numeric() => GlyphCategory::Digits,
        _ if ch.is_alphabetic() => GlyphCategory::Letters,
        '\u{00A1}'..='\u{00BF}' | '\u{2000}'..='\u{206F}' => GlyphCategory::Punctuation,
        _ if ch.is_ascii_punctuation() => GlyphCategory::Punctuation,
        _ => GlyphCategory::Other,
    }
}

/// The non-empty categories of `font`, in the order of `GlyphCategory`, each with its glyphs in
/// the order of the font. Every glyph appears in exactly one.
pub fn categories(font: &Font) -> Vec<(GlyphCategory, Vec<GlyphId>)> {
    let mut groups: Vec<(GlyphCategory, Vec<GlyphId>)> = Vec::new();
    for glyph in font.glyphs() {
        let kind = category(glyph.ch());
        match groups.iter_mut().find(|(known, _)| *known == kind) {
            Some((_, ids)) => ids.push(glyph.id()),
            None => groups.push((kind, vec![glyph.id()])),
        }
    }
    groups.sort_by_key(|(kind, _)| *kind);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_range_edge_lands_in_its_category() {
        let cases = [
            ('\u{2500}', GlyphCategory::Lines),
            ('\u{257F}', GlyphCategory::Lines),
            ('\u{2580}', GlyphCategory::Blocks),
            ('\u{259F}', GlyphCategory::Blocks),
            ('\u{25A0}', GlyphCategory::Geometric),
            ('\u{25FF}', GlyphCategory::Geometric),
            ('\u{2800}', GlyphCategory::Braille),
            ('\u{28FF}', GlyphCategory::Braille),
            ('\u{2190}', GlyphCategory::Arrows),
            ('\u{21FF}', GlyphCategory::Arrows),
            ('\u{27F0}', GlyphCategory::Arrows),
            ('\u{27FF}', GlyphCategory::Arrows),
            ('\u{2900}', GlyphCategory::Arrows),
            ('\u{297F}', GlyphCategory::Arrows),
            ('\u{2200}', GlyphCategory::Math),
            ('\u{22FF}', GlyphCategory::Math),
            ('+', GlyphCategory::Math),
            ('×', GlyphCategory::Math),
            ('÷', GlyphCategory::Math),
            ('¬', GlyphCategory::Math),
            ('7', GlyphCategory::Digits),
            ('²', GlyphCategory::Digits),
            ('a', GlyphCategory::Letters),
            ('é', GlyphCategory::Letters),
            ('!', GlyphCategory::Punctuation),
            ('$', GlyphCategory::Punctuation),
            ('¡', GlyphCategory::Punctuation),
            ('\u{2000}', GlyphCategory::Punctuation),
            ('\u{2014}', GlyphCategory::Punctuation), // dash-ok
            ('\u{206F}', GlyphCategory::Punctuation),
            ('\u{2603}', GlyphCategory::Other),
            (' ', GlyphCategory::Other),
        ];
        for (ch, expected) in cases {
            assert_eq!(category(Some(ch)), expected, "{ch:?}");
        }
    }

    #[test]
    fn a_glyph_without_a_character_is_mine() {
        assert_eq!(category(None), GlyphCategory::Mine);
    }

    #[test]
    fn categories_skip_empty_ones_and_hold_each_glyph_once() {
        let mut font = Font::new(1, 1).unwrap();
        let chars = [Some('b'), Some('─'), Some('a'), None, Some('1'), Some('█')];
        let ids: Vec<GlyphId> = chars
            .iter()
            .map(|&ch| font.push(ch, vec![true]).unwrap())
            .collect();
        let groups = categories(&font);
        let kinds: Vec<GlyphCategory> = groups.iter().map(|(kind, _)| *kind).collect();
        assert_eq!(
            kinds,
            [
                GlyphCategory::Letters,
                GlyphCategory::Digits,
                GlyphCategory::Lines,
                GlyphCategory::Blocks,
                GlyphCategory::Mine
            ]
        );
        assert_eq!(groups[0].1, [ids[0], ids[2]], "font order inside a group");
        let mut all: Vec<GlyphId> = groups.iter().flat_map(|(_, ids)| ids.clone()).collect();
        all.sort();
        let mut expected = ids.clone();
        expected.sort();
        assert_eq!(all, expected);
    }
}
