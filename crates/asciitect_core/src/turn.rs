//! ROLE: The character that stands for another once a selection is flipped or turned a quarter.
//! INVARIANTS: No letter or digit is ever a source or an image; a character without an image
//! stays itself; every flip undoes itself and a quarter turn is undone by the other one.

use crate::{Font, GlyphId};

/// How a selection is turned: flipped, or turned a quarter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Mirror from left to right.
    FlipHorizontal,
    /// Mirror from top to bottom.
    FlipVertical,
    /// A quarter turn clockwise.
    RotateRight,
    /// A quarter turn counterclockwise.
    RotateLeft,
}

impl Turn {
    /// The four turns, in the order the interface lists them.
    pub const ALL: [Turn; 4] = [
        Turn::FlipHorizontal,
        Turn::FlipVertical,
        Turn::RotateRight,
        Turn::RotateLeft,
    ];

    /// The turn that undoes this one: a flip undoes itself, right and left undo each other.
    pub fn inverse(self) -> Turn {
        match self {
            Turn::FlipHorizontal | Turn::FlipVertical => self,
            Turn::RotateRight => Turn::RotateLeft,
            Turn::RotateLeft => Turn::RotateRight,
        }
    }

    /// Whether the turn swaps width and height (the quarter turns).
    pub fn swaps_sides(self) -> bool {
        matches!(self, Turn::RotateRight | Turn::RotateLeft)
    }
}

/// The glyph that stands for glyph `id` once turned: the one `font` holds for the turned
/// character, provided `id` has a character and is the glyph `by_char` gives for it; else `id`.
pub(crate) fn turned_glyph(font: &Font, id: GlyphId, turn: Turn) -> GlyphId {
    let Some(ch) = font.get(id).and_then(|glyph| glyph.ch()) else {
        return id;
    };
    if font.by_char(ch) != Some(id) {
        return id;
    }
    font.by_char(turned_char(ch, turn)).unwrap_or(id)
}

/// The character that stands for `ch` once turned; `ch` itself when it has none.
pub fn turned_char(ch: char, turn: Turn) -> char {
    let image = match ch {
        '\u{2500}'..='\u{257F}' => frame(ch, turn),
        '\u{2580}'..='\u{259F}' => block(ch, turn),
        _ => sign(ch, turn),
    };
    image.unwrap_or(ch)
}

/// The other character of the pair that holds `ch`, if one does.
fn counterpart(ch: char, pairs: &[(char, char)]) -> Option<char> {
    pairs.iter().find_map(|&(a, b)| {
        if ch == a {
            Some(b)
        } else if ch == b {
            Some(a)
        } else {
            None
        }
    })
}

/// Pairs that swap under a left-right flip.
const SIGNS_LEFT_RIGHT: [(char, char); 7] = [
    ('/', '\\'),
    ('(', ')'),
    ('[', ']'),
    ('{', '}'),
    ('<', '>'),
    ('«', '»'),
    ('`', '´'),
];

/// Pairs that swap under a top-bottom flip.
const SIGNS_TOP_BOTTOM: [(char, char); 3] = [('/', '\\'), ('_', '¯'), ('!', '¡')];

/// Pairs that swap under a quarter turn, either way.
const SIGNS_QUARTER: [(char, char); 2] = [('-', '|'), ('/', '\\')];

/// Punctuation and symbols outside the frames and the blocks.
fn sign(ch: char, turn: Turn) -> Option<char> {
    let pairs: &[(char, char)] = match turn {
        Turn::FlipHorizontal => &SIGNS_LEFT_RIGHT,
        Turn::FlipVertical => &SIGNS_TOP_BOTTOM,
        Turn::RotateRight | Turn::RotateLeft => &SIGNS_QUARTER,
    };
    counterpart(ch, pairs)
}

/// What a frame line is made of on one side of its middle: nothing, or a stroke of a weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Arm {
    None,
    Light,
    Heavy,
    Double,
}

// Short names for the table of arms below.
use Arm::{Double as D, Heavy as H, Light as L, None as N};

/// The arms of every frame character that has any, read in the Unicode names: top, right,
/// bottom, left. The dashed lines, the arcs and the diagonals have no arms and are handled apart.
const ARMS: &[(char, [Arm; 4])] = &[
    ('─', [N, L, N, L]),
    ('━', [N, H, N, H]),
    ('│', [L, N, L, N]),
    ('┃', [H, N, H, N]),
    ('┌', [N, L, L, N]),
    ('┍', [N, H, L, N]),
    ('┎', [N, L, H, N]),
    ('┏', [N, H, H, N]),
    ('┐', [N, N, L, L]),
    ('┑', [N, N, L, H]),
    ('┒', [N, N, H, L]),
    ('┓', [N, N, H, H]),
    ('└', [L, L, N, N]),
    ('┕', [L, H, N, N]),
    ('┖', [H, L, N, N]),
    ('┗', [H, H, N, N]),
    ('┘', [L, N, N, L]),
    ('┙', [L, N, N, H]),
    ('┚', [H, N, N, L]),
    ('┛', [H, N, N, H]),
    ('├', [L, L, L, N]),
    ('┝', [L, H, L, N]),
    ('┞', [H, L, L, N]),
    ('┟', [L, L, H, N]),
    ('┠', [H, L, H, N]),
    ('┡', [H, H, L, N]),
    ('┢', [L, H, H, N]),
    ('┣', [H, H, H, N]),
    ('┤', [L, N, L, L]),
    ('┥', [L, N, L, H]),
    ('┦', [H, N, L, L]),
    ('┧', [L, N, H, L]),
    ('┨', [H, N, H, L]),
    ('┩', [H, N, L, H]),
    ('┪', [L, N, H, H]),
    ('┫', [H, N, H, H]),
    ('┬', [N, L, L, L]),
    ('┭', [N, L, L, H]),
    ('┮', [N, H, L, L]),
    ('┯', [N, H, L, H]),
    ('┰', [N, L, H, L]),
    ('┱', [N, L, H, H]),
    ('┲', [N, H, H, L]),
    ('┳', [N, H, H, H]),
    ('┴', [L, L, N, L]),
    ('┵', [L, L, N, H]),
    ('┶', [L, H, N, L]),
    ('┷', [L, H, N, H]),
    ('┸', [H, L, N, L]),
    ('┹', [H, L, N, H]),
    ('┺', [H, H, N, L]),
    ('┻', [H, H, N, H]),
    ('┼', [L, L, L, L]),
    ('┽', [L, L, L, H]),
    ('┾', [L, H, L, L]),
    ('┿', [L, H, L, H]),
    ('╀', [H, L, L, L]),
    ('╁', [L, L, H, L]),
    ('╂', [H, L, H, L]),
    ('╃', [H, L, L, H]),
    ('╄', [H, H, L, L]),
    ('╅', [L, L, H, H]),
    ('╆', [L, H, H, L]),
    ('╇', [H, H, L, H]),
    ('╈', [L, H, H, H]),
    ('╉', [H, L, H, H]),
    ('╊', [H, H, H, L]),
    ('╋', [H, H, H, H]),
    ('═', [N, D, N, D]),
    ('║', [D, N, D, N]),
    ('╒', [N, D, L, N]),
    ('╓', [N, L, D, N]),
    ('╔', [N, D, D, N]),
    ('╕', [N, N, L, D]),
    ('╖', [N, N, D, L]),
    ('╗', [N, N, D, D]),
    ('╘', [L, D, N, N]),
    ('╙', [D, L, N, N]),
    ('╚', [D, D, N, N]),
    ('╛', [L, N, N, D]),
    ('╜', [D, N, N, L]),
    ('╝', [D, N, N, D]),
    ('╞', [L, D, L, N]),
    ('╟', [D, L, D, N]),
    ('╠', [D, D, D, N]),
    ('╡', [L, N, L, D]),
    ('╢', [D, N, D, L]),
    ('╣', [D, N, D, D]),
    ('╤', [N, D, L, D]),
    ('╥', [N, L, D, L]),
    ('╦', [N, D, D, D]),
    ('╧', [L, D, N, D]),
    ('╨', [D, L, N, L]),
    ('╩', [D, D, N, D]),
    ('╪', [L, D, L, D]),
    ('╫', [D, L, D, L]),
    ('╬', [D, D, D, D]),
    ('╴', [N, N, N, L]),
    ('╵', [L, N, N, N]),
    ('╶', [N, L, N, N]),
    ('╷', [N, N, L, N]),
    ('╸', [N, N, N, H]),
    ('╹', [H, N, N, N]),
    ('╺', [N, H, N, N]),
    ('╻', [N, N, H, N]),
    ('╼', [N, H, N, L]),
    ('╽', [L, N, H, N]),
    ('╾', [N, L, N, H]),
    ('╿', [H, N, L, N]),
];

/// Where the box drawing characters start.
const FRAMES_START: u32 = 0x2500;

/// The arms of each character of the box drawing range, `None` for one without arms.
const ARMS_OF: [Option<[Arm; 4]>; 0x80] = {
    let mut out = [None; 0x80];
    let mut i = 0;
    while i < ARMS.len() {
        out[(ARMS[i].0 as u32 - FRAMES_START) as usize] = Some(ARMS[i].1);
        i += 1;
    }
    out
};

/// The arms of `ch`, top, right, bottom, left, when it is a frame character that has any; the
/// arcs, the dashed lines and the diagonals have none.
pub(crate) fn arms_of(ch: char) -> Option<[Arm; 4]> {
    let index = (ch as u32).checked_sub(FRAMES_START)? as usize;
    ARMS_OF.get(index).copied().flatten()
}

/// The frame character that has exactly `arms`, if one does.
pub(crate) fn char_of_arms(arms: [Arm; 4]) -> Option<char> {
    let ch = CHAR_OF_ARMS[arms_code(arms)];
    (ch != '\0').then_some(ch)
}

/// The arms as one number from 0 to 255, two bits for each.
const fn arms_code(arms: [Arm; 4]) -> usize {
    (arms[0] as usize)
        | ((arms[1] as usize) << 2)
        | ((arms[2] as usize) << 4)
        | ((arms[3] as usize) << 6)
}

/// The character that has the arms of each code, `'\0'` where none does.
const CHAR_OF_ARMS: [char; 256] = {
    let mut out = ['\0'; 256];
    let mut i = 0;
    while i < ARMS.len() {
        let code = arms_code(ARMS[i].1);
        assert!(out[code] == '\0', "two characters have the same arms");
        out[code] = ARMS[i].0;
        i += 1;
    }
    out
};

/// The arms once the character that has them is turned: each one moves to where the turn takes
/// its side.
pub(crate) fn turned_arms(arms: [Arm; 4], turn: Turn) -> [Arm; 4] {
    let [top, right, bottom, left] = arms;
    match turn {
        Turn::FlipHorizontal => [top, left, bottom, right],
        Turn::FlipVertical => [bottom, right, top, left],
        Turn::RotateRight => [left, top, right, bottom],
        Turn::RotateLeft => [right, bottom, left, top],
    }
}

/// Each arc with the light corner it turns like.
pub(crate) const ARCS: [(char, char); 4] = [('╭', '┌'), ('╮', '┐'), ('╯', '┘'), ('╰', '└')];

/// The dashed lines, each with the one it becomes under a quarter turn: a flip leaves them.
const DASHES: [(char, char); 6] = [
    ('┄', '┆'),
    ('┅', '┇'),
    ('┈', '┊'),
    ('┉', '┋'),
    ('╌', '╎'),
    ('╍', '╏'),
];

/// The two diagonals, which swap under every turn; the cross between them stays.
const DIAGONALS: [(char, char); 1] = [('╱', '╲')];

/// A character of the box drawing range.
fn frame(ch: char, turn: Turn) -> Option<char> {
    if let Some(arms) = ARMS_OF[(ch as u32 - FRAMES_START) as usize] {
        let image = CHAR_OF_ARMS[arms_code(turned_arms(arms, turn))];
        return (image != '\0').then_some(image);
    }
    if let Some(&(_, corner)) = ARCS.iter().find(|&&(arc, _)| arc == ch) {
        let image = frame(corner, turn)?;
        return ARCS.iter().find(|&&(_, c)| c == image).map(|&(arc, _)| arc);
    }
    if turn.swaps_sides()
        && let Some(image) = counterpart(ch, &DASHES)
    {
        return Some(image);
    }
    counterpart(ch, &DIAGONALS)
}

/// The block characters made of quarters of a cell, by the quarters they fill: bit 0 is the
/// upper left, bit 1 the upper right, bit 2 the lower left, bit 3 the lower right. Empty is not
/// a block, so slot 0 holds no character.
const QUARTERS: [char; 16] = [
    '\0', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

/// The eighths that turn: bottom, left, top, right, in the order a quarter turn to the right
/// takes them.
const EIGHTHS: [char; 4] = ['▁', '▏', '▔', '▕'];

/// A character of the block range.
fn block(ch: char, turn: Turn) -> Option<char> {
    if let Some(quarters) = QUARTERS.iter().position(|&q| q == ch) {
        // For each quarter, the one it moves to.
        let moves = match turn {
            Turn::FlipHorizontal => [1, 0, 3, 2],
            Turn::FlipVertical => [2, 3, 0, 1],
            Turn::RotateRight => [1, 3, 0, 2],
            Turn::RotateLeft => [2, 0, 3, 1],
        };
        let turned = (0..4)
            .filter(|quarter| (quarters >> quarter) & 1 == 1)
            .fold(0, |turned, quarter| turned | (1 << moves[quarter]));
        return Some(QUARTERS[turned]);
    }
    let side = EIGHTHS.iter().position(|&e| e == ch)?;
    let turned = match turn {
        // Only the left and right eighths mirror from left to right ...
        Turn::FlipHorizontal if side % 2 == 1 => (side + 2) % 4,
        // ... and only the bottom and top ones from top to bottom.
        Turn::FlipVertical if side % 2 == 0 => (side + 2) % 4,
        Turn::FlipHorizontal | Turn::FlipVertical => side,
        Turn::RotateRight => (side + 1) % 4,
        Turn::RotateLeft => (side + 3) % 4,
    };
    Some(EIGHTHS[turned])
}
