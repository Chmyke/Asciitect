//! Texts of the dialogs: new document, export, unsaved changes, backups, file conflicts, the
//! help window and the long jobs that make the window wait.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of a modal dialog.
#[derive(Debug, Clone, PartialEq)]
pub enum DialogText {
    // New document.
    NewDocument,
    Columns,
    Rows,
    Create,
    // Export.
    FileExportDesktopOnly,
    ExportPng,
    ExportGif,
    ExportText,
    FormatPng,
    FormatGif,
    FormatTxt,
    Scale,
    ExportPixels { width: u64, height: u64 },
    ImageTooLarge,
    Export,
    PreviewUnavailable,
    PngPreview,
    // GIF export and preview.
    GifPreparationAlreadyFinished,
    Loop,
    Bytes { count: usize },
    ExactPixels,
    TimingAdjusted,
    PreparingGifProgress { done: u32, total: u32 },
    PreparingGif,
    CouldNotStartGifExport { error: String },
    GifPreparationCouldNotFinish,
    Play,
    Pause,
    Restart,
    WhatCreate,
    WhatCancel,
    WhatSaveChanges,
    WhatDiscardChanges,
    WhatOk,
    WhatRecover,
    WhatDiscardBackups,
    WhatLater,
    WhatBack,
    WhatReplace,
    WhatSaveAs,
    WhatClose,
    WhatExport,
    WhatFormatPng,
    WhatFormatGif,
    WhatFormatTxt,
    WhatDownload,
    WhatLanguage,
    WhatPlayPreview,
    WhatPausePreview,
    WhatRestart,
    WhatStopWork,
    GifPreview,
    // Text export.
    CharactersOnly,
    ReadersSeeOwnFont,
    GlyphsWithoutCharacter { cells: usize, written_as: char },
    NoCharactersEmptyFile,
    // Unsaved changes and saving.
    UnsavedChanges,
    SaveChangesTo { name: String },
    SaveChanges,
    DiscardChanges,
    SaveDrawing,
    Download,
    // Failures and waiting.
    SomethingWentWrong,
    WaitingForFileDialog,
    ExportingPng,
    OpeningProject,
    // Backups.
    RecoverUnsavedWork,
    ClosedBeforeSaved,
    BackupsFound { count: usize },
    Recover,
    DiscardBackups,
    Later,
    Back,
    DiscardTheBackup,
    DiscardBackupsQuestion { count: usize },
    CannotBeRecovered,
    TheyCannotBeRecovered,
    BrowserKeptOneBackup,
    BrowserKeptBackups { count: usize },
    BackupIsSafetyNet,
    // A file changed or present.
    FileChangedOnDisk,
    FileChangedBy { name: String },
    Replace,
    SaveAsEllipsis,
    ReplaceName { name: String },
    FileAlreadyExists,
    // Settings: the row of the language.
    Language,
    // Settings: the unit the timeline shows and takes the duration of a frame in.
    FrameDuration,
    UnitMilliseconds,
    UnitFps,
    WhatDurationUnit,
    // Help.
    Shortcuts,
    SearchShortcuts,
    NoShortcutMatches,
    MouseRightButton,
    MouseRightButtonDoes,
    MouseRightClickTool,
    MouseRightClickToolDoes,
    MouseAndCanvas,
    Timeline,
    Credits,
    AppVersion { version: String },
    // What's new: the title of a release and the mark of each of its items.
    ReleaseTitle { version: String, date: String },
    ReleaseNew,
    ReleaseFixed,
    ReleaseQuiet,
}

impl Phrase for DialogText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::dialogs(self),
            Lang::Fr => fr::dialogs(self),
        }
    }
}

crate::phrase_display!(DialogText);
