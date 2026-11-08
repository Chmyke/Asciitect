//! Texts of the image-conversion workshop: its columns, the settings, the shade panel, the glyph
//! sheet and what it says when a conversion cannot start.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the conversion workshop.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkshopText {
    // The window and the middle.
    Title,
    ClickHelp,
    // The footer of the shade column.
    Converting {
        done: u32,
        total: u32,
    },
    CellsShareShade {
        cells: usize,
    },
    ImageOf {
        shown: usize,
        images: usize,
    },
    ResultLine {
        name: String,
        added: usize,
    },
    CompareHold,
    // The settings column: the seed and the dice.
    Seed,
    Shuffle,
    WhatApply,
    WhatCancel,
    WhatCompare,
    WhatEditGlyphs,
    WhatShuffle,
    WhatShape,
    WhatDensity,
    WhatEdges,
    WhatBlocks,
    WhatDrawingPalette,
    WhatFromImage,
    WhatLock,
    WhatBan,
    WhatFavourite,
    /// The lock of a section; `section` is the key of its heading.
    LockSection {
        section: Box<WorkshopText>,
    },
    NoBlocks,
    EditGlyphs,
    // The sections.
    SectionMethod,
    SectionSize,
    SectionImage,
    SectionGlyphs,
    SectionColours,
    SectionDither,
    // The methods.
    MethodShape,
    MethodDensity,
    MethodEdges,
    MethodBlocks,
    // The sliders and fields.
    EdgeThreshold,
    Brightness,
    Contrast,
    Gamma,
    Sharpen,
    DetailTexture,
    Count,
    Dither,
    Variants,
    // The colours.
    DrawingPalette,
    FromImage,
    // The SIZE section: `square` is the pitch of a square cell, otherwise the font's own.
    SizeLine {
        cols: u32,
        rows: u32,
        square: bool,
        cell_w: u32,
        cell_h: u32,
    },
    // The glyph sheet: the state of a tile, and the line of the GLYPHS section.
    GlyphAllowed,
    GlyphBanned,
    GlyphFavourite,
    GlyphInRamp,
    GlyphOutOfRamp,
    GlyphsInRamp {
        count: usize,
    },
    GlyphsSummary {
        allowed: usize,
        banned: usize,
        favourite: usize,
    },
    // The shade panel.
    SelectedShade,
    GlyphBestMatches,
    ForegroundNearby,
    BackgroundNearby,
    Replacements,
    RulesNote,
    ShadeOn {
        glyph: String,
        background: String,
    },
    ShadeInk {
        ink: String,
        cells: usize,
    },
    Empty,
    GlyphTile {
        glyph: String,
        current: bool,
    },
    Swatch {
        background: bool,
        hex: String,
        current: bool,
    },
    BanGlyph,
    FavouriteGlyph,
    RuleCells {
        cells: u32,
    },
    RemoveRule {
        place: usize,
    },
    // The source and what goes wrong.
    PastedImage,
    TooLarge {
        most: u64,
    },
    CouldNotStart {
        error: String,
    },
    ConversionLost,
}

impl Phrase for WorkshopText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::workshop(self),
            Lang::Fr => fr::workshop(self),
        }
    }
}

crate::phrase_display!(WorkshopText);
