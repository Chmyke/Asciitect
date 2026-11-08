//! What the keys do in the window, beyond the shortcut table.

use eframe::egui::{self, Event, Key};

use super::App;
use crate::shortcuts::{Action, Keyboard};

/// The keys a focused widget that is not a text field takes for itself: egui presses the button
/// on Enter and Space, and moves the focus on an arrow.
fn focused_widget_owns(key: Key) -> bool {
    matches!(
        key,
        Key::Enter | Key::Space | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
    )
}

/// The action a typed character stands for, while the action keeps its own key: `[` and `]`,
/// which AltGr layouts (AZERTY) write with a modifier egui may not map to the bracket keys, and
/// `+`, a key of its own on AZERTY and on the keypad while the zoom in key is `=`.
fn typed_action(ctx: &egui::Context, text: &str) -> Option<Action> {
    let action = match text {
        "[" => Action::SmallerBrush,
        "]" => Action::LargerBrush,
        "+" => Action::ZoomIn,
        _ => return None,
    };
    (Keyboard::of(ctx).binding(action) == action.default_binding()).then_some(action)
}

/// How many key presses of each action a character stands for (by `Action as usize`) the batch
/// holds. The typed character of a press comes before or after the press, so the two are
/// matched by count and not by order: a press and its character make one step.
fn typed_key_presses(
    ctx: &egui::Context,
    events: &[Event],
) -> std::collections::HashMap<usize, usize> {
    let keyboard = Keyboard::of(ctx);
    let mut presses = std::collections::HashMap::new();
    for event in events {
        if let Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
            && let Some(action) = keyboard.resolve(*key, *modifiers)
            && matches!(
                action,
                Action::SmallerBrush | Action::LargerBrush | Action::ZoomIn
            )
        {
            *presses.entry(action as usize).or_default() += 1;
        }
    }
    presses
}

impl App {
    /// Copies or cuts, then puts the text of the clipboard on the system clipboard: the window
    /// only receives a paste when that holds text.
    pub(super) fn copy_out(&mut self, ctx: &egui::Context, action: Action) {
        self.perform(action);
        if let Some(text) = self.editor.session.clipboard_text() {
            ctx.copy_text(text);
        }
    }

    /// Something transient is open that Escape calls off, and calling it off is all Escape
    /// does then: a swatch being edited, the size or the reference panel, the Brush menu or the
    /// menu of the Select button, a handle or a mirror axis being dragged. They see the key
    /// later in the frame.
    pub(super) fn escape_is_taken(&self) -> bool {
        self.editor.session.palette_edit().is_some()
            || self.panels.resize.open
            || self.panels.resize.bar.is_typing()
            || self.panels.brush.is_open()
            || self.panels.variant_menu.is_open()
            || self.panels.reference.open
            || self.panels.glyph_window.is_open()
            || self.editor.handle_drag.is_some()
            || self.editor.axis_drag.is_some()
    }

    /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
    /// A text field takes every key. A button reached by Tab keeps the keys egui gives it (Enter
    /// and Space press it, the arrows move the focus); every other key still runs its shortcut.
    pub(super) fn keyboard(&mut self, ctx: &egui::Context) {
        if self.modal_open() || ctx.text_edit_focused() {
            return;
        }
        let widget_has_focus = ctx.memory(|memory| memory.focused()).is_some();
        let events = ctx.input(|i| i.events.clone());
        let keyed = typed_key_presses(ctx, &events);
        let mut texts_seen: std::collections::HashMap<usize, usize> = Default::default();
        for event in events {
            let typing = self.editor.session.accepts_text();
            match event {
                Event::Copy => self.copy_out(ctx, Action::Copy),
                Event::Cut => self.copy_out(ctx, Action::Cut),
                Event::Paste(text) => {
                    if typing {
                        self.editor.session.paste_text(&text);
                    } else {
                        // Like every action, a paste ends the playback.
                        self.panels.animation.playback.stop();
                        let (x, y) = self.paste_point();
                        self.editor.session.paste_system_text(&text, x, y);
                    }
                }
                Event::Text(text) if typing => {
                    for ch in text.chars() {
                        self.editor.session.type_char(ch);
                    }
                }
                Event::Text(text) => {
                    // A typed `[`, `]` or `+` stands in for a key egui may not map (see
                    // `typed_action`).
                    if let Some(action) = typed_action(ctx, &text) {
                        let seen = texts_seen.entry(action as usize).or_default();
                        *seen += 1;
                        // A key press of the same batch has run (or will run) one step per
                        // press; the typed characters beyond those presses are the ones that
                        // act, whichever of the two the platform sends first.
                        if *seen > keyed.get(&(action as usize)).copied().unwrap_or(0) {
                            self.perform(action);
                        }
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if widget_has_focus && !modifiers.command && focused_widget_owns(key) {
                        continue;
                    }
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
                        // A page sends the key and then the event for a cut, a copy or a paste:
                        // the event alone acts, so that it acts once.
                        && !matches!(action, Action::Cut | Action::Copy | Action::Paste)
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
