//! French messages of the errors of the lower crates.

use std::borrow::Cow;

use crate::{ErrorText, FormatKind, GifDefect, MirrorAxis};

pub(crate) fn errors(t: &ErrorText) -> Cow<'static, str> {
    use ErrorText as E;
    match t {
        E::BadCanvasSize { max } => format!("le canevas fait de 1 à {max} cases de côté").into(),
        E::NoLayer => "un document a besoin d'au moins un calque".into(),
        E::NoFrame => "un document a besoin d'au moins une image".into(),
        E::CelCount => "il faut un dessin par calque et par image".into(),
        E::BadBlocks => "les dessins des images ne forment pas une seule suite par calque".into(),
        E::TooManyCells {
            cells,
            limit,
            desktop_limit,
        } => format!(
            "trop de cases : {}",
            over_the_limit(*cells, *limit, *desktop_limit)
        )
        .into(),
        E::CelSize => "un dessin ne correspond pas à la taille du canevas".into(),
        E::UnknownGlyph { id } => format!("glyphe {id} inconnu").into(),
        E::UnknownColor { id } => format!("couleur {id} inconnue").into(),
        E::BadTag { index } => format!("l'étiquette {index} sort des images").into(),
        E::BadMirror => "un axe de symétrie est hors du canevas".into(),
        E::BadPicture => "une image fait au moins 1 pixel sur 1 et compte 4 octets par pixel".into(),
        E::BadPlacement {
            max_width,
            max_offset,
        } => format!(
            "une référence demande une opacité de 0 à 100, une largeur de 1 à {max_width} \
             pixels et une position à {max_offset} pixels au plus du coin"
        )
        .into(),
        E::BadGroups { max_depth } => format!(
            "un calque est plus profond que son groupe ne le permet, ou dans plus de {max_depth} groupes"
        )
        .into(),
        E::Outdated => "le dessin a changé depuis le calcul du calque".into(),
        E::BadCellSize { max } => format!("une case fait de 1 à {max} pixels de côté").into(),
        E::BadBitmapSize => "le dessin du glyphe ne correspond pas à la taille de case".into(),
        E::DuplicateId { id } => format!("le glyphe {id} est défini deux fois").into(),
        E::IdExhausted => "plus aucun identifiant de glyphe libre".into(),
        E::TooManyGlyphs { max } => format!("une police compte au plus {max} glyphes").into(),
        E::UnusableCharacter => "utilisez un caractère imprimable".into(),
        E::CharacterTaken { ch } => format!("un autre glyphe représente déjà {ch}").into(),
        E::NoSuchCel => "calque ou image introuvable".into(),
        E::OutOfBounds => "case hors du canevas".into(),
        E::BadCanvas => "le canevas ne correspond pas au document".into(),
        E::NoReference => "le dessin n'a pas de référence".into(),
        E::ColorInUse { id } => format!("la couleur {id} est encore utilisée").into(),
        E::TooManyCellsNotice {
            cells,
            limit,
            desktop_limit,
        } => format!(
            "Trop de cases : {}",
            over_the_limit(*cells, *limit, *desktop_limit)
        )
        .into(),
        E::LayerLocked => "Calque verrouillé : déverrouillez-le pour écrire".into(),
        E::PosedLayer => "Calque pivoté ou mis à l'échelle : cet outil le veut droit".into(),
        E::FilterGlyphMissing => "La police n'a plus ce glyphe : choisissez-en un autre".into(),
        E::FilterLayerLocked => {
            "Calque verrouillé ou groupe : choisissez un calque déverrouillé pour appliquer un filtre"
                .into()
        }
        E::EffectLimit { max } => format!("Un calque porte {max} effets au plus").into(),
        E::ApplyLayerLocked => "Un calque est verrouillé : déverrouillez-le pour appliquer l'effet".into(),
        E::ApplyEffectOff => "Effet désactivé : activez-le pour l'appliquer".into(),
        E::ApplyEffectNotFirst => "Seul le premier effet s'applique : placez-le en haut".into(),
        E::ApplyGroupHasEffects => {
            "Un calque du groupe a un effet actif : appliquez-le ou désactivez-le d'abord".into()
        }
        E::ApplyFontTrial => "Des polices sont à l'essai : appliquez ou annulez d'abord la police".into(),
        E::NoSuchFrame => "image introuvable".into(),
        E::BadScale { max } => format!("l'échelle va de 1 à {max}").into(),
        E::ExportTooLargeAtScaleOne => {
            "l'image serait trop grande même à l'échelle 1 ; prenez un canevas ou une police plus petits".into()
        }
        E::ExportTooLarge => "l'image serait trop grande ; baissez l'échelle".into(),
        E::EncodePng { message } => format!("échec de l'encodage PNG : {message}").into(),
        E::ExportFinished => "l'export est déjà terminé".into(),
        E::GifBadScale { max } => gif(format!("l'échelle va de 1 à {max}")),
        E::GifTooLarge => gif("image trop grande ; réduisez l'échelle ou la taille du canevas"),
        E::GifTooManyColorsTransparent => gif(
            "trop de couleurs pour un export exact : 255 couleurs opaques au plus par image avec transparence",
        ),
        E::GifTooManyColors => {
            gif("trop de couleurs pour un export exact : 256 couleurs au plus par image")
        }
        E::GifFileTooLarge => gif("fichier trop gros ; réduisez l'échelle ou la durée de l'animation"),
        E::GifOutOfMemory => gif("mémoire insuffisante ; réduisez l'échelle ou la taille du canevas"),
        E::GifPlaybackTooLarge => gif("fichier trop gros"),
        E::GifPlaybackSize => gif("image trop grande ou vide"),
        E::GifNoImages => gif("l'animation n'a aucune image"),
        E::GifUnsupportedDisposal => gif("mode d'effacement non pris en charge dans l'animation préparée"),
        E::GifOutsideCanvas => gif("image hors du canevas"),
        E::GifFinished => gif("export déjà terminé"),
        E::GifCodec { message } => gif(message),
        E::GifInternal { what } => gif(match what {
            GifDefect::LostState => "l'export a perdu son état",
            GifDefect::MissingFrame => "image manquante",
            GifDefect::RenderFailed => "impossible de rendre l'image",
            GifDefect::InvalidMemoryLimit => "limite de mémoire invalide",
            GifDefect::MissingPalette => "palette manquante",
            GifDefect::MissingTransparencyEntry => "entrée de transparence manquante",
            GifDefect::MissingExactColor => "couleur exacte manquante",
        }),
        E::Overflow => "fichier trop gros".into(),
        E::ImportInvalidOptions {
            max_cell,
            max_pixel_height,
        } => format!(
            "Choisissez des cases de 1 à {max_cell} pixels, une hauteur en pixels finie, supérieure à 0 et d'au plus {max_pixel_height}, et un seuil de 1 à 255."
        )
        .into(),
        E::ImportFileTooLarge { mib } => {
            format!("Le fichier de police dépasse la limite d'import de {mib} Mio.").into()
        }
        E::ImportInvalidFont => "Ce fichier n'est pas une police vectorielle valide et prise en charge.".into(),
        E::ImportNoCharacters => {
            "Cette police n'a aucun caractère Unicode pris en charge (hors caractères de contrôle).".into()
        }
        E::ImportTooManyGlyphs { limit } => {
            format!("La police dépasse la limite d'import de {limit} caractères.").into()
        }
        E::ImportResourceLimit => "La police dépasse une limite de ressources de l'import (64 Mi pixels, 1024 pixels par côté de trame, 8192 commandes de contour par glyphe, 4 Mi commandes en tout, 32 Ki parties de glyphe parcourues par glyphe, 16 Mi en tout, 64 Ki opérations charstring par glyphe, 32 Mi en tout, ou 64 tables de caractères). Essayez des cases plus petites ou une hauteur en pixels plus petite.".into(),
        E::ImportFinished => "Cet import est déjà terminé.".into(),
        E::NotAnImage => "Ce fichier n'est pas une image PNG, JPEG ou GIF.".into(),
        E::Unreadable { reason } => format!("Impossible de lire l'image : {reason}").into(),
        E::ReadAlready => "elle a déjà été lue".into(),
        E::ReadTooBig { mib } => format!("elle dépasse {mib} Mio").into(),
        E::ReadPixelBytes {
            bytes,
            width,
            height,
        } => format!("{bytes} octets de pixels ne forment pas une image de {width} sur {height} pixels")
            .into(),
        E::ReadNoMemory => "la mémoire ne suffit pas pour la lire".into(),
        E::ReadColorKind => "ses couleurs sont d'un type non pris en charge".into(),
        E::ReadHeader => "son en-tête est illisible".into(),
        E::ReadCutShort => "fin de fichier inattendue".into(),
        E::ReadJpegDamaged => "les données JPEG sont abîmées".into(),
        E::ReadNoScreen => "son écran n'a pas de taille".into(),
        E::ReadNoImage => "elle ne contient aucune image".into(),
        E::ReadCodec { message } => message.clone().into(),
        E::PictureBytes {
            bytes,
            width,
            height,
        } => format!(
            "{bytes} octets de pixels ne peuvent pas former une image de {width} sur {height} pixels"
        )
        .into(),
        E::PictureTooBig {
            width,
            height,
            max_side,
            max_pixels,
        } => format!(
            "{width} sur {height} pixels, c'est plus de {max_side} par côté ou {max_pixels} en tout"
        )
        .into(),
        E::ReferenceNotRgba => "l'image de référence doit être un PNG RGBA 8 bits".into(),
        E::ReferenceSide {
            max_side,
            max_pixels,
        } => format!(
            "l'image de référence dépasse {max_side} pixels de côté ou {max_pixels} pixels en tout"
        )
        .into(),
        E::ReferenceDamaged { detail } => {
            format!("l'image de référence est abîmée : {detail}").into()
        }
        E::ReferenceEndsEarly => {
            "l'image de référence est abîmée : elle s'arrête avant sa dernière ligne".into()
        }
        E::ReferenceRowWidth => {
            "l'image de référence est abîmée : une ligne n'a pas la largeur de l'image".into()
        }
        E::TooManyPixels { millions } => format!(
            "L'image est trop grande : elle dépasse {millions} millions de pixels. Réduisez-la d'abord."
        )
        .into(),
        E::ReferenceTooLarge { mib } => {
            format!("l'image de référence dépasse {mib} Mio").into()
        }
        E::TooManyFrames { max } => {
            format!("Ce GIF a trop d'images à convertir ({max} au plus).").into()
        }
        E::AnimationTooLarge => "Ce GIF est trop gros pour être converti.".into(),
        E::FormatLine { line, message } => format!("ligne {line} : {message}").into(),
        E::FileUnexpectedEnd => "fin de fichier inattendue".into(),
        E::FileExpected { keyword } => format!("`{keyword}` attendu").into(),
        E::FileValueCount { keyword, count } => format!(
            "`{keyword}` prend {count} {}",
            if *count > 1 { "valeurs" } else { "valeur" }
        )
        .into(),
        E::FileBadNumber { text } => format!("`{text}` n'est pas un nombre valide").into(),
        E::FileTrailing => "contenu inattendu à la fin du fichier".into(),
        E::FileNotOfKind { kind } => {
            format!("ce n'est pas un fichier de {} Asciitect", kind_noun(*kind)).into()
        }
        E::FileNeedsNewer { kind, version } => format!(
            "ce fichier de {} demande une version plus récente d'Asciitect (format {version})",
            kind_noun(*kind)
        )
        .into(),
        E::FileAlreadyRead { kind } => {
            format!("le fichier de {} a déjà été lu", kind_noun(*kind)).into()
        }
        E::FileBadCharacter { text } => format!("`{text}` n'est pas un caractère valide").into(),
        E::FileGlyphRow { width } => {
            format!("une ligne de glyphe doit compter {width} caractères `.` ou `#`").into()
        }
        E::FileBadColor { text } => format!("`{text}` n'est pas une couleur").into(),
        E::FileCellShape { text } => {
            format!("forme de case « {text} » inconnue : native ou square attendu").into()
        }
        E::FileMirrorSyntax { axis, text } => format!(
            "l'axe de symétrie {} « {text} » n'est pas une position en demi-cases ni -",
            axis_noun(*axis)
        )
        .into(),
        E::FileMirrorOutside { axis, place, max } => format!(
            "l'axe de symétrie {} {place} est hors du canevas : attendu de 1 à {max}",
            axis_noun(*axis)
        )
        .into(),
        E::FileExpectedLayer => {
            "`layer <visible|hidden> <unlocked|locked> <name>` attendu".into()
        }
        E::FileExpectedTag => "`tag <from> <to> <name>` attendu".into(),
        E::FileGroupState { text } => {
            format!("état de groupe « {text} » inconnu : open ou closed attendu").into()
        }
        E::FileMotionProperty { text } => format!(
            "propriété « {text} » inconnue : position, anchor, scale, rotation ou opacity attendu"
        )
        .into(),
        E::FileMotionCurve { text } => format!(
            "courbe « {text} » inconnue : linear, ease-in, ease-out, ease-in-out ou hold attendu"
        )
        .into(),
        E::FileMotionValue { text } => format!("« {text} » n'est pas une valeur possible pour cette propriété").into(),
        E::FileMotionOrder => {
            "les lignes de mouvement vont par propriété (position, anchor, scale, rotation, opacity), une valeur d'abord, puis des clés sur des images croissantes"
                .into()
        }
        E::FileMotionFrame { frame, frames } => {
            format!("une clé sur l'image {frame}, mais le fichier a {frames} images").into()
        }
        E::FileEffectLine { text } => {
            format!("« {text} » n'est pas `effect <id> <on|off>`").into()
        }
        E::FileEffectParam { text } => {
            format!("« {text} » n'est pas un réglage possible pour cet effet").into()
        }
        E::FileEffectOrder => {
            "les réglages d'effet vont dans l'ordre, une valeur d'abord, puis des clés sur des images croissantes".into()
        }
        E::FileExpectedCel { layer, frame } => format!("`cel {layer} {frame}` attendu").into(),
        E::FileCellCount { expected, found } => {
            format!("{expected} cases attendues, {found} trouvées").into()
        }
        E::FileBadCell { token } => format!("case `{token}` invalide").into(),
        E::FileVisibility { text } => {
            format!("visibilité « {text} » inconnue : visible ou hidden attendu").into()
        }
        E::FileOpacity => "l'opacité de la référence va de 0 à 100".into(),
        E::FileReferenceWidth { max } => {
            format!("la largeur de la référence va de 1 à {max} pixels").into()
        }
        E::FileReferencePosition { max } => format!(
            "la position de la référence est à {max} pixels au plus du coin"
        )
        .into(),
        E::FileImageTooLong => "l'image est plus longue que ne l'annonce la ligne `png`".into(),
        E::FileExpectedBase64 => "ligne de texte base64 attendue".into(),
        E::FileImagePadding => "`=` termine l'image : seule sa dernière ligne est complétée".into(),
        E::FigNotFont => "Ce n'est pas une police FIGlet.".into(),
        E::FigCompressed => "Cette police FIGlet est compressée : décompressez-la d'abord.".into(),
        E::FigNotUtf8 => "Cette police TOIlet n'est pas en UTF-8 valide.".into(),
        E::FigBadHeader => "en-tête FIGlet invalide".into(),
        E::FigNoEndMark => "une ligne de caractère n'a pas de marque de fin".into(),
        E::FigBadCode { text } => format!("`{text}` n'est pas un code de caractère valide").into(),
        E::ConvertNoFrame => "Le fichier ne contient aucune image.".into(),
        E::ConvertFrameSize => "Impossible de lire l'image.".into(),
        E::ConvertEmptyGrid => "Le dessin n'a aucune case.".into(),
        E::ConvertTooLarge => "Ce dessin est trop grand pour être converti.".into(),
        E::RenderOutsideCanvas => "le rectangle sort du canevas".into(),
        E::RenderEmpty => "l'image n'aurait aucun pixel".into(),
        E::RenderTooLarge => "l'image serait trop grande".into(),
        E::RenderOutOfMemory => "mémoire insuffisante pour l'image".into(),
    }
}

/// The noun after « fichier de » in a message about a file of this kind.
fn kind_noun(kind: FormatKind) -> &'static str {
    match kind {
        FormatKind::Project => "projet",
        FormatKind::Font => "police",
    }
}

fn axis_noun(axis: MirrorAxis) -> &'static str {
    match axis {
        MirrorAxis::Vertical => "vertical",
        MirrorAxis::Horizontal => "horizontal",
    }
}

/// A GIF message: the same prefix on each.
fn gif(rest: impl std::fmt::Display) -> Cow<'static, str> {
    format!("GIF : {rest}").into()
}

/// The end of the message that refuses a drawing of `cells` cells under `limit`, which the error
/// and the notice each start in their own way. `desktop_limit` is set where the desktop app
/// allows more, and the message says so.
fn over_the_limit(cells: u64, limit: u64, desktop_limit: Option<u64>) -> String {
    let hint = match desktop_limit {
        Some(desktop) => format!(" ; l'application de bureau en permet {}", grouped(desktop)),
        None => String::new(),
    };
    format!(
        "{} dépasse la limite de {} (calques × images × largeur × hauteur){hint}",
        grouped(cells),
        grouped(limit)
    )
}

/// `number` with a no-break space between each group of three digits, as French writes it:
/// `52 428 800`.
pub(super) fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len());
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push('\u{a0}');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::grouped;

    #[test]
    fn numbers_are_grouped_by_thousands() {
        for (number, text) in [
            (0, "0"),
            (7, "7"),
            (999, "999"),
            (1_000, "1\u{a0}000"),
            (20_000_000, "20\u{a0}000\u{a0}000"),
            (52_428_800, "52\u{a0}428\u{a0}800"),
            (
                u64::MAX,
                "18\u{a0}446\u{a0}744\u{a0}073\u{a0}709\u{a0}551\u{a0}615",
            ),
        ] {
            assert_eq!(grouped(number), text);
        }
    }
}
