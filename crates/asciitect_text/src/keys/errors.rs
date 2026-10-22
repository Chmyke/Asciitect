//! Why an operation of the lower crates (document, font, export, import, convert, render) failed.
//!
//! Each error type of those crates maps to one of these keys with its `text()`; the limits and
//! counts the message names travel in the key, so this crate needs none of theirs.

use std::borrow::Cow;

use crate::{Lang, Phrase, en};

/// The message of an error.
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorText {
    // Document.
    BadCanvasSize {
        max: u32,
    },
    NoLayer,
    NoFrame,
    CelCount,
    /// A drawing holds too many cells; `desktop_limit` is set where the desktop app allows more.
    TooManyCells {
        cells: u64,
        limit: u64,
        desktop_limit: Option<u64>,
    },
    CelSize,
    UnknownGlyph {
        id: u32,
    },
    UnknownColor {
        id: u32,
    },
    BadTag {
        index: usize,
    },
    BadMirror,
    BadPicture,
    BadPlacement {
        max_width: u32,
        max_offset: i32,
    },
    Outdated,
    // Font.
    BadCellSize {
        max: u32,
    },
    BadBitmapSize,
    DuplicateId {
        id: u32,
    },
    IdExhausted,
    TooManyGlyphs {
        max: usize,
    },
    UnusableCharacter,
    CharacterTaken {
        ch: char,
    },
    // Edit.
    NoSuchCel,
    OutOfBounds,
    BadCanvas,
    NoReference,
    ColorInUse {
        id: u32,
    },
    // Notice shown when a command did nothing.
    TooManyCellsNotice {
        cells: u64,
        limit: u64,
        desktop_limit: Option<u64>,
    },
    LayerLocked,
    // Shared by export and render.
    NoSuchFrame,
    BadScale {
        max: u32,
    },
    // PNG export.
    ExportTooLargeAtScaleOne,
    ExportTooLarge,
    EncodePng {
        message: String,
    },
    ExportFinished,
    // GIF.
    GifBadScale {
        max: u32,
    },
    GifTooLarge,
    GifTooManyColorsTransparent,
    GifTooManyColors,
    GifFileTooLarge,
    GifOutOfMemory,
    GifPlaybackTooLarge,
    GifPlaybackSize,
    GifNoImages,
    GifUnsupportedDisposal,
    GifOutsideCanvas,
    GifFinished,
    GifCodec {
        message: String,
    },
    GifInternal {
        what: &'static str,
    },
    Overflow,
    // Font import.
    ImportInvalidOptions {
        max_cell: u32,
        max_pixel_height: f32,
    },
    ImportFileTooLarge {
        mib: usize,
    },
    ImportInvalidFont,
    ImportNoCharacters,
    ImportTooManyGlyphs {
        limit: usize,
    },
    ImportResourceLimit,
    ImportFinished,
    // Image import.
    NotAnImage,
    Unreadable {
        detail: String,
    },
    TooManyPixels {
        millions: u64,
    },
    ReferenceTooLarge {
        mib: usize,
    },
    TooManyFrames {
        max: usize,
    },
    AnimationTooLarge,
    // Text format.
    FormatLine {
        line: usize,
        message: String,
    },
    // Convert.
    ConvertNoFrame,
    ConvertFrameSize,
    ConvertEmptyGrid,
    ConvertTooLarge,
    // Render.
    RenderOutsideCanvas,
    RenderEmpty,
    RenderTooLarge,
    RenderOutOfMemory,
}

impl Phrase for ErrorText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::errors(self),
        }
    }
}

crate::phrase_display!(ErrorText);
