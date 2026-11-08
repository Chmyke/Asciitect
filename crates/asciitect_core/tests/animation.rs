use asciitect_core::{
    Cell, ColorId, Document, Font, Frame, FrameCel, GlyphId, Grid, Ink, Layer, Op, OpError, Run,
    Session, Tag, TimelineEdit, apply,
};

fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    Session::new(Document::new(3, 2, font).unwrap())
}

#[test]
fn undo_structure_cancels_the_gesture_before_retargeting_the_active_cel() {
    for layer in [true, false] {
        let mut s = session();
        if layer {
            s.insert_layer().unwrap();
        } else {
            s.insert_frame(false).unwrap();
        }
        s.set_tool(asciitect_core::Tool::Rect);
        s.pointer_down(0, 0);
        s.undo();
        s.pointer_up(2, 1);
        assert!(
            s.doc()
                .cel(0, 0)
                .unwrap()
                .cells()
                .iter()
                .all(|c| c.is_empty())
        );
        s.redo();
        assert_eq!(
            if layer {
                s.doc().layers().len()
            } else {
                s.doc().frames().len()
            },
            2
        );
    }
}

#[test]
fn duration_drag_is_one_undo_step_and_frame_changes_close_it() {
    let mut s = session();
    s.begin_duration_edit();
    s.set_frame_duration(200);
    s.set_frame_duration(350);
    s.finish_duration_edit();
    s.undo();
    assert_eq!(s.doc().frames()[0].duration_ms, 100);
    s.redo();
    assert_eq!(s.doc().frames()[0].duration_ms, 350);
    s.begin_duration_edit();
    s.set_frame_duration(400);
    s.insert_frame(false).unwrap();
    s.undo();
    assert_eq!(s.doc().frames().len(), 1);
    assert_eq!(s.doc().frames()[0].duration_ms, 400);
    s.undo();
    assert_eq!(s.doc().frames()[0].duration_ms, 350);
}

#[test]
fn frames_duplicate_all_layers_and_round_trip_history() {
    let mut s = session();
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    s.insert_layer().unwrap();
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    let before = s.doc().clone();
    s.insert_frame(true).unwrap();
    assert_eq!(s.frame(), 1);
    for l in 0..2 {
        assert_eq!(s.doc().cel(l, 0), s.doc().cel(l, 1));
    }
    s.undo();
    assert_eq!(s.doc(), &before);
    assert_eq!(s.frame(), 0);
    s.redo();
    assert_eq!(s.doc().frames().len(), 2);
    s.set_frame(1);
    s.set_frame_duration(275);
    assert_eq!(s.doc().frames()[1].duration_ms, 275);
    let before_delete = s.doc().clone();
    s.delete_frame();
    assert_eq!(s.frame(), 0);
    s.undo();
    assert_eq!(s.doc(), &before_delete);
    assert!(s.doc().validate().is_ok());
}

#[test]
fn layers_and_frames_reorder_without_losing_cells() {
    let mut s = session();
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    let marked = s.doc().cel(0, 0).unwrap().clone();
    s.insert_layer().unwrap();
    s.move_layer(0);
    assert_eq!(s.doc().cel(1, 0), Some(&marked));
    s.insert_frame(false).unwrap();
    s.move_frame(0);
    assert_eq!(s.doc().cel(1, 1), Some(&marked));
    s.delete_layer();
    s.undo();
    s.redo();
    assert!(s.layer() < s.doc().layers().len());
    s.delete_layer();
    assert_eq!(s.doc().layers().len(), 1);
    s.delete_frame();
    s.delete_frame();
    assert_eq!(s.doc().frames().len(), 1);
    assert!(s.doc().validate().is_ok());
}

#[test]
fn switching_frames_ends_the_old_stroke_and_locked_layers_ignore_paint() {
    let mut s = session();
    s.insert_frame(false).unwrap();
    s.set_frame(0);
    s.pointer_down(0, 0);
    s.set_frame(1);
    s.pointer_drag(2, 1);
    s.pointer_up(2, 1);
    assert!(
        s.doc()
            .cel(0, 1)
            .unwrap()
            .cells()
            .iter()
            .all(|c| c.is_empty())
    );
    s.update_layer(Layer {
        name: "Locked".into(),
        visible: false,
        locked: true,
        group: None,
        depth: 0,
        motion: Box::default(),
    });
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    assert!(
        s.doc()
            .cel(0, 1)
            .unwrap()
            .cells()
            .iter()
            .all(|c| c.is_empty())
    );
    s.undo();
    assert!(!s.doc().layers()[0].locked);
}

#[test]
fn existing_tags_stay_valid_and_undo_restores_them_exactly() {
    let mut d = session().into_document();
    d.add_frame(100);
    d.add_frame(100);
    d.tags.push(Tag {
        name: "walk".into(),
        from: 1,
        to: 2,
    });
    let mut s = Session::new(d);
    let before = s.doc().clone();
    s.insert_frame(false).unwrap();
    assert!(s.doc().validate().is_ok());
    s.undo();
    assert_eq!(s.doc(), &before);
    s.set_frame(1);
    s.delete_frame();
    assert!(s.doc().validate().is_ok());
    s.undo();
    assert_eq!(s.doc(), &before);
    s.move_frame(0);
    assert!(s.doc().validate().is_ok());
    s.undo();
    assert_eq!(s.doc(), &before);
}

/// Three frames, a tag on `from..=to`.
fn tagged(from: usize, to: usize) -> Session {
    let mut d = session().into_document();
    d.add_frame(100);
    d.add_frame(100);
    d.tags.push(Tag {
        name: "walk".into(),
        from,
        to,
    });
    Session::new(d)
}

fn span(s: &Session) -> (usize, usize) {
    (s.doc().tags[0].from, s.doc().tags[0].to)
}

#[test]
fn inserting_a_frame_before_a_tag_shifts_it() {
    let mut s = tagged(1, 2);
    s.insert_frame(false).unwrap();
    assert_eq!(s.frame(), 1, "the new frame follows the first one");
    assert_eq!(span(&s), (2, 3));
}

#[test]
fn moving_a_frame_takes_its_tag_along() {
    let mut s = tagged(2, 2);
    // The first frame goes last: the tagged one becomes the second.
    s.move_frame(2);
    assert_eq!(span(&s), (1, 1));
}

fn two_by_two() -> Document {
    let mut doc = session().into_document();
    doc.add_layer("Top");
    doc.add_frame(100);
    doc
}

fn insert_frame(index: usize, cels: Vec<Grid>, tags: Vec<Tag>) -> TimelineEdit {
    TimelineEdit::Frame {
        index,
        value: Some(Frame { duration_ms: 40 }),
        cels: cels.into_iter().map(FrameCel::Own).collect(),
        tags: tags.into(),
        motions: None,
    }
}

fn remove_frame(index: usize, cels: Vec<Grid>) -> TimelineEdit {
    TimelineEdit::Frame {
        index,
        value: None,
        cels: cels.into_iter().map(FrameCel::Own).collect(),
        tags: Box::default(),
        motions: None,
    }
}

/// One block of one frame per grid.
fn runs(grids: Vec<Grid>) -> Vec<Run> {
    grids.into_iter().map(|grid| Run { len: 1, grid }).collect()
}

fn layer() -> Option<Layer> {
    Some(Layer {
        name: "New".into(),
        visible: true,
        locked: false,
        group: None,
        depth: 0,
        motion: Box::default(),
    })
}

#[test]
fn timeline_edits_that_do_not_fit_are_refused_without_a_change() {
    let grids = |count| vec![Grid::new(3, 2); count];
    let tag = |from, to| Tag {
        name: "walk".into(),
        from,
        to,
    };
    let cases = [
        (insert_frame(3, grids(2), vec![]), OpError::NoSuchCel),
        (insert_frame(2, grids(1), vec![]), OpError::BadCanvas),
        (
            insert_frame(2, vec![Grid::new(2, 2); 2], vec![]),
            OpError::BadCanvas,
        ),
        // After the insertion there are three frames: 0 to 2.
        (
            insert_frame(2, grids(2), vec![tag(1, 3)]),
            OpError::OutOfBounds,
        ),
        (
            insert_frame(2, grids(2), vec![tag(2, 1)]),
            OpError::OutOfBounds,
        ),
        (remove_frame(2, vec![]), OpError::NoSuchCel),
        (remove_frame(0, grids(2)), OpError::NoSuchCel),
        (
            TimelineEdit::Layer {
                index: 3,
                value: layer(),
                runs: runs(grids(2)),
            },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::Layer {
                index: 2,
                value: layer(),
                runs: runs(grids(3)),
            },
            OpError::BadCanvas,
        ),
        (
            TimelineEdit::Layer {
                index: 2,
                value: None,
                runs: vec![],
            },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::Layer {
                index: 0,
                value: None,
                runs: runs(grids(2)),
            },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::MoveFrame {
                from: 2,
                to: 0,
                tags: Box::default(),
                motions: None,
                rows: None,
            },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::MoveFrame {
                from: 0,
                to: 2,
                tags: Box::default(),
                motions: None,
                rows: None,
            },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::MoveFrame {
                from: 0,
                to: 1,
                tags: vec![tag(0, 2)].into(),
                motions: None,
                rows: None,
            },
            OpError::OutOfBounds,
        ),
        (
            TimelineEdit::MoveLayer { from: 2, to: 0 },
            OpError::NoSuchCel,
        ),
        (
            TimelineEdit::MoveLayer { from: 0, to: 2 },
            OpError::NoSuchCel,
        ),
    ];
    let mut doc = two_by_two();
    let original = doc.clone();
    for (index, (edit, expected)) in cases.into_iter().enumerate() {
        assert_eq!(
            apply(&mut doc, &Op::Timeline(edit)).unwrap_err(),
            expected,
            "case {index}"
        );
        assert_eq!(doc, original, "case {index}");
    }
}

#[test]
fn the_only_frame_and_the_only_layer_cannot_be_removed() {
    let mut doc = session().into_document();
    let original = doc.clone();
    let only_layer = TimelineEdit::Layer {
        index: 0,
        value: None,
        runs: vec![],
    };
    assert_eq!(
        apply(&mut doc, &Op::Timeline(only_layer)).unwrap_err(),
        OpError::NoSuchCel
    );
    assert_eq!(
        apply(&mut doc, &Op::Timeline(remove_frame(0, vec![]))).unwrap_err(),
        OpError::NoSuchCel
    );
    assert_eq!(doc, original);
}

/// `frames` frames of a 3 × 2 drawing; frame `f` holds the glyph in cell `f` alone, read
/// row by row, so `order` tells the frames apart after they move.
fn marked(frames: usize) -> Session {
    let mut d = session().into_document();
    for _ in 1..frames {
        d.add_frame(100);
    }
    let cell = Cell {
        ink: Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(1),
        }),
        bg: None,
    };
    for f in 0..frames {
        d.cel_mut(0, f)
            .unwrap()
            .set(f as i32 % 3, f as i32 / 3, cell);
    }
    Session::new(d)
}

/// For each frame, the cell that holds its glyph.
fn order(s: &Session) -> Vec<usize> {
    (0..s.doc().frames().len())
        .map(|f| {
            s.doc()
                .cel(0, f)
                .unwrap()
                .cells()
                .iter()
                .position(|c| !c.is_empty())
                .unwrap()
        })
        .collect()
}

#[test]
fn a_group_of_frames_takes_one_duration_in_one_undo_step() {
    let mut s = marked(4);
    s.set_frames_duration(1..=2, 250);
    let ms: Vec<u32> = s.doc().frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(ms, [100, 250, 250, 100]);
    s.undo();
    assert!(s.doc().frames().iter().all(|f| f.duration_ms == 100));
    s.begin_duration_edit();
    s.set_frames_duration(0..=3, 120);
    s.set_frames_duration(0..=3, 130);
    s.finish_duration_edit();
    s.undo();
    assert!(
        s.doc().frames().iter().all(|f| f.duration_ms == 100),
        "one step for the run"
    );
}

#[test]
fn duplicating_a_group_inserts_the_copies_after_it() {
    let mut s = marked(4);
    let before = s.doc().clone();
    s.duplicate_frames(1..=2).unwrap();
    assert_eq!(order(&s), [0, 1, 2, 1, 2, 3]);
    assert_eq!(s.frame(), 3);
    s.undo();
    assert_eq!(s.doc(), &before);
}

#[test]
fn deleting_a_group_keeps_at_least_one_frame() {
    let mut s = marked(4);
    let before = s.doc().clone();
    s.delete_frames(0..=3);
    assert_eq!(s.doc(), &before, "every frame: refused");
    s.set_frame(2);
    s.delete_frames(1..=2);
    assert_eq!(order(&s), [0, 3]);
    assert_eq!(s.frame(), 1);
    s.undo();
    assert_eq!(s.doc(), &before);
}

#[test]
fn moving_a_group_keeps_its_order_and_the_current_frame_in_it() {
    let mut s = marked(5);
    let before = s.doc().clone();
    s.set_frame(2);
    s.move_frames(1..=2, 3);
    assert_eq!(order(&s), [0, 3, 4, 1, 2]);
    assert_eq!(s.frame(), 4);
    s.undo();
    assert_eq!(s.doc(), &before);
    s.move_frames(3..=4, 0);
    assert_eq!(order(&s), [3, 4, 0, 1, 2]);
    s.undo();
    s.move_frames(1..=2, 4);
    assert_eq!(s.doc(), &before, "a block that would not fit: refused");
}

#[test]
fn group_edits_keep_tags_valid_and_undo_restores_them() {
    for edit in 0..3 {
        let mut s = tagged(1, 2);
        let before = s.doc().clone();
        match edit {
            0 => s.duplicate_frames(0..=1).unwrap(),
            1 => s.delete_frames(0..=1),
            _ => s.move_frames(1..=2, 0),
        }
        assert_ne!(s.doc(), &before, "edit {edit} changed the drawing");
        assert!(s.doc().validate().is_ok(), "edit {edit}");
        s.undo();
        assert_eq!(s.doc(), &before, "edit {edit}");
    }
}

#[test]
fn a_layer_changes_its_flags_without_becoming_current() {
    let mut s = session();
    s.insert_layer().unwrap();
    let mut bottom = s.doc().layers()[0].clone();
    bottom.visible = false;
    s.update_layer_at(0, bottom);
    assert_eq!(s.layer(), 1);
    assert!(!s.doc().layers()[0].visible);
    s.undo();
    assert!(s.doc().layers()[0].visible);
}

#[test]
fn the_frames_revision_moves_with_the_frames_and_at_each_undo_only() {
    let mut s = marked(3);
    let start = s.frames_revision();
    let mut bottom = s.doc().layers()[0].clone();
    bottom.visible = false;
    s.update_layer_at(0, bottom);
    s.insert_layer().unwrap();
    assert_eq!(s.frames_revision(), start, "layers leave the frames alone");
    s.move_frames(0..=0, 2);
    let moved = s.frames_revision();
    assert!(moved > start);
    s.set_frames_duration(0..=1, 250);
    let timed = s.frames_revision();
    assert!(timed > moved);
    s.undo();
    let undone = s.frames_revision();
    assert!(undone > timed, "an undo may change the frames");
    s.redo();
    assert!(s.frames_revision() > undone);
}

#[test]
fn a_stale_copy_of_a_layer_with_the_same_flags_records_nothing() {
    use asciitect_core::{Property, Tool, Value};
    let mut s = session();
    s.brush.glyph = Some(GlyphId(1));
    s.pointer_down(0, 0);
    s.pointer_up(0, 0);
    assert!(s.doc().cel(0, 0).unwrap().get(0, 0).unwrap().ink.is_some());
    let stale = s.doc().layers()[0].clone();
    s.set_animated(Property::Position, true).unwrap();
    s.set_value(Property::Position, Value::Point((1, 0)))
        .unwrap();
    let moved = s.doc().layers()[0].clone();
    // A floating paste, which any recorded edit would put down.
    // The layer shows its cell (0, 0) one cell right.
    s.tool = Tool::Select;
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    s.copy();
    s.paste(2, 1);
    assert!(s.has_floating_selection());
    let state = s.state_id();
    s.update_layer_at(0, stale);
    assert!(s.has_floating_selection(), "the paste still floats");
    assert_eq!(s.state_id(), state, "nothing recorded");
    assert_eq!(s.doc().layers()[0], moved, "the motion stays");
}

/// A session of `frames` frames whose only layer holds Hue with a key of its turn at frame 2.
fn session_with_an_effect_key(frames: usize) -> Session {
    use asciitect_core::LiveEffect;
    use asciitect_core::effects::{Effect, ParamValue};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(3, 2, font).unwrap();
    for _ in 1..frames {
        doc.add_frame(100);
    }
    let mut hue = LiveEffect::new(Effect::Hue);
    assert!(hue.set(0, Some(2), ParamValue::Number(40)));
    doc.layer_mut(0).unwrap().motion.effects.push(hue);
    Session::new(doc)
}

fn effect_key_frames(s: &Session) -> Vec<usize> {
    s.doc().layers()[0].motion.effects[0].params[0]
        .keys
        .iter()
        .map(|key| key.frame)
        .collect()
}

#[test]
fn inserting_removing_moving_and_reversing_frames_shift_effect_keys() {
    let mut s = session_with_an_effect_key(4);
    let before = s.doc().clone();
    // Inserted after frame 0: the key moves on.
    s.set_frame(0);
    s.insert_frame(false).unwrap();
    assert_eq!(effect_key_frames(&s), [3]);
    s.doc().validate().unwrap();
    // Frame 1 (the new one) removed: back at 2.
    s.set_frame(1);
    s.delete_frame();
    assert_eq!(effect_key_frames(&s), [2]);
    s.doc().validate().unwrap();
    // Frame 2 moved to the end: the key goes with it.
    s.set_frame(2);
    s.move_frame(3);
    assert_eq!(effect_key_frames(&s), [3]);
    s.doc().validate().unwrap();
    // The frames reversed, one move at a time: the key ends on frame 0.
    for to in 0..3 {
        s.set_frame(3);
        s.move_frame(to);
    }
    assert_eq!(effect_key_frames(&s), [0]);
    s.doc().validate().unwrap();
    // Every edit undone: the key is back.
    while s.can_undo() {
        s.undo();
    }
    assert_eq!(*s.doc(), before);
    assert_eq!(effect_key_frames(&s), [2]);
}

#[test]
fn shifted_motions_carry_a_stack_without_pose_keys() {
    let mut s = session_with_an_effect_key(4);
    assert!(!s.doc().layers()[0].motion.pose_animated());
    s.set_frame(0);
    s.delete_frame();
    assert_eq!(effect_key_frames(&s), [1]);
    // The key's own frame removed: the setting keeps its value.
    s.set_frame(1);
    s.delete_frame();
    let track = &s.doc().layers()[0].motion.effects[0].params[0];
    assert!(track.keys.is_empty());
    assert_eq!(track.value, asciitect_core::effects::ParamValue::Number(40));
}

#[test]
fn frames_apart_are_copied_each_after_its_run() {
    let mut s = marked(6);
    let before = s.doc().clone();
    s.duplicate_frames([1, 2, 4]).unwrap();
    assert_eq!(order(&s), [0, 1, 2, 1, 2, 3, 4, 4, 5]);
    assert_eq!(s.frame(), 3, "the first copy");
    s.undo();
    assert_eq!(s.doc(), &before, "one undo step");
}

#[test]
fn frames_apart_are_deleted_and_their_durations_set_together() {
    let mut s = marked(6);
    let before = s.doc().clone();
    s.set_frames_duration([1, 4], 250);
    let ms: Vec<u32> = s.doc().frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(ms, [100, 250, 100, 100, 250, 100]);
    s.undo();
    assert_eq!(s.doc(), &before);
    s.delete_frames([1, 3, 5]);
    assert_eq!(order(&s), [0, 2, 4]);
    assert_eq!(s.frame(), 1, "the frame that followed the first deleted");
    s.undo();
    assert_eq!(s.doc(), &before, "one undo step");
}

#[test]
fn moving_frames_apart_brings_them_side_by_side_where_they_land() {
    let mut s = marked(6);
    let before = s.doc().clone();
    s.set_frame(4);
    s.move_frames([1, 4, 5], 2);
    assert_eq!(order(&s), [0, 2, 1, 4, 5, 3]);
    assert_eq!(s.frame(), 3, "the current frame went with them");
    s.undo();
    assert_eq!(s.doc(), &before, "one undo step");
    s.move_frames([0, 5], 0);
    assert_eq!(order(&s), [0, 5, 1, 2, 3, 4]);
    s.undo();
    s.move_frames([2, 5], 4);
    assert_eq!(order(&s), [0, 1, 3, 4, 2, 5]);
    s.undo();
    s.move_frames([1, 2], 1);
    assert_eq!(s.doc(), &before, "already in place: nothing");
    s.move_frames([1, 4], 5);
    assert_eq!(s.doc(), &before, "would not fit: nothing");
}

#[test]
fn shifting_frames_apart_keeps_the_gaps_between_them() {
    let mut s = marked(6);
    let before = s.doc().clone();
    s.set_frame(1);
    s.shift_frames([1, 2, 4], true);
    assert_eq!(order(&s), [0, 3, 1, 2, 5, 4]);
    assert_eq!(s.frame(), 2);
    s.undo();
    assert_eq!(s.doc(), &before, "one undo step");
    s.shift_frames([1, 2, 4], false);
    assert_eq!(order(&s), [1, 2, 0, 4, 3, 5]);
    s.undo();
    s.shift_frames([0, 3], false);
    assert_eq!(s.doc(), &before, "the first frame has nowhere to go");
    s.shift_frames([3, 5], true);
    assert_eq!(s.doc(), &before, "the last frame has nowhere to go");
}

#[test]
fn edits_of_frames_apart_keep_tags_valid() {
    for edit in 0..4 {
        let mut s = tagged(1, 2);
        let before = s.doc().clone();
        match edit {
            0 => s.duplicate_frames([0, 2]).unwrap(),
            1 => s.delete_frames([0, 2]),
            2 => s.move_frames([0, 2], 1),
            _ => s.shift_frames([0, 2], false),
        }
        if edit == 3 {
            assert_eq!(s.doc(), &before, "frame 0 cannot go left");
            continue;
        }
        assert_ne!(s.doc(), &before, "edit {edit} changed the drawing");
        assert!(s.doc().validate().is_ok(), "edit {edit}");
        s.undo();
        assert_eq!(s.doc(), &before, "edit {edit}");
    }
}
