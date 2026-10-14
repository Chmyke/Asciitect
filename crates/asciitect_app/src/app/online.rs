//! The steps of the browser version: asking the page for a file and acting on it when it
//! arrives. The page is the `Browser` interface, so the desktop replays all of it with a
//! stand-in.

use std::path::PathBuf;

use super::{App, Output};
use crate::browser::{Arrival, FileKind, MAX_FILE_BYTES, PickedFile};
use crate::dialogs::{Dialog, Pending};
use crate::editor::Editor;
use crate::exchange::{GIF_EXTENSION, PNG_EXTENSION, PROJECT_EXTENSION, TEXT_EXTENSION, file_name};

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

    /// Opens the small window that asks what to call the downloaded drawing, with the name it
    /// has now. `then` goes on once the drawing is downloaded; cancelling the window drops it.
    pub(super) fn ask_for_name(&mut self, then: Option<Pending>) {
        self.editor.session.finish_glyph_stroke();
        self.editor.session.commit_floating();
        self.editor.session.finish_palette_edit();
        self.dialog = Some(Dialog::save_drawing(self.editor.name(), then));
    }

    /// Downloads the drawing as `<name>.asciitect`. From then on the drawing has that name and
    /// nothing is left to save, as far as the page can tell.
    pub(super) fn download_project(&mut self, name: &str, then: Option<Pending>) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        let text = self.editor.project_text();
        browser.download(&file_name(name, PROJECT_EXTENSION), text.as_bytes());
        self.editor.mark_saved_as(name);
        if let Some(then) = then {
            self.proceed(then);
        }
    }

    /// Downloads an export under the name of the drawing, without asking for a name. The drawing
    /// keeps its state: an export is not a save.
    pub(super) fn download_export(&mut self, what: Output) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        let name = self.editor.name();
        match what {
            Output::Png { scale } => {
                self.editor.session.finish_glyph_stroke();
                self.editor.session.commit_floating();
                self.editor.session.finish_palette_edit();
                match self.editor.png_bytes(scale) {
                    Ok(png) => browser.download(&file_name(&name, PNG_EXTENSION), &png),
                    Err(message) => self.fail(message),
                }
            }
            Output::Gif(bytes) => browser.download(&file_name(&name, GIF_EXTENSION), &bytes),
            Output::Text(text) => {
                browser.download(&file_name(&name, TEXT_EXTENSION), text.as_bytes());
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
