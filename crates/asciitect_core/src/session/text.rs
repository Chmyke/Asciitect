//! Text entry in the cell grid.

use super::*;

impl Session {
    /// Where the next typed character goes, or `None` when no text is being entered.
    pub fn text_cursor(&self) -> Option<TextCursor> {
        self.text_cursor
    }

    /// True when typed characters go to the canvas rather than to shortcuts.
    pub fn accepts_text(&self) -> bool {
        self.tool == Tool::Text && self.text_cursor.is_some()
    }

    /// Stops text entry: the cursor goes away until the next click with the text tool.
    pub fn end_text(&mut self) {
        self.text_cursor = None;
    }

    /// Writes the glyph standing for `ch` at the cursor, through the mask, and advances.
    /// Characters the font does not have are skipped. On a locked layer nothing is written and
    /// the cursor stays where it is: the refusal is noted, see `refused()`.
    pub fn type_char(&mut self, ch: char) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        self.erase_refused = None;
        if self.locked() {
            self.refuse(Refused::LayerLocked);
            return;
        }
        let Some(glyph) = self.doc.font.by_char(ch) else {
            return;
        };
        let at = [(cursor.x, cursor.y)];
        let brush = self.resolve_brush(&at, Some(glyph));
        self.write_with(&at, painted(self.mask, brush));
        self.text_cursor = Some(TextCursor {
            x: cursor.x.saturating_add(1),
            ..cursor
        });
    }

    /// Moves the cursor down one row, back to the column where text entry started.
    pub fn text_newline(&mut self) {
        if let Some(cursor) = self.text_cursor.as_mut() {
            cursor.x = cursor.home_x;
            cursor.y = cursor.y.saturating_add(1);
        }
    }

    /// Moves the cursor back one column and erases the cell there as the eraser would; does
    /// nothing in the first column. On a locked layer the cursor stays where it is and the
    /// refusal is noted, see `refused()`.
    pub fn text_backspace(&mut self) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        if cursor.x <= 0 {
            return;
        }
        if self.locked() {
            // Returns before `note_erase_refusal`, so the lock is the one reason given, not also a
            // mask that would erase nothing.
            self.refuse(Refused::LayerLocked);
            return;
        }
        let cursor = TextCursor {
            x: cursor.x - 1,
            ..cursor
        };
        self.note_erase_refusal();
        self.write_with(&[(cursor.x, cursor.y)], erased(self.mask));
        self.text_cursor = Some(cursor);
    }

    /// Pastes text as one edit. CRLF is one newline; unavailable characters are skipped. On a
    /// locked layer nothing happens but the refusal being noted, see `refused()`.
    pub fn paste_text(&mut self, text: &str) {
        if !self.accepts_text() {
            return;
        }
        if self.locked() {
            self.refuse(Refused::LayerLocked);
            return;
        }
        self.finish_glyph_stroke();
        self.one_step(|session| {
            let mut chars = text.chars().peekable();
            while let Some(ch) = chars.next() {
                match ch {
                    '\r' => {
                        if chars.peek() == Some(&'\n') {
                            chars.next();
                        }
                        session.text_newline();
                    }
                    '\n' => session.text_newline(),
                    _ => session.type_char(ch),
                }
            }
        });
    }

    /// Moves the insertion point within the canvas, including its trailing column.
    pub fn move_text_cursor(&mut self, dx: i32, dy: i32) {
        if let Some(cursor) = &mut self.text_cursor {
            cursor.x = cursor.x.saturating_add(dx).clamp(0, self.doc.cols() as i32);
            cursor.y = cursor
                .y
                .saturating_add(dy)
                .clamp(0, self.doc.rows() as i32 - 1);
        }
    }

    /// Moves the cursor back to the column where text entry started.
    pub fn text_home(&mut self) {
        if let Some(cursor) = &mut self.text_cursor {
            cursor.x = cursor.home_x;
        }
    }

    /// Moves after the last occupied cell on the row, or to the line origin.
    pub fn text_end(&mut self) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return;
        };
        let x = (0..self.doc.cols() as i32)
            .rev()
            .find(|&x| grid.get(x, cursor.y).is_some_and(|cell| !cell.is_empty()))
            .map_or(cursor.home_x, |x| x + 1);
        self.text_cursor = Some(TextCursor { x, ..cursor });
    }
}
