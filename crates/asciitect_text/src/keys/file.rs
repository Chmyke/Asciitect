//! Texts of files, start-up, recovery and the browser: file names, file dialogs, the window
//! title, failure messages, backups.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the files, the start-up, the recovery of work or the browser page.
#[derive(Debug, Clone, PartialEq)]
pub enum FileText {
    // The program.
    /// The name of the program, as the window is first titled.
    AppName,
    /// The title of the window: the drawing's name, then the program's.
    WindowTitle {
        name: String,
    },
    // File names.
    /// A file that cannot be read as text, as the desktop's own file read words it.
    NotUtf8,
    EnterAName,
    NameForbiddenChars,
    /// Also the reason the font library gives for a font name Windows keeps.
    NameReservedByWindows,
    // File dialogs.
    NoFileDialog,
    FilterProject,
    FilterPng,
    FilterGif,
    FilterText,
    FilterFont,
    FilterAsciifont,
    FilterImages,
    RefusingOverwriteProject,
    RefusingOverwriteWithFont,
    // The browser.
    ProjectFile,
    FontFile,
    ImageFile,
    /// A file above the limit of its kind; `noun` is the key that names the kind.
    FileTooLarge {
        noun: Box<FileText>,
        mib: u64,
    },
    BrowserCouldNotRead,
    DownloadNotStarted {
        name: String,
    },
    UnsavedChanges,
    BrowserKeepsNoBackup,
    BrowserBackupUnreadable {
        error: String,
    },
    BackupGone,
    // Reading and writing in the background.
    CouldNotStartExport {
        error: String,
    },
    CouldNotStartReadingFile {
        name: String,
        error: String,
    },
    CouldNotStartReadingImage {
        error: String,
    },
    // Backups.
    BackupFailed {
        problem: String,
    },
    CouldNotRemoveBackup {
        error: String,
    },
    NotAnEarlierBackup,
    InvalidBackupName,
    BackupGatePoisoned,
    BackupOwnerMissing,
    BackupDirectoryMissing,
    BackupWorkerPanicked,
    // Settings.
    SettingsFromNewerVersion,
    // Failure messages.
    CannotStartTitle,
    StoppedTitle,
    /// No window on Linux: the window system or the graphics driver.
    WindowFailureOnLinux {
        details: String,
    },
    /// No window for want of OpenGL, off Linux.
    WindowFailureGraphics {
        details: String,
    },
    CannotOpenWindow {
        details: String,
    },
    CouldNotStart {
        details: String,
    },
    StoppedInternalError {
        details: String,
    },
    UnknownError,
    /// A panic's message and where it was raised.
    PanicAt {
        text: String,
        location: String,
    },
}

impl Phrase for FileText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::file(self),
            Lang::Fr => fr::file(self),
        }
    }
}

crate::phrase_display!(FileText);
