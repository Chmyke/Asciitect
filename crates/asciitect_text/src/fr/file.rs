//! French texts of the files, the start-up, the recovery of work and the browser page.

use std::borrow::Cow;

use crate::FileText;

pub(crate) fn file(t: &FileText) -> Cow<'static, str> {
    use FileText as F;
    match t {
        F::AppName => "Asciitect".into(),
        F::WindowTitle { name } => format!("{name} - Asciitect").into(),
        F::NotUtf8 => "le flux ne contenait pas d'UTF-8 valide".into(),
        F::EnterAName => "Saisissez un nom.".into(),
        F::NameForbiddenChars => {
            "Un nom ne peut contenir aucun de ces caractères : \\ / : * ? \" < > |".into()
        }
        F::NameReservedByWindows => "Ce nom est réservé par Windows : choisissez-en un autre.".into(),
        F::NoFileDialog => {
            "Aucune fenêtre de fichiers n'a pu s'ouvrir. Installez xdg-desktop-portal ou zenity, puis réessayez."
                .into()
        }
        F::FilterProject => "Projet Asciitect".into(),
        F::FilterPng => "Image PNG".into(),
        F::FilterGif => "Animation GIF".into(),
        F::FilterText => "Texte brut".into(),
        F::FilterFont => "Police".into(),
        F::FilterAsciifont => "Police Asciitect".into(),
        F::FilterImages => "Images".into(),
        F::RefusingOverwriteProject => "refus d'écraser un projet".into(),
        F::RefusingOverwriteWithFont => "Refus d'écraser un projet avec une police.".into(),
        F::ProjectFile => "Fichier de projet".into(),
        F::FontFile => "Fichier de police".into(),
        F::ImageFile => "Fichier image".into(),
        F::FileTooLarge { noun, mib } => {
            format!("{noun} trop volumineux : la limite est de {mib} Mio.").into()
        }
        F::BrowserCouldNotRead => "le navigateur n'a pas pu lire le fichier".into(),
        F::DownloadNotStarted { name } => {
            format!("{name} : le navigateur n'a pas pu lancer le téléchargement").into()
        }
        F::UnsavedChanges => "Asciitect a des modifications non enregistrées.".into(),
        F::BrowserKeepsNoBackup => "ce navigateur ne garde aucune copie de secours".into(),
        F::BrowserBackupUnreadable { error } => {
            format!("La copie de secours du navigateur est illisible : {error}").into()
        }
        F::BackupGone => "Cette copie de secours n'est plus disponible.".into(),
        F::CouldNotStartExport { error } => format!("Impossible de lancer l'export : {error}").into(),
        F::CouldNotStartReadingFile { name, error } => {
            format!("Impossible de commencer la lecture de {name} : {error}").into()
        }
        F::CouldNotStartReadingImage { error } => {
            format!("Impossible de commencer la lecture de l'image : {error}").into()
        }
        F::BackupFailed { problem } => {
            format!("La copie de secours automatique a échoué : {problem}").into()
        }
        F::CouldNotRemoveBackup { error } => {
            format!("Impossible de supprimer une copie de secours : {error}").into()
        }
        F::NotAnEarlierBackup => "pas une copie de secours antérieure".into(),
        F::InvalidBackupName => "nom de copie de secours invalide".into(),
        F::BackupGatePoisoned => "verrou des copies de secours corrompu".into(),
        F::BackupOwnerMissing => "propriétaire des copies de secours introuvable".into(),
        F::BackupDirectoryMissing => "dossier des copies de secours introuvable".into(),
        F::BackupWorkerPanicked => "la tâche des copies de secours a planté".into(),
        F::SettingsFromNewerVersion => {
            "les réglages ont été écrits par une version plus récente".into()
        }
        F::CannotStartTitle => "Asciitect ne peut pas démarrer".into(),
        F::StoppedTitle => "Asciitect s'est arrêté".into(),
        F::WindowFailureOnLinux { details } => format!(
            "Asciitect n'a pas pu ouvrir sa fenêtre.\n\
             \u{2022} Lancez-le dans une session graphique : WAYLAND_DISPLAY ou DISPLAY doit être \
             défini. Par SSH, utilisez l'écran de l'ordinateur lui-même, ou transférez l'affichage \
             avec ssh -X.\n\
             \u{2022} Vérifiez les pilotes graphiques : il faut OpenGL 2.0 ou plus récent. Installez \
             ou mettez à jour Mesa (les pilotes libres) ou le pilote de votre carte graphique.\n\n\
             Détails : {details}"
        )
        .into(),
        F::WindowFailureGraphics { details } => format!(
            "Votre ordinateur n'a pas pu ouvrir la fenêtre d'Asciitect : il faut un pilote \
             graphique avec OpenGL 2.0 ou plus récent.\n\
             \u{2022} Mettez à jour le pilote de votre carte graphique.\n\
             \u{2022} Si vous passez par le Bureau à distance, lancez Asciitect sur l'ordinateur \
             lui-même.\n\n\
             Détails : {details}"
        )
        .into(),
        F::CannotOpenWindow { details } => {
            format!("Asciitect n'a pas pu ouvrir sa fenêtre.\n\nDétails : {details}").into()
        }
        F::CouldNotStart { details } => {
            format!("Asciitect n'a pas pu démarrer.\n\nDétails : {details}").into()
        }
        F::StoppedInternalError { details } => format!(
            "Asciitect s'est arrêté à cause d'une erreur interne.\n\
             Si votre dessin avait des modifications non enregistrées, Asciitect proposera de les \
             récupérer au prochain démarrage (les dernières secondes peuvent manquer).\n\n\
             Détails : {details}"
        )
        .into(),
        F::UnknownError => "erreur inconnue".into(),
        F::PanicAt { text, location } => format!("{text} à {location}").into(),
    }
}
