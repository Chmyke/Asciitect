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
    // The button, the list and the panel.
    /// The button of the top bar that lists the filters.
    Filters,
    /// What the Filters button does.
    FiltersTip,
    /// Where the open filter writes: the selection of the current frame.
    OnSelection,
    /// Where the open filter writes: the whole current frame.
    OnFrame,
    /// Where the open filter writes: the selection, in every frame of the layer.
    OnSelectionEveryFrame,
    /// Where the open filter writes: every frame of the layer, whole.
    OnLayer,
    /// What All frames does in the panel of a filter.
    AllFramesTip,
    /// The tooltip of a colour setting.
    ChooseColor,
    /// The tooltip of a glyph setting.
    ChooseGlyph,
}

impl Phrase for EffectText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::effects(self),
        }
    }
}

crate::phrase_display!(EffectText);
