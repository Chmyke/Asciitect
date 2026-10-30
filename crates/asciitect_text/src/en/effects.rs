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
        E::Filters => "Filters".into(),
        E::FiltersTip => {
            "Filters: change the colors or the glyphs of the drawing, seen on it before Apply"
                .into()
        }
        E::OnSelection => "On the selection".into(),
        E::OnFrame => "On this frame".into(),
        E::OnSelectionEveryFrame => "On the selection, in every frame".into(),
        E::OnLayer => "On every frame of the layer".into(),
        E::AllFramesTip => "All frames: the filter reaches every frame of the layer".into(),
        E::ChooseColor => "Choose a color of the palette".into(),
        E::ChooseGlyph => "Choose a glyph of the font".into(),
    }
}
