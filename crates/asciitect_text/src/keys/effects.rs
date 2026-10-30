//! Texts of the effects: the name of each filter and of its settings.

use std::borrow::Cow;

use crate::{Lang, Phrase, en};

/// A text of the effects: a filter's name, or a setting no other domain names already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectText {
    // The filters.
    HueSaturation,
    Levels,
    ReplaceColor,
    ReplaceGlyph,
    // Their settings.
    Saturation,
    Lightness,
    /// The level that becomes black.
    Black,
    /// The level that becomes white.
    White,
    /// What is replaced.
    From,
    /// What replaces it.
    To,
    // Where a colour filter writes: the glyph's colour, the background, or both.
    Background,
    Both,
}

impl Phrase for EffectText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::effects(self),
        }
    }
}

crate::phrase_display!(EffectText);
