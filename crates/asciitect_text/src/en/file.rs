//! English texts of the files, the start-up, the recovery of work and the browser page.

use std::borrow::Cow;

use crate::FileText;

pub(crate) fn file(t: &FileText) -> Cow<'static, str> {
    use FileText as F;
    match t {
        F::AppName => "Asciitect".into(),
        F::WindowTitle { name } => format!("{name} - Asciitect").into(),
        F::NotUtf8 => "stream did not contain valid UTF-8".into(),
        F::EnterAName => "Enter a name.".into(),
        F::NameForbiddenChars => "A name cannot contain any of these: \\ / : * ? \" < > |".into(),
        F::NameReservedByWindows => "This name is reserved by Windows: choose another.".into(),
        F::NoFileDialog => {
            "No file dialog could open. Install xdg-desktop-portal or zenity, then try again."
                .into()
        }
        F::FilterProject => "Asciitect project".into(),
        F::FilterPng => "PNG image".into(),
        F::FilterGif => "GIF animation".into(),
        F::FilterText => "Plain text".into(),
        F::FilterFont => "Font".into(),
        F::FilterAsciifont => "Asciitect font".into(),
        F::FilterImages => "Images".into(),
        F::RefusingOverwriteProject => "refusing to overwrite a project".into(),
        F::RefusingOverwriteWithFont => "Refusing to overwrite a project with a font.".into(),
        F::ProjectFile => "Project file".into(),
        F::FontFile => "Font file".into(),
        F::ImageFile => "Image file".into(),
        F::FileTooLarge { noun, mib } => format!("{noun} exceeds the {mib} MiB limit.").into(),
        F::BrowserCouldNotRead => "the browser could not read the file".into(),
        F::DownloadNotStarted { name } => {
            format!("{name}: the browser could not start the download").into()
        }
        F::UnsavedChanges => "Asciitect has unsaved changes.".into(),
        F::BrowserKeepsNoBackup => "this browser keeps no backup".into(),
        F::BrowserBackupUnreadable { error } => {
            format!("The browser's backup cannot be read: {error}").into()
        }
        F::BackupGone => "This backup is no longer available.".into(),
        F::CouldNotStartExport { error } => format!("Could not start the export: {error}").into(),
        F::CouldNotStartReadingFile { name, error } => {
            format!("Could not start reading {name}: {error}").into()
        }
        F::CouldNotStartReadingImage { error } => {
            format!("Could not start reading the image: {error}").into()
        }
        F::BackupFailed { problem } => format!("Automatic backup failed: {problem}").into(),
        F::CouldNotRemoveBackup { error } => format!("Could not remove a backup: {error}").into(),
        F::NotAnEarlierBackup => "not an earlier backup".into(),
        F::InvalidBackupName => "invalid backup name".into(),
        F::BackupGatePoisoned => "backup gate poisoned".into(),
        F::BackupOwnerMissing => "backup owner missing".into(),
        F::BackupDirectoryMissing => "backup directory missing".into(),
        F::BackupWorkerPanicked => "backup worker panicked".into(),
        F::SettingsFromNewerVersion => "the settings were written by a newer version".into(),
        F::CannotStartTitle => "Asciitect can't start".into(),
        F::StoppedTitle => "Asciitect stopped".into(),
        F::WindowFailureOnLinux { details } => format!(
            "Asciitect could not open its window.\n\
             \u{2022} Start it inside a graphical session: WAYLAND_DISPLAY or DISPLAY must be \
             set. Over SSH, use the computer's own screen, or forward the display with \
             ssh -X.\n\
             \u{2022} Check the graphics drivers: it needs OpenGL 2.0 or later. Install or \
             update Mesa (the open-source drivers) or the driver of your graphics card.\n\n\
             Details: {details}"
        )
        .into(),
        F::WindowFailureGraphics { details } => format!(
            "Your computer could not open Asciitect's window: it needs a graphics driver \
             with OpenGL 2.0 or later.\n\
             \u{2022} Update your graphics card driver.\n\
             \u{2022} If you are using Remote Desktop, start Asciitect on the computer itself.\n\n\
             Details: {details}"
        )
        .into(),
        F::CannotOpenWindow { details } => {
            format!("Asciitect could not open its window.\n\nDetails: {details}").into()
        }
        F::CouldNotStart { details } => {
            format!("Asciitect could not start.\n\nDetails: {details}").into()
        }
        F::StoppedInternalError { details } => format!(
            "Asciitect stopped because of an internal error.\n\
             If your drawing had unsaved changes, Asciitect will offer to recover them the next \
             time it starts (the last few seconds may be missing).\n\n\
             Details: {details}"
        )
        .into(),
        F::UnknownError => "unknown error".into(),
        F::PanicAt { text, location } => format!("{text} at {location}").into(),
    }
}
