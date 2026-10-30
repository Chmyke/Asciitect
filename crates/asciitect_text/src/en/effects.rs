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
        E::EffectsTab { count: 0 } => "Effects".into(),
        E::EffectsTab { count } => format!("Effects ({count})").into(),
        E::AddEffect => "Add effect".into(),
        E::AddEffectTip => {
            "Lay an effect on the layer: its cells stay as they are, the effect shows on them"
                .into()
        }
        E::NoEffects => "No effect on this layer".into(),
        E::ShowEffect { name } => format!("Show {name}").into(),
        E::HideEffect { name } => format!("Hide {name}").into(),
        E::UnfoldSettings { name } => format!("Show the settings of {name}").into(),
        E::FoldSettings { name } => format!("Hide the settings of {name}").into(),
        E::EffectMenu { name } => format!("Menu of {name}").into(),
        E::MoveUp => "Move up".into(),
        E::MoveDown => "Move down".into(),
        E::Remove => "Remove".into(),
        E::ApplyEffectTip => {
            "Write the effect into the cells of every frame, then take it off the stack".into()
        }
        E::AnimateParam { name } => format!("Animate {name}").into(),
        E::FreezeParam { name } => format!("Stop animating {name} (animated)").into(),
        E::FreezeParamKeyed { name } => format!("Stop animating {name} (key at this frame)").into(),
    }
}
