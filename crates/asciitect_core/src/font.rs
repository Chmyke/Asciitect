use std::{collections::BTreeMap, fmt, sync::Arc};

use asciitect_text::ErrorText;

/// Largest glyph cell, in pixels per side.
pub const MAX_CELL_SIZE: u32 = 64;

/// Most glyphs a font holds: a damaged file cannot make it fill the memory.
pub const MAX_GLYPHS: usize = 65_536;

/// Stable identifier of a glyph inside a font. Cells refer to glyphs by id,
/// so reordering the sheet never changes a drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GlyphId(pub u32);

/// A one-bit mask tinted by the cell's foreground color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glyph {
    id: GlyphId,
    ch: Option<char>,
    bits: Arc<Vec<bool>>,
}

impl Glyph {
    /// The glyph's stable id.
    pub fn id(&self) -> GlyphId {
        self.id
    }

    /// The character this glyph stands for, when it has one.
    pub fn ch(&self) -> Option<char> {
        self.ch
    }

    /// Row-major pixels, `cell_w * cell_h` long.
    pub fn bits(&self) -> &[bool] {
        &self.bits
    }
}

/// Why a font or a glyph was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontError {
    /// A side of the cell is 0 or larger than `MAX_CELL_SIZE`.
    BadCellSize,
    /// A bitmap's length is not `cell_w * cell_h`.
    BadBitmapSize,
    /// The font already has a glyph with this id.
    DuplicateId(GlyphId),
    /// The font has no glyph with this id.
    UnknownGlyph(GlyphId),
    /// Every `u32` glyph id is taken.
    IdExhausted,
    /// The font already holds `MAX_GLYPHS` glyphs.
    TooManyGlyphs,
    /// A new glyph cannot stand for a control, invisible or combining character.
    UnusableCharacter(char),
    /// Another glyph of the font already stands for this character.
    CharacterTaken(char),
}

impl FontError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::BadCellSize => ErrorText::BadCellSize { max: MAX_CELL_SIZE },
            Self::BadBitmapSize => ErrorText::BadBitmapSize,
            Self::DuplicateId(id) => ErrorText::DuplicateId { id: id.0 },
            Self::UnknownGlyph(id) => ErrorText::UnknownGlyph { id: id.0 },
            Self::IdExhausted => ErrorText::IdExhausted,
            Self::TooManyGlyphs => ErrorText::TooManyGlyphs { max: MAX_GLYPHS },
            Self::UnusableCharacter(_) => ErrorText::UnusableCharacter,
            Self::CharacterTaken(ch) => ErrorText::CharacterTaken { ch: *ch },
        }
    }
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for FontError {}

/// A sheet of glyphs sharing one cell size. Sheet order is display order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    data: Arc<FontData>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FontData {
    cell_w: u32,
    cell_h: u32,
    glyphs: Vec<Glyph>,
    indices: BTreeMap<GlyphId, usize>,
    characters: BTreeMap<char, GlyphId>,
}

impl Font {
    /// An empty font whose cells measure `cell_w` by `cell_h` pixels, each from 1 to
    /// `MAX_CELL_SIZE`.
    pub fn new(cell_w: u32, cell_h: u32) -> Result<Self, FontError> {
        let valid = 1..=MAX_CELL_SIZE;
        if !valid.contains(&cell_w) || !valid.contains(&cell_h) {
            return Err(FontError::BadCellSize);
        }
        Ok(Self {
            data: Arc::new(FontData {
                cell_w,
                cell_h,
                glyphs: Vec::new(),
                indices: BTreeMap::new(),
                characters: BTreeMap::new(),
            }),
        })
    }

    /// Glyph width, in pixels.
    pub fn cell_w(&self) -> u32 {
        self.data.cell_w
    }

    /// Glyph height, in pixels.
    pub fn cell_h(&self) -> u32 {
        self.data.cell_h
    }

    /// All glyphs, in sheet order.
    pub fn glyphs(&self) -> &[Glyph] {
        &self.data.glyphs
    }

    /// Whether both fonts share the same immutable snapshot. Caches can check this in
    /// constant time; editing a shared font detaches it before changing its content.
    pub fn same_data(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
    }

    /// Position in sheet order, independent of the numeric glyph id.
    pub fn glyph_index(&self, id: GlyphId) -> Option<usize> {
        self.data.indices.get(&id).copied()
    }

    /// The glyph with this id, if the font has it.
    pub fn get(&self, id: GlyphId) -> Option<&Glyph> {
        self.glyph_index(id).map(|index| &self.data.glyphs[index])
    }

    /// Whether the font has a glyph with this id.
    pub fn contains(&self, id: GlyphId) -> bool {
        self.get(id).is_some()
    }

    /// The first glyph standing for `ch`.
    pub fn by_char(&self, ch: char) -> Option<GlyphId> {
        self.data.characters.get(&ch).copied()
    }

    /// Adds a glyph with a caller-chosen id (used when reading files).
    pub fn insert(
        &mut self,
        id: GlyphId,
        ch: Option<char>,
        bits: Vec<bool>,
    ) -> Result<(), FontError> {
        if bits.len() != (self.cell_w() * self.cell_h()) as usize {
            return Err(FontError::BadBitmapSize);
        }
        if self.contains(id) {
            return Err(FontError::DuplicateId(id));
        }
        if self.data.glyphs.len() >= MAX_GLYPHS {
            return Err(FontError::TooManyGlyphs);
        }
        let data = Arc::make_mut(&mut self.data);
        data.indices.insert(id, data.glyphs.len());
        if let Some(ch) = ch {
            data.characters.entry(ch).or_insert(id);
        }
        data.glyphs.push(Glyph {
            id,
            ch,
            bits: Arc::new(bits),
        });
        Ok(())
    }

    /// Adds a glyph with the next free id.
    pub fn push(&mut self, ch: Option<char>, bits: Vec<bool>) -> Result<GlyphId, FontError> {
        let next = self
            .data
            .indices
            .last_key_value()
            .map(|(id, _)| id.0.checked_add(1))
            .unwrap_or(Some(0));
        let next = match next {
            Some(next) => next,
            None => {
                let mut candidate = 0;
                for id in self.data.indices.keys() {
                    if id.0 != candidate {
                        break;
                    }
                    candidate = candidate.checked_add(1).ok_or(FontError::IdExhausted)?;
                }
                candidate
            }
        };
        self.insert(GlyphId(next), ch, bits)?;
        Ok(GlyphId(next))
    }

    /// Detaches the edited mask only; all other glyph bitmaps remain shared.
    pub(crate) fn bits_mut(&mut self, id: GlyphId) -> Option<&mut Vec<bool>> {
        let index = self.glyph_index(id)?;
        let data = Arc::make_mut(&mut self.data);
        Some(Arc::make_mut(&mut data.glyphs[index].bits))
    }

    /// Estimated snapshot payload; shared allocations may be counted more than once.
    pub(crate) fn retained_bytes(&self) -> usize {
        self.data.glyphs.capacity() * std::mem::size_of::<Glyph>()
            + self
                .data
                .glyphs
                .iter()
                .map(|glyph| glyph.bits.capacity())
                .sum::<usize>()
            + self.data.indices.len() * std::mem::size_of::<(GlyphId, usize)>()
            + self.data.characters.len() * std::mem::size_of::<(char, GlyphId)>()
    }

    /// Whether a glyph pixel is lit. Unknown glyphs and out-of-cell pixels are unlit.
    pub fn pixel(&self, id: GlyphId, x: u32, y: u32) -> bool {
        if x >= self.cell_w() || y >= self.cell_h() {
            return false;
        }
        self.get(id)
            .is_some_and(|g| g.bits[(y * self.cell_w() + x) as usize])
    }

    /// The pixels of glyph `id` in a cell of `cell_w` by `cell_h`, each taken from the nearest
    /// pixel of this font's cell: its own pixels when the size is the same.
    pub(crate) fn resampled_bits(&self, id: GlyphId, cell_w: u32, cell_h: u32) -> Vec<bool> {
        if (cell_w, cell_h) == (self.cell_w(), self.cell_h())
            && let Some(glyph) = self.get(id)
        {
            return glyph.bits().to_vec();
        }
        let mut bits = Vec::with_capacity((cell_w * cell_h) as usize);
        for y in 0..cell_h {
            for x in 0..cell_w {
                bits.push(self.pixel(id, x * self.cell_w() / cell_w, y * self.cell_h() / cell_h));
            }
        }
        bits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_holds_at_most_max_glyphs() {
        let mut font = Font::new(1, 1).unwrap();
        for _ in 0..MAX_GLYPHS {
            font.push(None, vec![false]).unwrap();
        }
        assert_eq!(font.push(None, vec![false]), Err(FontError::TooManyGlyphs));
        assert_eq!(
            font.insert(GlyphId(u32::MAX), Some('A'), vec![true]),
            Err(FontError::TooManyGlyphs)
        );
        assert_eq!(font.glyphs().len(), MAX_GLYPHS);
        assert_eq!(
            FontError::TooManyGlyphs.to_string(),
            "a font holds at most 65536 glyphs"
        );
    }

    #[test]
    fn pushing_past_the_largest_id_uses_an_unused_id() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(u32::MAX), None, vec![true]).unwrap();
        assert_eq!(font.push(None, vec![false]), Ok(GlyphId(0)));
    }

    #[test]
    fn cloned_fonts_share_bitmaps_until_a_valid_edit() {
        let mut font = Font::new(2, 1).unwrap();
        font.insert(GlyphId(80), Some('x'), vec![true, false])
            .unwrap();
        let snapshot = font.clone();
        assert!(std::ptr::eq(
            font.glyphs().as_ptr(),
            snapshot.glyphs().as_ptr()
        ));
        assert_eq!(
            font.insert(GlyphId(80), None, vec![false, true]),
            Err(FontError::DuplicateId(GlyphId(80)))
        );
        assert_eq!(
            font.insert(GlyphId(3), None, vec![true]),
            Err(FontError::BadBitmapSize)
        );
        assert!(
            std::ptr::eq(font.glyphs().as_ptr(), snapshot.glyphs().as_ptr()),
            "rejected edits leave the cached snapshot current"
        );
        font.insert(GlyphId(3), Some('y'), vec![false, true])
            .unwrap();
        assert!(snapshot.get(GlyphId(3)).is_none());
        assert_eq!(snapshot.get(GlyphId(80)).unwrap().bits(), &[true, false]);
        assert_eq!(font.get(GlyphId(3)).unwrap().bits(), &[false, true]);
    }

    #[test]
    fn arbitrary_ids_keep_sheet_order_and_the_first_character_match() {
        let mut font = Font::new(1, 1).unwrap();
        for (id, ch, bit) in [(91, 'x', true), (4, 'y', false), (70, 'x', false)] {
            font.insert(GlyphId(id), Some(ch), vec![bit]).unwrap();
        }
        assert_eq!(
            font.glyphs().iter().map(Glyph::id).collect::<Vec<_>>(),
            vec![GlyphId(91), GlyphId(4), GlyphId(70)]
        );
        assert_eq!(font.by_char('x'), Some(GlyphId(91)));
        assert!(font.pixel(GlyphId(91), 0, 0));
        assert!(!font.pixel(GlyphId(4), 0, 0));
        assert_eq!(font.push(None, vec![true]), Ok(GlyphId(92)));
        let mut equivalent = Font::new(1, 1).unwrap();
        for glyph in font.glyphs() {
            equivalent
                .insert(glyph.id(), glyph.ch(), glyph.bits().to_vec())
                .unwrap();
        }
        assert_eq!(
            font, equivalent,
            "equality follows content, not snapshot identity"
        );
    }

    #[test]
    fn pushing_past_the_largest_id_skips_the_ids_already_taken_from_zero() {
        let mut font = Font::new(1, 1).unwrap();
        for id in [0, 1, 2, u32::MAX] {
            font.insert(GlyphId(id), None, vec![true]).unwrap();
        }
        assert_eq!(font.push(None, vec![false]), Ok(GlyphId(3)));
    }

    #[test]
    fn font_errors_explain_themselves() {
        let cases = [
            (
                FontError::BadCellSize,
                "cell size must be 1 to 64 pixels per side",
            ),
            (
                FontError::BadBitmapSize,
                "glyph bitmap does not match the cell size",
            ),
            (
                FontError::DuplicateId(GlyphId(4)),
                "glyph 4 is defined twice",
            ),
            (FontError::UnknownGlyph(GlyphId(9)), "unknown glyph 9"),
            (FontError::IdExhausted, "no unused glyph identifier remains"),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn new_rejects_bad_cell_sizes() {
        assert_eq!(Font::new(0, 8).unwrap_err(), FontError::BadCellSize);
        assert_eq!(
            Font::new(8, MAX_CELL_SIZE + 1).unwrap_err(),
            FontError::BadCellSize
        );
        assert!(Font::new(1, MAX_CELL_SIZE).is_ok());
    }

    #[test]
    fn insert_checks_bitmap_size_and_duplicates() {
        let mut font = Font::new(2, 2).unwrap();
        assert_eq!(
            font.insert(GlyphId(1), None, vec![true; 3]),
            Err(FontError::BadBitmapSize)
        );
        assert_eq!(font.insert(GlyphId(1), None, vec![true; 4]), Ok(()));
        assert_eq!(
            font.insert(GlyphId(1), None, vec![false; 4]),
            Err(FontError::DuplicateId(GlyphId(1)))
        );
        assert_eq!(font.glyphs().len(), 1);
    }

    #[test]
    fn push_assigns_the_next_free_id() {
        let mut font = Font::new(1, 1).unwrap();
        assert_eq!(font.push(None, vec![true]), Ok(GlyphId(0)));
        font.insert(GlyphId(40), Some('('), vec![true]).unwrap();
        assert_eq!(font.push(Some('x'), vec![false]), Ok(GlyphId(41)));
    }

    #[test]
    fn lookups() {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true, false, false, true])
            .unwrap();
        assert_eq!(font.by_char('#'), Some(GlyphId(35)));
        assert_eq!(font.by_char('?'), None);
        assert!(font.contains(GlyphId(35)));
        assert_eq!(font.get(GlyphId(35)).unwrap().ch(), Some('#'));
        assert!(font.pixel(GlyphId(35), 0, 0));
        assert!(!font.pixel(GlyphId(35), 1, 0));
        assert!(font.pixel(GlyphId(35), 1, 1));
        assert!(!font.pixel(GlyphId(35), 2, 0), "out of the cell");
        assert!(!font.pixel(GlyphId(99), 0, 0), "unknown glyph");
    }
}
