//! A selection of any shape: moving, deleting, copying, turning and undoing act on its cells
//! only, and the cells of its bounding box outside it are never touched.

use asciitect_core::{
    Cell, ColorId, Document, Font, GlyphId, Ink, Region, Session, Tool, Turn::RotateRight,
};

const COLS: i32 = 12;
const ROWS: i32 = 6;

/// The character of the glyph of cell `index`: a Cyrillic letter, which no turn changes.
fn letter(index: i32) -> char {
    char::from_u32(0x0400 + index as u32).unwrap()
}

/// The cell that `(x, y)` holds before anything moves: its own glyph.
fn original(x: i32, y: i32) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId((y * COLS + x + 1) as u32),
            fg: ColorId(0),
        }),
        bg: None,
    }
}

/// An 8 x 16 font with one glyph per cell of the drawing, and a 12 x 6 drawing where every cell
/// holds its own glyph, with the Select tool.
fn session() -> Session {
    let mut font = Font::new(8, 16).unwrap();
    for index in 0..COLS * ROWS {
        let bits = (0..8 * 16).map(|bit| bit == index as usize).collect();
        font.insert(GlyphId(index as u32 + 1), Some(letter(index)), bits)
            .unwrap();
    }
    let mut doc = Document::new(COLS as u32, ROWS as u32, font).unwrap();
    for y in 0..ROWS {
        for x in 0..COLS {
            doc.cel_mut(0, 0).unwrap().set(x, y, original(x, y));
        }
    }
    let mut s = Session::new(doc);
    s.set_tool(Tool::Select);
    s
}

fn cell_at(s: &Session, x: i32, y: i32) -> Cell {
    s.doc().cel(0, 0).unwrap().get(x, y).unwrap()
}

/// Checks every cell of the drawing against `expected`.
fn assert_grid(s: &Session, expected: impl Fn(i32, i32) -> Cell) {
    for y in 0..ROWS {
        for x in 0..COLS {
            assert_eq!(cell_at(s, x, y), expected(x, y), "cell ({x}, {y})");
        }
    }
}

fn region(cells: &[(i32, i32)]) -> Region {
    Region::from_cells(cells.iter().copied()).unwrap()
}

/// An L at (1, 1): `X..` over `XXX`.
fn l_shape() -> Region {
    region(&[(1, 1), (1, 2), (2, 2), (3, 2)])
}

#[test]
fn moving_an_l_shape_moves_only_its_cells() {
    let mut s = session();
    let shape = l_shape();
    s.select_region(shape.clone());

    s.move_selection(3, 0);

    let moved = shape.translated(3, 0);
    assert_grid(&s, |x, y| {
        if moved.contains((x, y)) {
            original(x - 3, y)
        } else if shape.contains((x, y)) {
            Cell::EMPTY
        } else {
            original(x, y)
        }
    });
    // The corners of both boxes outside the L are untouched.
    assert_eq!(cell_at(&s, 2, 1), original(2, 1));
    assert_eq!(cell_at(&s, 6, 1), original(6, 1));
    assert_eq!(s.selection(), Some(&moved));
}

#[test]
fn an_empty_cell_of_the_shape_dropped_on_a_full_one_keeps_it() {
    let mut s = session();
    // The foot of the L is emptied first: the shape carries a hole of its own.
    s.select_region(region(&[(2, 2)]));
    s.delete_selection();
    let shape = l_shape();
    s.select_region(shape.clone());

    // Dropped two cells right, the hole lands on (4, 2), a full cell outside the source.
    s.move_selection(2, 0);

    let moved = shape.translated(2, 0);
    assert_grid(&s, |x, y| {
        if (x, y) == (4, 2) {
            // As for a rectangle, an empty cell of the clip lets the drawing under it show.
            original(4, 2)
        } else if moved.contains((x, y)) {
            original(x - 2, y)
        } else if shape.contains((x, y)) {
            Cell::EMPTY
        } else {
            original(x, y)
        }
    });
    assert_eq!(s.selection(), Some(&moved));
}

#[test]
fn delete_empties_only_the_shape() {
    let mut s = session();
    let shape = l_shape();
    s.select_region(shape.clone());

    s.delete_selection();

    assert_grid(&s, |x, y| {
        if shape.contains((x, y)) {
            Cell::EMPTY
        } else {
            original(x, y)
        }
    });
}

#[test]
fn cut_then_paste_keeps_the_shape() {
    let mut s = session();
    s.select_region(l_shape());

    s.cut();
    s.paste(6, 3);

    assert_eq!(s.selection_outline(), Some(l_shape().at(6, 3)));
    assert_eq!(s.selection_preview_at(6, 3), Some(original(1, 1)));
    assert_eq!(
        s.selection_preview_at(7, 3),
        None,
        "a cell of the box outside the shape keeps the drawing"
    );
    s.commit_floating();
    assert_eq!(cell_at(&s, 7, 3), original(7, 3));
    assert_eq!(cell_at(&s, 8, 4), original(3, 2));
    assert_eq!(s.selection(), Some(&l_shape().at(6, 3)));
}

#[test]
fn clipboard_text_writes_spaces_outside_the_shape() {
    let mut s = session();
    s.select_region(l_shape());

    s.copy();

    let at = |x: i32, y: i32| letter(y * COLS + x);
    let expected = format!("{}  \n{}{}{}", at(1, 1), at(1, 2), at(2, 2), at(3, 2));
    assert_eq!(s.clipboard_text(), Some(expected));
}

#[test]
fn turning_an_l_turns_its_shape() {
    let mut s = session();
    // `X...` over `XXXX` at (1, 1): a quarter turn keeps the centre, so the 2 x 4 result has
    // its corner one column right and one row up, at (2, 0).
    let shape = region(&[(1, 1), (1, 2), (2, 2), (3, 2), (4, 2)]);
    s.select_region(shape.clone());

    s.turn_selection(RotateRight);

    let turned = region(&[(2, 0), (3, 0), (2, 1), (2, 2), (2, 3)]);
    assert_eq!(turned, shape.turned(RotateRight).at(2, 0));
    let placed = [
        ((2, 0), original(1, 2)),
        ((3, 0), original(1, 1)),
        ((2, 1), original(2, 2)),
        ((2, 2), original(3, 2)),
        ((2, 3), original(4, 2)),
    ];
    assert_grid(&s, |x, y| {
        if let Some(&(_, cell)) = placed.iter().find(|(at, _)| *at == (x, y)) {
            cell
        } else if shape.contains((x, y)) {
            Cell::EMPTY
        } else {
            original(x, y)
        }
    });
    assert_eq!(s.selection(), Some(&turned));
}

#[test]
fn a_shape_dropped_half_outside_is_clipped() {
    let mut s = session();
    s.select_region(l_shape());

    s.move_selection(-2, 0);

    assert_eq!(cell_at(&s, 0, 2), original(2, 2));
    assert_eq!(cell_at(&s, 1, 2), original(3, 2));
    assert_eq!(s.selection(), Region::rect(0, 2, 2, 1).as_ref());

    s.move_selection(-20, 0);

    assert_eq!(s.selection(), None);
    assert_eq!(cell_at(&s, 0, 2), Cell::EMPTY);
}

#[test]
fn undo_and_redo_bring_back_the_shape() {
    let mut s = session();
    // A 3 x 3 ring at (2, 1): its middle cell is not selected.
    let ring = region(&[
        (2, 1),
        (3, 1),
        (4, 1),
        (2, 2),
        (4, 2),
        (2, 3),
        (3, 3),
        (4, 3),
    ]);
    s.select_region(ring.clone());
    let before = s.doc().clone();

    s.move_selection(4, 1);
    let after = s.doc().clone();
    assert_eq!(
        cell_at(&s, 7, 3),
        original(7, 3),
        "the hole keeps the drawing"
    );

    s.undo();
    assert_eq!(s.doc(), &before);
    assert_eq!(s.selection(), Some(&ring));

    s.redo();
    assert_eq!(s.doc(), &after);
    assert_eq!(s.selection(), Some(&ring.translated(4, 1)));
}

#[test]
fn the_revision_moves_with_the_shape_not_the_place() {
    let mut s = session();
    s.select_region(l_shape());
    s.copy();
    s.paste(0, 0);
    let revision = s.selection_revision();

    s.move_selection(2, 1);
    assert_eq!(s.selection_revision(), revision, "a key moves it");
    s.pointer_down(2, 1);
    s.pointer_drag(4, 2);
    s.pointer_up(5, 2);
    assert_eq!(s.selection_revision(), revision, "the pointer moves it");
    assert_eq!(s.selection_outline(), Some(l_shape().at(5, 2)));

    s.turn_selection(RotateRight);
    assert_ne!(s.selection_revision(), revision);
}

#[test]
fn pressing_in_the_box_beside_the_shape_does_not_move_it() {
    let mut s = session();
    s.select_region(l_shape());

    s.pointer_down(3, 1);

    assert!(!s.has_floating_selection());
    assert_eq!(s.selection(), None, "a new selection starts");
}
