//! French texts of the font screens.

use std::borrow::Cow;

use crate::FontsText;

/// `n` and the word, with an `s` when there are more than one (French counts 0 and 1 as singular).
fn counted(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n > 1 { "s" } else { "" })
}

pub(crate) fn fonts(t: &FontsText) -> Cow<'static, str> {
    use FontsText as F;
    match t {
        F::DefaultFontName => "Ma police".into(),
        F::ReservedNameSuffix => " police".into(),
        F::DocumentFont => "Police du document".into(),
        F::Fonts => "Polices".into(),
        F::MatchingNote => "Les caractères correspondants changent dans tout le dessin.\nLes glyphes sans correspondance sont gardés et ajustés à la nouvelle taille de case.".into(),
        F::LacksCharacters { characters, cells } => format!(
            "Il manque à cette police {} du dessin ({}).",
            counted(*characters, "caractère"),
            counted(*cells, "case")
        )
        .into(),
        F::AllCharactersPresent => "Tous les caractères du dessin sont dans cette police.".into(),
        F::ReplaceLacking => "Les remplacer par les plus proches".into(),
        F::CouldNotStartConversion { error } => {
            format!("Impossible de lancer la conversion de la police : {error}").into()
        }
        F::FontFileUnreadable => "Le fichier de police n'a pas pu être lu jusqu'au bout.".into(),
        F::ConversionUnfinished => "La conversion de la police n'a pas pu aboutir.".into(),
        F::Cell => "Case".into(),
        F::Pixels { value } => format!("{value} px").into(),
        F::PixelsSuffix => " px".into(),
        F::TypeSizePixels { value } => format!("{value:.2} px").into(),
        F::ImportNote => "Tous les caractères imprimables pris en charge sont importés. Les pixels hors de la case sont coupés.".into(),
        F::CouldNotStartReading { error } => {
            format!("Impossible de commencer la lecture de la police : {error}").into()
        }
        F::ExportAsciifont => "Exporter en .asciifont…".into(),
        F::LibraryRowSummary {
            width,
            height,
            glyphs,
        } => format!("{width}×{height} · {}", super::errors::grouped(*glyphs as u64)).into(),
        F::ThisDrawing => "Ce dessin".into(),
        F::BuiltIn => "Fournies".into(),
        F::Yours => "Les vôtres".into(),
        F::NoneYetImport => "Aucune pour l'instant. Importez une police pour la garder ici.".into(),
        F::Import => "Importer…".into(),
        F::WhatSheetZoomIn => "grossit la planche des glyphes".into(),
        F::WhatSheetZoomOut => "réduit la planche des glyphes".into(),
        F::WhatCloseGlyphWindow => "ferme les caractères".into(),
        F::WhatImport => "ajoute une police depuis un fichier".into(),
        F::WhatApplyFont => "garde cette police pour le dessin".into(),
        F::WhatCancelFont => "rend au dessin sa police".into(),
        F::WhatTryFont => "essaie cette police sur le dessin".into(),
        F::WhatReplaceLacking => "les caractères absents de la police deviennent les plus proches".into(),
        F::WhatNewGlyph => "dessine un glyphe à vous pour un caractère".into(),
        F::WhatDuplicateGlyph => "fait une variante à part ; le dessin garde l'original".into(),
        F::WhatDeleteFont => "supprime cette police de vos polices".into(),
        F::WhatKeepFont => "garde la police".into(),
        F::Converting => "Conversion…".into(),
        F::FromFile { file } => format!("Depuis {file}").into(),
        F::Size => "Taille".into(),
        F::Ink => "Encre".into(),
        F::Rename => "Renommer".into(),
        F::Delete => "Supprimer".into(),
        F::KeepInMyFonts => "Garder dans mes polices".into(),
        F::RemoveFromList => "Retirer de la liste".into(),
        F::ConfirmDelete { name } => format!(
            "Supprimer la police {name} de vos polices ? Les dessins qui l'utilisent gardent leur copie."
        )
        .into(),
        F::CouldNotReadLibrary { error } => {
            format!("Impossible de lire la bibliothèque de polices : {error}").into()
        }
        F::BadFontName => {
            "Choisissez un nom court, fait de lettres, chiffres, espaces, tirets ou soulignés.".into()
        }
        F::ChooseDifferentName => "Choisissez un autre nom pour cette police.".into(),
        F::FontNotInLibrary => "Cette police n'est plus dans la bibliothèque.".into(),
        F::NoGlyph => "Aucun glyphe".into(),
        F::NoGlyphHint => "Aucun glyphe : peindre seulement les fonds".into(),
        F::TypeAGlyph => "Tape un glyphe".into(),
        F::NoGlyphForChar { c } => format!("Pas de glyphe pour « {c} » dans cette police.").into(),
        F::GlyphName { label } => format!("Glyphe {label}").into(),
        F::GlyphsHeading {
            tab,
            count,
            width,
            height,
        } => format!("{tab} · {count} · {width}×{height}").into(),
        F::SheetZoomIn => "Glyphes plus grands".into(),
        F::SheetZoomOut => "Glyphes plus petits".into(),
        F::GlyphWindowTitle => "Caractères".into(),
        F::TabRecent => "Récents".into(),
        F::TabRecentNone => "Aucun glyphe utilisé pour l'instant".into(),
        F::TabTip { name, count } => match count {
            1 => format!("{name} : 1 glyphe").into(),
            count => format!("{name} : {count} glyphes").into(),
        },
        F::TabLetters => "Lettres".into(),
        F::TabDigits => "Chiffres".into(),
        F::TabPunctuation => "Ponctuation".into(),
        F::TabMath => "Maths".into(),
        F::TabArrows => "Flèches".into(),
        F::TabLines => "Traits".into(),
        F::TabBlocks => "Blocs".into(),
        F::TabGeometric => "Formes".into(),
        F::TabBraille => "Braille".into(),
        F::TabOther => "Autres".into(),
        F::TabMine => "Les miens".into(),
        F::TabAll => "Tous".into(),
        F::NewGlyph => "Nouveau glyphe".into(),
        F::SelectGlyph => "Choisissez un glyphe pour modifier ses pixels.".into(),
        F::GlyphCode { ch } => format!("{ch} · U+{:04X}", *ch as u32).into(),
        F::GlyphUses { count } => {
            format!("{count} utilisation{}", if *count > 1 { "s" } else { "" }).into()
        }
        F::EditsUpdate => "Les retouches s'appliquent partout où il sert dans le dessin.".into(),
        F::GlyphPixels => "Pixels du glyphe".into(),
        F::DrawErase => "Gauche : dessiner · Droit : effacer".into(),
        F::DuplicateGlyph => "Dupliquer le glyphe".into(),
        F::DuplicateGlyphHint => {
            "Crée une variante indépendante ; le dessin garde l'original.".into()
        }
        F::CharacterOptional => "Caractère (facultatif)".into(),
        F::LeaveEmpty => "Laissez vide pour un symbole de dessin sans caractère du clavier.".into(),
        F::CreateGlyph => "Créer le glyphe".into(),
        F::UnusableCharacter => "Utilisez un seul caractère imprimable, encore non attribué.".into(),
    }
}
