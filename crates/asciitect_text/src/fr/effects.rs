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
        E::Wave => "Vague".into(),
        E::Jitter => "Tremblement".into(),
        E::Scatter => "Dispersion".into(),
        E::Trails => "Traînées".into(),
        E::GroupColour => "Couleur et glyphe".into(),
        E::GroupMotion => "Mouvement".into(),
        E::Direction => "Direction".into(),
        E::Rows => "Lignes".into(),
        E::Columns => "Colonnes".into(),
        E::Amplitude => "Amplitude".into(),
        E::Wavelength => "Longueur d'onde".into(),
        E::Speed => "Vitesse".into(),
        E::Moves => "Unité".into(),
        E::WholeLayer => "Calque".into(),
        E::Cells => "Cases".into(),
        E::Amount => "Force".into(),
        E::Hold => "Tenue".into(),
        E::Distance => "Distance".into(),
        E::All => "Toutes".into(),
        E::Up => "Haut".into(),
        E::Down => "Bas".into(),
        E::Left => "Gauche".into(),
        E::Right => "Droite".into(),
        E::Length => "Longueur".into(),
        E::Fade => "Estompe".into(),
        E::Solid => "Plein".into(),
        E::ThinOut => "Troué".into(),
        E::Saturation => "Saturation".into(),
        E::Lightness => "Luminosité".into(),
        E::Black => "Noir".into(),
        E::White => "Blanc".into(),
        E::From => "De".into(),
        E::To => "Par".into(),
        E::Background => "Fond".into(),
        E::Both => "Les deux".into(),
        E::Filters => "Filtres".into(),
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
        E::WhatApplyFilter => "écrit le filtre dans le dessin".into(),
        E::WhatCancelFilter => "rend le dessin tel qu'il était".into(),
        E::WhatEffectsTab => "les effets posés sur le calque".into(),
        E::WhatAddEffect => "pose un effet sur le calque ; ses cases restent telles quelles".into(),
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
