//! French texts of the layer's pose.

use std::borrow::Cow;

use crate::LayerText;
use crate::keys::LayerProperty;

/// The name of a property, as its row and its track show it.
pub(crate) fn property(p: LayerProperty) -> &'static str {
    match p {
        LayerProperty::Position => "Position",
        LayerProperty::Anchor => "Ancre",
        LayerProperty::Scale => "Échelle",
        LayerProperty::Rotation => "Rotation",
        LayerProperty::Opacity => "Opacité",
    }
}

pub(crate) fn layer(t: &LayerText) -> Cow<'static, str> {
    use LayerText as L;
    Cow::Borrowed(match t {
        L::DefaultLayer { n } => return Cow::Owned(format!("Calque {n}")),
        L::DefaultGroup { n } => return Cow::Owned(format!("Groupe {n}")),
        L::Current { name } => return Cow::Owned(name.clone()),
        L::CurrentNamed { name } => return Cow::Owned(format!("Réglages de {name}")),
        L::Animate(p) => return Cow::Owned(format!("Animer : {}", property(*p))),
        L::Freeze(p) => {
            return Cow::Owned(format!("Ne plus animer : {} (animé)", property(*p)));
        }
        L::FreezeKeyed(p) => {
            return Cow::Owned(format!(
                "Ne plus animer : {} (clé sur cette image)",
                property(*p)
            ));
        }
        L::AxisField { property: p, y } => {
            return Cow::Owned(format!("{} {}", property(*p), if *y { "Y" } else { "X" }));
        }
        L::Property(p) => property(*p),
        L::Section => "Calque",
        L::WhatSection => "la place, la taille, l'angle et l'opacité du calque",
        L::WhatAnimate => "laisse la valeur changer d'une image à l'autre",
        L::WhatFreeze => "garde une seule valeur pour toutes les images",
        L::AxisX => "X",
        L::AxisY => "Y",
        L::PercentSuffix => " %",
        L::DegreesSuffix => "°",
        L::ToolMoveLayer => "Déplacer le calque",
        L::GestureMove => "Déplacer le calque",
        L::GestureMoveHow => "Glisser avec Déplacer le calque",
        L::GestureRotate => "Tourner le calque",
        L::GestureRotateHow => "Maj + glisser avec Déplacer le calque",
        L::GestureScale => "Redimensionner le calque",
        L::GestureScaleHow => "Ctrl + glisser avec Déplacer le calque",
    })
}
