//! Texts of the layer's pose: the Move layer tool and what the mouse does with it, and the Layer
//! panel.

use std::borrow::Cow;

use crate::{Lang, Phrase, en};

/// One of the four things a layer's pose is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerProperty {
    Position,
    Anchor,
    Scale,
    Rotation,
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
    Current { name: String },
    Property(LayerProperty),
    Animate(LayerProperty),
    Freeze(LayerProperty),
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
        }
    }
}

crate::phrase_display!(LayerText);
