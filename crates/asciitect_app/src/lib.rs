//! The Asciitect editor window. Every editing rule lives in `asciitect_core`:
//! this crate turns gestures into session calls and shows the result.

mod app;
mod bars;
pub mod canvas;
pub mod colors;
pub mod dialogs;
pub mod editor;
pub mod frame;
pub mod glyphs;
pub mod icons;
pub mod shortcuts;
pub mod theme;
mod tools;
pub mod view;

pub use app::App;
