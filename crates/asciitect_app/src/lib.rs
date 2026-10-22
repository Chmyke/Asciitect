//! The Asciitect editor window. Every editing rule lives in `asciitect_core`:
//! this crate turns gestures into session calls and shows the result.

pub mod animation;
mod app;
mod bars;
pub mod browser;
pub mod canvas;
mod canvas_overlay;
pub mod colors;
pub mod dialogs;
#[cfg(not(target_arch = "wasm32"))]
pub mod disk_stamp;
pub mod editor;
pub mod exchange;
#[cfg(not(target_arch = "wasm32"))]
pub mod failure;
#[cfg(not(target_arch = "wasm32"))]
pub mod files;
pub mod fonts;
pub mod frame;
pub mod glyph_editor;
pub mod glyphs;
pub mod icon;
pub mod icons;
pub mod layout;
pub mod mirror_axis;
pub mod picker;
pub mod preferences;
#[cfg(not(target_arch = "wasm32"))]
pub mod recovery;
pub mod reference;
pub mod reference_panel;
mod refusals;
pub mod resize;
pub mod shortcuts;
#[cfg(not(target_arch = "wasm32"))]
pub mod startup;
#[cfg(test)]
mod test_fonts;
pub mod theme;
pub mod tool_options;
mod tools;
pub mod view;
#[cfg(target_arch = "wasm32")]
pub mod web_browser;
#[cfg(target_arch = "wasm32")]
pub mod web_keys;
mod widgets;
pub mod work;
pub mod workshop;

pub use app::App;
pub use bars::{
    ERASES_NOTHING, FILL_EVERYWHERE_IN_EVERY_FRAME, FILL_EVERYWHERE_IN_FRAME, NAME_WIDTH,
    WRITES_BACKGROUND_ONLY, WRITES_COLOR_AND_BACKGROUND, WRITES_COLOR_ONLY,
    WRITES_GLYPH_AND_BACKGROUND, WRITES_GLYPH_AND_COLOR, WRITES_GLYPH_ONLY,
};
pub use tools::RIGHT_BADGE;
