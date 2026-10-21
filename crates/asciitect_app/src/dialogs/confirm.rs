//! ROLE: The questions asked before something is lost for good: a file another program changed,
//! a file that already has the name, and the backups of unsaved work.
//! INVARIANTS: Each dialog only collects the answer; the window does what it means. Cancel, Back
//! and Escape never write or delete anything.

use std::path::PathBuf;

use eframe::egui::Ui;

use super::{Answer, buttons};
#[cfg(not(target_arch = "wasm32"))]
use super::{Pending, Purpose};

/// The save that would erase what another program wrote in the file: replace it, choose another
/// file, or give up. `name` is the file's name, and `then` what goes on once the drawing is
/// saved, which only Replace and a file chosen carry on with.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn changed_on_disk(ui: &mut Ui, name: &str, then: Option<Pending>) -> Option<Answer> {
    ui.heading("The file changed on disk");
    ui.label(format!(
        "Another program changed {name} after Asciitect last opened or saved it."
    ));
    match buttons(ui, &["Replace", "Save as…", "Cancel"])? {
        "Replace" => Some(Answer::ReplaceChanged { then }),
        "Save as…" => Some(Answer::SaveElsewhere { then }),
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
    ui.heading(format!("Replace {}?", crate::files::file_name_of(path)));
    ui.label("A file with this name already exists in this folder.");
    match buttons(ui, &["Replace", "Cancel"])? {
        "Replace" => Some(Answer::ReplaceExisting {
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
        (
            "Discard the backup?".to_owned(),
            "It cannot be recovered afterwards.",
        )
    } else {
        (
            format!("Discard {} backups?", files.len()),
            "They cannot be recovered afterwards.",
        )
    };
    ui.heading(title);
    ui.label(warning);
    match buttons(ui, &["Discard backups", "Back"])? {
        "Discard backups" => Some(Answer::DiscardBackups(files.to_vec())),
        _ => Some(Answer::KeepBackups(files.to_vec())),
    }
}
