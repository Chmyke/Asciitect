//! Reading and writing Asciitect files, and exporting images.

pub mod base64;
mod builtin;
mod effectblock;
mod export;
mod export_text;
pub mod figlet;
mod fontblock;
mod fontfile;
mod gif_export;
mod image_import;
mod import_font;
mod job;
mod motionblock;
pub mod picture;
mod project;
mod reading;
mod referenceblock;
mod text;

pub use builtin::{BuiltinFont, DEFAULT_FONT_CREDIT, builtin_fonts, default_font, font_credits};
pub use export::{ExportError, PngJob, encode_png, export_png};
pub use export_text::{TextExport, export_text};
pub use fontfile::{read_font_file, write_font_file};
pub use gif_export::{
    GifError, GifExport, GifJob, GifOptions, GifPlayback, export_gif, gif_dimensions,
};
pub use image_import::{
    AnimationFrame, Imported, MAX_ANIMATION_BYTES, MAX_ANIMATION_FRAMES, animation_from_rgba,
    decode_animation, import_picture, import_rgba,
};
pub use import_font::{
    FontImportJob, ImportError, ImportOptions, MAX_IMPORT_BYTES, MAX_IMPORT_GLYPHS,
    MAX_PIXEL_HEIGHT, import_ttf,
};
pub use job::{Job, Progress, Step, advance};
pub use picture::{
    ImageError, MAX_DECODED_PIXELS, MAX_IMAGE_FILE_BYTES, MAX_PICTURE_PIXELS,
    MAX_PICTURE_PNG_BYTES, MAX_PICTURE_SIDE, picture_from_rgba, reduced_rgba,
};
pub use project::{PROJECT_EXTENSION, is_project_path, read_project, write_project};
pub use reading::{FontFileJob, ProjectJob};
pub use text::FormatError;

#[cfg(not(target_arch = "wasm32"))]
mod save;

#[cfg(not(target_arch = "wasm32"))]
pub use save::{Recovery, save_atomic, save_bytes_atomic, tidy_folder};
