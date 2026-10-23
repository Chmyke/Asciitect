//! A step that lays cells (a moved selection, a laid paste) keeps the rectangle from before and
//! after it: undo brings back the first, redo the second.

use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink, Region, Session, Tool};

fn rect(x: u32, y: u32, w: u32, h: u32) -> Option<Region> {
    Region::rect(x as i32, y as i32, w, h)
}

/// A 6 x 4 canvas with `A` painted at (0, 0) and (1, 0), the Select tool, and (0, 0)-(1, 0)
/// selected.
fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(6, 4, font).unwrap();
    let letter = Cell {
        ink: Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(9),
        }),
        bg: None,
    };
    doc.cel_mut(0, 0).unwrap().set(0, 0, letter);
    doc.cel_mut(0, 0).unwrap().set(1, 0, letter);
    let mut session = Session::new(doc);
    session.set_tool(Tool::Select);
    session.pointer_down(0, 0);
    session.pointer_up(1, 0);
    assert_eq!(session.selection().cloned(), rect(0, 0, 2, 1));
    session
}

#[test]
fn undoing_an_arrow_move_puts_the_selection_back() {
    let mut session = session();
    let before = session.doc().clone();
    session.move_selection(1, 1);
    assert_eq!(session.selection().cloned(), rect(1, 1, 2, 1));
    let moved = session.doc().clone();

    session.undo();
    assert_eq!(session.selection().cloned(), rect(0, 0, 2, 1));
    assert_eq!(session.doc(), &before);

    session.redo();
    assert_eq!(session.selection().cloned(), rect(1, 1, 2, 1));
    assert_eq!(session.doc(), &moved);
}

#[test]
fn undoing_a_mouse_move_puts_the_selection_back() {
    let mut session = session();
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_drag(2, 2);
    session.pointer_up(2, 2);
    assert_eq!(session.selection().cloned(), rect(2, 2, 2, 1));
    let moved = session.doc().clone();

    session.undo();
    assert_eq!(session.selection().cloned(), rect(0, 0, 2, 1));
    assert_eq!(session.doc(), &before);

    session.redo();
    assert_eq!(session.selection().cloned(), rect(2, 2, 2, 1));
    assert_eq!(session.doc(), &moved);
}

#[test]
fn undoing_a_laid_paste_puts_back_the_selection_from_before_the_paste() {
    let mut session = session();
    session.copy();
    session.pointer_down(4, 3);
    session.pointer_up(5, 3);
    assert_eq!(session.selection().cloned(), rect(4, 3, 2, 1));

    session.paste(2, 2);
    session.commit_floating();
    assert_eq!(session.selection().cloned(), rect(2, 2, 2, 1));

    session.undo();
    assert_eq!(session.selection().cloned(), rect(4, 3, 2, 1));

    session.redo();
    assert_eq!(session.selection().cloned(), rect(2, 2, 2, 1));
}

#[test]
fn undoing_a_pencil_stroke_leaves_the_selection_where_it_is() {
    let mut session = session();
    session.set_tool(Tool::Pencil);
    session.brush.glyph = Some(GlyphId(1));
    session.pointer_down(5, 3);
    session.pointer_up(5, 3);
    assert!(
        !session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(5, 3)
            .unwrap()
            .is_empty()
    );

    session.set_tool(Tool::Select);
    session.pointer_down(3, 0);
    session.pointer_up(4, 1);
    assert_eq!(session.selection().cloned(), rect(3, 0, 2, 2));

    session.undo();
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(5, 3)
            .unwrap()
            .is_empty()
    );
    assert_eq!(session.selection().cloned(), rect(3, 0, 2, 2));
}
