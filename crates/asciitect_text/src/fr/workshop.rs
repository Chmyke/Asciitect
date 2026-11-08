//! French texts of the conversion workshop.

use std::borrow::Cow;

use crate::WorkshopText;

/// The plural `s` of a French word: none for 0 and 1.
fn s(n: u64) -> &'static str {
    if n > 1 { "s" } else { "" }
}

pub(crate) fn workshop(t: &WorkshopText) -> Cow<'static, str> {
    use WorkshopText as T;
    match t {
        T::Title => "Convertir une image".into(),
        T::ClickHelp => {
            "Cliquez sur une case pour remplacer toutes les cases de la même nuance".into()
        }
        T::Converting { done, total } => format!("Conversion\u{2026} {done} / {total}").into(),
        T::CellsShareShade { cells } => {
            format!("{cells} case{} de cette nuance", s(*cells as u64)).into()
        }
        T::ImageOf { shown, images } => format!("Image {shown} sur {images}").into(),
        T::ResultLine { name, added } => {
            let p = s(*added as u64);
            format!(
                "Résultat : un nouveau calque « {name} », {added} couleur{} ajoutée{} à la palette",
                p, p
            )
            .into()
        }
        T::CompareHold => "Maintenir pour comparer avec l'image".into(),
        T::Seed => "Graine".into(),
        T::Shuffle => "Mélanger".into(),
        T::WhatApply => "écrit la conversion dans le dessin".into(),
        T::WhatCancel => "ferme sans convertir".into(),
        T::WhatCompare => "montre l'image tant qu'on appuie".into(),
        T::WhatEditGlyphs => "les glyphes que la conversion peut prendre".into(),
        T::WhatShuffle => "essaie d'autres réglages au hasard".into(),
        T::WhatShape => "des glyphes qui suivent les formes".into(),
        T::WhatDensity => "des glyphes aussi sombres que l'image".into(),
        T::WhatEdges => "des traits le long des contours".into(),
        T::WhatBlocks => "des glyphes pleins, comme des pixels".into(),
        T::WhatDrawingPalette => "les couleurs du dessin".into(),
        T::WhatFromImage => "des couleurs prises dans l'image".into(),
        T::WhatLock => "garde cette section telle quelle au mélange".into(),
        T::WhatBan => "la conversion n'utilise jamais ce glyphe".into(),
        T::WhatFavourite => "la conversion préfère ce glyphe".into(),
        T::LockSection { section } => format!("Verrouiller {section}").into(),
        T::NoBlocks => "Cette police n'a pas de glyphes de blocs.".into(),
        T::EditGlyphs => "Modifier\u{2026}".into(),
        T::SectionMethod => "MÉTHODE".into(),
        T::SectionSize => "TAILLE".into(),
        T::SectionImage => "IMAGE".into(),
        T::SectionGlyphs => "GLYPHES".into(),
        T::SectionColours => "COULEURS".into(),
        T::SectionDither => "TRAMAGE".into(),
        T::MethodShape => "Forme".into(),
        T::MethodDensity => "Densité".into(),
        T::MethodEdges => "Contours".into(),
        T::MethodBlocks => "Blocs".into(),
        T::EdgeThreshold => "Seuil des contours".into(),
        T::Brightness => "Luminosité".into(),
        T::Contrast => "Contraste".into(),
        T::Gamma => "Gamma".into(),
        T::Sharpen => "Netteté".into(),
        T::DetailTexture => "Détail \u{2194} Texture".into(),
        T::Count => "Nombre".into(),
        T::Dither => "Tramage".into(),
        T::Variants => "Variantes".into(),
        T::DrawingPalette => "Palette du dessin".into(),
        T::FromImage => "De l'image".into(),
        T::SizeLine {
            cols,
            rows,
            square,
            cell_w,
            cell_h,
        } => {
            let pitch = if *square { "carré" } else { "natif" };
            format!("{cols} \u{d7} {rows} cases \u{b7} pas {pitch} {cell_w}\u{d7}{cell_h}").into()
        }
        T::GlyphAllowed => "autorisé".into(),
        T::GlyphBanned => "banni".into(),
        T::GlyphFavourite => "favori".into(),
        T::GlyphInRamp => "dans la gamme".into(),
        T::GlyphOutOfRamp => "hors de la gamme".into(),
        T::GlyphsInRamp { count } => {
            format!("{count} glyphe{} dans la gamme", s(*count as u64)).into()
        }
        T::GlyphsSummary {
            allowed,
            banned,
            favourite,
        } => format!(
            "{allowed} autorisé{} \u{b7} {banned} banni{} \u{b7} {favourite} favori{}",
            s(*allowed as u64),
            s(*banned as u64),
            s(*favourite as u64)
        )
        .into(),
        T::SelectedShade => "NUANCE CHOISIE".into(),
        T::GlyphBestMatches => "GLYPHE \u{b7} MEILLEURS D'ABORD".into(),
        T::ForegroundNearby => "ENCRE \u{b7} COULEURS VOISINES".into(),
        T::BackgroundNearby => "FOND \u{b7} COULEURS VOISINES".into(),
        T::Replacements => "REMPLACEMENTS".into(),
        T::RulesNote => {
            "Chacun s'annule seul. Ils restent valables quand les curseurs bougent.".into()
        }
        T::ShadeOn { glyph, background } => format!("« {glyph} » sur #{background}").into(),
        T::ShadeInk { ink, cells } => {
            format!("encre #{ink} \u{b7} {cells} case{}", s(*cells as u64)).into()
        }
        T::Empty => "Vide".into(),
        T::GlyphTile { glyph, current } => {
            let state = if *current { "actuel" } else { "remplacer" };
            format!("Glyphe {glyph} \u{b7} {state}").into()
        }
        T::Swatch {
            background,
            hex,
            current,
        } => {
            let side = if *background { "Fond" } else { "Encre" };
            let current = if *current { " \u{b7} actuelle" } else { "" };
            format!("{side} #{hex}{current}").into()
        }
        T::BanGlyph => "Bannir le glyphe".into(),
        T::FavouriteGlyph => "Glyphe favori".into(),
        T::RuleCells { cells } => format!("{cells} case{}", s(u64::from(*cells))).into(),
        T::RemoveRule { place } => format!("Retirer la règle {place}").into(),
        T::PastedImage => "Image collée".into(),
        T::TooLarge { most } => {
            format!("Ce dessin est trop grand pour être converti (au plus {most} cases à ce pas).")
                .into()
        }
        T::CouldNotStart { error } => {
            format!("Impossible de lancer la conversion : {error}").into()
        }
        T::ConversionLost => "La conversion s'est arrêtée de façon inattendue.".into(),
    }
}
