//! The editor window: panels around the canvas, and what buttons and keys do.

use eframe::egui::{self, Event, Key, Ui};

use crate::canvas::{self, Surface};
use crate::editor::Editor;
use crate::shortcuts::{self, Action};
use crate::{bars, tools};

/// Width of the tools and colors panel, in points.
const TOOLS_WIDTH: f32 = 184.0;

/// Starting width of the glyph panel, in points.
const GLYPHS_WIDTH: f32 = 220.0;

/// The editor window. `show` draws all of it, so tests drive it without a window.
#[derive(Default)]
pub struct App {
    pub editor: Editor,
    surface: Surface,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.keyboard(ui.ctx());
        let mut clicked = None;
        egui::Panel::top("top_bar").show(ui, |ui| {
            clicked = clicked.or(bars::top(ui, &self.editor));
        });
        egui::Panel::bottom("status_bar").show(ui, |ui| bars::status(ui, &self.editor));
        egui::Panel::left("tools")
            .exact_size(TOOLS_WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                clicked = clicked.or(tools::show(ui, &self.editor));
            });
        egui::Panel::right("glyphs")
            .default_size(GLYPHS_WIDTH)
            .show(ui, |_ui| {});
        egui::CentralPanel::no_frame().show(ui, |ui| {
            canvas::show(ui, &mut self.editor, &mut self.surface);
        });
        if let Some(action) = clicked {
            self.perform(action);
        }
    }

    /// Does what a button or a shortcut asks.
    pub fn perform(&mut self, action: Action) {
        let editor = &mut self.editor;
        if let Some(tool) = action.tool() {
            editor.session.tool = tool;
            return;
        }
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
            Action::ZoomIn => editor.view.zoom_centered(editor.view.zoom + 1),
            Action::ZoomOut => editor
                .view
                .zoom_centered(editor.view.zoom.saturating_sub(1)),
            Action::ZoomFit => editor.fit_pending = true,
            Action::Pencil
            | Action::Eraser
            | Action::Line
            | Action::Rect
            | Action::Fill
            | Action::Picker
            | Action::Select
            | Action::Text => {} // Chosen above.
        }
    }

    /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
    fn keyboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let typing = self.editor.session.accepts_text();
            match event {
                Event::Copy => self.perform(Action::Copy),
                Event::Cut => self.perform(Action::Cut),
                Event::Paste(_) => self.perform(Action::Paste),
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
                    if typing && !modifiers.command {
                        let session = &mut self.editor.session;
                        match key {
                            Key::Enter => session.text_newline(),
                            Key::Backspace => session.text_backspace(),
                            Key::Escape => session.end_text(),
                            _ => {}
                        }
                    } else if let Some(action) = shortcuts::resolve(key, modifiers) {
                        self.perform(action);
                    }
                }
                _ => {}
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
