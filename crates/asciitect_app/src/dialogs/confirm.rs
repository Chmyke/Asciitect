//! ROLE: The questions asked before something is lost for good: a file another program changed,
//! a file that already has the name, and the backups of unsaved work.
//! INVARIANTS: Each dialog only collects the answer; the window does what it means. Cancel, Back
//! and Escape never write or delete anything.

use std::path::PathBuf;

use asciitect_text::{DialogText, Phrase};
use eframe::egui::Ui;

use super::{Answer, Choice, buttons};
#[cfg(not(target_arch = "wasm32"))]
use super::{Pending, Purpose};

/// The save that would erase what another program wrote in the file: replace it, choose another
/// file, or give up. `name` is the file's name, and `then` what goes on once the drawing is
/// saved, which only Replace and a file chosen carry on with.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn changed_on_disk(ui: &mut Ui, name: &str, then: Option<Pending>) -> Option<Answer> {
    ui.heading(DialogText::FileChangedOnDisk.show());
    ui.label(
        DialogText::FileChangedBy {
            name: name.to_owned(),
        }
        .show(),
    );
    match buttons(ui, &[Choice::Replace, Choice::SaveAs, Choice::Cancel])? {
        Choice::Replace => Some(Answer::ReplaceChanged { then }),
        Choice::SaveAs => Some(Answer::SaveElsewhere { then }),
        _ => Some(Answer::Cancel),
    }
}

/// The file at `path` exists, and the person never saw its name with the extension added.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn replace_existing(
    ui: &mut Ui,
    path: &std::path::Path,
    purpose: &Purpose,
) -> Option<Answer> {
    ui.heading(
        DialogText::ReplaceName {
            name: crate::files::file_name_of(path).to_string(),
        }
        .show(),
    );
    ui.label(DialogText::FileAlreadyExists.show());
    match buttons(ui, &[Choice::Replace, Choice::Cancel])? {
        Choice::Replace => Some(Answer::ReplaceExisting {
            path: path.to_owned(),
            purpose: purpose.clone(),
        }),
        _ => Some(Answer::Cancel),
    }
}

/// Deleting the backups cannot be undone: the person is asked again, and Back leaves them where
/// they are. The words are those a page uses for its own copy of the work.
pub(super) fn discard_backups(ui: &mut Ui, files: &[PathBuf]) -> Option<Answer> {
    let (title, warning) = if files.len() == 1 {
        (DialogText::DiscardTheBackup, DialogText::CannotBeRecovered)
    } else {
        (
            DialogText::DiscardBackupsQuestion { count: files.len() },
            DialogText::TheyCannotBeRecovered,
        )
    };
    ui.heading(title.show());
    ui.label(warning.show());
    match buttons(ui, &[Choice::DiscardBackups, Choice::Back])? {
        Choice::DiscardBackups => Some(Answer::DiscardBackups(files.to_vec())),
        _ => Some(Answer::KeepBackups(files.to_vec())),
    }
}
