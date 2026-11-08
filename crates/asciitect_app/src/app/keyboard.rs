//! What the keys do in the window, beyond the shortcut table.

use eframe::egui::{self, Event, Key};

use super::App;
use crate::shortcuts::{Action, Hit, Keyboard};

/// The keys a focused widget that is not a text field takes for itself: egui presses the button
/// on Enter and Space, and moves the focus on an arrow.
fn focused_widget_owns(key: Key) -> bool {
    matches!(
        key,
        Key::Enter | Key::Space | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
    )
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
            || self.panels.glyph_bubble.is_open()
            || self.editor.handle_drag.is_some()
            || self.editor.axis_drag.is_some()
    }

    /// What the keys do. Every press runs one action of the table (`Keyboard::hits`): by its key,
    /// else by the position of its digit, else by the character it typed. Typed text goes to the
    /// canvas while the text tool has a cursor, where the table keeps only the actions with Ctrl
    /// and the four cursor keys. A text field takes every key. A button reached by Tab keeps the
    /// keys egui gives it (Enter and Space press it, the arrows move the focus).
    pub(super) fn keyboard(&mut self, ctx: &egui::Context) {
        if self.modal_open() || ctx.text_edit_focused() {
            return;
        }
        let widget_has_focus = ctx.memory(|memory| memory.focused()).is_some();
        let events = ctx.input(|i| i.events.clone());
        if self.panels.glyph_bubble.is_open() {
            self.bubble_keys(ctx, &events);
            return;
        }
        // A focused widget keeps the arrows and Enter: the window's sheet must not act too.
        let taken = if widget_has_focus {
            Vec::new()
        } else {
            self.glyph_window_keys(&events)
        };
        let hits = Keyboard::of(ctx).hits(&events);
        let any_text = events.iter().any(|event| matches!(event, Event::Text(_)));
        for (at, event) in events.into_iter().enumerate() {
            if taken.contains(&at) {
                continue;
            }
            let typing = self.editor.session.accepts_text();
            let hit = hits.iter().find(|hit| hit.event == at).copied();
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
                // A sign typed with no key of its own (AltGr on AZERTY) runs its action.
                Event::Text(_) => {
                    if let Some(hit) = hit {
                        self.run_hit(hit);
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
                        self.editor.key_cursor.pressed = None;
                        continue;
                    }
                    let commits = hit.is_some_and(|hit| hit.action == Action::PressRelease)
                        && self.editor.session.has_floating_selection();
                    if typing && !modifiers.command && !commits {
                        let session = &mut self.editor.session;
                        match key {
                            Key::Enter => session.text_newline(),
                            Key::Backspace => session.text_backspace(),
                            Key::Escape => session.end_text(),
                            Key::Home => session.text_home(),
                            Key::End => session.text_end(),
                            // A key that types its own character writes it: the caret moves
                            // only by a press with no text, such as an arrow. (A page that
                            // sends no text events for a printable key rebound to a cursor
                            // action moves the caret there too: that is the rebound key.)
                            _ => {
                                if let Some(hit) = hit
                                    && !any_text
                                    && let Some((dx, dy)) = cursor_step(hit.action)
                                {
                                    session.move_text_cursor(dx, dy);
                                }
                            }
                        }
                    } else if let Some(hit) = hit {
                        self.run_hit(hit);
                    }
                }
                _ => {}
            }
        }
    }

    /// The glyph bubble is open: it takes the frame's key and text events, so no shortcut
    /// fires. Escape that closes it is not left for anything else to see.
    fn bubble_keys(&mut self, ctx: &egui::Context, events: &[Event]) {
        let font = self.editor.session.doc().font.clone();
        let picked = self
            .panels
            .glyph_bubble
            .keys(events, &font, crate::glyph_bubble::COLUMNS);
        if let Some(id) = picked {
            self.editor.session.use_glyph(Some(id));
        }
        if !self.panels.glyph_bubble.is_open() {
            ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Escape));
        }
    }

    /// The character window is open: the arrows and Enter drive its sheet, and no shortcut
    /// sees them. Returns the positions of the events it took.
    fn glyph_window_keys(&mut self, events: &[Event]) -> Vec<usize> {
        use crate::glyphs::NavKey;
        let mut taken = Vec::new();
        if !self.panels.glyph_window.is_open() {
            return taken;
        }
        for (at, event) in events.iter().enumerate() {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
                && modifiers.is_none()
            {
                let nav = match key {
                    Key::ArrowLeft => NavKey::Left,
                    Key::ArrowRight => NavKey::Right,
                    Key::ArrowUp => NavKey::Up,
                    Key::ArrowDown => NavKey::Down,
                    Key::Enter => NavKey::Enter,
                    _ => continue,
                };
                self.panels.glyph_window.key(nav);
                taken.push(at);
            }
        }
        taken
    }

    /// Does what an action asked by the keyboard asks, where the table does more than `perform`:
    /// the cursor keys nudge a selection or move the key cursor, the press key places a floating
    /// selection or presses the cursor's cell.
    fn run_hit(&mut self, hit: Hit) {
        let Hit {
            action, shifted, ..
        } = hit;
        if let Some((dx, dy)) = cursor_step(action) {
            let session = &self.editor.session;
            // A key press held on the selection is a gesture the arrows extend, not a nudge.
            if session.tool == asciitect_core::Tool::Select
                && self.editor.key_cursor.pressed.is_none()
                && (session.selection().is_some() || session.has_floating_selection())
            {
                let by = if shifted { NUDGE_BY_EIGHT } else { 1 };
                self.editor.session.move_selection(dx * by, dy * by);
            } else {
                self.key_cursor_step(dx, dy, shifted);
            }
        } else if action == Action::PressRelease {
            if self.editor.session.has_floating_selection() {
                self.editor.session.commit_floating();
            } else {
                self.key_press(shifted);
            }
        } else if !matches!(action, Action::Cut | Action::Copy | Action::Paste)
            && !(action == Action::Deselect && self.escape_is_taken())
        {
            // A page sends the key and then the event for a cut, a copy or a paste: the event
            // alone acts (above), so that it acts once.
            self.perform(action);
        }
    }

    /// Moves the cell cursor by `dx`, `dy` cells, eight times that when `shifted`. The first
    /// step puts it on the cell under the mouse, else on the middle of what is visible. While
    /// a key press is held, the step is a move of the pointer with the button down. The view
    /// scrolls to keep the cursor in sight.
    fn key_cursor_step(&mut self, dx: i32, dy: i32, shifted: bool) {
        let Some((area, image)) = self.canvas_geometry() else {
            return;
        };
        let editor = &mut self.editor;
        let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
        let visible = crate::view::uncovered(area, editor.overlay_right, editor.overlay_left);
        let center = crate::view::cell_at(image, cols, rows, visible.center());
        let hover = editor.hover;
        editor
            .key_cursor
            .step(hover, center, dx, dy, shifted, cols, rows);
        editor.key_cursor.drag(&mut editor.session);
        self.reveal_key_cursor(area, image);
    }

    /// Presses (or, the second time, releases) the cell under the cell cursor with the left
    /// button, or the right one when `shifted`. With no cursor yet, it is put where a first
    /// step would put it.
    fn key_press(&mut self, shifted: bool) {
        if self.editor.key_cursor.at.is_none() && true {
            self.key_cursor_step(0, 0, false);
        }
        let button = if shifted {
            asciitect_core::Button::Right
        } else {
            asciitect_core::Button::Left
        };
        let editor = &mut self.editor;
        editor.key_cursor.press(&mut editor.session, button);
    }

    /// Where the canvas and the drawing lay in the last frame.
    fn canvas_geometry(&self) -> Option<(egui::Rect, egui::Rect)> {
        Some((self.editor.canvas_area?, self.editor.canvas_image?))
    }

    /// Scrolls the view so that the cell cursor is inside the part of the canvas in sight.
    fn reveal_key_cursor(&mut self, area: egui::Rect, image: egui::Rect) {
        let editor = &mut self.editor;
        let Some((x, y)) = editor.key_cursor.at else {
            return;
        };
        let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
        let visible = crate::view::uncovered(area, editor.overlay_right, editor.overlay_left);
        let cell = crate::view::cells_rect(image, cols, rows, x, y, 1, 1);
        let ppp = editor.canvas_ppp;
        let image_px = image.size() * ppp / editor.view.zoom;
        crate::view::reveal(&mut editor.view, visible, image_px, ppp, cell);
    }
}

/// How many cells the cursor keys move a selection with Shift held.
const NUDGE_BY_EIGHT: i32 = 8;

/// The step of a cursor action, one cell: left, right, up or down.
fn cursor_step(action: Action) -> Option<(i32, i32)> {
    match action {
        Action::CursorLeft => Some((-1, 0)),
        Action::CursorRight => Some((1, 0)),
        Action::CursorUp => Some((0, -1)),
        Action::CursorDown => Some((0, 1)),
        _ => None,
    }
}
