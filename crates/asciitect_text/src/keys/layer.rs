//! Texts of the layer's pose: the Move layer tool and what the mouse does with it, and the Layer
//! panel.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// One of the five things a layer's pose is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerProperty {
    Position,
    Anchor,
    Scale,
    Rotation,
    Opacity,
}

/// A text of the layer's pose.
#[derive(Debug, PartialEq, Eq)]
pub enum LayerText {
    // The tool, as tooltips and the help list it.
    ToolMoveLayer,
    // What a drag with the tool does, then how.
    GestureMove,
    GestureMoveHow,
    GestureRotate,
    GestureRotateHow,
    GestureScale,
    GestureScaleHow,
    // The Layer panel: its section, the layer it shows, then a row and its diamond.
    Section,
    WhatSection,
    WhatAnimate,
    WhatFreeze,
    Current { name: String },
    // What a screen reader says of that name: the timeline names the layer too.
    CurrentNamed { name: String },
    // The names a new layer and a new group get, numbered, in the language of their creation.
    DefaultLayer { n: usize },
    DefaultGroup { n: usize },
    Property(LayerProperty),
    Animate(LayerProperty),
    Freeze(LayerProperty),
    // The same diamond when the property has a key at the current frame.
    FreezeKeyed(LayerProperty),
    // The name of one field of a row that has two: its row, then its axis.
    AxisField { property: LayerProperty, y: bool },
    // The fields: which axis, and what a value is counted in.
    AxisX,
    AxisY,
    PercentSuffix,
    DegreesSuffix,
}

impl Phrase for LayerText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::layer(self),
            Lang::Fr => fr::layer(self),
        }
    }
}

crate::phrase_display!(LayerText);
