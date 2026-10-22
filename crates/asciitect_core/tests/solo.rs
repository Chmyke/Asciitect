use asciitect_core::{CellRect, Dirty, Document, Font, GlyphId, Layer, Session, ViewId};

fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    Session::new(Document::new(3, 2, font).unwrap())
}

/// Three layers, the top one active.
fn three_layers() -> Session {
    let mut s = session();
    s.insert_layer().unwrap();
    s.insert_layer().unwrap();
    s
}

/// Draws a glyph in the cell (x, 0) of layer `layer`, leaving that layer active.
fn mark(s: &mut Session, layer: usize, x: i32) {
    s.set_layer(layer);
    s.brush.glyph = Some(GlyphId(1));
    s.pointer_down(x, 0);
    s.pointer_up(x, 0);
}

#[test]
fn solo_starts_off_and_toggling_puts_a_layer_in_solo_and_makes_it_active() {
    let mut s = three_layers();
    assert_eq!(s.solo(), None);
    s.set_layer(2);
    s.toggle_solo(0);
    assert_eq!(s.solo(), Some(0));
    assert_eq!(s.layer(), 0);
}

#[test]
fn solo_on_another_layer_moves_it_and_on_the_same_layer_removes_it() {
    let mut s = three_layers();
    s.toggle_solo(1);
    s.toggle_solo(2);
    assert_eq!(s.solo(), Some(2));
    assert_eq!(s.layer(), 2);
    s.set_layer(0);
    s.toggle_solo(2);
    assert_eq!(s.solo(), None);
    assert_eq!(s.layer(), 2, "the layer is still made active");
}

#[test]
fn solo_on_a_layer_that_does_not_exist_changes_nothing() {
    let mut s = three_layers();
    s.toggle_solo(1);
    s.toggle_solo(3);
    assert_eq!(s.solo(), Some(1));
    assert_eq!(s.layer(), 1);
}

#[test]
fn solo_is_not_a_change_of_the_drawing() {
    let mut s = three_layers();
    let (revision, undoable) = (s.revision(), s.can_undo());
    s.take_dirty();
    s.toggle_solo(1);
    assert_eq!(
        s.revision(),
        revision,
        "it does not make the drawing unsaved"
    );
    assert_eq!(s.can_undo(), undoable);
    assert_eq!(s.take_dirty(), Dirty::All, "but the canvas shows it");
    s.toggle_solo(1);
    assert_eq!(s.take_dirty(), Dirty::All);
    assert_eq!(s.take_changes(ViewId(1)), Dirty::All);
}

#[test]
fn the_flattened_drawing_ignores_the_solo() {
    let mut s = three_layers();
    mark(&mut s, 0, 0);
    mark(&mut s, 2, 1);
    let before = s.doc().flatten(0).unwrap();
    s.toggle_solo(1);
    assert_eq!(s.doc().flatten(0).unwrap(), before);
}

#[test]
fn flattening_one_layer_alone_reads_that_layer_even_when_it_is_hidden() {
    let mut s = three_layers();
    mark(&mut s, 0, 0);
    mark(&mut s, 2, 1);
    let mut hidden: Layer = s.doc().layers()[0].clone();
    hidden.visible = false;
    s.update_layer_at(0, hidden);
    let doc = s.doc();
    let rect = CellRect {
        x: 0,
        y: 0,
        w: 3,
        h: 2,
    };
    let only = doc.flatten_rect_only(0, rect, Some(0)).unwrap();
    assert_eq!(
        only.get(0, 0).unwrap().ink.map(|ink| ink.glyph),
        Some(GlyphId(1))
    );
    assert_eq!(
        only.get(1, 0).unwrap().ink,
        None,
        "the layer above is left out"
    );
    assert!(!doc.layers()[0].visible, "the eye is unchanged");
    assert_eq!(
        doc.flatten_rect_only(0, rect, None),
        doc.flatten_rect(0, rect),
        "without a layer it is the usual flatten"
    );
    assert!(doc.flatten_rect_only(0, rect, Some(3)).is_none());
}

#[test]
fn solo_follows_its_layer_when_a_layer_is_inserted_below_it() {
    let mut s = three_layers();
    s.toggle_solo(2);
    s.set_layer(0);
    s.insert_layer().unwrap();
    assert_eq!(s.doc().layers().len(), 4);
    assert_eq!(s.solo(), Some(3));
    s.undo();
    assert_eq!(s.solo(), Some(2));
    s.redo();
    assert_eq!(s.solo(), Some(3));
}

#[test]
fn solo_stays_when_a_layer_is_inserted_above_it() {
    let mut s = three_layers();
    s.toggle_solo(0);
    s.set_layer(2);
    s.insert_layer().unwrap();
    assert_eq!(s.solo(), Some(0));
}

#[test]
fn solo_follows_its_layer_when_another_layer_moves_past_it() {
    let mut s = three_layers();
    s.toggle_solo(1);
    s.set_layer(0);
    s.move_layer(2);
    assert_eq!(s.solo(), Some(0), "the layer above it went down by one");
    s.undo();
    assert_eq!(s.solo(), Some(1));
    s.redo();
    assert_eq!(s.solo(), Some(0));
    s.set_layer(2);
    s.move_layer(0);
    assert_eq!(s.solo(), Some(1), "a layer moved below it pushes it up");
}

#[test]
fn solo_follows_its_own_layer_when_it_moves() {
    let mut s = three_layers();
    s.toggle_solo(0);
    s.move_layer(2);
    assert_eq!(s.solo(), Some(2));
    s.undo();
    assert_eq!(s.solo(), Some(0));
    s.redo();
    assert_eq!(s.solo(), Some(2));
}

#[test]
fn solo_follows_its_layer_when_a_layer_below_it_is_deleted() {
    let mut s = three_layers();
    s.toggle_solo(2);
    s.set_layer(0);
    s.delete_layer();
    assert_eq!(s.solo(), Some(1));
    s.undo();
    assert_eq!(s.solo(), Some(2));
    s.redo();
    assert_eq!(s.solo(), Some(1));
}

#[test]
fn deleting_the_layer_in_solo_removes_the_solo_and_undo_does_not_bring_it_back() {
    let mut s = three_layers();
    s.toggle_solo(1);
    s.delete_layer();
    assert_eq!(s.solo(), None);
    s.undo();
    assert_eq!(s.doc().layers().len(), 3);
    assert_eq!(s.solo(), None, "no layer is shown alone by surprise");
}

#[test]
fn solo_survives_edits_that_do_not_touch_the_layers() {
    let mut s = three_layers();
    s.toggle_solo(1);
    mark(&mut s, 1, 0);
    s.undo();
    s.redo();
    assert_eq!(s.solo(), Some(1));
}
