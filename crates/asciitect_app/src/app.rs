//! The editor window: panels around the canvas, and what buttons, keys and dialogs do.

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
mod keyboard;
mod online;
mod settings;

use std::path::PathBuf;
use std::rc::Rc;

use eframe::egui::{self, Ui, ViewportCommand};

use crate::browser::{Browser, BrowserStore, FileKind};
use crate::dialogs::{self, Answer, Dialog, ExportSettings, Pending};
use crate::editor::Editor;
#[cfg(not(target_arch = "wasm32"))]
use crate::files::{NativePicker, Picker};
use crate::layout::{self, Panels};
use crate::preferences::{Keeper, Preferences};
#[cfg(not(target_arch = "wasm32"))]
use crate::recovery::Autosave;
use crate::shortcuts::{Action, Keyboard};

/// An export the export dialog asked for.
enum Output {
    /// The current frame as a PNG, scaled.
    Png { scale: u32 },
    /// The animation the dialog prepared.
    Gif(std::sync::Arc<[u8]>),
    /// The text the dialog showed.
    Text(std::sync::Arc<str>),
}

/// The editor window. `show` draws all of it, so tests drive it without a window.
pub struct App {
    pub editor: Editor,
    /// The open dialog; while there is one, the window behind it ignores keys.
    pub dialog: Option<Dialog>,
    /// A dialog waiting for the open one to be answered: a launch error behind a recovery
    /// offer.
    queued: Option<Dialog>,
    /// Where files are chosen; tests put their own here.
    #[cfg(not(target_arch = "wasm32"))]
    pub picker: Box<dyn Picker>,
    #[cfg(not(target_arch = "wasm32"))]
    autosave: Option<Autosave>,
    /// A problem shown in the status bar, such as a failed backup.
    notice: Option<String>,
    pub panels: Panels,
    /// The window may close: the changes were saved or discarded.
    quit: bool,
    window_title: String,
    /// The settings last applied or written, compared each frame to notice a change, and the
    /// wait before they are written.
    keeper: Keeper,
    /// What the export dialog opens with.
    pub export_settings: ExportSettings,
    /// The page this window lives in; `None` on the desktop.
    browser: Option<Rc<dyn Browser>>,
    /// Whether the browser was last told to ask before the tab goes.
    warned: bool,
    /// The kind of file last asked of the browser and not answered yet. The first answer takes
    /// it (a later one is dropped); a cancelled chooser leaves it set until the next request.
    awaiting: Option<FileKind>,
}

// Derivable only in the browser build, where the desktop-only fields are absent.
#[cfg_attr(target_arch = "wasm32", allow(clippy::derivable_impls))]
impl Default for App {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            dialog: None,
            queued: None,
            #[cfg(not(target_arch = "wasm32"))]
            picker: Box::new(NativePicker::default()),
            #[cfg(not(target_arch = "wasm32"))]
            autosave: None,
            notice: None,
            panels: Panels::default(),
            quit: false,
            window_title: String::new(),
            keeper: Keeper::new(Preferences::default(), None),
            export_settings: ExportSettings::default(),
            browser: None,
            warned: false,
            awaiting: None,
        }
    }
}

impl App {
    /// Does what the font panel asked for: in a page, through the browser's chooser and a
    /// download; on the desktop, through the system's dialogs.
    fn font_request(&mut self, request: crate::fonts::Request) {
        match self.browser {
            Some(_) => self.font_request_online(request),
            #[cfg(not(target_arch = "wasm32"))]
            None => self.font_request_with_picker(request),
            // A page without its browser interface cannot reach any file.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Starts from `prefs`, and keeps `file` current with the person's settings.
    pub fn with_preferences(self, prefs: Preferences, file: Option<PathBuf>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let store = file.map(|file| {
            Box::new(crate::preferences::FileStore::new(file))
                as Box<dyn crate::preferences::PreferencesStore>
        });
        // The browser keeps its settings in the page's memory, not in a file.
        #[cfg(target_arch = "wasm32")]
        let store = {
            let _ = file;
            None
        };
        self.remembering(prefs, store)
    }

    /// Lives in `browser`'s page: its memory holds the settings (the window and the last folder
    /// are not kept there), and it is told when leaving the page would lose work.
    pub fn with_browser(mut self, browser: Rc<dyn Browser>) -> Self {
        let stored = browser
            .read_preferences()
            .map(|text| Preferences::from_text(&text))
            .unwrap_or_default();
        let prefs = Preferences {
            window: None,
            last_dir: None,
            ..stored
        };
        self.browser = Some(Rc::clone(&browser));
        self.panels.fonts.set_browser(true);
        self.remembering(prefs, Some(Box::new(BrowserStore(browser))))
    }

    /// Whether a window over the editor takes the person's attention: a dialog, the font panel
    /// or the new-glyph window. Playback stops and shortcuts wait while one is open.
    fn modal_open(&self) -> bool {
        self.dialog.is_some() || self.panels.fonts.is_open || self.panels.glyph_editor.new_open
    }

    pub fn show(&mut self, ui: &mut Ui) {
        if self.modal_open() {
            self.panels.animation.playback.stop();
        }
        Keyboard::publish(ui.ctx(), self.browser.is_some());
        self.receive();
        self.window(ui.ctx());
        self.backup(ui.ctx());
        self.keyboard(ui.ctx());
        let notice = self.notice.as_deref();
        if let Some(action) = layout::show(ui, &mut self.editor, &mut self.panels, notice) {
            self.perform(action);
        }
        if self.dialog.is_none() {
            if let Some(request) = self.panels.fonts.show(ui.ctx(), &mut self.editor) {
                self.font_request(request);
            }
            if !self.panels.fonts.is_open {
                self.panels.glyph_editor.modal(ui.ctx(), &mut self.editor);
            }
        }
        if let Some(dialog) = &mut self.dialog {
            let answer = dialogs::show(ui.ctx(), dialog);
            // Taken before the dialog goes: a choice made in the frame that closes it counts.
            if let Some(settings) = dialog.export_settings() {
                self.export_settings = settings;
            }
            if let Some(answer) = answer {
                self.dialog = None;
                self.answer(answer);
                if self.dialog.is_none() {
                    self.dialog = self.queued.take();
                }
            }
        }
        self.remember(ui.ctx());
        self.watch_leaving();
    }

    /// Whether closing the window or leaving the page would lose work: unsaved changes, or a
    /// selection still floating above the drawing.
    fn has_unsaved_work(&self) -> bool {
        self.editor.is_modified() || self.editor.session.has_floating_selection()
    }

    /// Tells the browser whether it must ask before the page goes, when that changed.
    fn watch_leaving(&mut self) {
        let warn = self.has_unsaved_work();
        if let Some(browser) = &self.browser
            && warn != self.warned
        {
            browser.warn_before_leaving(warn);
            self.warned = warn;
        }
    }

    /// The title last given to the window.
    pub fn window_title(&self) -> &str {
        &self.window_title
    }

    /// Keeps the window title current and asks before closing with unsaved changes, in place of
    /// any dialog that is open.
    fn window(&mut self, ctx: &egui::Context) {
        let title = format!("{} — Asciitect", self.editor.title());
        if title != self.window_title {
            // The browser build sets the tab title itself: eframe's web backend only warns here.
            #[cfg(not(target_arch = "wasm32"))]
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
        if self.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            if self.has_unsaved_work() {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                let asking = matches!(
                    self.dialog,
                    Some(Dialog::Unsaved {
                        then: Pending::Close,
                        ..
                    })
                );
                if !asking {
                    // The person asked to leave: a dialog in the way gives up its place.
                    self.dialog = Some(self.unsaved(Pending::Close));
                }
            } else {
                // Saved just before closing: the last backup is stale and must not come back.
                self.forget_backup();
            }
        }
    }

    /// Does what a button or a shortcut asks.
    pub fn perform(&mut self, action: Action) {
        self.panels.animation.playback.stop();
        if let Some(tool) = action.tool() {
            // A text cursor left behind would swallow the next shortcut letters.
            self.editor.session.set_tool(tool);
            return;
        }
        match action {
            Action::New => self.request(Pending::New),
            Action::Open => self.request(Pending::Open),
            Action::Save => {
                self.begin_save(false, None);
            }
            Action::SaveAs => {
                self.begin_save(true, None);
            }
            Action::Export => {
                self.editor.settle();
                self.dialog = Some(Dialog::export_with(
                    self.editor.session.doc(),
                    self.editor.session.frame(),
                    self.export_settings,
                    self.can_save_files(),
                ));
            }
            Action::Help => self.dialog = Some(Dialog::Help),
            _ => self.edit(action),
        }
    }

    /// The actions that change the drawing, the selection or the view.
    fn edit(&mut self, action: Action) {
        let editor = &mut self.editor;
        let session = &mut editor.session;
        match action {
            Action::Undo => session.undo(),
            Action::Redo => session.redo(),
            Action::Cut => session.cut(),
            Action::Copy => session.copy(),
            Action::Paste => {
                // Under the pointer, else where the selection is, else the top-left corner.
                let at = editor
                    .hover
                    .or_else(|| {
                        session
                            .selection()
                            .map(|rect| (rect.x as i32, rect.y as i32))
                    })
                    .unwrap_or((0, 0));
                session.paste(at.0, at.1);
            }
            Action::Delete => session.delete_selection(),
            Action::SelectAll => session.select_all(),
            Action::Deselect => session.clear_selection(),
            Action::ZoomIn => editor
                .view
                .zoom_centered(crate::view::zoom_in(editor.view.zoom)),
            Action::ZoomOut => editor
                .view
                .zoom_centered(crate::view::zoom_out(editor.view.zoom)),
            Action::ZoomFit => editor.fit_pending = true,
            Action::SwapColors => session.swap_brush_colors(),
            // Files, help and tools are handled by `perform`.
            Action::New
            | Action::Open
            | Action::Save
            | Action::SaveAs
            | Action::Export
            | Action::Help
            | Action::Pencil
            | Action::Eraser
            | Action::Line
            | Action::Rect
            | Action::Fill
            | Action::Picker
            | Action::Select
            | Action::Text => {}
        }
    }

    fn unsaved(&self, then: Pending) -> Dialog {
        Dialog::Unsaved {
            name: self.editor.name(),
            then,
        }
    }

    /// Acts on what was chosen in a dialog.
    fn answer(&mut self, answer: Answer) {
        match answer {
            Answer::Cancel => {}
            Answer::Create { cols, rows } => match Editor::blank(cols, rows) {
                Ok(editor) => self.replace_editor(editor),
                Err(error) => self.fail(error.to_string()),
            },
            Answer::Export { scale } => self.export(Output::Png { scale }),
            Answer::ExportGif { bytes } => self.export(Output::Gif(bytes)),
            Answer::ExportText { text } => self.export(Output::Text(text)),
            Answer::Save(then) => {
                if self.begin_save(false, Some(then.clone())) {
                    self.proceed(then);
                }
            }
            Answer::Download { name, then } => self.download_project(&name, then),
            Answer::Discard(then) => {
                self.editor.session.cancel_selection_gesture();
                self.proceed(then);
            }
            Answer::Recover(path) => self.recover(&path),
            Answer::DiscardBackups(paths) => self.discard_backups(&paths),
        }
    }

    /// Asks about unsaved changes before replacing the document or closing.
    fn request(&mut self, then: Pending) {
        if self.has_unsaved_work() {
            self.dialog = Some(self.unsaved(then));
        } else {
            self.proceed(then);
        }
    }

    /// Goes on once the changes are saved or may be lost.
    fn proceed(&mut self, then: Pending) {
        match then {
            Pending::New => self.dialog = Some(Dialog::new_document()),
            Pending::Open => self.open(),
            #[cfg(not(target_arch = "wasm32"))]
            Pending::OpenPath(path) => {
                self.open_path(&path);
            }
            Pending::Close => {
                self.quit = true;
                self.forget_backup();
            }
        }
    }

    /// Asks which project to open: the browser's chooser in a page, the system dialog on the
    /// desktop.
    fn open(&mut self) {
        match self.browser {
            Some(_) => self.ask_for_file(FileKind::Project),
            #[cfg(not(target_arch = "wasm32"))]
            None => self.open_with_picker(),
            // A page without its browser interface cannot reach any file.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    /// Whether a file can leave the window: written on the desktop, downloaded in a page.
    fn can_save_files(&self) -> bool {
        self.browser.is_some() || cfg!(not(target_arch = "wasm32"))
    }

    /// Hands an export over: as a download named after the drawing in a page, through the
    /// system's save dialog on the desktop.
    fn export(&mut self, what: Output) {
        match self.browser {
            Some(_) => self.download_export(what),
            #[cfg(not(target_arch = "wasm32"))]
            None => match what {
                Output::Png { scale } => self.export_png_to_disk(scale),
                Output::Gif(bytes) => self.export_gif_to_disk(&bytes),
                Output::Text(text) => self.export_text_to_disk(&text),
            },
            // A page without its browser interface cannot reach any file.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    /// Starts saving the drawing: in a page, by opening the window that asks for a name, which
    /// carries `then` to go on once the drawing is downloaded; on the desktop, by writing the
    /// file (asking for one when `choose` or when it has none). Returns whether the drawing is
    /// saved by now, which is never the case in a page.
    fn begin_save(&mut self, choose: bool, then: Option<Pending>) -> bool {
        match self.browser {
            Some(_) => {
                self.ask_for_name(then);
                false
            }
            #[cfg(not(target_arch = "wasm32"))]
            None => self.save_with_picker(choose),
            #[cfg(target_arch = "wasm32")]
            None => {
                let _ = choose;
                false
            }
        }
    }

    /// Shows another document; the backup of the previous one is out of date. The person's
    /// animation choices carry over, the rest starts afresh.
    fn replace_editor(&mut self, editor: Editor) {
        self.editor = editor;
        self.panels.animation = self.panels.animation.for_new_document();
        self.panels.fonts = crate::fonts::FontPanel::default();
        self.panels.fonts.set_browser(self.browser.is_some());
        self.panels.glyph_editor = crate::glyph_editor::GlyphEditor::default();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(autosave) = &mut self.autosave {
            autosave.document_replaced();
        }
    }

    /// Says what went wrong, after the dialog already open if there is one.
    fn fail(&mut self, message: String) {
        let error = Dialog::Error(message);
        match self.dialog {
            Some(_) => self.queued = Some(error),
            None => self.dialog = Some(error),
        }
    }
}

/// The recovery copies of a drawing are kept by the desktop only: a page has none to write, read
/// or discard, so these do nothing there.
#[cfg(target_arch = "wasm32")]
impl App {
    fn backup(&mut self, _ctx: &egui::Context) {}

    fn forget_backup(&mut self) {}

    fn recover(&mut self, _path: &std::path::Path) {}

    fn discard_backups(&mut self, _paths: &[PathBuf]) {}
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
