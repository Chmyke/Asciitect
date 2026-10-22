//! The steps of the browser version: asking the page for a file and acting on it when it
//! arrives. The page is the `Browser` interface, so the desktop replays all of it with a
//! stand-in.

use std::path::PathBuf;
use std::time::Duration;

use asciitect_io::read_project;
use asciitect_text::{FileText, ToolText};
use eframe::egui;

use super::{App, Output};
use crate::browser::{Arrival, FileKind, PickedFile};
use crate::dialogs::{Dialog, Pending};
use crate::editor::Editor;
use crate::exchange::{
    FONT_EXTENSION, GIF_EXTENSION, PNG_EXTENSION, PROJECT_EXTENSION, TEXT_EXTENSION, file_name,
};
use crate::fonts::Request;
use crate::reference_panel::{ImportPictureJob, ReferenceRequest};

impl App {
    /// Asks the browser for a file of `kind`. The file comes back later, through `receive`; a
    /// cancelled chooser sends nothing.
    pub(super) fn ask_for_file(&mut self, kind: FileKind) {
        if let Some(browser) = &self.browser {
            browser.request_file(kind);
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
            // The paste waited for has come: what it brings, or why it is refused, follows.
            let pasted = matches!(self.dialog, Some(Dialog::Paste));
            if pasted {
                self.dialog = None;
            }
            match arrival {
                Arrival::File(file) => match kind {
                    FileKind::Project => self.open_picked(file),
                    FileKind::Font => self.font_picked(file),
                    // A pasted image has no name of its own: the browser makes one up.
                    FileKind::Image => {
                        let job = ImportPictureJob::file(file.bytes.into());
                        let job = if self.converting {
                            job.for_conversion()
                        } else {
                            job
                        };
                        self.start_import(job, (!pasted).then_some(file.name));
                    }
                },
                Arrival::TooLarge { name, .. } => {
                    self.refuse(kind, format!("{name}: {}", kind.too_large(&name)))
                }
                Arrival::Unreadable { name, reason } => {
                    self.refuse(kind, format!("{name}: {reason}"));
                }
                Arrival::NoImage => self.notify(ToolText::NoClipboardImage.to_string()),
            }
        }
    }

    /// Opens the small window that asks what to call the downloaded drawing, with the name it
    /// has now. `then` goes on once the drawing is downloaded; cancelling the window drops it.
    pub(super) fn ask_for_name(&mut self, then: Option<Pending>) {
        self.editor.settle();
        self.dialog = Some(Dialog::save_drawing(self.editor.name(), then));
    }

    /// Downloads the drawing as `<name>.asciitect`. From then on the drawing has that name and
    /// nothing is left to save, as far as the page can tell. A download that cannot start says
    /// so and leaves the drawing unsaved; what was to follow is dropped.
    pub(super) fn download_project(&mut self, name: &str, then: Option<Pending>) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        let text = self.editor.project_text();
        if let Err(message) = browser.download(&file_name(name, PROJECT_EXTENSION), text.as_bytes())
        {
            self.fail(message);
            return;
        }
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
        let started = match what {
            Output::Png { scale } => {
                let to = crate::dialogs::Destination::Download(file_name(&name, PNG_EXTENSION));
                self.start_png(scale, to);
                Ok(())
            }
            Output::Gif(bytes) => browser.download(&file_name(&name, GIF_EXTENSION), &bytes),
            Output::Text(text) => {
                browser.download(&file_name(&name, TEXT_EXTENSION), text.as_bytes())
            }
        };
        if let Err(message) = started {
            self.fail(message);
        }
    }

    /// Says why a file of `kind` was not taken: in the font panel for a font, in a dialog
    /// otherwise.
    fn refuse(&mut self, kind: FileKind, message: String) {
        match kind {
            FileKind::Project | FileKind::Image => self.fail(message),
            FileKind::Font => self.panels.fonts.arrival_failed(message),
        }
    }

    /// What the reference panel asked for, in a page: the browser's chooser for an image file,
    /// or the next image the person pastes in the page, which the page waits for in a dialog;
    /// the image goes under the drawing or to the conversion workshop.
    pub(super) fn reference_request_online(&mut self, request: ReferenceRequest) {
        self.converting = request.converts();
        match request {
            ReferenceRequest::Import | ReferenceRequest::ConvertImage => {
                self.ask_for_file(FileKind::Image);
            }
            ReferenceRequest::Paste | ReferenceRequest::ConvertPasted => {
                if let Some(browser) = &self.browser {
                    browser.arm_paste();
                    self.awaiting = Some(FileKind::Image);
                    self.dialog = Some(Dialog::Paste);
                }
            }
            // Reads no image: the window opens the workshop itself (`App::reference_request`).
            ReferenceRequest::ConvertReference => {}
        }
    }

    /// Hands the font file the person chose to the font panel, which previews it.
    fn font_picked(&mut self, file: PickedFile) {
        self.panels.fonts.arrived(&file.name, file.bytes);
    }

    /// What the font panel asked for, in a page: the browser's chooser for any font, a download
    /// for the document's font.
    pub(super) fn font_request_online(&mut self, request: Request) {
        match request {
            Request::Open => self.ask_for_file(FileKind::Font),
            Request::Export => {
                self.editor.session.finish_glyph_stroke();
                let text = asciitect_io::write_font_file(self.editor.session.drawing_font());
                if let Some(browser) = &self.browser {
                    let name = file_name(&self.editor.name(), FONT_EXTENSION);
                    if let Err(message) = browser.download(&name, text.as_bytes()) {
                        self.panels.fonts.error(message);
                    }
                }
            }
        }
    }

    /// Keeps the browser's copy of the drawing by the rules of `OnlineBackup`, offers the copies
    /// that tabs now gone left, and says in the status bar why a copy could not be kept while
    /// there is something to lose. Called every frame; the page is woken up for the next check.
    pub(super) fn keep_online_copy(&mut self, ctx: &egui::Context) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        // The offer waits for the first moment no window is in the way.
        if !self.modal_open()
            && let Some(backups) = self.online_backup.take_offer(browser.as_ref())
        {
            self.dialog = Some(Dialog::RecoverOnline {
                backups,
                confirming: false,
            });
        }
        let now = ctx.input(|input| input.time);
        let wait = self.online_backup.tick(now, &self.editor, browser.as_ref());
        self.notice = browser
            .backup_problem()
            .filter(|_| self.has_unsaved_work())
            .map(|problem| FileText::BackupFailed { problem }.to_string());
        ctx.request_repaint_after(Duration::from_secs_f64(wait));
    }

    /// Opens the browser's earlier copy `id`. It becomes this tab's copy at once, then the earlier
    /// one goes: the work is never without a copy. A copy that is gone or unreadable is said so
    /// and changes nothing.
    pub(super) fn recover_online(&mut self, id: &str) {
        let Some(browser) = self.browser.clone() else {
            return;
        };
        let Some(text) = browser.earlier_backup_text(id) else {
            return self.fail(FileText::BackupGone.to_string());
        };
        match read_project(&text) {
            Ok(doc) => {
                self.replace_editor(Editor::recovered(doc));
                browser.adopt_backup(id);
                self.online_backup.recovered(&self.editor);
            }
            Err(error) => self.fail(
                FileText::BrowserBackupUnreadable {
                    error: error.to_string(),
                }
                .to_string(),
            ),
        }
    }

    /// Deletes the browser's earlier copies `ids`.
    pub(super) fn discard_online(&mut self, ids: &[String]) {
        if let Some(browser) = &self.browser {
            browser.discard_backups(ids);
        }
    }

    /// Shows the project the person chose, or says why it cannot be read and changes nothing.
    /// The drawing takes the name of the file and is not modified.
    fn open_picked(&mut self, file: PickedFile) {
        match std::str::from_utf8(&file.bytes) {
            Ok(text) => self.start_open(file.name.clone(), text, PathBuf::from(&file.name)),
            Err(_) => self.fail(format!("{}: {}", file.name, FileText::NotUtf8)),
        }
    }
}
