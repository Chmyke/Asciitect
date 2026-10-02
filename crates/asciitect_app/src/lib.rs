//! The Asciitect editor window. Every editing rule lives in `asciitect_core`:
//! this crate turns gestures into session calls and shows the result.

mod app;
pub mod canvas;
pub mod editor;
pub mod frame;
pub mod theme;
pub mod view;

pub use app::App;
