//! Texts of the font screens: the font panel, the glyph sheet and the glyph editor.

use std::borrow::Cow;

use crate::{Lang, Phrase, en};

/// A text of the font panel, the glyph sheet or the glyph editor.
#[derive(Debug, Clone, PartialEq)]
pub enum FontsText {
    // Font panel.
    /// The name the font to keep starts with.
    DefaultFontName,
    /// The first row of the library: the font the drawing has.
    DocumentFont,
    Fonts,
    MatchingNote,
    ApplyFont,
    /// What the font shown lacks of the drawing, in characters and in cells.
    LacksCharacters {
        characters: usize,
        cells: usize,
    },
    AllCharactersPresent,
    ReplaceLacking,
    BuiltInLibrary,
    CouldNotStartConversion {
        error: String,
    },
    FontFileUnreadable,
    ConversionUnfinished,
    Cell,
    /// A size in pixels, with its number written whole.
    Pixels {
        value: u32,
    },
    /// The suffix of a drag value counting pixels.
    PixelsSuffix,
    TypeSize,
    /// A type size in pixels, with two decimals.
    TypeSizePixels {
        value: f32,
    },
    InkThreshold,
    UpdatePreview,
    UpdatePreviewHint,
    ImportNote,
    ConvertingFont,
    ReadingFont,
    PreviewSummary {
        glyphs: usize,
        width: u32,
        height: u32,
    },
    CouldNotStartReading {
        error: String,
    },
    OpenFont,
    ExportAsciifont,
    LibraryRowSummary {
        width: u32,
        height: u32,
        glyphs: usize,
    },
    YourFonts,
    NoneYet,
    SaveDocumentFont,
    AddToLibrary,
    CouldNotReadLibrary {
        error: String,
    },
    BadFontName,
    ChooseDifferentName,
    /// The font a person asked to rewrite is no longer in the folder.
    FontNotInLibrary,
    // Glyph sheet.
    /// The name of the button that clears the brush glyph.
    NoGlyph,
    NoGlyphHint,
    /// The name of a glyph button: `label` is its character, else its id.
    GlyphName {
        label: String,
    },
    GlyphsHeading {
        count: usize,
        width: u32,
        height: u32,
    },
    /// The title of the floating character window.
    GlyphWindowTitle,
    // Tabs of the glyph sheet and the character window.
    TabRecent,
    /// Why the Recent tab is greyed.
    TabRecentNone,
    TabLetters,
    TabDigits,
    TabPunctuation,
    TabMath,
    TabArrows,
    TabLines,
    TabBlocks,
    TabGeometric,
    TabBraille,
    TabOther,
    TabMine,
    TabAll,
    // Glyph editor.
    GlyphEditor,
    NewGlyph,
    SelectGlyph,
    /// A glyph's character and its code point.
    GlyphCode {
        ch: char,
    },
    GlyphUses {
        count: usize,
    },
    EditsUpdate,
    GlyphPixels,
    DrawErase,
    DuplicateGlyph,
    DuplicateGlyphHint,
    CharacterOptional,
    LeaveEmpty,
    CreateGlyph,
    UnusableCharacter,
}

impl Phrase for FontsText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::fonts(self),
        }
    }
}

crate::phrase_display!(FontsText);
