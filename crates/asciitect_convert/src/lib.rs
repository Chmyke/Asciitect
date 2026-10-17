//! ROLE: Turns decoded pictures into cells (a glyph, an ink colour, a background colour) on the
//! font and at the cell size of a drawing. Pure: no file, no thread, no clock, no UI.
//! INVARIANTS: The same inputs give the same output on x86_64 and on wasm32. Every float
//! computation is made of `+`, `-`, `*`, `/` and `sqrt` only, which IEEE 754 defines exactly;
//! powers and cube roots are written by hand in `math`. No hash table anywhere, so no iteration
//! order depends on a random seed.

mod adjust;
mod colours;
mod dither;
mod glyphs;
mod math;
mod methods;
mod output;
mod preselect;
mod rank;
mod sample;
mod seed;
mod select;
mod settings;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use preselect::{Effort, FULL_GLYPHS, PREVIEW_GLYPHS};
pub use sample::{Area, Source};
pub use settings::{ColourSource, Locks, Method, Settings};
