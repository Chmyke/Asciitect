//! French texts of the timeline.

use std::borrow::Cow;

use crate::TimelineText;
use crate::fr::layer::property;
use crate::keys::KeyCurve;

pub(crate) fn timeline(t: &TimelineText) -> Cow<'static, str> {
    use TimelineText as T;
    match t {
        T::FirstFrame => "Première image".into(),
        T::PreviousFrame => "Image précédente".into(),
        T::NextFrame => "Image suivante".into(),
        T::LastFrame => "Dernière image".into(),
        T::LoopPlayback => "Lire en boucle".into(),
        T::OnionSkin => "Pelure d'oignon".into(),
        T::OnionSkinTip => "Pelure d'oignon : les images autour de celle-ci, en couleur".into(),
        T::OnionSkinSettings => "Réglages de la pelure d'oignon".into(),
        T::OnionSkinSettingsTip => "Combien d'images la pelure d'oignon montre".into(),
        T::OnionBefore => "Avant".into(),
        T::OnionAfter => "Après".into(),
        T::OnionFramesBefore => "Images de pelure avant".into(),
        T::OnionFramesAfter => "Images de pelure après".into(),
        T::DurationSuffix => " ms".into(),
        T::LongestDuration => "99999 ms".into(),
        T::DurationOfPicked { count } => {
            format!("Durée de chacune des {count} images sélectionnées").into()
        }
        T::MovingFrames { count: 1 } => "Déplacement d'une image".into(),
        T::MovingFrames { count } => format!("Déplacement de {count} images").into(),
        T::DurationOfFrame => "Durée de l'image".into(),
        T::Fps { value, decimals } => format!("{} i/s", rate(*value, *decimals)).into(),
        T::FpsBelowHundredth => "< 0.01 i/s".into(),
        T::Frames => "Images".into(),
        T::AddFrame => "Ajouter une image".into(),
        T::AddFrameTip => "Ajouter une image vide après celle-ci".into(),
        T::DuplicateFrame => "Dupliquer l'image".into(),
        T::DuplicatePickedFramesTip => "Dupliquer les images sélectionnées".into(),
        T::DuplicateFrameTip => "Dupliquer l'image".into(),
        T::DeleteFrame => "Supprimer l'image".into(),
        T::KeepsOneFrame => "Un dessin garde au moins une image".into(),
        T::DeletePickedFramesTip => "Supprimer les images sélectionnées".into(),
        T::DeleteFrameTip => "Supprimer l'image".into(),
        T::MoveFrameLeft => "Déplacer l'image à gauche".into(),
        T::MoveLeft => "Vers la gauche".into(),
        T::MoveFrameRight => "Déplacer l'image à droite".into(),
        T::MoveRight => "Vers la droite".into(),
        T::CelName { layer, frame } => format!("Calque {layer}, image {frame}").into(),
        T::CelDrawn => "dessinée".into(),
        T::CelEmpty => "vide".into(),
        T::CelHeld { from, to } => format!("maintenue de l'image {from} à {to}").into(),
        T::SplitBlock => "Couper ici".into(),
        T::MakeUnique => "Rendre unique".into(),
        T::DeleteBlock => "Supprimer le bloc".into(),
        T::ExtendBlock => "Prolonger".into(),
        T::MergeIdentical => "Fusionner les images identiques".into(),
        T::LayerVisible { number } => format!("Calque {number} visible").into(),
        T::HideLayer => "Masquer le calque".into(),
        T::ShowLayer => "Afficher le calque".into(),
        T::LayerLocked { number } => format!("Calque {number} verrouillé").into(),
        T::UnlockLayer => "Déverrouiller le calque".into(),
        T::LockLayer => "Verrouiller le calque : le dessin n'y touche plus".into(),
        T::SoloMark => "S".into(),
        T::LayerSolo { number } => format!("Calque {number} en solo").into(),
        T::SoloLayer => "Afficher seulement ce calque sur le canevas".into(),
        T::UnsoloLayer => "Afficher de nouveau tous les calques sur le canevas".into(),
        T::Frame { number } => format!("Image {number}").into(),
        T::FrameTip { number, ms } => format!("Image {number} · {ms} ms").into(),
        T::Layers => "Calques".into(),
        T::AddLayer => "Ajouter un calque".into(),
        T::AddLayerTip => "Ajouter un calque au-dessus".into(),
        T::KeepsOneLayer => "Un dessin garde au moins un calque".into(),
        T::LayerIsLocked => "Le calque est verrouillé".into(),
        T::DeleteLayerTip => "Supprimer le calque".into(),
        T::DeleteLayer => "Supprimer le calque".into(),
        T::MoveLayerUp => "Monter le calque".into(),
        T::MoveLayerUpTip => "Monter le calque".into(),
        T::MoveLayerDown => "Descendre le calque".into(),
        T::MoveLayerDownTip => "Descendre le calque".into(),
        T::RenameLayer => "Renommer le calque".into(),
        T::GroupLayer => "Grouper le calque".into(),
        T::Ungroup => "Dégrouper".into(),
        T::GroupContent { number } => format!("Contenu du calque {number}").into(),
        T::OpenGroup => "Afficher les calques du groupe".into(),
        T::CloseGroup => "Masquer les calques du groupe".into(),
        T::LayerTracks { number } => format!("Pistes du calque {number}").into(),
        T::ShowTracks => "Afficher les pistes : position, ancre, échelle, rotation, opacité".into(),
        T::HideTracks => "Masquer les pistes".into(),
        T::Track { layer, property: p } => format!("Calque {layer}, {}", property(*p)).into(),
        T::TrackCel {
            layer,
            property: p,
            frame,
        } => format!("Calque {layer}, {}, image {frame}", property(*p)).into(),
        T::Key {
            layer,
            property: p,
            frame,
        } => format!("Calque {layer}, {} (clé), image {frame}", property(*p)).into(),
        T::EffectSetting { effect, param } => format!("{effect} : {param}").into(),
        T::EffectTrack {
            layer,
            effect,
            param,
        } => format!("Calque {layer}, {effect} : {param}").into(),
        T::EffectTrackCel {
            layer,
            effect,
            param,
            frame,
        } => format!("Calque {layer}, {effect} : {param}, image {frame}").into(),
        T::EffectKey {
            layer,
            effect,
            param,
            frame,
        } => format!("Calque {layer}, {effect} : {param} (clé), image {frame}").into(),
        T::Curve(curve) => match curve {
            KeyCurve::Linear => "Linéaire",
            KeyCurve::EaseIn => "Accélérer",
            KeyCurve::EaseOut => "Ralentir",
            KeyCurve::EaseInOut => "Accélérer et ralentir",
            KeyCurve::Hold => "Constant",
        }
        .into(),
        T::DeleteKey => "Supprimer la clé".into(),
        T::CopyKey => "Copier la clé".into(),
        T::PasteKey => "Coller la clé".into(),
        T::Preview => "Aperçu".into(),
        T::PixelsOneToOne => "Pixels 1:1 · faites défiler pour examiner".into(),
        T::PixelsReduced { step } => {
            format!("Pixels 1:{step} · faites défiler pour examiner").into()
        }
        T::AnimationPreview => "Aperçu de l'animation".into(),
        T::GestureSelectFrames => "Sélectionner des images à la suite".into(),
        T::GestureSelectFramesHow => "Maj + clic sur un numéro d'image".into(),
        T::GesturePickFrames => "Sélectionner des images éparses".into(),
        T::GesturePickFramesHow => "Ctrl + clic sur des numéros d'images".into(),
        T::GestureRenameLayer => "Renommer un calque".into(),
        T::GestureRenameLayerHow => "Double-clic sur son nom".into(),
        T::GestureMove => "Déplacer une image ou un calque".into(),
        T::GestureMoveHow => "Le glisser".into(),
        T::GestureMoreActions => "Autres actions".into(),
        T::GestureMoreActionsHow => "Clic droit sur un numéro d'image ou un nom de calque".into(),
    }
}

/// `value` with `decimals` digits after the point and no useless zero: 12.50 is "12.5", 10.0 "10".
fn rate(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}
