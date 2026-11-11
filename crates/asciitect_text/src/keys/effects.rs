//! Texts of the effects: the name of each filter and of its settings, and the Effects section of
//! the section of the current layer, at the foot of the right column.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the effects: a filter's name, or a setting no other domain names already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectText {
    // The filters.
    HueSaturation,
    Levels,
    ReplaceColor,
    ReplaceGlyph,
    // The motion effects, and the two groups of the list that offers the effects.
    Wave,
    Jitter,
    Scatter,
    Trails,
    /// The group of the effects that change the colours and the glyphs.
    GroupColour,
    /// The group of the effects that move the cells.
    GroupMotion,
    // Their settings.
    Direction,
    Rows,
    Columns,
    Amplitude,
    Wavelength,
    Speed,
    /// What the jitter moves: its setting, then its options (the layer, the cells; the rows
    /// are `Rows`).
    Moves,
    WholeLayer,
    Cells,
    Amount,
    /// How many frames a jitter keeps one draw.
    Hold,
    Distance,
    // The directions of a scatter.
    All,
    Up,
    Down,
    Left,
    Right,
    // The trails: how long, and how they fade (solid, or thinning out).
    Length,
    Fade,
    Solid,
    ThinOut,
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
    // The Effects section: its tab, with the number of effects of the current layer.
    EffectsTab {
        count: usize,
    },
    /// The button that lists the effects to lay on the layer, and what it does.
    AddEffect,
    WhatApplyFilter,
    WhatCancelFilter,
    WhatEffectsTab,
    WhatAddEffect,
    /// What the section shows of a layer without effects.
    NoEffects,
    // A row of the stack, named after its effect: its eye, the button that unfolds its settings,
    // its menu.
    ShowEffect {
        name: String,
    },
    HideEffect {
        name: String,
    },
    UnfoldSettings {
        name: String,
    },
    FoldSettings {
        name: String,
    },
    EffectMenu {
        name: String,
    },
    // The entries of the menu of a row, then what its Apply does.
    MoveUp,
    MoveDown,
    Remove,
    ApplyEffectTip,
    // The diamond of a setting, named after it: animate it, or freeze it (animated, then with a
    // key at the current frame).
    AnimateParam {
        name: String,
    },
    FreezeParam {
        name: String,
    },
    FreezeParamKeyed {
        name: String,
    },
}

impl Phrase for EffectText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::effects(self),
            Lang::Fr => fr::effects(self),
        }
    }
}

crate::phrase_display!(EffectText);
