//! Reading and writing Asciitect files, and exporting images.

mod builtin;
mod export;
mod fontblock;
mod fontfile;
mod import_font;
mod project;
mod text;

pub use builtin::{DEFAULT_FONT_CREDIT, builtin_fonts, default_font};
pub use export::{ExportError, encode_png, export_png};
pub use fontfile::{read_font_file, write_font_file};
pub use import_font::{
    ImportError, ImportOptions, MAX_IMPORT_BYTES, MAX_IMPORT_GLYPHS, MAX_PIXEL_HEIGHT, import_ttf,
};
pub use project::{read_project, write_project};
pub use text::FormatError;

#[cfg(not(target_arch = "wasm32"))]
mod save;

#[cfg(not(target_arch = "wasm32"))]
pub use save::{Recovery, save_atomic};
