//! ROLE: Turns decoded pictures into cells (a glyph, an ink colour, a background colour) on the
//! font and at the cell size of a drawing. Pure: no file, no thread, no clock, no UI. The
//! `Engine` computes a `Plan` step by step and ranks the candidates of every cell; `select`
//! picks a shade per cell from them, cheaply, under the glyph choices, the variants and the
//! replacement rules; `converted` turns the selections into grids and palette entries. For
//! Apply, the engine selects every frame itself and keeps only the selections
//! (`Engine::start_apply`), so that an animation fits in memory; `layer` lays the result in the
//! frames of a new layer of the drawing, the one way the command line and the workshop share.
//! INVARIANTS: The same inputs give the same output on x86_64 and on wasm32, whatever the pace
//! of the steps. Every float computation is made of `+`, `-`, `*`, `/` and `sqrt` only, which
//! IEEE 754 defines exactly; powers and cube roots are written by hand in `math`. No hash table
//! anywhere, so no iteration order depends on a random seed.

mod adjust;
mod budget;
mod colours;
mod dither;
mod engine;
mod glyphs;
mod layer;
mod math;
mod methods;
mod output;
mod pick;
mod preselect;
mod rank;
mod sample;
mod seed;
mod select;
mod settings;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use colours::Colours;
#[cfg(any(test, feature = "testing"))]
pub use engine::Starts;
pub use engine::{
    ConvertError, Engine, Frames, Input, MAX_ENGINE_BYTES, MAX_PIXELS, Plan, STEP_UNITS, Stepped,
    most_cells,
};
pub use glyphs::{BLOCK_CHARS, GlyphInfo, Shapes, nearest_shapes};
pub use layer::{
    Laid, REFERENCE_NAME, Recipe, applied_layer, convert_to_layer, drawing_input, new_layer,
    previewed_frame, reference_input,
};
pub use output::{Converted, appended_colours, converted};
pub use preselect::{Effort, FULL_GLYPHS, PREVIEW_GLYPHS};
pub use rank::{Candidate, TOP};
pub use sample::{Area, Source};
pub use select::{
    Choices, FAVOURITE_TOLERANCE, GlyphChoices, Ranked, Rule, Selection, Shade, select, with_rule,
};
pub use settings::{ColourSource, Locks, Method, Settings};
