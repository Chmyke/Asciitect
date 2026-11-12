use asciitect_core::{CellRect, Dirty};

fn cell(x: u32, y: u32) -> Dirty {
    Dirty::Cells(CellRect { x, y, w: 1, h: 1 })
}

#[test]
fn merging_sparse_regions_covers_every_edit_without_overlapping_patches() {
    let (cols, rows) = (241_u32, 139_u32);
    let mut first = Dirty::None;
    let mut second = Dirty::None;
    let mut changed = Vec::new();
    for i in 0..37 {
        let point = ((i * 71 + 7) % cols, (i * 31 + 11) % rows);
        changed.push(point);
        if i % 2 == 0 {
            first = first.union(cell(point.0, point.1));
        } else {
            second = second.union(cell(point.0, point.1));
        }
    }
    let dirty = first.union(second);
    assert_eq!(dirty.union(Dirty::None), dirty);
    assert_eq!(Dirty::None.union(dirty), dirty);
    assert_eq!(dirty.union(Dirty::All), Dirty::All);
    assert_eq!(Dirty::All.union(dirty), Dirty::All);
    let mut painted = vec![false; (cols * rows) as usize];
    for region in dirty.regions(cols, rows) {
        assert!(region.w > 0 && region.h > 0);
        assert!(region.x + region.w <= cols && region.y + region.h <= rows);
        for y in region.y..region.y + region.h {
            for x in region.x..region.x + region.w {
                let previous = std::mem::replace(&mut painted[(y * cols + x) as usize], true);
                assert!(!previous, "patches overlap at ({x}, {y})");
            }
        }
    }
    for (x, y) in changed {
        assert!(
            painted[(y * cols + x) as usize],
            "changed cell ({x}, {y}) was missed"
        );
    }
}

#[test]
fn a_dense_edit_coalesces_to_one_clipped_region() {
    let (cols, rows) = (73, 59);
    let mut dirty = Dirty::None;
    for y in 0..rows {
        for x in 0..cols {
            dirty = dirty.union(cell(x, y));
        }
    }
    assert_eq!(
        dirty.regions(cols, rows).collect::<Vec<_>>(),
        vec![CellRect {
            x: 0,
            y: 0,
            w: cols,
            h: rows
        }]
    );
}

#[test]
fn small_edits_keep_their_exact_rectangle() {
    let dirty = cell(3, 4).union(cell(5, 6));
    assert_eq!(
        dirty,
        Dirty::Cells(CellRect {
            x: 3,
            y: 4,
            w: 3,
            h: 3
        })
    );
    assert_eq!(
        dirty.regions(4, 5).collect::<Vec<_>>(),
        vec![CellRect {
            x: 3,
            y: 4,
            w: 1,
            h: 1
        }]
    );
    assert!(Dirty::None.regions(4, 5).next().is_none());
}

#[test]
fn a_rectangle_joins_tiles_the_same_way_from_either_side() {
    let tiles = cell(0, 0).union(cell(100, 100));
    let lone = cell(40, 70);
    assert_eq!(lone.union(tiles), tiles.union(lone));
    let tile = |x, y| CellRect { x, y, w: 32, h: 32 };
    assert_eq!(
        lone.union(tiles).regions(128, 128).collect::<Vec<_>>(),
        vec![tile(0, 0), tile(32, 64), tile(96, 96)]
    );
}

#[test]
fn rectangles_that_cover_no_canvas_cell_add_no_tile() {
    let empty = Dirty::Cells(CellRect {
        x: 500,
        y: 500,
        w: 0,
        h: 0,
    });
    let beyond = Dirty::Cells(CellRect {
        x: asciitect_core::MAX_CANVAS,
        y: 0,
        w: 5,
        h: 1,
    });
    let only_origin = vec![CellRect {
        x: 0,
        y: 0,
        w: 32,
        h: 32,
    }];
    for nothing in [empty, beyond] {
        // Far enough from the origin that the union switches to tiles.
        let dirty = cell(0, 0).union(nothing);
        assert!(matches!(dirty, Dirty::Tiles(_)), "{nothing:?}");
        assert_eq!(dirty.regions(1024, 1024).collect::<Vec<_>>(), only_origin);
    }
}

#[test]
fn each_view_reads_what_changed_since_it_last_looked() {
    use asciitect_core::{Document, Font, GlyphId, Session, ViewId};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(8, 4, font).unwrap());
    let onion = ViewId(1);
    assert_eq!(
        s.take_changes(onion),
        Dirty::All,
        "a view starts by seeing everything"
    );
    assert_eq!(s.take_dirty(), Dirty::All);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    assert_eq!(s.take_dirty(), cell(1, 1));
    assert_eq!(s.take_dirty(), Dirty::None, "the canvas has seen it");
    s.pointer_down(5, 2);
    s.pointer_up(5, 2);
    // The onion skin did not look in between: it gets both edits, whatever the canvas read.
    assert_eq!(s.take_changes(onion), cell(1, 1).union(cell(5, 2)));
    assert_eq!(s.take_changes(onion), Dirty::None);
    assert_eq!(s.take_dirty(), cell(5, 2));
    assert_eq!(
        s.take_changes(ViewId(7)),
        Dirty::All,
        "a later view starts from everything"
    );
}

/// A 4 by 3 glyph shown at three cells of an 8 by 4 drawing with two layers and two frames,
/// one of them on a hidden layer and one on the second frame. The cell of the second frame lies
/// outside the rectangle of the two others, so a footprint that left it out would be a smaller
/// rectangle.
fn glyph_shown_in_three_places() -> (asciitect_core::Session, asciitect_core::GlyphId, Dirty) {
    use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink, Session};
    let glyph = GlyphId(7);
    let mut font = Font::new(4, 3).unwrap();
    font.insert(glyph, Some('A'), vec![false; 12]).unwrap();
    let mut doc = Document::new(8, 4, font).unwrap();
    let hidden = doc.add_layer("Hidden");
    doc.layer_mut(hidden).unwrap().visible = false;
    let second = doc.add_frame(100);
    let shows = Cell {
        ink: Some(Ink {
            glyph,
            fg: ColorId(0),
        }),
        bg: None,
    };
    for (layer, frame, x, y) in [(0, 0, 1, 0), (hidden, 0, 5, 3), (0, second, 7, 0)] {
        doc.cel_mut(layer, frame).unwrap().set(x, y, shows);
    }
    let everywhere = cell(1, 0).union(cell(5, 3)).union(cell(7, 0));
    (Session::new(doc), glyph, everywhere)
}

#[test]
fn a_glyph_stroke_and_its_undo_redraw_every_cell_that_shows_the_glyph() {
    let (mut s, glyph, everywhere) = glyph_shown_in_three_places();
    s.take_dirty();
    assert!(s.begin_glyph_stroke(glyph, 0, 0, true));
    assert_eq!(s.take_dirty(), everywhere);
    s.drag_glyph_stroke(3, 0);
    assert!(s.doc().font.pixel(glyph, 3, 0));
    assert_eq!(s.take_dirty(), everywhere, "the second segment");
    s.finish_glyph_stroke();
    s.undo();
    assert!(!s.doc().font.pixel(glyph, 0, 0));
    assert_eq!(s.take_dirty(), everywhere, "the undo of both segments");
    s.redo();
    assert!(s.doc().font.pixel(glyph, 3, 0));
    assert_eq!(s.take_dirty(), everywhere, "the redo of both segments");
    s.undo();
    assert_eq!(s.take_dirty(), everywhere, "an undo after a redo");
}

/// Does `edit`, then undoes and redoes it: the revision moves, the canvas redraws `redraws`.
fn expect_redraw(
    s: &mut asciitect_core::Session,
    edit: impl FnOnce(&mut asciitect_core::Session),
    redraws: Dirty,
    what: &str,
) {
    s.take_dirty();
    let revision = s.revision();
    edit(s);
    assert!(s.revision() > revision, "{what}: the revision must move");
    assert_eq!(s.take_dirty(), redraws, "{what}");
    s.undo();
    assert_eq!(s.take_dirty(), redraws, "{what}: undone");
    s.redo();
    assert_eq!(s.take_dirty(), redraws, "{what}: redone");
}

#[test]
fn durations_and_layer_names_do_not_redraw_the_canvas() {
    use asciitect_core::{Document, Font, GlyphId, Session};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(8, 4, font).unwrap());
    s.insert_layer().unwrap();
    let mut layer = s.doc().layers()[s.layer()].clone();

    expect_redraw(
        &mut s,
        |s| s.set_frame_duration(250),
        Dirty::None,
        "a duration",
    );
    layer.name = "Sky".into();
    expect_redraw(
        &mut s,
        |s| s.update_layer(layer.clone()),
        Dirty::None,
        "a name",
    );
    layer.locked = true;
    expect_redraw(
        &mut s,
        |s| s.update_layer(layer.clone()),
        Dirty::None,
        "a lock",
    );
    layer.visible = false;
    expect_redraw(
        &mut s,
        |s| s.update_layer(layer.clone()),
        Dirty::All,
        "hiding a layer",
    );
    layer.visible = true;
    layer.name = "Shown again".into();
    expect_redraw(
        &mut s,
        |s| s.update_layer(layer.clone()),
        Dirty::All,
        "showing a layer while renaming it",
    );
}

#[test]
fn glyph_edits_replayed_around_other_edits_redraw_the_cells_of_their_own_time() {
    use asciitect_core::{Document, Font, GlyphId, Session, Tool};
    let glyph = GlyphId(7);
    let mut font = Font::new(4, 3).unwrap();
    font.insert(glyph, Some('A'), vec![false; 12]).unwrap();
    let mut s = Session::new(Document::new(8, 4, font).unwrap());
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(glyph);
    // The glyph is shown at (1, 0); the first stroke edits it there.
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    s.begin_glyph_stroke(glyph, 0, 0, true);
    s.finish_glyph_stroke();
    // A second cell shows it; the second stroke edits it in both.
    s.pointer_down(5, 3);
    s.pointer_up(5, 3);
    s.begin_glyph_stroke(glyph, 1, 1, true);
    s.finish_glyph_stroke();
    let (a, b) = (cell(1, 0), cell(5, 3));
    s.take_dirty();

    s.undo();
    assert_eq!(s.take_dirty(), a.union(b), "the second stroke, undone");
    s.undo();
    assert_eq!(s.take_dirty(), b, "the second cell, undone");
    s.undo();
    assert_eq!(s.take_dirty(), a, "the first stroke, undone: one cell then");
    s.redo();
    assert_eq!(s.take_dirty(), a, "the first stroke, redone");
    s.redo();
    assert_eq!(s.take_dirty(), b, "the second cell, redone");
    s.redo();
    assert_eq!(s.take_dirty(), a.union(b), "the second stroke, redone");
}

#[test]
fn glyph_edits_around_a_resize_redraw_the_cells_of_their_own_time() {
    use asciitect_core::{Anchor, Document, Font, GlyphId, Session, Tool};
    let glyph = GlyphId(7);
    let mut font = Font::new(4, 3).unwrap();
    font.insert(glyph, Some('A'), vec![false; 12]).unwrap();
    let mut s = Session::new(Document::new(8, 4, font).unwrap());
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(glyph);
    // The glyph is shown at (1, 0); the first stroke edits it there.
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    s.begin_glyph_stroke(glyph, 0, 0, true);
    s.finish_glyph_stroke();
    // Growing the canvas around its middle moves the drawing by (2, 2): the glyph is shown at
    // (3, 2) when the second stroke edits it.
    assert_eq!(s.resize_canvas(12, 8, Anchor::CENTER), Ok(false));
    s.begin_glyph_stroke(glyph, 1, 1, true);
    s.finish_glyph_stroke();
    let (before, after) = (cell(1, 0), cell(3, 2));
    s.take_dirty();

    s.undo();
    assert_eq!(
        s.take_dirty(),
        after,
        "the second stroke, on the grown canvas"
    );
    s.undo();
    assert_eq!(s.take_dirty(), Dirty::All, "the resize, undone");
    s.undo();
    assert_eq!(
        s.take_dirty(),
        before,
        "the first stroke, on the old canvas"
    );
    s.redo();
    assert_eq!(s.take_dirty(), before, "the first stroke, redone");
    s.redo();
    assert_eq!(s.take_dirty(), Dirty::All, "the resize, redone");
    s.redo();
    assert_eq!(s.take_dirty(), after, "the second stroke, redone");
}

/// A session on an 8 by 4 drawing whose only layer goes through `effects`, the pencil drawing
/// `#`, everything already seen by the canvas.
fn under(effects: Vec<asciitect_core::LiveEffect>) -> asciitect_core::Session {
    use asciitect_core::{Document, Font, GlyphId, Session, Tool};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(8, 4, font).unwrap();
    doc.layer_mut(0).unwrap().motion.effects = effects;
    let mut s = Session::new(doc);
    s.set_tool(Tool::Pencil);
    s.brush.glyph = Some(GlyphId(1));
    s.take_dirty();
    s.take_changes(OTHER);
    s
}

/// A view other than the canvas (the onion skin, the thumbnails): it shows every layer moving.
const OTHER: asciitect_core::ViewId = asciitect_core::ViewId(1);

fn effect(effect: asciitect_core::effects::Effect) -> asciitect_core::LiveEffect {
    asciitect_core::LiveEffect::new(effect)
}

#[test]
fn an_edit_under_a_motion_effect_dirties_the_whole_canvas() {
    use asciitect_core::effects::Effect;
    for moving in [
        Effect::Wave,
        Effect::Jitter,
        Effect::Scatter,
        Effect::Trails,
    ] {
        let mut s = under(vec![effect(Effect::Hue), effect(moving)]);
        assert!(s.doc().moves(0), "{moving:?}");
        s.pointer_down(1, 1);
        s.pointer_up(1, 1);
        // Under the gesture the canvas shows the layer still: the cell where it is drawn (the
        // canvas redraws everything when the layer moves again, at the release).
        assert_eq!(
            s.take_dirty(),
            Dirty::Cells(asciitect_core::CellRect {
                x: 1,
                y: 1,
                w: 1,
                h: 1
            }),
            "{moving:?}: the canvas, held still"
        );
        assert_eq!(
            s.take_changes(OTHER),
            Dirty::All,
            "{moving:?}: the cell shows elsewhere"
        );
        s.undo();
        assert_eq!(s.take_dirty(), Dirty::All, "{moving:?}: undone");
        s.redo();
        assert_eq!(s.take_dirty(), Dirty::All, "{moving:?}: redone");
    }
}

#[test]
fn an_edit_without_a_motion_effect_dirties_only_its_cells() {
    use asciitect_core::effects::Effect;
    let mut off = effect(Effect::Wave);
    off.on = false;
    for (effects, what) in [
        (Vec::new(), "no effect"),
        (vec![effect(Effect::Hue)], "a colour effect"),
        (vec![off], "a motion effect switched off"),
    ] {
        let mut s = under(effects);
        assert!(!s.doc().moves(0), "{what}");
        s.pointer_down(1, 1);
        s.pointer_up(1, 1);
        assert_eq!(s.take_dirty(), cell(1, 1), "{what}");
        s.undo();
        assert_eq!(s.take_dirty(), cell(1, 1), "{what}: undone");
    }
}

#[test]
fn a_glyph_edit_under_a_motion_effect_redraws_everything() {
    use asciitect_core::GlyphId;
    use asciitect_core::effects::Effect;
    let mut s = under(vec![effect(Effect::Scatter)]);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    s.take_dirty();
    assert!(s.begin_glyph_stroke(GlyphId(1), 0, 0, false));
    s.finish_glyph_stroke();
    assert_eq!(
        s.take_dirty(),
        Dirty::All,
        "the glyph shows where the cells moved"
    );
}
