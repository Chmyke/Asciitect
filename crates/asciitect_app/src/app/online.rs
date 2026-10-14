//! The steps of the browser version: asking the page for a file and acting on it when it
//! arrives. The page is the `Browser` interface, so the desktop replays all of it with a
//! stand-in.

use std::path::PathBuf;

use super::App;
use crate::browser::{Arrival, FileKind, MAX_FILE_BYTES, PickedFile};
use crate::editor::Editor;

impl App {
    /// Asks the browser for a file of `kind`. The file comes back later, through `receive`; a
    /// cancelled chooser sends nothing.
    pub(super) fn ask_for_file(&mut self, kind: FileKind) {
        if let Some(browser) = &self.browser {
            browser.request_file(kind, MAX_FILE_BYTES);
            self.awaiting = Some(kind);
        }
    }

    /// Acts on the file that arrived since the last frame, if the window asked for one.
    pub(super) fn receive(&mut self) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        while let Some(arrival) = browser.take_arrival() {
            // A file nobody asked for (or a second one) is not acted on.
            let Some(kind) = self.awaiting.take() else {
                continue;
            };
            match arrival {
                Arrival::File(file) => match kind {
                    FileKind::Project => self.open_picked(file),
                },
                Arrival::TooLarge { name, .. } => {
                    self.fail(format!(
                        "{name}: {} exceeds the {} MiB limit.",
                        kind.noun(),
                        MAX_FILE_BYTES / 1024 / 1024
                    ));
                }
                Arrival::Unreadable { name, reason } => self.fail(format!("{name}: {reason}")),
            }
        }
    }

    /// Shows the project the person chose, or says why it cannot be read and changes nothing.
    /// The drawing takes the name of the file and is not modified.
    fn open_picked(&mut self, file: PickedFile) {
        match Editor::from_bytes(&file.name, &file.bytes) {
            Ok(mut editor) => {
                editor.mark_saved(PathBuf::from(&file.name));
                self.replace_editor(editor);
            }
            Err(message) => self.fail(message),
        }
    }
}
