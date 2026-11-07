//! Why an operation of the lower crates (document, font, export, import, convert, render) failed.
//!
//! Each error type of those crates maps to one of these keys with its `text()`; the limits and
//! counts the message names travel in the key, so this crate needs none of theirs.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// The kind of a project or font file, as a message names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatKind {
    Project,
    Font,
}

/// A mirror axis, as a message names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MirrorAxis {
    Vertical,
    Horizontal,
}

/// What an export relied on that did not hold: a defect, not a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GifDefect {
    LostState,
    MissingFrame,
    RenderFailed,
    InvalidMemoryLimit,
    MissingPalette,
    MissingTransparencyEntry,
    MissingExactColor,
}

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
    BadBlocks,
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
    BadGroups {
        max_depth: u8,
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
    PosedLayer,
    /// A filter names a glyph the drawing's font no longer has.
    FilterGlyphMissing,
    /// A filter on a locked layer or a group.
    FilterLayerLocked,
    /// A layer already holds the most live effects it may.
    EffectLimit {
        max: usize,
    },
    /// Apply on a locked layer, or on a group holding one.
    ApplyLayerLocked,
    /// Apply on an effect turned off.
    ApplyEffectOff,
    /// Apply on an effect that is not the first of its stack.
    ApplyEffectNotFirst,
    /// Apply on a group in which a layer or a group has an effect turned on.
    ApplyGroupHasEffects,
    /// Apply while fonts are being tried.
    ApplyFontTrial,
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
        what: GifDefect,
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
    /// The image could not be read, for `reason`.
    Unreadable {
        reason: Box<ErrorText>,
    },
    ReadAlready,
    ReadTooBig {
        mib: usize,
    },
    ReadPixelBytes {
        bytes: usize,
        width: u32,
        height: u32,
    },
    ReadNoMemory,
    ReadColorKind,
    ReadHeader,
    ReadCutShort,
    ReadJpegDamaged,
    ReadNoScreen,
    ReadNoImage,
    /// The words of a decoder or encoder library, as it wrote them.
    ReadCodec {
        message: String,
    },
    PictureBytes {
        bytes: usize,
        width: u32,
        height: u32,
    },
    PictureTooBig {
        width: u32,
        height: u32,
        max_side: u32,
        max_pixels: u64,
    },
    // A stored reference image.
    ReferenceNotRgba,
    ReferenceSide {
        max_side: u32,
        max_pixels: u64,
    },
    ReferenceDamaged {
        detail: String,
    },
    ReferenceEndsEarly,
    ReferenceRowWidth,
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
        message: Box<ErrorText>,
    },
    FileUnexpectedEnd,
    FileExpected {
        keyword: String,
    },
    FileValueCount {
        keyword: String,
        count: usize,
    },
    FileBadNumber {
        text: String,
    },
    FileTrailing,
    FileNotOfKind {
        kind: FormatKind,
    },
    FileNeedsNewer {
        kind: FormatKind,
        version: u32,
    },
    FileAlreadyRead {
        kind: FormatKind,
    },
    FileBadCharacter {
        text: String,
    },
    FileGlyphRow {
        width: u32,
    },
    FileBadColor {
        text: String,
    },
    FileCellShape {
        text: String,
    },
    FileMirrorSyntax {
        axis: MirrorAxis,
        text: String,
    },
    FileMirrorOutside {
        axis: MirrorAxis,
        place: u32,
        max: u32,
    },
    FileExpectedLayer,
    FileExpectedTag,
    FileGroupState {
        text: String,
    },
    FileMotionProperty {
        text: String,
    },
    FileMotionCurve {
        text: String,
    },
    FileMotionValue {
        text: String,
    },
    FileMotionOrder,
    FileMotionFrame {
        frame: usize,
        frames: usize,
    },
    /// An `effect` line that is not `effect <id> <on|off>`.
    FileEffectLine {
        text: String,
    },
    /// A `param` line naming no setting of its effect, or a value it cannot read.
    FileEffectParam {
        text: String,
    },
    /// `param` lines out of the order of the settings, or keys not on increasing images.
    FileEffectOrder,
    FileExpectedCel {
        layer: usize,
        frame: usize,
    },
    FileCellCount {
        expected: usize,
        found: usize,
    },
    FileBadCell {
        token: String,
    },
    FileVisibility {
        text: String,
    },
    FileOpacity,
    FileReferenceWidth {
        max: u32,
    },
    FileReferencePosition {
        max: i32,
    },
    FileImageTooLong,
    FileExpectedBase64,
    FileImagePadding,
    // FIGlet and TOIlet fonts.
    FigNotFont,
    FigCompressed,
    FigNotUtf8,
    FigBadHeader,
    FigNoEndMark,
    FigBadCode {
        text: String,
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
            Lang::Fr => fr::errors(self),
        }
    }
}

crate::phrase_display!(ErrorText);
