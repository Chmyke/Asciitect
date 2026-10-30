//! ROLE: sets text in a FIGlet font, horizontally, as figlet 2.2.5 does with an unlimited
//! width: full width, fitting, controlled smushing by the six rules, or universal smushing, as
//! the font's header says, left to right or right to left.
//! INVARIANTS: pure, and never panics. `smush_amount`, `smush` and `add` follow figlet's
//! `smushamt`, `smushem` and `addchar` line for line, including their C string semantics (a
//! read past the end of a row reads NUL; writing NUL cuts the row), so the output equals
//! figlet's. Lines of text are stacked without vertical smushing. Unlike figlet, a character the
//! font lacks is skipped (figlet draws an empty one, which only changes the next smushing).

use super::{FigFont, KERN, SMUSH};

/// Rule bits of the horizontal layout.
const EQUAL: u32 = 1;
const LOWLINE: u32 = 2;
const HIERARCHY: u32 = 4;
const PAIR: u32 = 8;
const BIG_X: u32 = 16;
const HARDBLANK: u32 = 32;

/// The rows of `text` set in `font`: each line of the text gives `font.height()` rows, the
/// hardblanks shown as spaces. Rows keep figlet's trailing spaces and may differ in length.
/// A tab is a space, `\r\n`, `\r`, `\x0b` and `\x0c` end a line like `\n`, and other control
/// characters are dropped, as figlet does. A last empty line gives no rows.
pub fn render(font: &FigFont, text: &str) -> Vec<String> {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split(['\n', '\r', '\x0b', '\x0c']).collect();
    let mut setter = Setter::new(font);
    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        setter.clear();
        for ch in line.chars() {
            let ch = if ch == '\t' { ' ' } else { ch };
            if !ch.is_control() {
                setter.add(ch);
            }
        }
        // figlet prints its last line only when it holds something.
        if i + 1 < lines.len() || !setter.rows[0].is_empty() {
            out.extend(setter.rows.iter().map(|row| {
                row.iter()
                    .map(|&c| if c == font.hardblank { ' ' } else { c })
                    .collect::<String>()
            }));
        }
    }
    out
}

/// figlet's state while it sets one line.
struct Setter<'a> {
    font: &'a FigFont,
    /// The output rows of the line being set (figlet's `outputline`).
    rows: Vec<Vec<char>>,
    /// The widths of the previous and the current character, as figlet's `getletter` keeps
    /// them: they carry over from one line to the next.
    previous_width: usize,
    current_width: usize,
}

impl<'a> Setter<'a> {
    fn new(font: &'a FigFont) -> Self {
        Self {
            font,
            rows: vec![Vec::new(); font.height],
            previous_width: 0,
            current_width: 0,
        }
    }

    fn clear(&mut self) {
        for row in &mut self.rows {
            row.clear();
        }
    }

    /// figlet's `outlinelen`: the length of the first row.
    fn line_len(&self) -> usize {
        self.rows[0].len()
    }

    /// Adds `ch` at the end of the line (at its start when right to left).
    fn add(&mut self, ch: char) {
        let Some(glyph) = self.font.glyphs.get(&ch) else {
            return;
        };
        self.previous_width = self.current_width;
        self.current_width = glyph.first().map_or(0, Vec::len);
        let amount = self.smush_amount(glyph);
        let line_len = self.line_len();
        for (row, piece) in glyph.iter().enumerate() {
            if self.font.right_to_left {
                let mut merged = piece.clone();
                for k in 0..amount {
                    let at = self.current_width - amount + k;
                    let smushed = self.smush(get(&merged, at), get(&self.rows[row], k));
                    set(&mut merged, at, smushed);
                }
                merged.extend(self.rows[row].get(amount..).unwrap_or_default());
                self.rows[row] = merged;
            } else {
                for k in 0..amount {
                    let column = (line_len + k).saturating_sub(amount);
                    let smushed = self.smush(get(&self.rows[row], column), get(piece, k));
                    set(&mut self.rows[row], column, smushed);
                }
                let rest = piece.get(amount..).unwrap_or_default();
                self.rows[row].extend_from_slice(rest);
            }
        }
    }

    /// How many columns the character `glyph` can move into the line (figlet's `smushamt`).
    fn smush_amount(&self, glyph: &[Vec<char>]) -> usize {
        if self.font.smush_mode & (SMUSH | KERN) == 0 {
            return 0;
        }
        let line_len = self.line_len() as isize;
        let width = self.current_width as isize;
        let mut most = width;
        for (line, piece) in self.rows.iter().zip(glyph) {
            let (ch1, ch2, mut amount);
            if self.font.right_to_left {
                most = most.min(line.len() as isize);
                // The last visible column of the character, then the first of the line.
                let mut piece_end = piece.len();
                while piece_end > 0 && is_blank(get(piece, piece_end)) {
                    piece_end -= 1;
                }
                ch1 = get(piece, piece_end);
                let mut line_start = 0;
                while get(line, line_start) == ' ' {
                    line_start += 1;
                }
                ch2 = get(line, line_start);
                amount = line_start as isize + width - 1 - piece_end as isize;
            } else {
                // The last visible column of the line, then the first of the character.
                let mut line_end = line.len();
                while line_end > 0 && is_blank(get(line, line_end)) {
                    line_end -= 1;
                }
                ch1 = get(line, line_end);
                let mut piece_start = 0;
                while get(piece, piece_start) == ' ' {
                    piece_start += 1;
                }
                ch2 = get(piece, piece_start);
                amount = piece_start as isize + line_len - 1 - line_end as isize;
            }
            if is_blank(ch1) || (ch2 != '\0' && self.smush(ch1, ch2) != '\0') {
                amount += 1;
            }
            most = most.min(amount);
        }
        // Only rows of unequal length could make it negative, where figlet's C goes astray.
        most.max(0) as usize
    }

    /// What `left` and `right` become when they share a column, or NUL when they cannot
    /// (figlet's `smushem`).
    fn smush(&self, left: char, right: char) -> char {
        if left == ' ' {
            return right;
        }
        if right == ' ' {
            return left;
        }
        // A character one column wide (or empty) never overlaps another.
        if self.previous_width < 2 || self.current_width < 2 {
            return '\0';
        }
        let mode = self.font.smush_mode;
        if mode & SMUSH == 0 {
            return '\0';
        }
        let hardblank = self.font.hardblank;
        if mode & 63 == 0 {
            // Universal smushing: a visible character wins over a hardblank, and otherwise the
            // later character of the text wins.
            if left == hardblank {
                return right;
            }
            if right == hardblank {
                return left;
            }
            return if self.font.right_to_left { left } else { right };
        }
        if mode & HARDBLANK != 0 && left == hardblank && right == hardblank {
            return left;
        }
        if left == hardblank || right == hardblank {
            return '\0';
        }
        if mode & EQUAL != 0 && left == right {
            return left;
        }
        if mode & LOWLINE != 0 {
            if left == '_' && c_in("|/\\[]{}()<>", right) {
                return right;
            }
            if right == '_' && c_in("|/\\[]{}()<>", left) {
                return left;
            }
        }
        if mode & HIERARCHY != 0 {
            // Each class gives way to a later one: `|`, `/\`, `[]`, `{}`, `()`, `<>`.
            const LATER: [(&str, &str); 5] = [
                ("|", "/\\[]{}()<>"),
                ("/\\", "[]{}()<>"),
                ("[]", "{}()<>"),
                ("{}", "()<>"),
                ("()", "<>"),
            ];
            for (class, later) in LATER {
                if c_in(class, left) && c_in(later, right) {
                    return right;
                }
                if c_in(class, right) && c_in(later, left) {
                    return left;
                }
            }
        }
        if mode & PAIR != 0
            && matches!(
                (left, right),
                ('[', ']') | (']', '[') | ('{', '}') | ('}', '{') | ('(', ')') | (')', '(')
            )
        {
            return '|';
        }
        if mode & BIG_X != 0 {
            match (left, right) {
                ('/', '\\') => return '|',
                ('\\', '/') => return 'Y',
                ('>', '<') => return 'X',
                _ => {}
            }
        }
        '\0'
    }
}

/// Whether C's `strchr(set, c)` finds `c`: it always finds NUL, the end of every string.
fn c_in(set: &str, c: char) -> bool {
    c == '\0' || set.contains(c)
}

/// A blank of figlet's loops: a space, or the NUL past the end of a row.
fn is_blank(c: char) -> bool {
    c == ' ' || c == '\0'
}

/// The character at `at`, or NUL past the end, as a C string reads.
fn get(row: &[char], at: usize) -> char {
    row.get(at).copied().unwrap_or('\0')
}

/// Writes `c` at `at` as C writes into a string: NUL cuts the row there; a character just past
/// the end extends it (where figlet would read whatever its buffer held); farther is ignored.
fn set(row: &mut Vec<char>, at: usize, c: char) {
    if at < row.len() {
        if c == '\0' {
            row.truncate(at);
        } else {
            row[at] = c;
        }
    } else if at == row.len() && c != '\0' {
        row.push(c);
    }
}
