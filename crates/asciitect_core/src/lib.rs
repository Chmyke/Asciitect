//! Document model and editing operations. No I/O, no UI.

mod anchor;
mod big_pixels;
mod boxes;
mod brush_tip;
mod cell_shape;
mod cells;
mod closest;
mod color;
pub mod density;
mod dirty;
mod document;
pub mod effects;
mod font;
mod glyph_category;
pub mod gradient;
mod grid;
mod history;
mod mask;
mod mirror;
mod motion;
pub mod nearest;
pub mod noise;
pub mod oklab;
mod op;
mod plain_text;
mod reference;
mod region;
mod session;
mod shape;
mod text_art;
pub mod transform;
mod turn;

pub use anchor::{Align, Anchor};
pub use big_pixels::big_pixels;
pub use boxes::{BoxStyle, missing_chars, style_chars};
pub use brush_tip::{BrushTip, MAX_SIZE, MIN_SIZE, TipShape, footprint};
pub use cell_shape::{CellGeometry, CellShape};
pub use cells::{DESKTOP_MAX_CELLS, MAX_CELLS, WEB_MAX_CELLS, cell_count, check_cells};
pub use color::{ColorId, DEFAULT_PALETTE_CREDIT, Palette, Rgb};
pub use density::{Ramp, RampStep};
pub use document::{
    Composition, DocError, Document, DocumentParts, Frame, FrameCel, Group, Layer, LayerRuns,
    MAX_DEPTH, Motions, NewLayer, Placed, Pose, Posing, Run, Span, Stratum, Tag, TimelineEdit,
    layer_name,
};
pub use effects::{LiveEffect, MAX_EFFECTS};
pub use font::{Font, FontError, Glyph, GlyphId, MAX_CELL_SIZE, MAX_GLYPHS};
pub use glyph_category::{GlyphCategory, categories, category};
pub use gradient::GradientShape;
pub use grid::{Cell, CellRect, Grid, Ink, MAX_CANVAS};
pub use history::History;
pub use mask::{Channel, Look, Mask};
pub use mirror::{Mirror, Reflection, mirrored_writes};
pub use motion::{
    Bezier, CELLS, CellPoint, Channels, Ease, Key, Motion, OPACITY, Property, ROTATION, SCALE,
    Track, Value,
};
pub use op::{Applied, CellChange, Dirty, Op, OpError, apply, apply_owned};
pub use plain_text::{NO_CHARACTER, cell_char};
pub use reference::{
    Corner, MAX_REFERENCE_OFFSET, MAX_REFERENCE_WIDTH, Picture, Placement, Reference, fitted_rect,
};
pub use region::{Edge, Outline, Region};
pub use session::{
    Brush, Button, Combine, FillMode, GradientSettings, LayerHandle, PasteNotice, RectShape,
    Refused, SelectShape, SelectionPreview, Session, ShapeWrite, StateId, TextCursor, TextShape,
    Tool, ToolSettings, TrackId, TransformFrame, ViewId, Well,
};
pub use shape::{
    ellipse_cells, filled_ellipse_cells, filled_rect_cells, flood_cells, flood_cells_within,
    line_cells, matching_cells, rect_cells, square_corner, thick_ellipse_cells, thick_rect_cells,
};
pub use text_art::{TextArt, read_text_art};
pub use turn::{Turn, turned_char};
