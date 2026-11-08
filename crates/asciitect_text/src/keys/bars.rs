//! Texts of the bars: the reminders and notices of the status bar, the canvas size, the strip
//! over the canvas, the tabs of the right panel and the name of an unsaved drawing.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the top bar, the status bar, the strip over the canvas or the right panel.
#[derive(Debug, Clone, PartialEq)]
pub enum BarText {
    // Status bar: what the settings change.
    /// Shown while the session says an erasure was refused.
    ErasesNothing,
    WritesGlyphOnly,
    WritesColorOnly,
    WritesBackgroundOnly,
    WritesGlyphAndColor,
    WritesGlyphAndBackground,
    WritesColorAndBackground,
    FillEverywhereInFrame,
    FillEverywhereInEveryFrame,
    // Status bar: a pasted text.
    NothingToPaste,
    /// Characters the font lacks, which became empty cells; one or several.
    CharactersNotInFont {
        count: usize,
    },
    /// A pasted text cut at the largest canvas, `size` cells each way.
    CutTo {
        size: u32,
    },
    // Status bar: the canvas.
    CanvasCells {
        cols: u32,
        rows: u32,
    },
    /// A resize that cut content off, and the key that restores it.
    CroppedUndoRestores {
        undo: String,
    },
    // The strip over the canvas.
    // The right panel.
    Typographer,
    Animation,
    WhatTypographer,
    WhatAnimation,
    WhatApplyPaste,
    WhatCancelPaste,
    // The drawing.
    /// The name of a drawing that has no file yet.
    Untitled,
}

impl Phrase for BarText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::bars(self),
            Lang::Fr => fr::bars(self),
        }
    }
}

crate::phrase_display!(BarText);
