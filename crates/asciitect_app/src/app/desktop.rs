//! The desktop's own steps: files through the system's dialogs and the disk, and the backup of
//! unsaved work.

use std::path::{Path, PathBuf};

use asciitect_text::{FileText, ToolText};
use eframe::egui;

use super::App;
use crate::browser::FileKind;
use crate::dialogs::{Choosing, Destination, Dialog, Pending, Purpose};
use crate::editor::Editor;
use crate::exchange::{FONT_EXTENSION, GIF_EXTENSION};
use crate::files::{self, Ask};
use crate::recovery::Autosave;
use crate::reference_panel::{ImportPictureJob, ReferenceRequest};

/// The question a dialog is asked for `purpose`, with `name` proposed for a file to write.
fn ask_for(purpose: &Purpose, name: String) -> Ask {
    match purpose {
        Purpose::OpenProject => Ask::OpenProject,
        Purpose::SaveProject { .. } => Ask::SaveProject(name),
        Purpose::ExportPng { .. } => Ask::SavePng(name),
        Purpose::ExportGif(_) => Ask::SaveGif(name),
        Purpose::ExportText(_) => Ask::SaveText(name),
        Purpose::OpenFont => Ask::OpenFont,
        // The font's own name, not the drawing's.
        Purpose::SaveFont { name, .. } => Ask::SaveFont(name.clone()),
        Purpose::OpenImage { .. } => Ask::OpenImage,
    }
}

/// The extension of the file written for `purpose`, which a name typed without one gets;
/// `None` for the purposes that open a file.
fn extension_of(purpose: &Purpose) -> Option<&'static str> {
    match purpose {
        Purpose::OpenProject | Purpose::OpenFont | Purpose::OpenImage { .. } => None,
        Purpose::SaveProject { .. } => Some(files::PROJECT_EXTENSION),
        Purpose::ExportPng { .. } => Some(files::PNG_EXTENSION),
        Purpose::ExportGif(_) => Some(GIF_EXTENSION),
        Purpose::ExportText(_) => Some(files::TEXT_EXTENSION),
        Purpose::SaveFont { .. } => Some(FONT_EXTENSION),
    }
}

impl App {
    pub(super) fn font_request_with_picker(&mut self, request: crate::fonts::Request) {
        use crate::fonts::Request;
        match request {
            Request::Open => self.choose(Purpose::OpenFont),
            Request::Export { font, name } => self.choose(Purpose::SaveFont {
                font: Box::new(font),
                name,
            }),
        }
    }

    /// Asks for the file `purpose` needs. Where the system's dialog makes the window wait, it
    /// opens beside it and the window shows `Dialog::Choosing` until it is answered, when
    /// `Answer::Chosen` comes back to `chosen`; elsewhere the answer is there at once.
    pub(super) fn choose(&mut self, purpose: Purpose) {
        let ask = ask_for(&purpose, self.editor.name());
        match self.picker.ask_apart(&ask) {
            Some(receiver) => {
                self.dialog = Some(Dialog::Choosing(Box::new(Choosing::new(purpose, receiver))));
            }
            None => {
                let path = files::answer_now(self.picker.as_ref(), &ask);
                self.chosen(purpose, path);
            }
        }
    }

    /// Does what the file chosen for `purpose` was chosen for, once it is known to be the right
    /// one. `None` is a dialog closed without a choice: nothing changes, and no folder is
    /// remembered. Unless the system had no dialog to open, and the person is told.
    pub(super) fn chosen(&mut self, purpose: Purpose, path: Option<PathBuf>) {
        // Asked at every answer, so that a failure of the system that went on to serve a dialog
        // is not held against the next one the person closes.
        let could_not_open = self.picker.could_not_open();
        let Some(path) = path else {
            if could_not_open {
                self.fail(FileText::NoFileDialog.to_string());
            }
            return;
        };
        if let Some(dir) = files::folder_of(&path) {
            self.picker.remember_directory(dir);
        }
        let Some(extension) = extension_of(&purpose) else {
            return self.act_on(purpose, path);
        };
        let (path, added) = files::with_extension(path, extension);
        // A file that would be refused is not worth a question: `act_on` says why at once.
        let refused =
            !matches!(purpose, Purpose::SaveProject { .. }) && self.editor.is_project_file(&path);
        if added && path.exists() && !refused {
            // The system's dialog asked about the name the person typed, not about this one.
            self.dialog = Some(Dialog::ReplaceExisting { path, purpose });
        } else {
            self.act_on(purpose, path);
        }
    }

    /// Opens the file `path` for `purpose`, or writes it, over what it holds.
    pub(super) fn act_on(&mut self, purpose: Purpose, path: PathBuf) {
        match purpose {
            Purpose::OpenProject => self.open_path(&path),
            Purpose::SaveProject { then } => {
                if self.write_project(&path)
                    && let Some(then) = then
                {
                    self.proceed(then);
                }
            }
            Purpose::ExportPng { scale } => match self.editor.may_export_to(&path) {
                Ok(()) => self.start_png(scale, Destination::File(path)),
                Err(message) => self.fail(message),
            },
            Purpose::ExportGif(bytes) => {
                if let Err(message) = self.editor.export_gif_bytes(&path, &bytes) {
                    self.fail(message);
                }
            }
            Purpose::ExportText(text) => {
                if let Err(message) = self.editor.export_text(&path, &text) {
                    self.fail(message);
                }
            }
            Purpose::OpenFont => {
                if let Err(error) = self.panels.fonts.load(&path) {
                    self.panels.fonts.error(error);
                }
            }
            Purpose::SaveFont { font, .. } => self.write_font(path, &font),
            Purpose::OpenImage { converts } => self.read_image(&path, converts),
        }
    }

    /// Writes `font` at `path`, unless that would write over a project.
    fn write_font(&mut self, path: PathBuf, font: &asciitect_core::Font) {
        if self.editor.is_project_file(&path) {
            self.panels
                .fonts
                .error(FileText::RefusingOverwriteWithFont.to_string());
            return;
        }
        let text = asciitect_io::write_font_file(font);
        if let Err(error) = asciitect_io::save_atomic(&path, &text) {
            self.panels
                .fonts
                .error(format!("{}: {error}", path.display()));
        }
    }

    /// Asks for the image the person chooses, or reads the clipboard's, into the reference or for
    /// the conversion workshop; or says why it cannot.
    pub(super) fn reference_request_with_picker(&mut self, request: ReferenceRequest) {
        let converts = request.converts();
        match request {
            ReferenceRequest::Import | ReferenceRequest::ConvertImage => {
                self.choose(Purpose::OpenImage { converts });
            }
            ReferenceRequest::Paste | ReferenceRequest::ConvertPasted => {
                match self.picker.clipboard_image() {
                    Some(image) => {
                        let job = ImportPictureJob::pixels(image.width, image.height, image.rgba);
                        self.start_picture_import(job, converts, None);
                    }
                    None => self.notify(ToolText::NoClipboardImage.to_string()),
                }
            }
            // Reads no image: the window opens the workshop itself (`App::reference_request`).
            ReferenceRequest::ConvertReference => {}
        }
    }

    /// Reads the image file at `path` into the reference, or for the conversion workshop when
    /// `converts`; or says why it cannot. The image's path is not kept.
    fn read_image(&mut self, path: &Path, converts: bool) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let kind = FileKind::Image;
        match crate::fonts::read_up_to(path, kind.limit(&name)) {
            Ok(Some(bytes)) => {
                let job = ImportPictureJob::file(bytes.into());
                self.start_picture_import(job, converts, Some(path.display().to_string()));
            }
            Ok(None) => self.fail(format!("{}: {}", path.display(), kind.too_large(&name))),
            Err(error) => self.fail(format!("{}: {error}", path.display())),
        }
    }

    /// Starts reading `job`, for the conversion workshop when `converts`. `named` is the file the
    /// image comes from; a pasted image has none.
    fn start_picture_import(
        &mut self,
        job: ImportPictureJob,
        converts: bool,
        named: Option<String>,
    ) {
        let job = if converts { job.for_conversion() } else { job };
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

    /// Keeps the person's fonts in `dir`, which the font panel lists and adds to. A window not
    /// given one reads and writes no folder of fonts.
    pub fn with_font_library(mut self, dir: PathBuf) -> Self {
        self.panels.fonts.set_library(dir);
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
        self.notice = autosave.problem().map(|problem| {
            FileText::BackupFailed {
                problem: problem.to_owned(),
            }
            .to_string()
        });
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
            self.fail(
                FileText::CouldNotRemoveBackup {
                    error: error.to_string(),
                }
                .to_string(),
            );
        }
    }

    /// Reads the project at `path` step by step, then shows it; or says why it cannot be read.
    pub(super) fn open_path(&mut self, path: &std::path::Path) {
        match crate::disk_stamp::read_to_string(path) {
            Ok((text, disk)) => {
                self.start_opening(path.display().to_string(), &text, path.to_owned(), disk)
            }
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

    /// Saves to the document's file, asking for one when `choose` or when it has none, and
    /// asking what to do when another program changed the file since. Returns whether the
    /// document is saved by now, which is not the case once a dialog is asked: the save, and
    /// `then`, the step that was waiting for it, go on from the answer.
    pub(super) fn save_with_picker(&mut self, choose: bool, then: Option<Pending>) -> bool {
        self.editor.settle();
        match self.editor.path.clone() {
            Some(path) if !choose && self.editor.changed_on_disk() => {
                self.dialog = Some(Dialog::ChangedOnDisk {
                    name: files::file_name_of(&path),
                    then,
                });
                false
            }
            Some(path) if !choose => self.write_project(&path),
            _ => {
                self.choose(Purpose::SaveProject { then });
                false
            }
        }
    }

    /// Writes the project over the file another program changed, as the person chose, then goes
    /// on with `then`.
    pub(super) fn replace_changed(&mut self, then: Option<Pending>) {
        let Some(path) = self.editor.path.clone() else {
            return;
        };
        if self.write_project(&path)
            && let Some(then) = then
        {
            self.proceed(then);
        }
    }

    /// Writes the project at `path`, or says why it cannot. Returns whether it is saved.
    fn write_project(&mut self, path: &Path) -> bool {
        match self.editor.save(path) {
            Ok(()) => true,
            Err(message) => {
                self.fail(message);
                false
            }
        }
    }
}
