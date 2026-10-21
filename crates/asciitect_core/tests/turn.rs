use Turn::*;
use asciitect_core::{Turn, turned_char};

/// Every character a drawing is likely to hold from the built-in font: printable ASCII,
/// Latin-1, box drawing and blocks.
fn covered() -> impl Iterator<Item = char> {
    ('\u{20}'..='\u{7E}')
        .chain('\u{A0}'..='\u{FF}')
        .chain('\u{2500}'..='\u{259F}')
}

fn h(c: char) -> char {
    turned_char(c, FlipHorizontal)
}
fn v(c: char) -> char {
    turned_char(c, FlipVertical)
}
fn r(c: char) -> char {
    turned_char(c, RotateRight)
}
fn l(c: char) -> char {
    turned_char(c, RotateLeft)
}

#[test]
fn flips_undo_themselves() {
    for c in covered() {
        assert_eq!(h(h(c)), c, "horizontal flip of {c:?}");
        assert_eq!(v(v(c)), c, "vertical flip of {c:?}");
    }
}

#[test]
fn a_quarter_turn_and_its_inverse_cancel_out_and_four_make_a_full_turn() {
    for c in covered() {
        assert_eq!(l(r(c)), c, "left after right of {c:?}");
        assert_eq!(r(l(c)), c, "right after left of {c:?}");
        assert_eq!(r(r(r(r(c)))), c, "four quarter turns of {c:?}");
    }
}

#[test]
fn two_quarter_turns_are_both_flips_for_frames_and_blocks() {
    for c in '\u{2500}'..='\u{259F}' {
        assert_eq!(r(r(c)), h(v(c)), "half turn of {c:?}");
    }
}

#[test]
fn no_letter_or_digit_turns_or_appears() {
    for c in covered() {
        for t in Turn::ALL {
            let image = turned_char(c, t);
            if c.is_alphanumeric() {
                assert_eq!(image, c, "{c:?} under {t:?}");
            }
            if image != c {
                assert!(!image.is_alphanumeric(), "{c:?} under {t:?} gave {image:?}");
            }
        }
    }
}

#[test]
fn frames_turn_into_frames_and_blocks_into_blocks() {
    for c in '\u{2500}'..='\u{257F}' {
        for t in Turn::ALL {
            let image = turned_char(c, t);
            assert!(
                ('\u{2500}'..='\u{257F}').contains(&image),
                "{c:?} under {t:?} gave {image:?}"
            );
        }
    }
    for c in '\u{2580}'..='\u{259F}' {
        for t in Turn::ALL {
            let image = turned_char(c, t);
            assert!(
                ('\u{2580}'..='\u{259F}').contains(&image),
                "{c:?} under {t:?} gave {image:?}"
            );
        }
    }
}

#[test]
fn the_inverse_of_a_turn_undoes_it() {
    for c in covered() {
        for t in Turn::ALL {
            assert_eq!(
                turned_char(turned_char(c, t), t.inverse()),
                c,
                "{c:?} under {t:?}"
            );
        }
    }
    assert_eq!(FlipHorizontal.inverse(), FlipHorizontal);
    assert_eq!(FlipVertical.inverse(), FlipVertical);
    assert_eq!(RotateRight.inverse(), RotateLeft);
    assert_eq!(RotateLeft.inverse(), RotateRight);
}

#[test]
fn only_the_quarter_turns_swap_width_and_height() {
    assert_eq!(
        Turn::ALL,
        [FlipHorizontal, FlipVertical, RotateRight, RotateLeft]
    );
    let swapping: Vec<Turn> = Turn::ALL.into_iter().filter(|t| t.swaps_sides()).collect();
    assert_eq!(swapping, [RotateRight, RotateLeft]);
}

#[rustfmt::skip]
const PAIRS: &[(char, Turn, char)] = &[
    ('/', FlipHorizontal, '\\'), ('(', FlipHorizontal, ')'), ('[', FlipHorizontal, ']'),
    ('{', FlipHorizontal, '}'), ('<', FlipHorizontal, '>'), ('«', FlipHorizontal, '»'),
    ('`', FlipHorizontal, '´'), ('/', FlipVertical, '\\'), ('_', FlipVertical, '¯'),
    ('!', FlipVertical, '¡'), ('-', RotateRight, '|'), ('|', RotateLeft, '-'),
    ('/', RotateRight, '\\'), ('┌', FlipHorizontal, '┐'), ('╒', FlipHorizontal, '╕'),
    ('├', FlipHorizontal, '┤'), ('┌', FlipVertical, '└'), ('┌', RotateRight, '┐'),
    ('┐', RotateRight, '┘'), ('┘', RotateRight, '└'), ('└', RotateRight, '┌'),
    ('━', RotateRight, '┃'), ('╞', RotateRight, '╥'), ('╼', RotateRight, '╽'),
    ('╭', FlipHorizontal, '╮'), ('╭', RotateRight, '╮'), ('╱', FlipHorizontal, '╲'),
    ('╱', RotateRight, '╲'), ('╳', FlipVertical, '╳'), ('┄', RotateRight, '┆'),
    ('┄', FlipHorizontal, '┄'), ('▌', FlipHorizontal, '▐'), ('▀', FlipVertical, '▄'),
    ('▀', RotateRight, '▐'), ('▐', RotateRight, '▄'), ('▄', RotateRight, '▌'),
    ('▌', RotateRight, '▀'), ('▖', FlipHorizontal, '▗'), ('▘', RotateRight, '▝'),
    ('▚', FlipHorizontal, '▞'), ('▙', FlipHorizontal, '▟'), ('▁', FlipVertical, '▔'),
    ('▏', FlipHorizontal, '▕'), ('▁', RotateRight, '▏'), ('▏', RotateRight, '▔'),
    ('▔', RotateRight, '▕'), ('▕', RotateRight, '▁'),
    // Unchanged: no counterpart, a letter, or a cycle that would need a letter.
    ('<', RotateRight, '<'), ('^', RotateRight, '^'), ('^', FlipVertical, '^'),
    ('(', RotateRight, '('), ('_', RotateRight, '_'), ('▂', RotateRight, '▂'),
    ('░', FlipHorizontal, '░'), ('º', FlipHorizontal, 'º'), ('b', FlipHorizontal, 'b'),
    ('R', FlipHorizontal, 'R'), ('v', FlipVertical, 'v'), ('x', RotateRight, 'x'),
];

#[test]
fn the_pairs_written_by_hand_hold() {
    for &(source, turn, expected) in PAIRS {
        assert_eq!(
            turned_char(source, turn),
            expected,
            "{source:?} under {turn:?}"
        );
    }
}
