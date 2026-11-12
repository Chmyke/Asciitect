use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink, Session, Tool};

fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(7), Some('A'), vec![true]).unwrap();
    font.insert(GlyphId(2), Some('B'), vec![true]).unwrap();
    let mut doc = Document::new(5, 3, font).unwrap();
    doc.cel_mut(0, 0).unwrap().set(
        0,
        0,
        Cell {
            ink: Some(Ink {
                glyph: GlyphId(7),
                fg: ColorId(9),
            }),
            bg: None,
        },
    );
    let mut session = Session::new(doc);
    session.tool = Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_up(1, 0);
    session.copy();
    session
}

#[test]
fn a_paste_is_only_a_preview_until_explicitly_confirmed() {
    let mut session = session();
    let before = session.doc().clone();
    let state = session.state_id();
    session.paste(2, 1);
    assert_eq!(
        session.doc(),
        &before,
        "pasting must not write cells before confirmation"
    );
    assert_eq!(session.state_id(), state);
    session.pointer_down(2, 1);
    session.pointer_drag(3, 2);
    session.pointer_up(3, 2);
    assert_eq!(
        session.doc(),
        &before,
        "releasing a pasted block only positions it"
    );
    session.commit_floating();
    assert_eq!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(3, 2)
            .unwrap()
            .ink
            .unwrap()
            .glyph,
        GlyphId(7)
    );
    session.undo();
    assert_eq!(
        session.doc(),
        &before,
        "positioning and confirmation undo in one step"
    );
    assert!(!session.can_undo());
    session.redo();
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(3, 2)
            .unwrap()
            .ink
            .is_some()
    );
}

#[test]
fn cancelling_or_undoing_a_floating_paste_preserves_the_original_document() {
    let mut session = session();
    let before = session.doc().clone();
    let selection = session.selection().cloned();
    session.paste(2, 1);
    session.move_selection(-1, 1);
    assert!(session.cancel_selection_gesture());
    assert_eq!(session.doc(), &before);
    assert_eq!(session.selection().cloned(), selection);
    assert_eq!(session.selection_preview_at(1, 2), None);
    session.paste(3, 2);
    session.undo();
    assert!(!session.has_floating_selection());
    assert_eq!(session.doc(), &before);
    assert!(!session.can_redo());
}

#[test]
fn moving_a_selection_previews_the_cleared_source_and_composited_destination() {
    let mut doc = session().doc().clone();
    let upper = doc.add_layer("Upper");
    let upper_cell = Cell {
        ink: Some(Ink {
            glyph: GlyphId(2),
            fg: ColorId(8),
        }),
        bg: None,
    };
    doc.cel_mut(upper, 0).unwrap().set(0, 0, upper_cell);
    let mut session = Session::new(doc);
    session.set_layer(upper);
    session.tool = Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    let before = session.doc().clone();
    session.pointer_down(0, 0);
    session.pointer_drag(2, 1);
    assert_eq!(session.doc(), &before);
    let source = session.selection_preview_at(0, 0).unwrap();
    assert_eq!(
        source.ink.unwrap().glyph,
        GlyphId(7),
        "clearing the upper layer reveals the lower one"
    );
    let destination = session.selection_preview_at(2, 1).unwrap();
    assert_eq!(destination, upper_cell);
    session.pointer_up(2, 1);
    let flat = session.doc().flatten(0).unwrap();
    assert_eq!(flat.get(0, 0), Some(source));
    assert_eq!(flat.get(2, 1), Some(destination));
    session.undo();
    assert_eq!(session.doc(), &before);
}

#[test]
fn clipped_and_locked_pastes_do_not_add_unexpected_edits() {
    let mut session = session();
    let before = session.doc().clone();
    session.paste(9, 9);
    assert_eq!(session.selection_preview_at(0, 0), None);
    assert_eq!(session.selection_preview_at(9, 9), None);
    session.commit_floating();
    assert_eq!(session.doc(), &before);
    assert!(!session.can_undo());
    let mut locked = before.clone();
    locked.layer_mut(0).unwrap().locked = true;
    let mut session = Session::new(locked.clone());
    session.select_all();
    session.copy();
    session.paste(2, 1);
    assert!(!session.has_floating_selection());
    assert_eq!(session.doc(), &locked);
}

#[test]
fn resizing_cancels_a_floating_paste_before_changing_geometry() {
    let mut session = session();
    session.paste(2, 1);
    session
        .resize_canvas(4, 3, asciitect_core::Anchor::TOP_LEFT)
        .unwrap();
    assert!(!session.has_floating_selection());
    assert_eq!(session.selection_preview_at(2, 1), None);
    session.commit_floating();
    assert_eq!(
        session.doc().cel(0, 0).unwrap().get(2, 1),
        Some(Cell::EMPTY)
    );
}

#[test]
fn changing_tool_layer_or_frame_cannot_leave_a_stale_placement() {
    let mut doc = session().doc().clone();
    doc.add_layer("Other");
    doc.add_frame(100);
    for change in 0..3 {
        let mut session = Session::new(doc.clone());
        session.select_all();
        session.copy();
        session.paste(1, 1);
        match change {
            // A tool that draws puts the paste down instead (see `deselect`).
            0 => session.set_tool(Tool::Fill),
            1 => {
                session.set_layer(1);
            }
            _ => {
                session.set_frame(1);
            }
        }
        assert!(!session.has_floating_selection());
        session.commit_floating();
        assert_eq!(session.doc(), &doc);
        assert_eq!(session.selection_preview_at(1, 1), None);
    }
}

#[test]
fn a_large_sparse_selection_previews_only_cells_that_change() {
    let mut doc = Document::new(1024, 1024, session().doc().font.clone()).unwrap();
    let cell = session().doc().cel(0, 0).unwrap().get(0, 0).unwrap();
    doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
    let mut session = Session::new(doc);
    session.set_tool(Tool::Select);
    session.select_all();
    session.pointer_down(0, 0);
    session.pointer_drag(1, 1);
    assert_eq!(session.selection_preview_at(0, 0), Some(Cell::EMPTY));
    assert_eq!(session.selection_preview_at(1, 1), Some(cell));
    assert_eq!(
        session.selection_preview_at(2, 2),
        None,
        "unchanged empty cells need no repaint"
    );
    let start = std::time::Instant::now();
    for step in 1..=128 {
        let offset = 1 + step % 2;
        session.pointer_drag(offset, offset);
        assert_eq!(
            std::hint::black_box(session.selection_preview_at(offset, offset)),
            Some(cell)
        );
    }
    eprintln!(
        "128 sparse 1024² pointer moves and cell previews: {:?}",
        start.elapsed()
    );
}

#[test]
fn preview_matches_commit_with_overlap_holes_clipping_and_opaque_layers() {
    let mut doc = session().doc().clone();
    let lower = doc.cel(0, 0).unwrap().get(0, 0).unwrap();
    for y in 0..3 {
        for x in 0..5 {
            doc.cel_mut(0, 0).unwrap().set(x, y, lower);
        }
    }
    let active = doc.add_layer("Move");
    let upper = Cell {
        ink: Some(Ink {
            glyph: GlyphId(2),
            fg: ColorId(8),
        }),
        bg: None,
    };
    doc.cel_mut(active, 0).unwrap().set(1, 0, upper);
    doc.cel_mut(active, 0).unwrap().set(3, 1, upper);
    let cover = doc.add_layer("Opaque cover");
    doc.cel_mut(cover, 0).unwrap().set(
        2,
        1,
        Cell {
            ink: None,
            bg: Some(ColorId(3)),
        },
    );
    for (dx, dy) in [(1, 1), (-2, -1), (-1, 0), (0, 0)] {
        for pasted in [false, true] {
            let mut session = Session::new(doc.clone());
            session.set_layer(active);
            session.set_tool(Tool::Select);
            session.pointer_down(1, 0);
            session.pointer_up(3, 1);
            if pasted {
                session.copy();
                session.paste(1 + dx, dy);
                assert_eq!(session.selection_source_outline(), None);
            } else {
                session.pointer_down(1, 0);
                session.pointer_drag(1 + dx, dy);
                assert_eq!(session.selection_source_outline().unwrap().bounds().x, 1);
            }
            let mut expected = doc.flatten(0).unwrap();
            for y in 0..3 {
                for x in 0..5 {
                    if let Some(cell) = session.selection_preview_at(x, y) {
                        expected.set(x, y, cell);
                    }
                }
            }
            assert_eq!(session.doc(), &doc, "preview must not change the document");
            assert_eq!(session.selection_preview_at(-1, 0), None);
            assert_eq!(session.selection_preview_at(5, 3), None);
            session.commit_floating();
            assert_eq!(
                session.doc().flatten(0).unwrap(),
                expected,
                "offset {dx},{dy}; pasted={pasted}"
            );
        }
    }
}

#[test]
fn moving_a_dense_megapixel_selection_queries_only_the_requested_cells() {
    let mut doc = Document::new(1024, 1024, session().doc().font.clone()).unwrap();
    let cell = session().doc().cel(0, 0).unwrap().get(0, 0).unwrap();
    for y in 0..1024 {
        for x in 0..1024 {
            doc.cel_mut(0, 0).unwrap().set(x, y, cell);
        }
    }
    let mut session = Session::new(doc);
    session.set_tool(Tool::Select);
    session.select_all();
    session.pointer_down(0, 0);
    let state = session.state_id();
    let start = std::time::Instant::now();
    for step in 1..=128 {
        let offset = 1 + step % 2;
        session.pointer_drag(offset, offset);
        assert_eq!(
            std::hint::black_box(session.selection_preview_at(0, 0)),
            Some(Cell::EMPTY)
        );
        assert_eq!(session.selection_preview_at(500, 500), None);
    }
    eprintln!(
        "128 dense 1024² pointer moves and cell previews: {:?}",
        start.elapsed()
    );
    assert_eq!(session.state_id(), state);
    assert_eq!(session.doc().cel(0, 0).unwrap().get(0, 0), Some(cell));
}

#[test]
fn the_paste_preview_ignores_hidden_layers() {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(7), Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    doc.add_layer("top");
    let ink = Cell {
        ink: Some(Ink {
            glyph: GlyphId(7),
            fg: ColorId(9),
        }),
        bg: None,
    };
    doc.cel_mut(1, 0).unwrap().set(0, 0, ink);
    let hidden = Cell {
        ink: None,
        bg: Some(ColorId(3)),
    };
    doc.cel_mut(0, 0).unwrap().set(1, 0, hidden);
    doc.layer_mut(0).unwrap().visible = false;
    let mut s = Session::new(doc);
    s.set_layer(1);
    s.tool = Tool::Select;
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.copy();
    s.paste(1, 0);
    assert_eq!(s.selection_preview_at(1, 0), Some(ink));
}

#[test]
fn dragging_a_selection_on_a_locked_layer_neither_lifts_nor_moves_its_cells() {
    let mut session = session();
    let mut layer = session.doc().layers()[0].clone();
    layer.locked = true;
    session.update_layer(layer);
    session.pointer_down(0, 0);
    session.pointer_up(1, 0);
    let selected = session.selection().cloned();
    let before = session.doc().clone();
    let state = session.state_id();
    session.pointer_down(0, 0);
    session.pointer_drag(3, 2);
    assert!(!session.has_floating_selection());
    assert_eq!(session.selection_preview_at(3, 2), None);
    assert_eq!(session.selection_preview_at(0, 0), None);
    session.pointer_up(3, 2);
    assert_eq!(session.doc(), &before);
    assert_eq!(session.state_id(), state);
    assert_eq!(session.selection().cloned(), selected);
}
