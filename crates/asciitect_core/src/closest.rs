//! The character of a font that best stands in for one it lacks: a frame character by another
//! with the same arms, anything else by the glyph whose shape is nearest.

use crate::{Font, GlyphId};

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

/// The frame characters, each with the arms it draws, in the order they are offered in place of
/// one another: light lines first, then heavy, double, rounded and dashed ones.
const FRAMES: [(char, u8); 52] = [
    ('─', LEFT | RIGHT),
    ('│', UP | DOWN),
    ('┌', DOWN | RIGHT),
    ('┐', DOWN | LEFT),
    ('└', UP | RIGHT),
    ('┘', UP | LEFT),
    ('├', UP | DOWN | RIGHT),
    ('┤', UP | DOWN | LEFT),
    ('┬', DOWN | LEFT | RIGHT),
    ('┴', UP | LEFT | RIGHT),
    ('┼', UP | DOWN | LEFT | RIGHT),
    ('━', LEFT | RIGHT),
    ('┃', UP | DOWN),
    ('┏', DOWN | RIGHT),
    ('┓', DOWN | LEFT),
    ('┗', UP | RIGHT),
    ('┛', UP | LEFT),
    ('┣', UP | DOWN | RIGHT),
    ('┫', UP | DOWN | LEFT),
    ('┳', DOWN | LEFT | RIGHT),
    ('┻', UP | LEFT | RIGHT),
    ('╋', UP | DOWN | LEFT | RIGHT),
    ('═', LEFT | RIGHT),
    ('║', UP | DOWN),
    ('╔', DOWN | RIGHT),
    ('╗', DOWN | LEFT),
    ('╚', UP | RIGHT),
    ('╝', UP | LEFT),
    ('╠', UP | DOWN | RIGHT),
    ('╣', UP | DOWN | LEFT),
    ('╦', DOWN | LEFT | RIGHT),
    ('╩', UP | LEFT | RIGHT),
    ('╬', UP | DOWN | LEFT | RIGHT),
    ('╭', DOWN | RIGHT),
    ('╮', DOWN | LEFT),
    ('╰', UP | RIGHT),
    ('╯', UP | LEFT),
    ('┄', LEFT | RIGHT),
    ('┅', LEFT | RIGHT),
    ('┈', LEFT | RIGHT),
    ('┉', LEFT | RIGHT),
    ('╌', LEFT | RIGHT),
    ('╍', LEFT | RIGHT),
    ('┆', UP | DOWN),
    ('┇', UP | DOWN),
    ('┊', UP | DOWN),
    ('┋', UP | DOWN),
    ('╎', UP | DOWN),
    ('╏', UP | DOWN),
    ('-', LEFT | RIGHT),
    ('|', UP | DOWN),
    ('+', UP | DOWN | LEFT | RIGHT),
];

fn arms(ch: char) -> Option<u8> {
    FRAMES
        .iter()
        .find(|(frame, _)| *frame == ch)
        .map(|&(_, arms)| arms)
}

/// The glyph of `font` that best stands in for the character `ch` drawn as `bits`, `bits` being
/// in `font`'s cell: a frame character with the same arms when the font has one, otherwise the
/// glyph standing for a character whose shape differs least once both are blurred, so that a
/// line one pixel aside still counts as close. A glyph with ink is never given a blank one. The
/// first in order wins among equals.
pub(crate) fn closest(font: &Font, ch: Option<char>, bits: &[bool]) -> Option<GlyphId> {
    if let Some(wanted) = ch.and_then(arms) {
        let same = FRAMES
            .iter()
            .filter(|&&(_, arms)| arms == wanted)
            .find_map(|&(frame, _)| font.by_char(frame));
        if same.is_some() {
            return same;
        }
    }
    let (w, h) = (font.cell_w() as usize, font.cell_h() as usize);
    let target = blurred(bits, w, h);
    let inked = bits.iter().any(|&lit| lit);
    font.glyphs()
        .iter()
        .filter(|glyph| glyph.ch().is_some())
        .filter(|glyph| !inked || glyph.bits().iter().any(|&lit| lit))
        .min_by_key(|glyph| {
            blurred(glyph.bits(), w, h)
                .iter()
                .zip(&target)
                .map(|(a, b)| a.abs_diff(*b) as u32)
                .sum::<u32>()
        })
        .map(|glyph| glyph.id())
}

/// Each pixel of a `w` by `h` mask counted with its eight neighbors, doubled at its center.
fn blurred(bits: &[bool], w: usize, h: usize) -> Vec<u16> {
    let lit = |x: isize, y: isize| -> u16 {
        let inside = x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h;
        u16::from(inside && bits[y as usize * w + x as usize])
    };
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h as isize {
        for x in 0..w as isize {
            let mut sum = lit(x, y);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    sum += lit(x + dx, y + dy);
                }
            }
            out.push(sum);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_character_is_listed_once() {
        for (index, (ch, _)) in FRAMES.iter().enumerate() {
            assert!(
                !FRAMES[index + 1..].iter().any(|(other, _)| other == ch),
                "{ch}"
            );
        }
    }

    #[test]
    fn a_light_line_comes_before_a_heavier_one_with_the_same_arms() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('═'), vec![true]).unwrap();
        font.insert(GlyphId(2), Some('─'), vec![true]).unwrap();
        assert_eq!(closest(&font, Some('━'), &[true]), Some(GlyphId(2)));
    }
}
