//! The desktop's own steps: files through the system's dialogs and the disk, and the backup of
//! unsaved work.

use std::path::PathBuf;

use eframe::egui;

use super::App;
use crate::browser::FileKind;
use crate::dialogs::{Dialog, Pending};
use crate::editor::Editor;
use crate::exchange::{FONT_EXTENSION, GIF_EXTENSION};
use crate::files;
use crate::recovery::Autosave;
use crate::reference_panel::{ImportPictureJob, NO_CLIPBOARD_IMAGE, ReferenceRequest};

impl App {
    pub(super) fn font_request_with_picker(&mut self, request: crate::fonts::Request) {
        use crate::fonts::Request;
        match request {
            Request::Open => {
                if let Some(path) = self.picker.open_font()
                    && let Err(error) = self.panels.fonts.load(&path)
                {
                    self.panels.fonts.error(error);
                }
            }
            Request::Export => {
                self.editor.session.finish_glyph_stroke();
                let Some(path) = self.picker.save_font(&self.editor.name()) else {
                    return;
                };
                let path = files::with_extension(path, FONT_EXTENSION);
                let project = self
                    .editor
                    .path
                    .as_ref()
                    .and_then(|p| p.canonicalize().ok());
                if asciitect_io::is_project_path(&path)
                    || project.is_some_and(|p| path.canonicalize().ok().as_ref() == Some(&p))
                {
                    self.panels
                        .fonts
                        .error("Refusing to overwrite a project with a font.".into());
                    return;
                }
                let text = asciitect_io::write_font_file(self.editor.session.drawing_font());
                if let Err(error) = asciitect_io::save_atomic(&path, &text) {
                    self.panels
                        .fonts
                        .error(format!("{}: {error}", path.display()));
                }
            }
        }
    }

    /// Reads the image the person chooses, or the clipboard's, into the reference or for the
    /// conversion workshop; or says why it cannot. The image's path is not kept.
    pub(super) fn reference_request_with_picker(&mut self, request: ReferenceRequest) {
        let (job, named) = match request {
            ReferenceRequest::Import | ReferenceRequest::ConvertImage => {
                let Some(path) = self.picker.pick_image() else {
                    return;
                };
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let kind = FileKind::Image;
                match crate::fonts::read_up_to(&path, kind.limit(&name)) {
                    Ok(Some(bytes)) => (
                        ImportPictureJob::file(bytes.into()),
                        Some(path.display().to_string()),
                    ),
                    Ok(None) => {
                        return self.fail(format!("{}: {}", path.display(), kind.too_large(&name)));
                    }
                    Err(error) => return self.fail(format!("{}: {error}", path.display())),
                }
            }
            ReferenceRequest::Paste | ReferenceRequest::ConvertPasted => {
                match self.picker.clipboard_image() {
                    Some(image) => (
                        ImportPictureJob::pixels(image.width, image.height, image.rgba),
                        None,
                    ),
                    None => return self.notify(NO_CLIPBOARD_IMAGE.to_owned()),
                }
            }
            // Reads no image: the window opens the workshop itself (`App::reference_request`).
            ReferenceRequest::ConvertReference => return,
        };
        let job = if request.converts() {
            job.for_conversion()
        } else {
            job
        };
        self.start_import(job, named);
    }

    /// Opens the project at `path` in this window, asking first about unsaved changes. It is the
    /// way in for a file opened from outside the window: one double-clicked while the window is
    /// open, or a recent file. Nothing calls it yet.
    pub fn open_file(&mut self, path: PathBuf) {
        self.request(Pending::OpenPath(path));
    }

    /// Backs up unsaved work in `dir`, and offers the backups an earlier run left there.
    pub fn with_recovery(mut self, dir: PathBuf) -> Self {
        let autosave = Autosave::new(dir);
        let leftovers = autosave.leftovers();
        if !leftovers.is_empty() {
            // Unsaved work is offered first; a launch error waits behind it.
            let waiting = self.dialog.replace(Dialog::Recover(leftovers));
            self.queued = waiting.or(self.queued.take());
        }
        self.autosave = Some(autosave);
        self
    }

    /// Opens the project handed over at launch, as File → Open does; the dialogs then open
    /// in its folder. A file that cannot be read leaves the blank document and says why.
    pub fn with_document(mut self, path: &std::path::Path) -> Self {
        if self.open_now(path)
            && let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty())
        {
            self.picker.remember_directory(dir);
        }
        self
    }

    pub(super) fn backup(&mut self, ctx: &egui::Context) {
        // Once the window is closing, its backup has been dealt with and must not come back.
        if self.quit {
            return;
        }
        let Some(autosave) = &mut self.autosave else {
            return;
        };
        let wait = autosave.tick(ctx.input(|i| i.time), &self.editor);
        self.notice = autosave
            .problem()
            .map(|problem| format!("Automatic backup failed: {problem}"));
        // Wake up for the next backup even if nothing else happens.
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
    }

    pub(super) fn forget_backup(&mut self) {
        if let Some(autosave) = &mut self.autosave {
            // Closing anyway: a backup that cannot be removed is offered next time.
            let _ = autosave.clear();
        }
    }

    pub(super) fn recover(&mut self, path: &std::path::Path) {
        let Some(autosave) = &mut self.autosave else {
            return;
        };
        match autosave.recover(path) {
            Ok(editor) => self.replace_editor(editor),
            Err(message) => self.fail(message),
        }
    }

    pub(super) fn discard_backups(&mut self, paths: &[PathBuf]) {
        if let Some(autosave) = &self.autosave
            && let Err(error) = autosave.discard(paths)
        {
            self.fail(format!("Could not remove a backup: {error}"));
        }
    }

    pub(super) fn open_with_picker(&mut self) {
        if let Some(path) = self.picker.open_project() {
            self.open_path(&path);
        }
    }

    /// Reads the project at `path` step by step, then shows it; or says why it cannot be read.
    pub(super) fn open_path(&mut self, path: &std::path::Path) {
        match std::fs::read_to_string(path) {
            Ok(text) => self.start_open(path.display().to_string(), &text, path.to_owned()),
            Err(error) => self.fail(format!("{}: {error}", path.display())),
        }
    }

    /// Shows the project at `path` at once, or says why it cannot be read: at launch, before
    /// the window shows. Returns whether it opened.
    fn open_now(&mut self, path: &std::path::Path) -> bool {
        match Editor::open(path) {
            Ok(editor) => {
                self.replace_editor(editor);
                true
            }
            Err(message) => {
                self.fail(message);
                false
            }
        }
    }

    /// Saves to the document's file, asking for one when `choose` or when it has none.
    /// Returns whether the document is now saved.
    pub(super) fn save_with_picker(&mut self, choose: bool) -> bool {
        self.editor.settle();
        let path = match &self.editor.path {
            Some(path) if !choose => path.clone(),
            _ => match self.picker.save_project(&self.editor.name()) {
                Some(path) => files::with_extension(path, files::PROJECT_EXTENSION),
                None => return false,
            },
        };
        match self.editor.save(&path) {
            Ok(()) => true,
            Err(message) => {
                self.fail(message);
                false
            }
        }
    }

    /// Asks where to write the PNG, then exports it step by step.
    pub(super) fn export_png_to_disk(&mut self, scale: u32) {
        let Some(path) = self.picker.save_png(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::PNG_EXTENSION);
        if let Err(message) = self.editor.may_export_to(&path) {
            return self.fail(message);
        }
        self.start_png(scale, crate::dialogs::Destination::File(path));
    }

    pub(super) fn export_gif_to_disk(&mut self, bytes: &[u8]) {
        let Some(path) = self.picker.save_gif(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, GIF_EXTENSION);
        if let Err(message) = self.editor.export_gif_bytes(&path, bytes) {
            self.fail(message);
        }
    }

    pub(super) fn export_text_to_disk(&mut self, text: &str) {
        let Some(path) = self.picker.save_text(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::TEXT_EXTENSION);
        if let Err(message) = self.editor.export_text(&path, text) {
            self.fail(message);
        }
    }
}
