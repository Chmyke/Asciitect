//! The editor window: panels around the canvas, and what buttons, keys and dialogs do.

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
mod keyboard;
mod online;
mod settings;

use std::path::PathBuf;
use std::rc::Rc;

use asciitect_core::Well;
use asciitect_text::FileText;
use eframe::egui::{self, Ui, ViewportCommand};

use crate::browser::{Browser, BrowserStore, FileKind};
#[cfg(not(target_arch = "wasm32"))]
use crate::dialogs::Purpose;
use crate::dialogs::{self, Answer, Destination, Dialog, ExportSettings, Pending, Work};
use crate::editor::Editor;
#[cfg(not(target_arch = "wasm32"))]
use crate::files::{NativePicker, Picker};
use crate::layout::{self, Panels};
use crate::preferences::{Keeper, Preferences};
#[cfg(not(target_arch = "wasm32"))]
use crate::recovery::Autosave;
use crate::reference_panel::{ImportPictureJob, ReferenceRequest};
use crate::shortcuts::{Action, Keyboard};
use crate::workshop::WorkshopSource;
use asciitect_core::{Channel, ColorId};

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
    /// The inner size of the window when it was last asked to fit its screen: asked once, so a
    /// system that refuses is not asked again at every frame.
    #[cfg(not(target_arch = "wasm32"))]
    oversize: Option<egui::Vec2>,
    /// The settings last applied or written, compared each frame to notice a change, and the
    /// wait before they are written.
    keeper: Keeper,
    /// What the export dialog opens with.
    pub export_settings: ExportSettings,
    /// The code of the language of the interface as the preferences store it (`None` until
    /// one is found).
    pub language: Option<String>,
    /// The page this window lives in; `None` on the desktop.
    browser: Option<Rc<dyn Browser>>,
    /// Whether the browser was last told to ask before the tab goes.
    warned: bool,
    /// The kind of file last asked of the browser and not answered yet. The first answer takes
    /// it (a later one is dropped); a cancelled chooser leaves it set until the next request.
    awaiting: Option<FileKind>,
    /// Whether the image awaited from the page is to be converted rather than laid under the
    /// drawing.
    converting: bool,
    /// How long work such as a PNG export advances: a worker on the desktop, the frames in a
    /// page; tests drive it in frames.
    pub pilot: crate::work::Pilot,
    /// The rules of the browser's backup copy of the drawing; idle without a browser.
    online_backup: crate::browser::backup::OnlineBackup,
    /// The program's page was asked for: the end of the frame opens it.
    opening_website: bool,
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
            #[cfg(not(target_arch = "wasm32"))]
            oversize: None,
            keeper: Keeper::new(Preferences::default(), None),
            export_settings: ExportSettings::default(),
            language: None,
            browser: None,
            warned: false,
            awaiting: None,
            converting: false,
            pilot: crate::work::Pilot::default(),
            online_backup: Default::default(),
            opening_website: false,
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

    /// Does what the reference panel asked for: in a page, through the browser's chooser or a
    /// paste in the page; on the desktop, through the system's dialog or clipboard.
    fn reference_request(&mut self, request: ReferenceRequest) {
        if request == ReferenceRequest::ConvertReference {
            self.open_workshop(WorkshopSource::Reference);
            return;
        }
        match self.browser {
            Some(_) => self.reference_request_online(request),
            #[cfg(not(target_arch = "wasm32"))]
            None => self.reference_request_with_picker(request),
            // A page without its browser interface cannot reach any image.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    /// Opens the conversion workshop on `source`, where the person left it last time.
    fn open_workshop(&mut self, source: WorkshopSource) {
        let workshop = &mut self.panels.workshop;
        let remembered = workshop.remembered().clone();
        workshop.set_pilot(self.pilot);
        workshop.open(&mut self.editor, source, &remembered);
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

    /// Whether a window over the editor takes the person's attention: a dialog, the font panel,
    /// the panel of big letters or of a filter, the new-glyph window or the conversion workshop.
    /// Playback stops and shortcuts wait while one is open.
    fn modal_open(&self) -> bool {
        self.dialog.is_some()
            || self.panels.fonts.is_open
            || self.panels.big_text.is_open()
            || self.editor.session.filter().is_some()
            || self.panels.glyph_editor.new_open
            || self.panels.workshop.is_open
    }

    pub fn show(&mut self, ui: &mut Ui) {
        crate::widgets::note_typing(ui.ctx());
        if self.modal_open() {
            self.panels.animation.playback.stop();
        }
        Keyboard::publish(ui.ctx(), self.browser.is_some());
        self.receive();
        self.window(ui.ctx());
        self.backup(ui.ctx());
        self.keep_online_copy(ui.ctx());
        self.keyboard(ui.ctx());
        // A dialog or another window over the editor takes the Escape key: the character window goes.
        if self.modal_open() {
            self.panels.glyph_window.close();
            self.panels.glyph_bubble.close();
        }
        let notice = self.notice.as_deref();
        if let Some(action) = layout::show(ui, &mut self.editor, &mut self.panels, notice) {
            self.perform(action);
        }
        crate::colors::screen_pick(ui.ctx(), &mut self.editor.session, &mut self.panels.colors);
        // A dialog takes the place of the reference panel, which ends its drag, if any.
        if self.dialog.is_some() {
            self.panels.reference.open = false;
        }
        if let Some(request) = self.panels.reference.show(ui.ctx(), &mut self.editor) {
            self.reference_request(request);
        }
        if self.dialog.is_none() {
            // Applied or closed, the workshop leaves nothing for the window to do.
            let _ = self.panels.workshop.show(ui.ctx(), &mut self.editor);
            if let Some(request) = self.panels.fonts.show(ui.ctx(), &mut self.editor) {
                self.font_request(request);
            }
            self.panels.big_text.show(ui.ctx(), &mut self.editor);
            self.panels.filters.show(ui.ctx(), &mut self.editor);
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
                // A paste no longer waited for is not taken when it comes after all.
                if matches!(self.dialog, Some(Dialog::Paste)) {
                    self.awaiting = None;
                    if let Some(browser) = &self.browser {
                        browser.disarm_paste();
                    }
                }
                self.dialog = None;
                self.answer(answer);
                // This frame still shows the dialog. A click answers with input, which brings
                // the next frame; a work that ended on its own thread does not.
                ui.ctx().request_repaint();
                if self.dialog.is_none() {
                    self.dialog = self.queued.take();
                    // A close asked during work: with nothing left to lose, it needs no question.
                    let closing = matches!(
                        self.dialog,
                        Some(Dialog::Unsaved {
                            then: Pending::Close,
                            ..
                        })
                    );
                    if closing && !self.has_unsaved_work() {
                        self.dialog = None;
                        self.proceed(Pending::Close);
                    }
                }
            }
        }
        if std::mem::take(&mut self.opening_website) {
            crate::help_menu::open_website(ui.ctx());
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
        let title = FileText::WindowTitle {
            name: self.editor.title(),
        }
        .to_string();
        if title != self.window_title {
            // The browser build sets the tab title itself: eframe's web backend only warns here.
            #[cfg(not(target_arch = "wasm32"))]
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
        // A page has no window of its own to resize.
        #[cfg(not(target_arch = "wasm32"))]
        if let Some((inner, size)) = ctx.input(|i| {
            let viewport = i.viewport();
            if viewport.minimized == Some(true) || viewport.maximized == Some(true) {
                return None;
            }
            let inner = viewport.inner_rect?;
            let frame = viewport
                .outer_rect
                .map_or(egui::Vec2::ZERO, |outer| outer.size() - inner.size());
            let size = crate::layout::fit_on_screen(inner.size(), frame, viewport.monitor_size?)?;
            Some((inner.size(), size))
        }) && self.oversize != Some(inner)
        {
            self.oversize = Some(inner);
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size));
        }
        if self.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) {
            if self.dialog.as_ref().is_some_and(Dialog::is_waiting) {
                // Work in progress finishes, or is cancelled, before the window goes, and so
                // does a file dialog beside the window: then the question about changes, or
                // none when nothing is left to lose (see `show`).
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.queued = Some(self.unsaved(Pending::Close));
            } else if self.has_unsaved_work() {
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
        if let Some(turn) = action.turn() {
            // A turn does nothing while the animation plays, and does not stop it either.
            if !self.panels.animation.playback.is_playing() {
                self.editor.session.turn_selection(turn);
            }
            return;
        }
        if let Some(step) = action.brush_step() {
            // A setting, not an edit: it neither stops the playback nor joins an undo step.
            self.step_brush(step);
            return;
        }
        if let Some((well, number)) = color_choice(action) {
            // A setting too: the colours of the digit keys, never past the palette.
            self.editor
                .session
                .set_brush_color(well, ColorId(number - 1));
            return;
        }
        if action == Action::NoBackground {
            // The same kind of setting as the colours of the digit keys.
            self.editor.session.clear_background();
            return;
        }
        // The timeline's own actions do what its buttons do, playing or not.
        let animation = &mut self.panels.animation;
        let now = animation.now;
        if crate::animation::commands::act(&mut self.editor, animation, action, now) {
            return;
        }
        // What the canvas shows and the panels that open: settings, not edits, which leave a
        // playback running.
        let surface = &mut self.panels.surface;
        match action {
            Action::ToggleGrid => surface.grid = !surface.grid,
            Action::Transparency => surface.transparency = !surface.transparency,
            Action::ReferencePanel => self.panels.reference.toggle(),
            Action::Filters => self.panels.filters.toggle_list(),
            _ => self.change(action),
        }
    }

    /// The actions that stop a playback: the edits, the tools and the windows.
    fn change(&mut self, action: Action) {
        self.panels.animation.playback.stop();
        if let Some(tool) = action.tool() {
            let action = self.next_variant(action);
            // A variant may be a tool of its own (the loop of U goes through the ellipse).
            let tool = action.tool().unwrap_or(tool);
            if let Some(shape) = action.select_shape() {
                self.editor.session.set_select_shape(shape);
            }
            if let Some(shape) = action.rect_shape() {
                self.editor.session.set_rect_shape(shape);
            }
            if let Some(shape) = action.text_shape() {
                self.editor.session.set_text_shape(shape);
            }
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
            // The "?" button or its key toggles the menu.
            Action::Help => {
                self.dialog = match self.dialog {
                    Some(Dialog::HelpMenu { .. }) => None,
                    _ => Some(Dialog::HelpMenu {
                        selected: 0,
                        fresh: true,
                    }),
                }
            }
            Action::Settings => self.dialog = Some(self.settings_dialog()),
            Action::ToggleTimeline => {
                let open = self.panels.animation.timeline_open();
                self.panels.animation.set_timeline_open(!open);
            }
            Action::Shortcuts => self.dialog = Some(Dialog::help()),
            Action::CustomizeShortcuts => self.dialog = Some(Dialog::shortcuts()),
            Action::WhatsNew => self.dialog = Some(Dialog::WhatsNew),
            Action::About => self.dialog = Some(Dialog::About),
            Action::Website => self.opening_website = true,
            Action::ScreenPicker => self.panels.colors.screen.request(),
            Action::ColorToGlyph => self
                .panels
                .colors
                .send_to(&mut self.editor.session, Well::Glyph),
            Action::ColorToBackground => self
                .panels
                .colors
                .send_to(&mut self.editor.session, Well::Background),
            Action::Fonts => {
                self.editor.session.finish_glyph_stroke();
                self.panels.fonts.open(&mut self.editor);
            }
            _ => self.edit(action),
        }
    }

    /// The action to run for a press of `action`, a tool: pressing the key of Select, Rectangle
    /// (then Ellipse, then Box) or Text while that tool is in use chooses its next variant, in a
    /// loop. The other actions (Lasso, Wand, Box, Big letters, Big pixels) always choose their own.
    fn next_variant(&self, action: Action) -> Action {
        use asciitect_core::{RectShape, SelectShape, TextShape, Tool};
        let session = &self.editor.session;
        let after = |all: &[Action], now: Action| {
            let at = all.iter().position(|a| *a == now).unwrap_or(0);
            all[(at + 1) % all.len()]
        };
        match action {
            Action::Select if session.tool == Tool::Select => {
                let all = SelectShape::ALL.map(Action::of_select_shape);
                after(&all, Action::of_select_shape(session.select_shape()))
            }
            // The order of the variants of the Shapes button: Rectangle, Ellipse, Box.
            Action::Rect if session.tool == Tool::Ellipse => Action::BoxTool,
            Action::Rect if session.tool == Tool::Rect => match session.rect_shape() {
                RectShape::Plain => Action::Ellipse,
                RectShape::Box => Action::Rect,
            },
            Action::Text if session.tool == Tool::Text => {
                let all = TextShape::ALL.map(Action::of_text_shape);
                after(&all, Action::of_text_shape(session.text_shape()))
            }
            _ => action,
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
                let (x, y) = self.paste_point();
                self.editor.session.paste(x, y);
            }
            Action::Delete => session.delete_selection(),
            Action::SelectAll => session.select_all(),
            Action::Deselect => session.clear_selection(),
            Action::Reselect => session.reselect(),
            Action::InvertSelection => session.invert_selection(),
            Action::FillSelection => session.fill_selection(),
            // A refusal (past the cell budget) is told by the session, as for a new layer.
            Action::LayerViaCopy => session.layer_via(false).unwrap_or(()),
            Action::LayerViaCut => session.layer_via(true).unwrap_or(()),
            Action::SelectionMenu => {
                let at = self.selection_menu_point();
                self.open_selection_menu(at);
            }
            Action::ZoomIn => editor
                .view
                .zoom_centered(crate::view::zoom_in(editor.view.zoom)),
            Action::ZoomOut => editor
                .view
                .zoom_centered(crate::view::zoom_out(editor.view.zoom)),
            Action::ZoomFit => editor.fit_pending = true,
            Action::SwapColors => session.swap_brush_colors(),
            Action::ResetColors => session.reset_brush_colors(),
            Action::ToggleReference => session.toggle_reference(),
            Action::PreviousColor | Action::NextColor => {
                let id = session.brush_entry(Well::Glyph).unwrap_or(session.brush.fg);
                let next = if action == Action::NextColor {
                    id.0.checked_add(1)
                } else {
                    id.0.checked_sub(1)
                };
                // The ends of the palette stop the step: no wrapping.
                if let Some(next) = next {
                    session.set_brush_color(Well::Glyph, ColorId(next));
                }
            }
            Action::WriteGlyph => {
                session.toggle_channel(Channel::Glyph);
            }
            Action::WriteColor => {
                session.toggle_channel(Channel::Color);
            }
            Action::WriteBackground => {
                session.toggle_channel(Channel::Background);
            }
            Action::LayerAbove => {
                session.set_layer(session.layer() + 1);
            }
            Action::LayerBelow => {
                if let Some(layer) = session.layer().checked_sub(1) {
                    session.set_layer(layer);
                }
            }
            Action::GlyphWindow => self.panels.colors.open_glyph_window(),
            Action::PickGlyph => {
                let current = self.editor.session.brush.glyph;
                self.panels.glyph_bubble.open(current);
            }
            // Files, help, tools, turns and the colors sent to a well are handled by `perform`.
            Action::FlipHorizontal
            | Action::FlipVertical
            | Action::RotateRight
            | Action::RotateLeft
            | Action::New
            | Action::Open
            | Action::Save
            | Action::SaveAs
            | Action::Export
            | Action::Help
            | Action::Settings
            | Action::ToggleTimeline
            | Action::Shortcuts
            | Action::WhatsNew
            | Action::Website
            | Action::About
            | Action::ScreenPicker
            | Action::ColorToGlyph
            | Action::ColorToBackground
            | Action::Pencil
            | Action::Eraser
            | Action::Rect
            | Action::BoxTool
            | Action::Ellipse
            | Action::Fill
            | Action::Gradient
            | Action::Picker
            | Action::Select
            | Action::Lasso
            | Action::Wand
            | Action::Text
            | Action::BigLetters
            | Action::BigPixels
            | Action::ReferenceTool
            | Action::MoveLayerTool
            | Action::SmallerBrush
            | Action::LargerBrush
            | Action::Fonts
            | Action::CustomizeShortcuts
            | Action::ToggleGrid
            | Action::Transparency
            | Action::ReferencePanel
            | Action::Filters
            | Action::PlayPause
            | Action::PreviousFrame
            | Action::NextFrame
            | Action::FirstFrame
            | Action::LastFrame
            | Action::LoopPlayback
            | Action::OnionSkin
            | Action::NewFrame
            | Action::DuplicateFrame
            | Action::DeleteFrame
            | Action::MoveFrameLeft
            | Action::MoveFrameRight
            | Action::NewLayer
            | Action::DeleteLayer
            | Action::MoveLayerUp
            | Action::MoveLayerDown => {}
            // The colours of the digit keys and no background are settings, done by `perform`.
            Action::GlyphColor1
            | Action::GlyphColor2
            | Action::GlyphColor3
            | Action::GlyphColor4
            | Action::GlyphColor5
            | Action::GlyphColor6
            | Action::GlyphColor7
            | Action::GlyphColor8
            | Action::GlyphColor9
            | Action::BackgroundColor1
            | Action::BackgroundColor2
            | Action::BackgroundColor3
            | Action::BackgroundColor4
            | Action::BackgroundColor5
            | Action::BackgroundColor6
            | Action::BackgroundColor7
            | Action::BackgroundColor8
            | Action::BackgroundColor9
            | Action::NoBackground
            // The cursor keys and the press key are handled in `keyboard.rs` (`run_hit`), where
            // the selection, the text caret and the cell cursor are known.
            | Action::CursorLeft
            | Action::CursorRight
            | Action::CursorUp
            | Action::CursorDown
            | Action::PressRelease => {}
        }
    }

    /// Grows (`step` 1) or shrinks (-1) by one what the Brush group is about, within the sizes it
    /// can have: the tip of the pencil or the eraser, or the thickness of the shapes. With the
    /// group greyed (no such tool, or the box) nothing changes.
    fn step_brush(&mut self, step: i8) {
        use crate::tool_options::BrushSubject;
        let session = &mut self.editor.session;
        match crate::tool_options::brush_subject(session) {
            BrushSubject::Tip(tool) => {
                let Some(tip) = session.tip(tool) else {
                    return;
                };
                let size = tip.size.saturating_add_signed(step);
                session.set_tip(tool, asciitect_core::BrushTip::new(tip.shape, size));
            }
            BrushSubject::Thickness => {
                let thickness = session.thickness().saturating_add_signed(step);
                session.set_thickness(thickness);
            }
            BrushSubject::Box | BrushSubject::Gradient | BrushSubject::Nothing => {}
        }
    }

    /// Where a paste floats: under the pointer, brought back into the image when it is in the
    /// margin (the paste would float out of sight there); else at the corner of the selection's
    /// bounding box, else the top-left corner. A cell of the current layer's drawing: the one
    /// the pointer shows, on a posed layer.
    /// Where the menu of the selection opens: where a right-click asked for it, else at the
    /// middle of the selection on the screen, else at the middle of the canvas.
    fn selection_menu_point(&mut self) -> egui::Pos2 {
        let editor = &mut self.editor;
        if let Some(at) = editor.menu_at.take() {
            return at;
        }
        let session = &editor.session;
        let (cols, rows) = (session.doc().cols(), session.doc().rows());
        let on_selection = editor
            .canvas_image
            .zip(session.selection())
            .map(|(image, region)| {
                let bounds = region.bounds();
                let (x, y) = crate::canvas_overlay::on_screen(session, (bounds.x, bounds.y));
                crate::view::cells_rect(image, cols, rows, x, y, bounds.w, bounds.h).center()
            });
        on_selection
            .or(editor.canvas_area.map(|area| area.center()))
            .unwrap_or(egui::Pos2::ZERO)
    }

    /// Opens the menu of the selection at `at`, or closes it when it is open.
    fn open_selection_menu(&mut self, at: egui::Pos2) {
        self.dialog = match self.dialog {
            Some(Dialog::SelectionMenu { .. }) => None,
            None => Some(Dialog::SelectionMenu {
                selected: 0,
                fresh: true,
                at,
            }),
            // Another dialog keeps the stage.
            Some(_) => return,
        };
    }

    fn paste_point(&self) -> (i32, i32) {
        let editor = &self.editor;
        let (cols, rows) = (
            editor.session.doc().cols() as i32,
            editor.session.doc().rows() as i32,
        );
        editor
            .hover
            .and_then(|(x, y)| editor.session.source_cell(x, y))
            .map(|(x, y)| (x.clamp(0, cols - 1), y.clamp(0, rows - 1)))
            .or_else(|| {
                editor
                    .session
                    .selection()
                    .map(|region| (region.bounds().x, region.bounds().y))
            })
            .unwrap_or((0, 0))
    }

    fn unsaved(&self, then: Pending) -> Dialog {
        Dialog::Unsaved {
            name: self.editor.name(),
            then,
        }
    }

    /// The Settings panel, showing the choices as they are now.
    fn settings_dialog(&self) -> Dialog {
        Dialog::Settings {
            unit: self.panels.animation.duration_unit,
        }
    }

    /// Acts on what was chosen in a dialog.
    fn answer(&mut self, answer: Answer) {
        match answer {
            Answer::Cancel => {}
            Answer::ShowHelp => self.dialog = Some(Dialog::help()),
            Answer::CustomizeShortcuts => self.dialog = Some(Dialog::shortcuts()),
            Answer::Perform(action) => self.perform(action),
            Answer::Language(lang) => {
                asciitect_text::set_lang(lang);
                self.language = Some(lang.code().to_owned());
                if let Some(browser) = &self.browser {
                    browser.speak(lang.code());
                }
                self.dialog = Some(self.settings_dialog());
            }
            Answer::DurationUnit(unit) => {
                self.panels.animation.duration_unit = unit;
                self.dialog = Some(self.settings_dialog());
            }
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
            Answer::AskToDiscard(paths) => self.dialog = Some(Dialog::ConfirmDiscard(paths)),
            Answer::DiscardBackups(paths) => self.discard_backups(&paths),
            Answer::KeepBackups(paths) => self.dialog = Some(Dialog::Recover(paths)),
            #[cfg(not(target_arch = "wasm32"))]
            Answer::ReplaceChanged { then } => self.replace_changed(then),
            #[cfg(not(target_arch = "wasm32"))]
            Answer::SaveElsewhere { then } => self.choose(Purpose::SaveProject { then }),
            #[cfg(not(target_arch = "wasm32"))]
            Answer::ReplaceExisting { path, purpose } => self.act_on(purpose, path),
            Answer::PngReady { bytes, to } => self.deliver(&bytes, to),
            Answer::Failed(message) => self.fail(message),
            #[cfg(not(target_arch = "wasm32"))]
            Answer::Chosen { purpose, path } => self.chosen(purpose, path),
            Answer::Opened {
                doc,
                path,
                #[cfg(not(target_arch = "wasm32"))]
                disk,
            } => {
                let mut editor = Editor::new(*doc);
                #[cfg(not(target_arch = "wasm32"))]
                editor.mark_saved_from_disk(path, disk);
                #[cfg(target_arch = "wasm32")]
                editor.mark_saved(path);
                self.replace_editor(editor);
            }
            Answer::RecoverOnline(id) => self.recover_online(&id),
            Answer::DiscardOnlineBackups(ids) => self.discard_online(&ids),
            Answer::Imported(imported) => {
                let (width, height) = (imported.picture.width(), imported.picture.height());
                self.editor.session.set_reference(imported.picture);
                if imported.reduced_from.is_some() {
                    let notice = crate::reference_panel::reduction_notice(width, height);
                    self.dialog = Some(Dialog::Notice(notice));
                }
            }
            Answer::Decoded { frames, name } => {
                let source = match name {
                    // The file's name, not the folders before it (a path on the desktop).
                    Some(name) => WorkshopSource::File {
                        name: std::path::Path::new(&name).file_name().map_or_else(
                            || name.clone(),
                            |file| file.to_string_lossy().into_owned(),
                        ),
                        frames,
                    },
                    None => WorkshopSource::Pasted { frames },
                };
                self.open_workshop(source);
            }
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
            None => self.choose(Purpose::OpenProject),
            // A page without its browser interface cannot reach any file.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    /// Starts exporting the current frame as a PNG, step by step: the "Exporting PNG" dialog
    /// shows how far it is, and the file goes `to` its destination once ready.
    fn start_png(&mut self, scale: u32, to: Destination) {
        self.editor.settle();
        let doc = std::sync::Arc::new(self.editor.session.doc().clone());
        let job = match asciitect_io::PngJob::new(doc, self.editor.session.frame(), scale) {
            Ok(job) => job,
            Err(error) => return self.fail(error.to_string()),
        };
        match crate::work::Runner::start(job, self.pilot) {
            Ok(runner) => {
                let work = Work::Png {
                    runner: Box::new(runner),
                    to,
                };
                self.dialog = Some(Dialog::Working(Box::new(work)));
            }
            Err(error) => self.fail(
                FileText::CouldNotStartExport {
                    error: error.to_string(),
                }
                .to_string(),
            ),
        }
    }

    /// Starts reading the project `text` that a page handed over: no file of this disk is behind
    /// it, so on the desktop, where the page is replayed, the stamp finds nothing to compare.
    fn start_open(&mut self, name: String, text: &str, path: PathBuf) {
        #[cfg(not(target_arch = "wasm32"))]
        let disk = crate::disk_stamp::DiskStamp::of(&path, text.as_bytes());
        self.start_opening(
            name,
            text,
            path,
            #[cfg(not(target_arch = "wasm32"))]
            disk,
        );
    }

    /// Starts reading the project `text`, step by step: the "Opening project" dialog shows how
    /// far it is; the drawing, once read, takes `path`. `name` starts the error messages.
    /// The first slice is read at once: a small project (most of them) opens now, without the
    /// dialog, and a file that is no project says so now. On the desktop `disk` is the stamp of
    /// the file as `text` was read from it, its date taken before the bytes: a program that
    /// changes the file meanwhile is seen as one that changed it after.
    fn start_opening(
        &mut self,
        name: String,
        text: &str,
        path: PathBuf,
        #[cfg(not(target_arch = "wasm32"))] disk: crate::disk_stamp::DiskStamp,
    ) {
        use asciitect_io::Job;
        let mut job = asciitect_io::ProjectJob::new(std::sync::Arc::from(text));
        match job.step() {
            Ok(asciitect_io::Step::Done { output, .. }) => {
                return self.answer(Answer::Opened {
                    doc: Box::new(output),
                    path,
                    #[cfg(not(target_arch = "wasm32"))]
                    disk,
                });
            }
            Ok(asciitect_io::Step::Pending { .. }) => {}
            Err(error) => return self.fail(format!("{name}: {error}")),
        }
        match crate::work::Runner::start(job, self.pilot) {
            Ok(runner) => {
                let work = Work::Open {
                    runner,
                    name,
                    path,
                    #[cfg(not(target_arch = "wasm32"))]
                    disk,
                };
                self.dialog = Some(Dialog::Working(Box::new(work)));
            }
            Err(error) => self.fail(
                FileText::CouldNotStartReadingFile {
                    name,
                    error: error.to_string(),
                }
                .to_string(),
            ),
        }
    }

    /// Starts reading an image into the reference: the "Importing image…" dialog shows first,
    /// then the image, once read, replaces any reference as one undo step. `name`, the file's,
    /// starts the message of an image that cannot be read; a pasted image has none.
    fn start_import(&mut self, job: ImportPictureJob, name: Option<String>) {
        match crate::work::Runner::start(job, self.pilot) {
            Ok(runner) => {
                let work = Work::Picture {
                    runner,
                    name,
                    painted_in: None,
                };
                self.dialog = Some(Dialog::Working(Box::new(work)));
            }
            Err(error) => self.fail(
                FileText::CouldNotStartReadingImage {
                    error: error.to_string(),
                }
                .to_string(),
            ),
        }
    }

    /// Hands a finished export over: written on the desktop, downloaded in a page.
    fn deliver(&mut self, bytes: &[u8], to: Destination) {
        let delivered = match to {
            #[cfg(not(target_arch = "wasm32"))]
            Destination::File(path) => self.editor.export_png_bytes(&path, bytes),
            Destination::Download(name) => match &self.browser {
                Some(browser) => browser.download(&name, bytes),
                None => Ok(()),
            },
        };
        if let Err(message) = delivered {
            self.fail(message);
        }
    }

    /// Whether a file can leave the window: written on the desktop, downloaded in a page.
    fn can_save_files(&self) -> bool {
        self.browser.is_some() || cfg!(not(target_arch = "wasm32")) // text-ok
    }

    /// Hands an export over: as a download named after the drawing in a page, through the
    /// system's save dialog on the desktop.
    fn export(&mut self, what: Output) {
        match self.browser {
            Some(_) => self.download_export(what),
            #[cfg(not(target_arch = "wasm32"))]
            None => self.choose(match what {
                Output::Png { scale } => Purpose::ExportPng { scale },
                Output::Gif(bytes) => Purpose::ExportGif(bytes),
                Output::Text(text) => Purpose::ExportText(text),
            }),
            // A page without its browser interface cannot reach any file.
            #[cfg(target_arch = "wasm32")]
            None => {}
        }
    }

    /// Starts saving the drawing: in a page, by opening the window that asks for a name, which
    /// carries `then` to go on once the drawing is downloaded; on the desktop, by writing the
    /// file (asking for one when `choose` or when it has none, which carries `then` as well).
    /// Returns whether the drawing is saved by now: never in a page, and not once a file is asked
    /// for, where `then` goes on after the answer.
    fn begin_save(&mut self, choose: bool, then: Option<Pending>) -> bool {
        match self.browser {
            Some(_) => {
                self.ask_for_name(then);
                false
            }
            #[cfg(not(target_arch = "wasm32"))]
            None => self.save_with_picker(choose, then),
            #[cfg(target_arch = "wasm32")]
            None => {
                let _ = choose;
                false
            }
        }
    }

    /// Shows another document; the backup of the previous one is out of date. The person's
    /// animation choices and tool settings carry over, the rest starts afresh.
    fn replace_editor(&mut self, mut editor: Editor) {
        // The right-click tool, the masks and the fill mode belong to the person, not to the file.
        editor
            .session
            .adopt_tool_settings(self.editor.session.tool_settings());
        self.editor = editor;
        self.panels.animation = self.panels.animation.for_new_document();
        self.panels.fonts = self.panels.fonts.for_new_document();
        self.panels.glyph_editor = crate::glyph_editor::GlyphEditor::default();
        // What the workshop remembers belongs to the person, not to the file.
        let remembered = self.panels.workshop.remembered().clone();
        self.panels.workshop = crate::workshop::Workshop::default();
        self.panels.workshop.remember(remembered);
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(autosave) = &mut self.autosave {
            autosave.document_replaced();
        }
    }

    /// Says what went wrong, after the dialog already open if there is one.
    fn fail(&mut self, message: String) {
        self.say(Dialog::Error(message));
    }

    /// Says `message`, which reports nothing wrong, after the dialog already open if there is one.
    fn notify(&mut self, message: String) {
        self.say(Dialog::Notice(message));
    }

    /// Shows `dialog`, or keeps it for when the one already open closes.
    fn say(&mut self, dialog: Dialog) {
        match self.dialog {
            Some(_) => self.queued = Some(dialog),
            None => self.dialog = Some(dialog),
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
        // A page opens addresses itself; the desktop hands them to the system.
        #[cfg(not(target_arch = "wasm32"))]
        crate::help_menu::follow(ui.ctx());
    }
}

/// The well and the number (one to nine) that a colour action of the digit keys chooses.
fn color_choice(action: Action) -> Option<(Well, u32)> {
    use Action::*;
    let choice = match action {
        GlyphColor1 => (Well::Glyph, 1),
        GlyphColor2 => (Well::Glyph, 2),
        GlyphColor3 => (Well::Glyph, 3),
        GlyphColor4 => (Well::Glyph, 4),
        GlyphColor5 => (Well::Glyph, 5),
        GlyphColor6 => (Well::Glyph, 6),
        GlyphColor7 => (Well::Glyph, 7),
        GlyphColor8 => (Well::Glyph, 8),
        GlyphColor9 => (Well::Glyph, 9),
        BackgroundColor1 => (Well::Background, 1),
        BackgroundColor2 => (Well::Background, 2),
        BackgroundColor3 => (Well::Background, 3),
        BackgroundColor4 => (Well::Background, 4),
        BackgroundColor5 => (Well::Background, 5),
        BackgroundColor6 => (Well::Background, 6),
        BackgroundColor7 => (Well::Background, 7),
        BackgroundColor8 => (Well::Background, 8),
        BackgroundColor9 => (Well::Background, 9),
        _ => return None,
    };
    Some(choice)
}
