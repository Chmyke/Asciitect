//! Document model and editing operations. No I/O, no UI.

mod anchor;
mod color;
mod document;
mod font;
mod grid;
mod history;
mod op;
mod session;
mod shape;

pub use anchor::{Align, Anchor};
pub use color::{ColorId, DEFAULT_PALETTE_CREDIT, Palette, Rgb};
pub use document::{DocError, Document, DocumentParts, Frame, Layer, Tag};
pub use font::{Font, FontError, Glyph, GlyphId, MAX_CELL_SIZE};
pub use grid::{Cell, CellRect, Grid, Ink, MAX_CANVAS};
pub use history::History;
pub use op::{Applied, CellChange, Dirty, Op, OpError, apply};
pub use session::{Brush, Outline, Session, TextCursor, Tool, Well};
pub use shape::{flood_cells, line_cells, rect_cells};
