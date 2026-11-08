//! French texts of the bars.

use std::borrow::Cow;

use crate::BarText;

pub(crate) fn bars(t: &BarText) -> Cow<'static, str> {
    use BarText as B;
    match t {
        B::ErasesNothing => "La couleur seule n'efface rien : activez Glyphe ou Fond".into(),
        B::WritesGlyphOnly => "Écrit : Glyphe seul".into(),
        B::WritesColorOnly => "Écrit : Couleur seule".into(),
        B::WritesBackgroundOnly => "Écrit : Fond seul".into(),
        B::WritesGlyphAndColor => "Écrit : Glyphe et Couleur".into(),
        B::WritesGlyphAndBackground => "Écrit : Glyphe et Fond".into(),
        B::WritesColorAndBackground => "Écrit : Couleur et Fond".into(),
        B::FillEverywhereInFrame => "Remplissage : partout dans cette image".into(),
        B::FillEverywhereInEveryFrame => "Remplissage : partout dans chaque image".into(),
        B::NothingToPaste => "Rien à coller dans ce texte".into(),
        B::CharactersNotInFont { count } => match count {
            1 => "1 caractère absent de la police : laissé vide".into(),
            count => format!("{count} caractères absents de la police : laissés vides").into(),
        },
        B::CutTo { size } => format!("Rogné à {size} × {size}").into(),
        B::CroppedUndoRestores { undo } => format!("Rogné · {undo} pour revenir").into(),
        B::Grid => "Grille".into(),
        B::Transparency => "Transparence".into(),
        B::Typographer => "Typographe".into(),
        B::Animation => "Animation".into(),
        B::WhatTypographer => "glyphes, couleurs et polices".into(),
        B::WhatAnimation => "la timeline, ses calques et leurs effets".into(),
        B::WhatApplyPaste => "pose le collage flottant".into(),
        B::WhatCancelPaste => "abandonne le collage flottant".into(),
        B::Untitled => "Sans titre".into(),
    }
}
