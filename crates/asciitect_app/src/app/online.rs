//! The steps of the browser version: asking the page for a file and acting on it when it
//! arrives. The page is the `Browser` interface, so the desktop replays all of it with a
//! stand-in.

use std::path::PathBuf;

use super::{App, Output};
use crate::browser::{Arrival, FileKind, MAX_FILE_BYTES, PickedFile};
use crate::dialogs::{Dialog, Pending};
use crate::editor::Editor;
use crate::exchange::{
    FONT_EXTENSION, GIF_EXTENSION, PNG_EXTENSION, PROJECT_EXTENSION, TEXT_EXTENSION, file_name,
};
use crate::fonts::Request;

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
                    FileKind::Font | FileKind::OutlineFont => self.font_picked(kind, file),
                },
                Arrival::TooLarge { name, .. } => self.refuse(
                    kind,
                    format!(
                        "{name}: {} exceeds the {} MiB limit.",
                        kind.noun(),
                        MAX_FILE_BYTES / 1024 / 1024
                    ),
                ),
                Arrival::Unreadable { name, reason } => {
                    self.refuse(kind, format!("{name}: {reason}"));
                }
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

    /// Says why a file of `kind` was not taken: in the font panel for a font, in a dialog
    /// otherwise.
    fn refuse(&mut self, kind: FileKind, message: String) {
        match kind {
            FileKind::Project => self.fail(message),
            FileKind::Font | FileKind::OutlineFont => {
                if self.panels.fonts.is_open {
                    self.panels.fonts.error(message);
                }
            }
        }
    }

    /// Previews the font file the person chose in the font panel. A panel that was closed
    /// meanwhile ignores it.
    fn font_picked(&mut self, kind: FileKind, file: PickedFile) {
        if !self.panels.fonts.is_open {
            return;
        }
        let label = std::path::Path::new(&file.name)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let outline = kind == FileKind::OutlineFont;
        if let Err(message) = self.panels.fonts.accept(label, file.bytes, outline) {
            self.panels.fonts.error(message);
        }
    }

    /// What the font panel asked for, in a page: the browser's chooser for the two ways to open
    /// a font, a download for the document's font.
    pub(super) fn font_request_online(&mut self, request: Request) {
        match request {
            Request::Open => self.ask_for_file(FileKind::Font),
            Request::Import => self.ask_for_file(FileKind::OutlineFont),
            Request::Export => {
                self.editor.session.finish_glyph_stroke();
                let text = asciitect_io::write_font_file(&self.editor.session.doc().font);
                if let Some(browser) = &self.browser {
                    let name = file_name(&self.editor.name(), FONT_EXTENSION);
                    browser.download(&name, text.as_bytes());
                }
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
