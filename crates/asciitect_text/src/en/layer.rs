//! English texts of the layer's pose.

use std::borrow::Cow;

use crate::LayerText;

pub(crate) fn layer(t: &LayerText) -> Cow<'static, str> {
    use LayerText as L;
    Cow::Borrowed(match t {
        L::ToolMoveLayer => "Move layer",
        L::GestureMove => "Move the layer",
        L::GestureMoveHow => "Drag with Move layer",
        L::GestureRotate => "Turn the layer",
        L::GestureRotateHow => "Shift + drag with Move layer",
        L::GestureScale => "Scale the layer",
        L::GestureScaleHow => "Ctrl + drag with Move layer",
    })
}
