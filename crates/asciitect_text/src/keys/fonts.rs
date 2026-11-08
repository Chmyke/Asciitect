//! Texts of the font screens: the font panel, the glyph sheet and the glyph editor.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the font panel, the glyph sheet or the glyph editor.
#[derive(Debug, Clone, PartialEq)]
pub enum FontsText {
    // Font panel.
    /// The name the font to keep starts with.
    DefaultFontName,
    /// What follows a font name made from a file name that Windows reserves ("CON font").
    ReservedNameSuffix,
    /// The first row of the library: the font the drawing has.
    DocumentFont,
    Fonts,
    MatchingNote,
    /// What the font shown lacks of the drawing, in characters and in cells.
    LacksCharacters {
        characters: usize,
        cells: usize,
    },
    AllCharactersPresent,
    ReplaceLacking,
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
    /// A type size in pixels, with two decimals.
    TypeSizePixels {
        value: f32,
    },
    ImportNote,
    CouldNotStartReading {
        error: String,
    },
    ExportAsciifont,
    /// The cell and the number of glyphs of a font, on the right of its row.
    LibraryRowSummary {
        width: u32,
        height: u32,
        glyphs: usize,
    },
    /// The small grey titles of the three parts of the list.
    ThisDrawing,
    BuiltIn,
    Yours,
    /// Under "Yours" while it holds no font.
    NoneYetImport,
    /// The button that opens a font file of any kind.
    Import,
    WhatSheetZoomIn,
    WhatSheetZoomOut,
    WhatCloseGlyphWindow,
    WhatImport,
    WhatApplyFont,
    WhatCancelFont,
    WhatTryFont,
    WhatReplaceLacking,
    WhatNewGlyph,
    WhatDuplicateGlyph,
    WhatDeleteFont,
    WhatKeepFont,
    /// In the row of a font being read or converted, in place of its cell and glyphs.
    Converting,
    /// The title of the settings of a font converted from `file`.
    FromFile {
        file: String,
    },
    /// The type size of a conversion.
    Size,
    /// The ink threshold of a conversion.
    Ink,
    Rename,
    Delete,
    KeepInMyFonts,
    /// In a page, where no font is kept: drops a font from the list.
    RemoveFromList,
    ConfirmDelete {
        name: String,
    },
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
    /// The title of the bubble that takes the character of the glyph to paint with.
    TypeAGlyph,
    /// The bubble found no glyph in the font for the character typed.
    NoGlyphForChar {
        c: char,
    },
    /// The name of a glyph button: `label` is its character, else its id.
    GlyphName {
        label: String,
    },
    /// The heading of the sheet: the tab shown, how many glyphs it holds, the size of a cell.
    GlyphsHeading {
        tab: String,
        count: usize,
        width: u32,
        height: u32,
    },
    /// The buttons that zoom the glyph sheet in and out.
    SheetZoomIn,
    SheetZoomOut,
    /// The title of the floating character window.
    GlyphWindowTitle,
    // Tabs of the glyph sheet and the character window.
    TabRecent,
    /// Why the Recent tab is greyed.
    TabRecentNone,
    /// The tooltip of a tab, whose button shows a glyph only: its name and how many it holds.
    TabTip {
        name: String,
        count: usize,
    },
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
            Lang::Fr => fr::fonts(self),
        }
    }
}

crate::phrase_display!(FontsText);
