//! The built-in 8x8 font draws every frame and block: a turned character must show the turned
//! edges of the character it came from.

use asciitect_core::{Turn, turned_char};
use asciitect_io::builtin_fonts;

/// Characters whose edges cannot follow the table because of how font8x8 draws them, not
/// because of the table, each with the reason.
const EXCEPTIONS: &[(char, &str)] = &[
    ('┈', DASH_PHASE),
    ('┉', DASH_PHASE),
    ('┊', DASH_PHASE),
    ('┋', DASH_PHASE),
];

/// Why the four-dash lines do not show the turned edges: font8x8 draws them out of step.
const DASH_PHASE: &str =
    "font8x8 starts the horizontal dashes on a dash and the vertical ones on a gap";

/// The lengths of the runs of lit pixels along one line of pixels.
fn runs(line: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut out = Vec::new();
    let mut run = 0;
    for lit in line {
        if lit {
            run += 1;
        } else if run > 0 {
            out.push(run);
            run = 0;
        }
    }
    if run > 0 {
        out.push(run);
    }
    out
}

/// The runs of lit pixels on the top, right, bottom and left edges. The top and the bottom read
/// from left to right, the left and the right from top to bottom.
fn edges(bits: &[bool], w: usize, h: usize) -> [Vec<usize>; 4] {
    [
        runs((0..w).map(|x| bits[x])),
        runs((0..h).map(|y| bits[y * w + w - 1])),
        runs((0..w).map(|x| bits[(h - 1) * w + x])),
        runs((0..h).map(|y| bits[y * w])),
    ]
}

fn rev(mut runs: Vec<usize>) -> Vec<usize> {
    runs.reverse();
    runs
}

/// The edges `e` must have once the glyph that has them is turned by `t`.
fn turned_edges(e: [Vec<usize>; 4], t: Turn) -> [Vec<usize>; 4] {
    let [top, right, bottom, left] = e;
    match t {
        Turn::FlipHorizontal => [rev(top), left, rev(bottom), right],
        Turn::FlipVertical => [bottom, rev(right), top, rev(left)],
        Turn::RotateRight => [rev(left), top, rev(right), bottom],
        Turn::RotateLeft => [right, rev(bottom), left, rev(top)],
    }
}

#[test]
fn turned_frames_and_blocks_have_the_turned_edges_of_the_font() {
    let font = builtin_fonts().remove(0).1;
    let (w, h) = (font.cell_w() as usize, font.cell_h() as usize);
    let edges_of = |ch: char| {
        let glyph = font.get(font.by_char(ch)?)?;
        Some(edges(glyph.bits(), w, h))
    };
    let mut checked = 0;
    let mut failures = Vec::new();
    for c in '\u{2500}'..='\u{259F}' {
        for t in Turn::ALL {
            let d = turned_char(c, t);
            if d == c || EXCEPTIONS.iter().any(|&(ch, _)| ch == c) {
                continue;
            }
            let (Some(from), Some(to)) = (edges_of(c), edges_of(d)) else {
                continue;
            };
            checked += 1;
            if to != turned_edges(from, t) {
                failures.push(format!("{c:?} under {t:?} gave {d:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failures: {failures:#?}",
        failures.len()
    );
    assert!(checked > 250, "only {checked} pairs checked");
}
