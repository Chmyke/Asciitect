//! The glyphs the person chose lately.

use crate::GlyphId;

use super::Session;

/// How many chosen glyphs the session remembers.
const RECENT_GLYPHS: usize = 24;

impl Session {
    /// Puts `glyph` on the brush. A glyph (not `None`) also goes first among the recent ones,
    /// without a duplicate, keeping the last 24. For a choice of the person, not for the
    /// brush a tool picks up from the drawing.
    pub fn use_glyph(&mut self, glyph: Option<GlyphId>) {
        self.brush.glyph = glyph;
        if let Some(id) = glyph {
            self.recent.retain(|&known| known != id);
            self.recent.insert(0, id);
            self.recent.truncate(RECENT_GLYPHS);
        }
    }

    /// The recent glyphs the current font still has, the latest first. Not saved with the
    /// drawing.
    pub fn recent_glyphs(&self) -> Vec<GlyphId> {
        self.recent
            .iter()
            .copied()
            .filter(|&id| self.doc.font.contains(id))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Font};

    fn session(count: u32) -> (Session, Vec<GlyphId>) {
        let mut font = Font::new(1, 1).unwrap();
        let ids = (0..count)
            .map(|n| font.push(char::from_u32(0x100 + n), vec![true]).unwrap())
            .collect();
        (Session::new(Document::new(4, 4, font).unwrap()), ids)
    }

    #[test]
    fn a_used_glyph_goes_first_without_a_duplicate() {
        let (mut s, ids) = session(3);
        s.use_glyph(Some(ids[0]));
        s.use_glyph(Some(ids[1]));
        s.use_glyph(Some(ids[0]));
        assert_eq!(s.recent_glyphs(), [ids[0], ids[1]]);
        assert_eq!(s.brush.glyph, Some(ids[0]));
    }

    #[test]
    fn only_24_glyphs_are_kept() {
        let (mut s, ids) = session(30);
        for &id in &ids {
            s.use_glyph(Some(id));
        }
        let recent = s.recent_glyphs();
        assert_eq!(recent.len(), 24);
        assert_eq!(recent[0], ids[29]);
        assert_eq!(recent[23], ids[6]);
    }

    #[test]
    fn using_no_glyph_leaves_the_recent_ones_alone() {
        let (mut s, ids) = session(2);
        s.use_glyph(Some(ids[0]));
        s.use_glyph(None);
        assert_eq!(s.brush.glyph, None);
        assert_eq!(s.recent_glyphs(), [ids[0]]);
    }

    #[test]
    fn a_glyph_the_font_no_longer_has_is_forgotten() {
        let (mut s, ids) = session(1);
        s.use_glyph(Some(ids[0]));
        let added = s.add_glyph(None).unwrap();
        s.use_glyph(Some(added));
        assert_eq!(s.recent_glyphs(), [added, ids[0]]);
        s.undo();
        assert!(!s.doc().font.contains(added));
        assert_eq!(s.recent_glyphs(), [ids[0]]);
        s.redo();
        assert_eq!(s.recent_glyphs(), [added, ids[0]], "back with the font");
    }

    #[test]
    fn a_font_change_keeps_the_glyph_ids_and_so_the_recent_glyphs() {
        let (mut s, ids) = session(2);
        s.use_glyph(Some(ids[0]));
        s.use_glyph(Some(ids[1]));
        let mut font = Font::new(1, 1).unwrap();
        font.push(Some('\u{101}'), vec![true]).unwrap();
        s.use_font(font).unwrap();
        assert_eq!(s.recent_glyphs(), [ids[1], ids[0]]);
    }
}
