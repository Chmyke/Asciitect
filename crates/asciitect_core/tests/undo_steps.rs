//! What one undo takes back when two edits overlap: an edit made during a stroke is a step of
//! its own, and the stroke goes on in a step after it.

use asciitect_core::{ColorId, Document, Font, GlyphId, Rgb, Session, Tool};

fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(4, 2, font).unwrap();
    doc.add_frame(100);
    let mut s = Session::new(doc);
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(GlyphId(1));
    s
}

fn painted(s: &Session) -> usize {
    let grid = s.doc().cel(0, s.frame()).unwrap();
    grid.cells().iter().filter(|cell| !cell.is_empty()).count()
}

#[test]
fn a_palette_change_during_a_stroke_is_undone_alone() {
    let mut s = session();
    let original = s.doc().palette.get(ColorId(1)).unwrap();
    s.pointer_down(0, 0);
    s.set_palette_color(ColorId(1), Rgb::new(1, 2, 3));
    s.pointer_drag(2, 0);
    s.pointer_up(2, 0);
    assert_eq!(painted(&s), 3);
    // The rest of the stroke, then the color, then the start of the stroke.
    s.undo();
    assert_eq!(painted(&s), 1);
    assert_eq!(s.doc().palette.get(ColorId(1)), Some(Rgb::new(1, 2, 3)));
    s.undo();
    assert_eq!(s.doc().palette.get(ColorId(1)), Some(original));
    assert_eq!(painted(&s), 1);
    s.undo();
    assert_eq!(painted(&s), 0);
    assert!(!s.can_undo());
}
