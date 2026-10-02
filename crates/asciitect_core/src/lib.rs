//! Document model and editing operations. No I/O, no UI.

mod color;
mod font;

pub use color::{ColorId, Palette, Rgb};
pub use font::{Font, FontError, Glyph, GlyphId, MAX_CELL_SIZE};
