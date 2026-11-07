//! French texts of the effects.

use std::borrow::Cow;

use crate::EffectText;

pub(crate) fn effects(t: &EffectText) -> Cow<'static, str> {
    use EffectText as E;
    match t {
        E::HueSaturation => "Teinte / Saturation".into(),
        E::Levels => "Niveaux".into(),
        E::ReplaceColor => "Remplacer la couleur".into(),
        E::ReplaceGlyph => "Remplacer le glyphe".into(),
        E::Saturation => "Saturation".into(),
        E::Lightness => "Luminosité".into(),
        E::Black => "Noir".into(),
        E::White => "Blanc".into(),
        E::From => "De".into(),
        E::To => "Par".into(),
        E::Background => "Fond".into(),
        E::Both => "Les deux".into(),
        E::Filters => "Filtres".into(),
        E::FiltersTip => {
            "Filtres : modifient les couleurs ou les glyphes du dessin, visibles dessus avant « Appliquer »"
                .into()
        }
        E::OnSelection => "Sur la sélection".into(),
        E::OnFrame => "Sur cette image".into(),
        E::OnSelectionEveryFrame => "Sur la sélection, dans toutes les images".into(),
        E::OnLayer => "Sur toutes les images du calque".into(),
        E::AllFramesTip => "Toutes les images : le filtre atteint chaque image du calque".into(),
        E::ChooseColor => "Choisir une couleur de la palette".into(),
        E::ChooseGlyph => "Choisir un glyphe de la police".into(),
        E::EffectsTab { count: 0 } => "Effets".into(),
        E::EffectsTab { count } => format!("Effets ({count})").into(),
        E::AddEffect => "Ajouter un effet".into(),
        E::AddEffectTip => {
            "Poser un effet sur le calque : ses cases restent telles quelles, l'effet s'affiche par-dessus"
                .into()
        }
        E::NoEffects => "Aucun effet sur ce calque".into(),
        E::ShowEffect { name } => format!("Afficher {name}").into(),
        E::HideEffect { name } => format!("Masquer {name}").into(),
        E::UnfoldSettings { name } => format!("Afficher les réglages de {name}").into(),
        E::FoldSettings { name } => format!("Masquer les réglages de {name}").into(),
        E::EffectMenu { name } => format!("Menu de {name}").into(),
        E::MoveUp => "Monter".into(),
        E::MoveDown => "Descendre".into(),
        E::Remove => "Retirer".into(),
        E::ApplyEffectTip => {
            "Écrire l'effet dans les cases de chaque image, puis le retirer de la pile".into()
        }
        E::AnimateParam { name } => format!("Animer {name}").into(),
        E::FreezeParam { name } => format!("Ne plus animer {name} (animé)").into(),
        E::FreezeParamKeyed { name } => {
            format!("Ne plus animer {name} (clé sur cette image)").into()
        }
    }
}
