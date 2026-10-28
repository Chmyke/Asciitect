//! Texts of the layer's pose: the Move layer tool and what the mouse does with it.

use std::borrow::Cow;

use crate::{Lang, Phrase, en};

/// A text of the layer's pose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

impl Phrase for LayerText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::layer(self),
        }
    }
}

crate::phrase_display!(LayerText);
