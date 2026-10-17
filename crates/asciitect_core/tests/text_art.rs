//! A text read as a drawing: lines, tabs, spaces, controls, characters the font lacks, the crop
//! to what is drawn and the cut at the largest canvas.

use asciitect_core::{Cell, ColorId, Font, GlyphId, Ink, MAX_CANVAS, TextArt, read_text_art};

const SLASH: GlyphId = GlyphId(3);
const BACKSLASH: GlyphId = GlyphId(4);
const UNDERSCORE: GlyphId = GlyphId(5);
const SPACE: GlyphId = GlyphId(6);
const FG: ColorId = ColorId(2);
const EMPTY: Cell = Cell::EMPTY;

/// A 1 x 1 font whose glyph ids are not the code points; it even has a glyph for the space.
fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(SLASH, Some('/'), vec![true]).unwrap();
    font.insert(BACKSLASH, Some('\\'), vec![true]).unwrap();
    font.insert(UNDERSCORE, Some('_'), vec![true]).unwrap();
    font.insert(SPACE, Some(' '), vec![false]).unwrap();
    font
}

/// A painted cell: `glyph` in the colour `FG`, without background.
fn painted(glyph: GlyphId) -> Cell {
    Cell {
        ink: Some(Ink { glyph, fg: FG }),
        bg: None,
    }
}

fn read(text: &str) -> TextArt {
    read_text_art(text, &font(), FG)
}

#[test]
fn lines_end_with_crlf_lf_or_cr() {
    let art = read("/\\\r\n_\rx");
    assert_eq!((art.w, art.h), (2, 2));
    assert_eq!(
        art.cells,
        [
            painted(SLASH),
            painted(BACKSLASH),
            painted(UNDERSCORE),
            EMPTY
        ]
    );
    assert_eq!(art.missing, 1);
    assert!(!art.cut);
    let lf = read("/\\\n_");
    assert_eq!((lf.w, lf.h), (2, 2));
    assert_eq!(lf.cells, art.cells);
}

#[test]
fn a_tab_goes_to_the_next_multiple_of_eight() {
    let art = read("/\n\t/");
    assert_eq!((art.w, art.h), (9, 2));
    assert_eq!(art.cells[0], painted(SLASH));
    assert_eq!(art.cells[9 + 8], painted(SLASH));
    assert_eq!(art.cells.iter().filter(|cell| !cell.is_empty()).count(), 2);
    // A tab inside a line goes to the following stop, and one on a stop jumps a whole stop.
    let art = read("///\t/\n////////\t/");
    assert_eq!(art.w, 17);
    assert_eq!(art.cells[8], painted(SLASH));
    assert_eq!(art.cells[17 + 16], painted(SLASH));
}

#[test]
fn spaces_and_no_break_spaces_are_transparent() {
    let art = read(" /\u{a0}/  ");
    assert_eq!((art.w, art.h), (3, 1));
    assert_eq!(art.cells, [painted(SLASH), EMPTY, painted(SLASH)]);
    assert_eq!(art.missing, 0);
}

#[test]
fn escape_sequences_controls_and_byte_order_marks_take_no_cell() {
    let art = read("\u{feff}\u{1b}[31m/\u{1b}[0m\u{7}");
    assert_eq!((art.w, art.h), (1, 1));
    assert_eq!(art.cells, [painted(SLASH)]);
    assert_eq!(art.missing, 0);
    // A sequence with parameters and an intermediate byte, between two characters.
    let art = read("/\u{1b}[38;5;196 m\\");
    assert_eq!((art.w, art.h), (2, 1));
    assert_eq!(art.cells, [painted(SLASH), painted(BACKSLASH)]);
}

#[test]
fn a_broken_escape_sequence_does_not_swallow_the_next_line() {
    let art = read("\u{1b}[31\n/");
    assert_eq!((art.w, art.h), (1, 1));
    assert_eq!(art.cells, [painted(SLASH)]);
}

#[test]
fn missing_characters_leave_an_empty_cell_and_are_counted() {
    let art = read("/é😀/");
    assert_eq!((art.w, art.h), (4, 1));
    assert_eq!(art.cells, [painted(SLASH), EMPTY, EMPTY, painted(SLASH)]);
    assert_eq!(art.missing, 2);
}

#[test]
fn cells_take_the_colour_given_without_background() {
    let art = read("/\\_");
    for (cell, glyph) in art.cells.iter().zip([SLASH, BACKSLASH, UNDERSCORE]) {
        assert_eq!(cell.ink, Some(Ink { glyph, fg: FG }));
        assert_eq!(cell.bg, None);
    }
    assert_eq!(font().by_char('/'), Some(SLASH));
}

#[test]
fn the_drawing_is_cropped_to_what_it_draws() {
    let art = read("\n\n   /\n  \n");
    assert_eq!((art.w, art.h), (1, 1));
    assert_eq!(art.cells, [painted(SLASH)]);
    let art = read("  /\n\n /  \n");
    assert_eq!((art.w, art.h), (2, 3));
    assert_eq!(
        art.cells,
        [EMPTY, painted(SLASH), EMPTY, EMPTY, painted(SLASH), EMPTY]
    );
}

#[test]
fn a_text_wider_or_taller_than_the_largest_canvas_is_cut() {
    let line = "/".repeat(2000);
    let text = vec![line; 2000].join("\n");
    let art = read(&text);
    assert_eq!((art.w, art.h), (MAX_CANVAS, MAX_CANVAS));
    assert_eq!(art.cells.len(), (MAX_CANVAS * MAX_CANVAS) as usize);
    assert!(art.cut);
    assert!(art.cells.iter().all(|cell| *cell == painted(SLASH)));
    assert!(!read("/").cut);
}

#[test]
fn a_text_too_wide_or_too_tall_is_cut_on_that_side_only() {
    let wide = read(&"/".repeat(1500));
    assert_eq!((wide.w, wide.h), (MAX_CANVAS, 1));
    assert!(wide.cut);
    let tall = read(&vec!["/"; 1500].join("\n"));
    assert_eq!((tall.w, tall.h), (1, MAX_CANVAS));
    assert!(tall.cut);
}

#[test]
fn the_crop_comes_before_the_cut() {
    let text = format!("{}{}", " ".repeat(100), "/".repeat(MAX_CANVAS as usize));
    let art = read(&text);
    assert_eq!((art.w, art.h), (MAX_CANVAS, 1));
    assert!(!art.cut, "the margin is cropped, so nothing is cut");
}

#[test]
fn a_text_whose_painted_cells_all_fall_past_the_cut_is_empty_and_cut() {
    // One `/` at the end of the first line and one at the start of the 1501st: the box is
    // 1501 x 1501, and the 1024 x 1024 block cut from its corner holds neither.
    let mut lines = vec![String::new(); 1501];
    lines[0] = format!("{}/", " ".repeat(1500));
    lines[1500] = "/".to_owned();
    let art = read(&lines.join("\n"));
    assert_eq!((art.w, art.h), (0, 0));
    assert!(art.cells.is_empty());
    assert!(art.cut);
    assert_eq!(art.missing, 0);
}

#[test]
fn a_text_with_nothing_to_draw_is_empty() {
    for (text, missing) in [("", 0), ("   \n", 0), ("é", 1)] {
        let art = read(text);
        assert_eq!((art.w, art.h), (0, 0), "{text:?}");
        assert!(art.cells.is_empty(), "{text:?}");
        assert_eq!(art.missing, missing, "{text:?}");
        assert!(!art.cut, "{text:?}");
    }
}
