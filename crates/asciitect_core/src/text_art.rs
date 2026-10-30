//! A text from another program read as a drawing: one cell per character, to paste.

use std::iter::Peekable;
use std::str::Chars;

use crate::{Cell, ColorId, Font, GlyphId, Ink, MAX_CANVAS};

/// A tab moves to the next column that is a multiple of this.
const TAB_STOP: usize = 8;

/// A text read as cells: `w` × `h` cells, row by row, cropped to what it draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextArt {
    pub w: u32,
    pub h: u32,
    pub cells: Vec<Cell>,
    /// How many characters the font lacks: each left a transparent cell.
    pub missing: usize,
    /// Columns or lines past `MAX_CANVAS` were dropped.
    pub cut: bool,
    /// The column and the line of the text where the first cell kept lies: the blank columns
    /// and lines cropped off its left and its top.
    pub left: u32,
    pub top: u32,
}

impl TextArt {
    /// A text with nothing left to draw: no cell, whatever was lost on the way.
    fn nothing(missing: usize, cut: bool) -> Self {
        Self {
            w: 0,
            h: 0,
            cells: Vec::new(),
            missing,
            cut,
            left: 0,
            top: 0,
        }
    }
}

/// The columns and lines a text draws on: first and last, both included.
#[derive(Clone, Copy)]
struct Bounds {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

impl Bounds {
    /// These bounds grown to hold the cell at (`col`, `row`).
    fn around(self, col: usize, row: usize) -> Self {
        Self {
            left: self.left.min(col),
            top: self.top.min(row),
            right: self.right.max(col),
            bottom: self.bottom.max(row),
        }
    }
}

/// Reads `text` as a drawing in `font`: each character a cell of color `fg` without background.
pub fn read_text_art(text: &str, font: &Font, fg: ColorId) -> TextArt {
    // The text is read twice rather than kept whole: once to find what it draws, once to fill
    // only the cells that stay, so that an enormous text never takes more room than the largest
    // canvas.
    let mut missing = 0;
    let mut bounds: Option<Bounds> = None;
    scan(text, font, |col, row, glyph| {
        if glyph.is_none() {
            missing += 1;
        } else {
            bounds = Some(match bounds {
                Some(bounds) => bounds.around(col, row),
                None => Bounds {
                    left: col,
                    top: row,
                    right: col,
                    bottom: row,
                },
            });
        }
    });
    let Some(bounds) = bounds else {
        return TextArt::nothing(missing, false);
    };

    let limit = MAX_CANVAS as usize;
    let (full_w, full_h) = (
        bounds.right - bounds.left + 1,
        bounds.bottom - bounds.top + 1,
    );
    let (w, h) = (full_w.min(limit), full_h.min(limit));
    let cut = full_w > w || full_h > h;
    let mut cells = vec![Cell::EMPTY; w * h];
    let mut painted = false;
    scan(text, font, |col, row, glyph| {
        let Some(glyph) = glyph else { return };
        let (x, y) = (col - bounds.left, row - bounds.top);
        if x < w && y < h {
            cells[y * w + x] = Cell {
                ink: Some(Ink { glyph, fg }),
                bg: None,
            };
            painted = true;
        }
    });
    // Everything painted may lie past the cut: then nothing is left, as for a text of spaces.
    if !painted {
        return TextArt::nothing(missing, cut);
    }
    TextArt {
        w: w as u32,
        h: h as u32,
        cells,
        missing,
        cut,
        // Within a text no larger than the largest canvas, past which nothing is drawn anyway.
        left: bounds.left.min(limit) as u32,
        top: bounds.top.min(limit) as u32,
    }
}

/// Walks `text` and calls `visit` with the column, the line and the glyph of every character that
/// takes a cell and is not a space: `None` for a character the font lacks. Line ends, tabs,
/// spaces, escape sequences and control characters only move the position.
fn scan(text: &str, font: &Font, mut visit: impl FnMut(usize, usize, Option<GlyphId>)) {
    let (mut col, mut row) = (0, 0);
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                (col, row) = (0, row + 1);
            }
            '\n' => (col, row) = (0, row + 1),
            '\t' => col = (col / TAB_STOP + 1) * TAB_STOP,
            '\u{1b}' => {
                if chars.peek() == Some(&'[') {
                    chars.next();
                    skip_escape_sequence(&mut chars);
                }
            }
            '\u{feff}' => {}
            _ if ch.is_control() => {}
            _ if ch.is_whitespace() => col += 1,
            _ => {
                visit(col, row, font.by_char(ch));
                col += 1;
            }
        }
    }
}

/// Skips what follows `ESC [` up to and including the final byte (`@` to `~`). A character that
/// cannot belong to a sequence ends it unread, so a broken one does not swallow the text after it.
fn skip_escape_sequence(chars: &mut Peekable<Chars>) {
    while let Some(&next) = chars.peek() {
        match next {
            ' '..='?' => {
                chars.next();
            }
            '@'..='~' => {
                chars.next();
                return;
            }
            _ => return,
        }
    }
}
