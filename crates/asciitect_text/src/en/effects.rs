//! English texts of the effects.

use std::borrow::Cow;

use crate::EffectText;

pub(crate) fn effects(t: &EffectText) -> Cow<'static, str> {
    use EffectText as E;
    match t {
        E::HueSaturation => "Hue / Saturation".into(),
        E::Levels => "Levels".into(),
        E::ReplaceColor => "Replace color".into(),
        E::ReplaceGlyph => "Replace glyph".into(),
        E::Saturation => "Saturation".into(),
        E::Lightness => "Lightness".into(),
        E::Black => "Black".into(),
        E::White => "White".into(),
        E::From => "From".into(),
        E::To => "To".into(),
        E::Background => "Background".into(),
        E::Both => "Both".into(),
    }
}
