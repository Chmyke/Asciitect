//! The cell cursor: drawing with the keyboard. The arrows move a cell outline over the drawing,
//! Enter presses the left button on it and Enter again releases it (Shift+Enter: the right
//! button). Between the two, each step is a pointer move with the button down.

use asciitect_core::{Button, SelectShape, Session, Tool};

/// How many cells a step goes with Shift held.
const FAR: i32 = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyCursor {
    /// The cell the cursor is on; `None` while the mouse has the canvas.
    pub at: Option<(i32, i32)>,
    /// The button a key press holds down, if any.
    pub pressed: Option<Button>,
}

impl KeyCursor {
    /// First step: start at `hover` if Some, else `center`; later steps move by (dx, dy)
    /// (x 8 when `far`), clamped to 0..cols, 0..rows.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        hover: Option<(i32, i32)>,
        center: (i32, i32),
        dx: i32,
        dy: i32,
        far: bool,
        cols: u32,
        rows: u32,
    ) {
        let by = if far { FAR } else { 1 };
        let next = match self.at {
            Some((x, y)) => (x + dx * by, y + dy * by),
            None => hover.unwrap_or(center),
        };
        self.at = Some(next);
        self.clamp(cols, rows);
    }

    /// Brings the cursor back inside a drawing of `cols` x `rows` cells, after the drawing has
    /// become smaller (a resize, its undo, another file).
    pub fn clamp(&mut self, cols: u32, rows: u32) {
        if let Some((x, y)) = self.at {
            let clamp = |value: i32, count: u32| value.clamp(0, count.max(1) as i32 - 1);
            self.at = Some((clamp(x, cols), clamp(y, rows)));
        }
    }

    /// Enter (Left) or Shift+Enter (Right) at the cursor. One-shot tools (Fill, Picker, Select
    /// with the Wand shape) and Text press and release at once; others toggle a held press.
    pub fn press(&mut self, session: &mut Session, button: Button) {
        if self.pressed.is_some() {
            self.release(session);
            return;
        }
        let Some((x, y)) = self.at else {
            return;
        };
        let tool = match button {
            Button::Left => session.tool,
            Button::Right => session.right_tool(),
        };
        // The Reference tool writes no cell and holds no button.
        if tool == Tool::Reference {
            return;
        }
        session.set_layer_pointer(x as f32 + 0.5, y as f32 + 0.5);
        session.pointer_down_by(button, x, y);
        if session.gesture_button() != Some(button) {
            return;
        }
        if one_shot(tool, session.select_shape()) {
            session.pointer_up_by(button, x, y);
        } else {
            self.pressed = Some(button);
        }
    }

    /// Follows a step of the cursor while a key press is held.
    pub fn drag(&self, session: &mut Session) {
        if let (Some(_), Some((x, y))) = (self.pressed, self.at) {
            session.set_layer_pointer(x as f32 + 0.5, y as f32 + 0.5);
            session.pointer_drag(x, y);
        }
    }

    /// Ends a held press (a real mouse press calls this first).
    pub fn release(&mut self, session: &mut Session) {
        if let (Some(button), Some((x, y))) = (self.pressed.take(), self.at) {
            session.pointer_up_by(button, x, y);
        }
    }

    /// The mouse moved over the drawing: the cursor goes.
    pub fn hide(&mut self) {
        self.at = None;
    }
}

/// Tools that act at the press and keep nothing held.
fn one_shot(tool: Tool, shape: SelectShape) -> bool {
    match tool {
        Tool::Fill | Tool::Picker | Tool::Text => true,
        Tool::Select => shape == SelectShape::Wand,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_step_starts_at_the_mouse_else_the_center() {
        let mut cursor = KeyCursor::default();
        cursor.step(Some((3, 4)), (8, 5), 1, 0, false, 16, 8);
        assert_eq!(cursor.at, Some((3, 4)));
        cursor.step(Some((9, 9)), (8, 5), 1, 0, false, 16, 8);
        assert_eq!(cursor.at, Some((4, 4)), "later steps move");
        let mut cursor = KeyCursor::default();
        cursor.step(None, (8, 5), -1, 0, false, 16, 8);
        assert_eq!(cursor.at, Some((8, 5)));
    }

    #[test]
    fn steps_clamp_to_the_drawing() {
        let mut cursor = KeyCursor {
            at: Some((0, 0)),
            pressed: None,
        };
        cursor.step(None, (0, 0), -1, -1, false, 16, 8);
        assert_eq!(cursor.at, Some((0, 0)));
        cursor.at = Some((15, 7));
        cursor.step(None, (0, 0), 1, 1, false, 16, 8);
        assert_eq!(cursor.at, Some((15, 7)));
    }

    #[test]
    fn clamp_brings_the_cursor_back_into_a_smaller_drawing() {
        let mut cursor = KeyCursor {
            at: Some((30, 20)),
            pressed: None,
        };
        cursor.clamp(16, 8);
        assert_eq!(cursor.at, Some((15, 7)));
        cursor.clamp(40, 40);
        assert_eq!(cursor.at, Some((15, 7)), "a bigger drawing moves nothing");
        let mut hidden = KeyCursor::default();
        hidden.clamp(4, 4);
        assert_eq!(hidden.at, None);
    }

    #[test]
    fn shift_steps_eight_cells() {
        let mut cursor = KeyCursor {
            at: Some((2, 3)),
            pressed: None,
        };
        cursor.step(None, (0, 0), 1, 0, true, 40, 40);
        assert_eq!(cursor.at, Some((10, 3)));
        cursor.step(None, (0, 0), 0, -1, true, 40, 40);
        assert_eq!(cursor.at, Some((10, 0)), "clamped at the top");
    }
}
