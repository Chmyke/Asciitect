use std::fmt;

/// Largest glyph cell, in pixels per side.
pub const MAX_CELL_SIZE: u32 = 64;

/// Stable identifier of a glyph inside a font. Cells refer to glyphs by id,
/// so reordering the sheet never changes a drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GlyphId(pub u32);

/// A one-bit mask tinted by the cell's foreground color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glyph {
    id: GlyphId,
    ch: Option<char>,
    bits: Vec<bool>,
}

impl Glyph {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontError {
    BadCellSize,
    BadBitmapSize,
    DuplicateId(GlyphId),
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadCellSize => {
                write!(f, "cell size must be 1 to {MAX_CELL_SIZE} pixels per side")
            }
            Self::BadBitmapSize => write!(f, "glyph bitmap does not match the cell size"),
            Self::DuplicateId(id) => write!(f, "glyph {} is defined twice", id.0),
        }
    }
}

impl std::error::Error for FontError {}

/// A sheet of glyphs sharing one cell size. Sheet order is display order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    cell_w: u32,
    cell_h: u32,
    glyphs: Vec<Glyph>,
}

impl Font {
    pub fn new(cell_w: u32, cell_h: u32) -> Result<Self, FontError> {
        let valid = 1..=MAX_CELL_SIZE;
        if !valid.contains(&cell_w) || !valid.contains(&cell_h) {
            return Err(FontError::BadCellSize);
        }
        Ok(Self {
            cell_w,
            cell_h,
            glyphs: Vec::new(),
        })
    }

    pub fn cell_w(&self) -> u32 {
        self.cell_w
    }

    pub fn cell_h(&self) -> u32 {
        self.cell_h
    }

    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    pub fn get(&self, id: GlyphId) -> Option<&Glyph> {
        self.glyphs.iter().find(|g| g.id == id)
    }

    pub fn contains(&self, id: GlyphId) -> bool {
        self.get(id).is_some()
    }

    /// The first glyph standing for `ch`.
    pub fn by_char(&self, ch: char) -> Option<GlyphId> {
        self.glyphs.iter().find(|g| g.ch == Some(ch)).map(|g| g.id)
    }

    /// Adds a glyph with a caller-chosen id (used when reading files).
    pub fn insert(
        &mut self,
        id: GlyphId,
        ch: Option<char>,
        bits: Vec<bool>,
    ) -> Result<(), FontError> {
        if bits.len() != (self.cell_w * self.cell_h) as usize {
            return Err(FontError::BadBitmapSize);
        }
        if self.contains(id) {
            return Err(FontError::DuplicateId(id));
        }
        self.glyphs.push(Glyph { id, ch, bits });
        Ok(())
    }

    /// Adds a glyph with the next free id.
    pub fn push(&mut self, ch: Option<char>, bits: Vec<bool>) -> Result<GlyphId, FontError> {
        let next = self
            .glyphs
            .iter()
            .map(|g| g.id.0.saturating_add(1))
            .max()
            .unwrap_or(0);
        self.insert(GlyphId(next), ch, bits)?;
        Ok(GlyphId(next))
    }

    /// Whether a glyph pixel is lit. Unknown glyphs and out-of-cell pixels are unlit.
    pub fn pixel(&self, id: GlyphId, x: u32, y: u32) -> bool {
        if x >= self.cell_w || y >= self.cell_h {
            return false;
        }
        self.get(id)
            .is_some_and(|g| g.bits[(y * self.cell_w + x) as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
