use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Rgb, Session, Tool, Well};

fn session(locked: bool) -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(3, 2, font).unwrap();
    doc.layer_mut(0).unwrap().locked = locked;
    let mut session = Session::new(doc);
    session.tool = Tool::Fill;
    session.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    session
}

#[test]
fn filling_outside_the_canvas_does_not_add_a_free_color() {
    let mut session = session(false);
    let before = session.doc().clone();
    session.pointer_down(-1, 0);
    session.pointer_up(-1, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_a_locked_layer_does_not_add_a_free_color() {
    let mut session = session(true);
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_empty_with_empty_leaves_an_unused_free_foreground_unregistered() {
    let mut session = session(false);
    session.brush.glyph = None;
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
}

#[test]
fn filling_an_identical_cell_preserves_redo() {
    let mut session = session(false);
    session.set_brush_color(Well::Glyph, ColorId(0));
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.undo();
    session.brush.glyph = None;
    let revision = session.revision();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.revision(), revision);
    assert!(session.can_redo());
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| *cell == Cell::EMPTY)
    );
}

#[test]
fn filling_with_a_used_free_color_registers_it_and_undo_restores_the_cells() {
    let mut session = session(false);
    let colors = session.doc().palette.len();
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    assert_eq!(session.doc().palette.len(), colors + 1);
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| cell.ink.is_some())
    );
    session.undo();
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .all(|cell| *cell == Cell::EMPTY)
    );
}
