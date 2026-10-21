//! What one undo takes back when two edits overlap: an edit made during a stroke is a step of
//! its own, and the stroke goes on in a step after it.

use asciitect_core::{
    Anchor, CellShape, ColorId, Document, Font, GlyphId, Mirror, Rgb, Session, Tool,
};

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

#[test]
fn a_glyph_added_during_a_run_of_durations_is_undone_alone_and_the_run_goes_on() {
    let mut s = session();
    let duration = |s: &Session| s.doc().frames()[0].duration_ms;
    s.begin_duration_edit();
    s.set_frame_duration(120);
    s.set_frame_duration(140);
    let added = s.add_glyph(Some('Z')).unwrap();
    s.set_frame_duration(160);
    s.set_frame_duration(180);
    s.finish_duration_edit();
    assert_eq!(duration(&s), 180);
    // The durations after the glyph, then the glyph, then the durations before it.
    s.undo();
    assert_eq!(duration(&s), 140);
    assert!(s.doc().font.contains(added));
    s.undo();
    assert!(!s.doc().font.contains(added));
    assert_eq!(duration(&s), 140);
    s.undo();
    assert_eq!(duration(&s), 100);
    assert!(!s.can_undo());
}

#[test]
fn a_selection_pasted_during_a_run_of_durations_leaves_the_run_whole() {
    let mut s = session();
    let duration = |s: &Session| s.doc().frames()[0].duration_ms;
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.set_tool(Tool::Select);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.copy();
    s.begin_duration_edit();
    s.set_frame_duration(120);
    s.paste(3, 0);
    s.set_frame_duration(140);
    assert!(
        s.has_floating_selection(),
        "a duration keeps the paste floating"
    );
    s.set_frame_duration(160);
    s.finish_duration_edit();
    // The floating paste first, then the whole run of durations.
    s.undo();
    assert!(!s.has_floating_selection());
    assert_eq!(duration(&s), 160);
    s.undo();
    assert_eq!(duration(&s), 100, "120 to 160 are one step");
    assert_eq!(painted(&s), 1);
}

#[test]
fn undo_and_redo_go_to_the_layer_and_frame_they_change() {
    let mut s = session();
    s.insert_layer().unwrap();
    assert_eq!((s.layer(), s.frame()), (1, 0));
    s.set_frame(1);
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.set_layer(0);
    s.set_frame(0);
    s.undo();
    assert_eq!((s.layer(), s.frame()), (1, 1), "where the stroke was");
    assert_eq!(
        s.doc().cel(1, 1).unwrap().get(0, 0),
        Some(asciitect_core::Cell::EMPTY)
    );
    s.set_layer(0);
    s.set_frame(0);
    s.redo();
    assert_eq!((s.layer(), s.frame()), (1, 1));
    // A duration goes to its frame, and keeps the layer.
    s.set_frame(0);
    s.set_layer(0);
    s.set_frame(1);
    s.set_frame_duration(250);
    s.set_frame(0);
    s.undo();
    assert_eq!((s.layer(), s.frame()), (0, 1));
    assert_eq!(s.doc().frames()[1].duration_ms, 100);
    // A palette change writes no cel: the view stays.
    s.set_palette_color(ColorId(1), Rgb::new(9, 9, 9));
    s.set_frame(0);
    s.undo();
    assert_eq!((s.layer(), s.frame()), (0, 0));
}

fn vertical(place: u32) -> Mirror {
    Mirror {
        vertical: Some(place),
        horizontal: None,
    }
}

#[test]
fn setting_the_mirror_is_one_step_and_marks_the_drawing_changed() {
    let mut s = session();
    let before = s.revision();
    assert!(s.set_mirror(Mirror::OFF.with_vertical(true, 4)));
    assert!(s.revision() > before);
    assert_eq!(s.mirror(), vertical(4));
    s.undo();
    assert_eq!(s.mirror(), Mirror::OFF);
    assert!(!s.can_undo());
}

#[test]
fn an_unchanged_mirror_adds_no_step() {
    let mut s = session();
    assert!(!s.set_mirror(Mirror::OFF));
    assert!(!s.can_undo());
    assert!(s.set_mirror(vertical(3)));
    let revision = s.revision();
    assert!(!s.set_mirror(vertical(3)));
    assert_eq!(s.revision(), revision);
    // An axis outside the canvas is refused and changes nothing.
    assert!(!s.set_mirror(vertical(0)));
    assert!(!s.set_mirror(vertical(8)));
    assert_eq!(s.mirror(), vertical(3));
}

fn wide() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(40, 2, font).unwrap());
    assert!(s.set_mirror(vertical(10)));
    s
}

#[test]
fn a_resize_recenters_the_axes_and_undo_brings_both_back() {
    let mut s = wide();
    s.resize_canvas(60, 2, Anchor::TOP_LEFT).unwrap();
    assert_eq!(s.mirror(), vertical(60));
    s.undo();
    assert_eq!(s.doc().cols(), 40);
    assert_eq!(s.mirror(), vertical(10));
    s.redo();
    assert_eq!((s.doc().cols(), s.mirror()), (60, vertical(60)));
}

#[test]
fn a_reshape_recenters_the_axes_and_undo_brings_both_back() {
    let mut s = wide();
    s.reshape_canvas(60, 2, Anchor::TOP_LEFT, CellShape::Square)
        .unwrap();
    assert_eq!(s.mirror(), vertical(60));
    assert_eq!(s.doc().cell_shape(), CellShape::Square);
    s.undo();
    assert_eq!(s.doc().cols(), 40);
    assert_eq!(s.mirror(), vertical(10));
    assert_eq!(s.doc().cell_shape(), CellShape::Native);
    // A reshape that keeps the size leaves the axes where they are.
    s.reshape_canvas(40, 2, Anchor::TOP_LEFT, CellShape::Square)
        .unwrap();
    assert_eq!(s.mirror(), vertical(10));
}

#[test]
fn shrinking_the_canvas_undoes_with_an_axis_the_smaller_canvas_could_not_hold() {
    let mut s = wide();
    assert!(s.set_mirror(vertical(70)));
    s.resize_canvas(20, 2, Anchor::TOP_LEFT).unwrap();
    assert_eq!(s.mirror(), vertical(20));
    s.undo();
    assert_eq!((s.doc().cols(), s.mirror()), (40, vertical(70)));
    s.redo();
    assert_eq!((s.doc().cols(), s.mirror()), (20, vertical(20)));
}

#[test]
fn a_gesture_and_its_reflections_are_one_step() {
    let mut s = session();
    assert!(s.set_mirror(Mirror {
        vertical: Some(4),
        horizontal: None,
    }));
    s.pointer_down(0, 0);
    s.pointer_drag(1, 0);
    s.pointer_drag(0, 1);
    s.pointer_up(0, 1);
    assert_eq!(painted(&s), 6);
    s.undo();
    assert_eq!(painted(&s), 0);
    s.set_tool(Tool::Rect);
    s.pointer_down(0, 0);
    s.pointer_up(1, 1);
    assert_eq!(painted(&s), 8);
    s.undo();
    assert_eq!(painted(&s), 0);
    // The mirror itself is the step before.
    assert_eq!(s.mirror().vertical, Some(4));
    s.undo();
    assert_eq!(s.mirror(), Mirror::OFF);
}
