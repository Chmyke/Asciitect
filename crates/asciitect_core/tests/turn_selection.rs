//! Flipping and turning a selection: the cells move, their characters follow, and the whole
//! command is one undo step, or none for a paste still floating.

use asciitect_core::{
    Cell, ColorId, Document, Font, GlyphId, Ink, Region, Session, Tool, Turn, Turn::*,
};

const SLASH: GlyphId = GlyphId(1);
const BACK: GlyphId = GlyphId(2);
const A: GlyphId = GlyphId(3);
const OPEN: GlyphId = GlyphId(4);
const BLANK: GlyphId = GlyphId(5);
const SLASH2: GlyphId = GlyphId(6);

/// A 1 x 2 font: `/` and `\` swap, `(` has no `)`, `A` is a letter, `BLANK` has no character,
/// and `SLASH2` stands for `/` after `SLASH` did. The 1 x 2 bitmaps repeat (4 possible bitmaps
/// for 6 glyphs); only ids and characters matter in the turn path.
fn font() -> Font {
    let mut font = Font::new(1, 2).unwrap();
    font.insert(SLASH, Some('/'), vec![true, false]).unwrap();
    font.insert(BACK, Some('\\'), vec![false, true]).unwrap();
    font.insert(A, Some('A'), vec![true, true]).unwrap();
    font.insert(OPEN, Some('('), vec![false, false]).unwrap();
    font.insert(BLANK, None, vec![true, false]).unwrap();
    font.insert(SLASH2, Some('/'), vec![false, true]).unwrap();
    font
}

fn ink(g: GlyphId, fg: u16) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: g,
            fg: ColorId(u32::from(fg)),
        }),
        bg: None,
    }
}

fn document(cols: u32, rows: u32, cells: &[(i32, i32, Cell)]) -> Document {
    let mut doc = Document::new(cols, rows, font()).unwrap();
    for &(x, y, cell) in cells {
        doc.cel_mut(0, 0).unwrap().set(x, y, cell);
    }
    doc
}

fn session_of(doc: Document) -> Session {
    let mut s = Session::new(doc);
    s.set_tool(Tool::Select);
    s
}

fn session(cols: u32, rows: u32, cells: &[(i32, i32, Cell)]) -> Session {
    session_of(document(cols, rows, cells))
}

fn select(s: &mut Session, x0: i32, y0: i32, x1: i32, y1: i32) {
    s.pointer_down(x0, y0);
    s.pointer_up(x1, y1);
}

fn rect(x: u32, y: u32, w: u32, h: u32) -> Option<Region> {
    Region::rect(x as i32, y as i32, w, h)
}

fn cell_at(s: &Session, x: i32, y: i32) -> Cell {
    s.doc().cel(0, 0).unwrap().get(x, y).unwrap()
}

fn glyph_at(s: &Session, x: i32, y: i32) -> Option<GlyphId> {
    cell_at(s, x, y).ink.map(|ink| ink.glyph)
}

/// Every non-empty cell of the canvas, row by row.
fn painted(s: &Session) -> Vec<(i32, i32)> {
    let grid = s.doc().cel(0, 0).unwrap();
    (0..s.doc().rows() as i32)
        .flat_map(|y| (0..s.doc().cols() as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| !grid.get(x, y).unwrap().is_empty())
        .collect()
}

#[test]
fn flipping_mirrors_the_cells_and_their_glyphs() {
    let slash = Cell {
        bg: Some(ColorId(7)),
        ..ink(SLASH, 1)
    };
    let mut s = session(4, 2, &[(0, 0, slash), (1, 0, ink(A, 2))]);
    let before = s.doc().clone();
    select(&mut s, 0, 0, 2, 0);

    s.turn_selection(FlipHorizontal);

    assert_eq!(cell_at(&s, 0, 0), Cell::EMPTY);
    assert_eq!(cell_at(&s, 1, 0), ink(A, 2));
    assert_eq!(
        cell_at(&s, 2, 0),
        Cell {
            bg: Some(ColorId(7)),
            ..ink(BACK, 1)
        }
    );
    s.undo();
    assert_eq!(s.doc(), &before);
}

/// The cells of a `w` by `h` rectangle at (`x`, `y`), row by row.
fn cells_in(s: &Session, x: i32, y: i32, w: i32, h: i32) -> Vec<Cell> {
    (y..y + h)
        .flat_map(|row| (x..x + w).map(move |col| (col, row)))
        .map(|(col, row)| cell_at(s, col, row))
        .collect()
}

#[test]
fn each_turn_puts_the_cells_and_their_glyphs_where_they_belong() {
    // An asymmetric 3 x 2 block at (1, 1), every cell with its own glyph and colour:
    //   `/`(1)  A(2)     `(`(3)
    //   `\`(4)  BLANK(5) SLASH2(6)
    let block = [
        (1, 1, ink(SLASH, 1)),
        (2, 1, ink(A, 2)),
        (3, 1, ink(OPEN, 3)),
        (1, 2, ink(BACK, 4)),
        (2, 2, ink(BLANK, 5)),
        (3, 2, ink(SLASH2, 6)),
    ];
    // After the turn: the result rectangle (x, y, w, h), then its cells row by row as
    // (glyph, colour). `/` and `\` swap under every turn; the other glyphs stay themselves.
    let cases = [
        (
            FlipHorizontal,
            (1, 1, 3, 2),
            [
                (OPEN, 3),
                (A, 2),
                (BACK, 1),
                (SLASH2, 6),
                (BLANK, 5),
                (SLASH, 4),
            ],
        ),
        (
            FlipVertical,
            (1, 1, 3, 2),
            [
                (SLASH, 4),
                (BLANK, 5),
                (SLASH2, 6),
                (BACK, 1),
                (A, 2),
                (OPEN, 3),
            ],
        ),
        (
            // Clockwise: the top row ends in the right column, the bottom row in the left one.
            RotateRight,
            (1, 1, 2, 3),
            [
                (SLASH, 4),
                (BACK, 1),
                (BLANK, 5),
                (A, 2),
                (SLASH2, 6),
                (OPEN, 3),
            ],
        ),
        (
            // Counterclockwise: the top row ends in the left column, read from the bottom up.
            RotateLeft,
            (1, 1, 2, 3),
            [
                (OPEN, 3),
                (SLASH2, 6),
                (A, 2),
                (BLANK, 5),
                (BACK, 1),
                (SLASH, 4),
            ],
        ),
    ];
    for (turn, (x, y, w, h), expected) in cases {
        let mut s = session(6, 5, &block);
        select(&mut s, 1, 1, 3, 2);

        s.turn_selection(turn);

        let expected: Vec<Cell> = expected.iter().map(|&(g, fg)| ink(g, fg)).collect();
        assert_eq!(cells_in(&s, x, y, w, h), expected, "{turn:?}");
        assert_eq!(
            s.selection().cloned(),
            rect(x as u32, y as u32, w as u32, h as u32),
            "{turn:?}"
        );
        assert_eq!(painted(&s).len(), 6, "{turn:?}: nothing is left behind");
    }
}

#[test]
fn rotating_keeps_the_centre_with_division_towards_zero() {
    let cases = [
        ((1, 1, 3, 2), (1, 1, 2, 3)),
        ((1, 1, 2, 3), (1, 1, 3, 2)),
        ((1, 1, 4, 1), (2, 0, 1, 4)),
        ((2, 2, 1, 1), (2, 2, 1, 1)),
    ];
    for ((x, y, w, h), (nx, ny, nw, nh)) in cases {
        let mut s = session(8, 8, &[]);
        select(&mut s, x, y, x + w - 1, y + h - 1);
        assert_eq!(
            s.selection().cloned(),
            rect(x as u32, y as u32, w as u32, h as u32)
        );

        s.turn_selection(RotateRight);

        assert_eq!(
            s.selection().cloned(),
            rect(nx, ny, nw, nh),
            "{w} x {h} at ({x}, {y}) turned right"
        );
    }
}

#[test]
fn the_cells_left_behind_are_emptied() {
    let cells: Vec<(i32, i32, Cell)> = (1..=3)
        .flat_map(|x| (1..=2).map(move |y| (x, y, ink(A, 1))))
        .collect();
    let mut s = session(6, 5, &cells);
    select(&mut s, 1, 1, 3, 2);

    s.turn_selection(RotateRight);

    let left = painted(&s);
    assert_eq!(left.len(), 6);
    assert!(
        left.iter()
            .all(|&(x, y)| (1..=2).contains(&x) && (1..=3).contains(&y)),
        "{left:?}"
    );
    assert_eq!(cell_at(&s, 3, 1), Cell::EMPTY);
    assert_eq!(cell_at(&s, 3, 2), Cell::EMPTY);
}

/// A 4 x 3 block at (1, 0) of a 7 x 6 canvas, mixing every kind of cell.
fn mixed() -> Session {
    let block = [
        (0, 0, ink(SLASH, 1)),
        (1, 0, ink(BACK, 2)),
        (2, 0, ink(A, 3)),
        (3, 0, ink(OPEN, 4)),
        (0, 1, ink(BLANK, 5)),
        (2, 1, ink(SLASH, 6)),
        (3, 1, ink(A, 7)),
        (0, 2, ink(OPEN, 8)),
        (1, 2, ink(BACK, 9)),
        (3, 2, ink(BLANK, 10)),
    ];
    let cells: Vec<(i32, i32, Cell)> = block.iter().map(|&(x, y, c)| (x + 1, y, c)).collect();
    let mut s = session(7, 6, &cells);
    select(&mut s, 1, 0, 4, 2);
    s
}

#[test]
fn two_flips_four_quarter_turns_and_right_then_left_give_back_the_document() {
    let sequences: [&[Turn]; 5] = [
        &[FlipHorizontal, FlipHorizontal],
        &[FlipVertical, FlipVertical],
        &[RotateRight, RotateLeft],
        &[RotateLeft, RotateRight],
        &[RotateRight, RotateRight, RotateRight, RotateRight],
    ];
    let start = mixed();
    for turns in sequences {
        let mut s = mixed();
        for &turn in turns {
            s.turn_selection(turn);
        }
        assert_eq!(s.doc(), start.doc(), "{turns:?}");
        assert_eq!(s.selection(), start.selection(), "{turns:?}");
    }
}

#[test]
fn at_the_edge_the_block_is_cut_and_undo_brings_it_all_back() {
    let cells: Vec<(i32, i32, Cell)> = (2..=5).map(|x| (x, 1, ink(A, 1))).collect();
    let mut s = session(6, 2, &cells);
    let before = s.doc().clone();
    select(&mut s, 2, 1, 5, 1);

    s.turn_selection(RotateRight);

    assert_eq!(painted(&s), vec![(3, 0), (3, 1)]);
    assert_eq!(s.selection().cloned(), rect(3, 0, 1, 2));
    let first = s.doc().clone();

    s.undo();
    assert_eq!(s.doc(), &before);
    assert_eq!(s.selection().cloned(), rect(2, 1, 4, 1));

    s.turn_selection(RotateRight);
    assert_eq!(s.doc(), &first);
}

#[test]
fn glyphs_without_a_counterpart_stay() {
    let mut s = session(
        4,
        1,
        &[
            (0, 0, ink(OPEN, 1)),
            (1, 0, ink(BLANK, 2)),
            (2, 0, ink(A, 3)),
        ],
    );
    select(&mut s, 0, 0, 2, 0);

    s.turn_selection(FlipHorizontal);

    assert_eq!(glyph_at(&s, 0, 0), Some(A));
    assert_eq!(glyph_at(&s, 1, 0), Some(BLANK));
    assert_eq!(glyph_at(&s, 2, 0), Some(OPEN));
}

#[test]
fn only_the_first_glyph_of_a_character_turns() {
    let mut s = session(2, 1, &[(0, 0, ink(SLASH2, 1))]);
    let before = s.doc().clone();
    select(&mut s, 0, 0, 0, 0);

    s.turn_selection(FlipHorizontal);
    assert_eq!(glyph_at(&s, 0, 0), Some(SLASH2));

    s.turn_selection(FlipHorizontal);
    assert_eq!(s.doc(), &before);
}

#[test]
fn nothing_turns_without_a_selection_on_a_locked_layer_during_a_gesture_or_while_typing() {
    let cells = [(0, 0, ink(SLASH, 1)), (1, 0, ink(A, 2))];

    // No selection.
    let no_selection = session(4, 2, &cells);

    // A locked layer, with a selection.
    let mut doc = document(4, 2, &cells);
    doc.layer_mut(0).unwrap().locked = true;
    let mut locked = session_of(doc);
    select(&mut locked, 0, 0, 1, 0);
    assert!(locked.selection().is_some());

    // A pencil stroke not yet released, with a selection.
    // Choosing the pencil drops the selection: Select all with the pencil makes one.
    let mut stroke = session(4, 2, &cells);
    stroke.set_tool(Tool::Pencil);
    stroke.select_all();
    stroke.pointer_down(3, 1);
    assert!(stroke.selection().is_some());

    // The text cursor put by a click, with a selection.
    let mut typing = session(4, 2, &cells);
    typing.set_tool(Tool::Text);
    typing.select_all();
    typing.pointer_down(3, 1);
    typing.pointer_up(3, 1);
    assert!(typing.accepts_text());
    assert!(typing.selection().is_some());

    for (name, mut s) in [
        ("no selection", no_selection),
        ("locked layer", locked),
        ("pointer gesture", stroke),
        ("typing", typing),
    ] {
        let doc = s.doc().clone();
        let state = s.state_id();
        assert!(!s.can_turn_selection(), "{name}");
        for turn in Turn::ALL {
            s.turn_selection(turn);
            assert_eq!(s.doc(), &doc, "{name}: {turn:?}");
            assert_eq!(s.state_id(), state, "{name}: {turn:?}");
        }
    }
}

#[test]
fn a_selection_can_be_turned_and_a_floating_paste_too() {
    let mut s = session(5, 3, &[(0, 0, ink(SLASH, 1)), (1, 0, ink(A, 2))]);
    assert!(!s.can_turn_selection());
    select(&mut s, 0, 0, 1, 0);
    assert!(s.can_turn_selection());
    s.copy();
    s.clear_selection();
    assert!(!s.can_turn_selection());
    s.paste(3, 2);
    assert!(s.can_turn_selection());
}

#[test]
fn a_floating_paste_turns_without_a_step_and_lands_in_one() {
    let mut s = session(6, 4, &[(0, 0, ink(SLASH, 1)), (1, 0, ink(A, 2))]);
    let before = s.doc().clone();
    select(&mut s, 0, 0, 1, 0);
    s.copy();
    s.paste(3, 2);
    let state = s.state_id();
    let revision = s.floating_revision();

    s.turn_selection(FlipHorizontal);

    assert_eq!(s.state_id(), state);
    assert!(s.floating_revision() > revision);
    assert_eq!(s.selection_preview_at(3, 2).unwrap().ink.unwrap().glyph, A);
    assert_eq!(
        s.selection_preview_at(4, 2).unwrap().ink.unwrap().glyph,
        BACK
    );
    assert_eq!(s.doc(), &before, "a floating paste writes nothing");

    s.commit_floating();
    assert_eq!(glyph_at(&s, 3, 2), Some(A));
    assert_eq!(glyph_at(&s, 4, 2), Some(BACK));
    s.undo();
    assert_eq!(s.doc(), &before);
}

#[test]
fn a_floating_paste_turned_a_quarter_keeps_its_centre() {
    let mut s = session(
        8,
        8,
        &[(0, 0, ink(A, 1)), (1, 0, ink(A, 1)), (2, 0, ink(A, 1))],
    );
    select(&mut s, 0, 0, 2, 0);
    s.copy();
    s.paste(3, 3);
    assert_eq!(
        s.selection_outline()
            .map(|o| o.bounds())
            .map(|o| (o.x, o.y, o.w, o.h)),
        Some((3, 3, 3, 1))
    );

    s.turn_selection(RotateRight);

    let outline = s.selection_outline().unwrap().bounds();
    assert_eq!((outline.x, outline.y, outline.w, outline.h), (4, 2, 1, 3));
}

#[test]
fn undo_after_a_turn_puts_the_selection_back() {
    let cells: Vec<(i32, i32, Cell)> = (1..=3)
        .flat_map(|x| (1..=2).map(move |y| (x, y, ink(A, 1))))
        .collect();
    let mut s = session(6, 5, &cells);
    select(&mut s, 1, 1, 3, 2);

    s.turn_selection(RotateRight);
    assert_eq!(s.selection().cloned(), rect(1, 1, 2, 3));

    s.undo();
    assert_eq!(s.selection().cloned(), rect(1, 1, 3, 2));
}

#[test]
fn a_paste_and_a_lift_count_as_new_floating_content() {
    let mut s = session(6, 3, &[(0, 0, ink(A, 1)), (1, 0, ink(A, 1))]);
    select(&mut s, 0, 0, 1, 0);
    s.copy();
    let start = s.floating_revision();

    s.pointer_down(0, 0);
    let lifted = s.floating_revision();
    assert!(lifted > start, "pressing inside the selection lifts it");
    s.pointer_drag(2, 1);
    s.pointer_up(2, 1);

    s.paste(3, 2);
    assert!(s.floating_revision() > lifted);
}

#[test]
fn a_floating_paste_finds_its_counterparts_in_its_own_font() {
    // The document font has `/` but no `\`; the copied cells use a `\` glyph that is gone from
    // the document by the time they are pasted, so the paste brings it back with it.
    let mut font = Font::new(1, 2).unwrap();
    font.insert(SLASH, Some('/'), vec![true, false]).unwrap();
    let mut s = Session::new(Document::new(6, 3, font).unwrap());
    let back = s.add_glyph(Some('\\')).unwrap();
    s.brush.glyph = Some(SLASH);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.brush.glyph = Some(back);
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    s.set_tool(Tool::Select);
    select(&mut s, 0, 0, 1, 0);
    s.copy();
    for _ in 0..3 {
        s.undo();
    }
    assert!(!s.doc().font.contains(back));
    let before = s.doc().clone();

    s.paste(2, 1);
    assert!(s.selection_preview_font().glyphs().len() > s.doc().font.glyphs().len());
    s.turn_selection(FlipHorizontal);
    s.commit_floating();

    assert_eq!(glyph_at(&s, 2, 1), Some(SLASH), "`\\` turned into `/`");
    let pasted = glyph_at(&s, 3, 1).unwrap();
    assert_eq!(
        s.doc().font.get(pasted).unwrap().ch(),
        Some('\\'),
        "`/` turned into the `\\` the paste brought"
    );
    assert!(s.doc().validate().is_ok());
    s.undo();
    assert_eq!(
        s.doc(),
        &before,
        "one undo takes back the cells and the font"
    );
}
