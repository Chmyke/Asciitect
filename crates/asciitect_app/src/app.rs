//! The editor window: panels around the canvas, and what buttons, keys and dialogs do.

mod online;

use std::path::PathBuf;
use std::rc::Rc;

use eframe::egui::{self, Event, Key, Ui, ViewportCommand};

use crate::browser::{Browser, BrowserStore, FileKind};
use crate::dialogs::{self, Answer, Dialog, ExportSettings, Pending};
use crate::editor::Editor;
#[cfg(not(target_arch = "wasm32"))]
use crate::files::{self, NativePicker, Picker};
use crate::layout::{self, Panels, TimelineHeight};
use crate::preferences::{self, Keeper, Preferences};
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
    /// What kind of file the window is waiting for from the browser; `None` when it asked for
    /// none.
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

    #[cfg(not(target_arch = "wasm32"))]
    fn font_request_with_picker(&mut self, request: crate::fonts::Request) {
        use crate::fonts::Request;
        match request {
            Request::Open | Request::Import => {
                let outline = matches!(request, Request::Import);
                let path = if outline {
                    self.picker.import_font()
                } else {
                    self.picker.open_font()
                };
                if let Some(path) = path
                    && let Err(error) = self.panels.fonts.load(&path, outline)
                {
                    self.panels.fonts.error(error);
                }
            }
            Request::Export => {
                self.editor.session.finish_glyph_stroke();
                let Some(path) = self.picker.save_font(&self.editor.name()) else {
                    return;
                };
                let path = files::with_extension(path, "asciifont");
                let project = self
                    .editor
                    .path
                    .as_ref()
                    .and_then(|p| p.canonicalize().ok());
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("asciitect"))
                    || project.is_some_and(|p| path.canonicalize().ok().as_ref() == Some(&p))
                {
                    self.panels
                        .fonts
                        .error("Refusing to overwrite a project with a font.".into());
                    return;
                }
                let text = asciitect_io::write_font_file(&self.editor.session.doc().font);
                if let Err(error) = asciitect_io::save_atomic(&path, &text) {
                    self.panels
                        .fonts
                        .error(format!("{}: {error}", path.display()));
                }
            }
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Starts from `prefs`, and keeps `file` current with the person's settings.
    pub fn with_preferences(self, prefs: Preferences, file: Option<PathBuf>) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let store = file.map(|file| {
            Box::new(preferences::FileStore::new(file)) as Box<dyn preferences::PreferencesStore>
        });
        // The browser keeps its settings in the page's memory, not in a file.
        #[cfg(target_arch = "wasm32")]
        let store = {
            let _ = file;
            None
        };
        self.remembering(prefs, store)
    }

    /// Starts from `prefs`, and keeps `store` current with the person's settings.
    fn remembering(
        mut self,
        prefs: Preferences,
        store: Option<Box<dyn preferences::PreferencesStore>>,
    ) -> Self {
        self.panels.surface.grid = prefs.grid;
        self.panels.surface.transparency = prefs.transparency;
        self.panels.animation.onion = prefs.onion;
        self.panels.animation.looping = prefs.looping;
        self.panels.animation.active_tab = prefs.animation_tab;
        self.panels.timeline_height = TimelineHeight(prefs.timeline_height);
        self.export_settings = ExportSettings {
            format: prefs.export_format,
            scale: prefs.export_scale,
            looping: prefs.export_loop,
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = &prefs.last_dir {
            self.picker.remember_directory(dir);
        }
        self.keeper = Keeper::new(prefs, store);
        self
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

    /// The settings as they are now, the window included.
    fn current_preferences(&self, ctx: &egui::Context) -> Preferences {
        // The system reports the window in points scaled by the interface zoom; the next launch
        // asks for it in points at the native scale.
        let zoom = ctx.zoom_factor();
        let (minimized, maximized, size, position) = ctx.input(|i| {
            let viewport = i.viewport();
            (
                viewport.minimized.unwrap_or(false),
                viewport.maximized.unwrap_or(false),
                viewport
                    .inner_rect
                    .map(|rect| [rect.width() * zoom, rect.height() * zoom]),
                viewport
                    .outer_rect
                    .map(|rect| [rect.min.x * zoom, rect.min.y * zoom]),
            )
        });
        // A page has no window of its own and no folder to remember.
        let in_page = self.browser.is_some();
        let window = if in_page {
            None
        } else {
            preferences::observe(
                self.keeper.seen().window,
                minimized,
                maximized,
                size,
                position,
            )
        };
        #[cfg(not(target_arch = "wasm32"))]
        let last_dir = self.picker.directory().filter(|_| !in_page);
        #[cfg(target_arch = "wasm32")]
        let last_dir = None;
        Preferences {
            window,
            grid: self.panels.surface.grid,
            transparency: self.panels.surface.transparency,
            onion: self.panels.animation.onion,
            looping: self.panels.animation.looping,
            animation_tab: self.panels.animation.active_tab,
            // A collapsed window squeezes the panel: its height is not the person's choice.
            timeline_height: if minimized {
                self.keeper.seen().timeline_height
            } else {
                self.panels.timeline_height.0
            },
            last_dir,
            export_format: self.export_settings.format,
            export_scale: self.export_settings.scale,
            export_loop: self.export_settings.looping,
        }
    }

    /// Writes the settings a second after they last changed, and at once when the window
    /// closes.
    fn remember(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let current = self.current_preferences(ctx);
        let closing = self.quit || ctx.input(|i| i.viewport().close_requested());
        if let Some(wait) = self.keeper.note(now, current, closing) {
            ctx.request_repaint_after(wait);
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        if self.dialog.is_some() || self.panels.fonts.is_open || self.panels.glyph_editor.new_open {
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

    /// Keeps the window title current and asks before closing with unsaved changes.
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
                if self.dialog.is_none() {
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
                self.editor.session.finish_glyph_stroke();
                self.editor.session.commit_floating();
                self.editor.session.finish_palette_edit();
                let mut dialog = Dialog::export_with(
                    self.editor.session.doc(),
                    self.editor.session.frame(),
                    self.export_settings,
                );
                dialog.set_saves_files(self.can_save_files());
                self.dialog = Some(dialog);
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
                if self.begin_save(false, Some(then)) {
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

    /// Copies or cuts, then puts the text of the clipboard on the system clipboard: the window
    /// only receives a paste when that holds text.
    fn copy_out(&mut self, ctx: &egui::Context, action: Action) {
        self.perform(action);
        if let Some(text) = self.editor.session.clipboard_text() {
            ctx.copy_text(text);
        }
    }

    /// Something transient is open that Escape calls off, and calling it off is all Escape
    /// does then: a swatch being edited, the size panel, a handle being dragged. They see the
    /// key later in the frame.
    fn escape_is_taken(&self) -> bool {
        self.editor.session.palette_edit().is_some()
            || self.panels.resize.open
            || self.editor.handle_drag.is_some()
    }

    /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
    fn keyboard(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some()
            || self.panels.fonts.is_open
            || self.panels.glyph_editor.new_open
            || ctx.egui_wants_keyboard_input()
        {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let typing = self.editor.session.accepts_text();
            match event {
                Event::Copy => self.copy_out(ctx, Action::Copy),
                Event::Cut => self.copy_out(ctx, Action::Cut),
                Event::Paste(text) => {
                    if typing {
                        self.editor.session.paste_text(&text);
                    } else {
                        self.perform(Action::Paste);
                    }
                }
                Event::Text(text) if typing => {
                    for ch in text.chars() {
                        self.editor.session.type_char(ch);
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if key == Key::Escape && self.escape_is_taken() {
                        continue;
                    }
                    if key == Key::Escape && self.editor.session.cancel_pointer_gesture() {
                        continue;
                    }
                    if !modifiers.command
                        && self.editor.session.has_floating_selection()
                        && key == Key::Enter
                    {
                        self.editor.session.commit_floating();
                    } else if typing && !modifiers.command {
                        let session = &mut self.editor.session;
                        match key {
                            Key::Enter => session.text_newline(),
                            Key::Backspace => session.text_backspace(),
                            Key::Escape => session.end_text(),
                            Key::ArrowLeft => session.move_text_cursor(-1, 0),
                            Key::ArrowRight => session.move_text_cursor(1, 0),
                            Key::ArrowUp => session.move_text_cursor(0, -1),
                            Key::ArrowDown => session.move_text_cursor(0, 1),
                            Key::Home => session.text_home(),
                            Key::End => session.text_end(),
                            _ => {}
                        }
                    } else if !modifiers.command
                        && self.editor.session.tool == asciitect_core::Tool::Select
                        && matches!(
                            key,
                            Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
                        )
                    {
                        let (dx, dy) = match key {
                            Key::ArrowLeft => (-1, 0),
                            Key::ArrowRight => (1, 0),
                            Key::ArrowUp => (0, -1),
                            Key::ArrowDown => (0, 1),
                            _ => (0, 0),
                        };
                        self.editor.session.move_selection(dx, dy);
                    } else if let Some(action) = Keyboard::of(ctx).resolve(key, modifiers)
                        && !(action == Action::Deselect && self.escape_is_taken())
                    {
                        self.perform(action);
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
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
        if self.open_path(path)
            && let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty())
        {
            self.picker.remember_directory(dir);
        }
        self
    }

    fn backup(&mut self, ctx: &egui::Context) {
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

    fn forget_backup(&mut self) {
        if let Some(autosave) = &mut self.autosave {
            // Closing anyway: a backup that cannot be removed is offered next time.
            let _ = autosave.clear();
        }
    }

    fn recover(&mut self, path: &std::path::Path) {
        let Some(autosave) = &mut self.autosave else {
            return;
        };
        match autosave.recover(path) {
            Ok(editor) => self.replace_editor(editor),
            Err(message) => self.fail(message),
        }
    }

    fn discard_backups(&mut self, paths: &[PathBuf]) {
        if let Some(autosave) = &self.autosave
            && let Err(error) = autosave.discard(paths)
        {
            self.fail(format!("Could not remove a backup: {error}"));
        }
    }

    fn open_with_picker(&mut self) {
        if let Some(path) = self.picker.open_project() {
            self.open_path(&path);
        }
    }

    /// Shows the project at `path`, or says why it cannot be read. Returns whether it opened.
    fn open_path(&mut self, path: &std::path::Path) -> bool {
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
    fn save_with_picker(&mut self, choose: bool) -> bool {
        self.editor.session.finish_glyph_stroke();
        self.editor.session.commit_floating();
        self.editor.session.finish_palette_edit();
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

    fn export_png_to_disk(&mut self, scale: u32) {
        self.editor.session.finish_glyph_stroke();
        self.editor.session.commit_floating();
        self.editor.session.finish_palette_edit();
        let Some(path) = self.picker.save_png(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::PNG_EXTENSION);
        if let Err(message) = self.editor.export_png(&path, scale) {
            self.fail(message);
        }
    }

    fn export_gif_to_disk(&mut self, bytes: &[u8]) {
        let Some(path) = self.picker.save_gif(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, "gif");
        if let Err(message) = self.editor.export_gif_bytes(&path, bytes) {
            self.fail(message);
        }
    }

    fn export_text_to_disk(&mut self, text: &str) {
        let Some(path) = self.picker.save_text(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::TEXT_EXTENSION);
        if let Err(message) = self.editor.export_text(&path, text) {
            self.fail(message);
        }
    }
}

/// The browser build gets file access with the web release (lot 5).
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
