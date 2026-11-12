//! The Asciitect editor window. Every editing rule lives in `asciitect_core`:
//! this crate turns gestures into session calls and shows the result.

pub mod action_menu;
pub mod animation;
mod app;
mod bars;
pub mod big_text;
pub mod browser;
pub mod canvas;
mod canvas_overlay;
pub mod colors;
pub mod dialogs;
#[cfg(not(target_arch = "wasm32"))]
pub mod disk_stamp;
pub mod editor;
pub mod effect_fields;
pub mod effects_panel;
pub mod exchange;
#[cfg(not(target_arch = "wasm32"))]
pub mod failure;
#[cfg(not(target_arch = "wasm32"))]
pub mod files;
pub mod filters;
pub mod fonts;
pub mod frame;
pub mod glyph_bubble;
pub mod glyph_editor;
pub mod glyph_window;
pub mod glyphs;
pub mod help_menu;
pub mod icon;
pub mod icons;
pub mod key_cursor;
pub mod language;
pub mod layer_panel;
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
pub mod screen_pick;
pub mod selection_bar;
pub mod selection_menu;
pub mod shortcut_editor;
pub mod shortcut_sheet;
pub mod shortcuts;
pub mod size_bar;
#[cfg(not(target_arch = "wasm32"))]
pub mod startup;
pub mod stepper;
#[cfg(test)]
mod test_fonts;
pub mod theme;
pub mod tool_options;
pub mod tools;
pub mod transform_handles;
pub mod view;
#[cfg(target_arch = "wasm32")]
pub mod web_browser;
#[cfg(target_arch = "wasm32")]
pub mod web_keys;
mod widgets;
pub mod work;
pub mod workshop;

pub use app::App;
