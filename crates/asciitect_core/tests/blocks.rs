//! Timeline edits on a document whose drawings serve several frames: each edit keeps, grows,
//! shrinks or splits the blocks, and its inverse brings back the exact sharing.
use asciitect_core::{
    Anchor, Cell, CellShape, ColorId, Document, DocumentParts, Font, Frame, FrameCel, GlyphId,
    Grid, Ink, Layer, Mirror, Op, OpError, Palette, Run, Session, Span, TimelineEdit, Tool,
    apply_owned,
};

#[path = "support/gestures.rs"]
mod gestures;

fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
    font
}

/// A 2 x 1 grid holding glyph 1 at column `x`, or nothing for `None`.
fn grid(x: Option<i32>) -> Grid {
    let mut grid = Grid::new(2, 1);
    if let Some(x) = x {
        let ink = Some(Ink {
            glyph: GlyphId(1),
            fg: ColorId(15),
        });
        grid.set(x, 0, Cell { ink, bg: None });
    }
    grid
}

fn layer(name: &str) -> Layer {
    Layer {
        name: name.into(),
        visible: true,
        locked: false,
        group: None,
        depth: 0,
        motion: Box::default(),
    }
}

fn document(frames: usize, cels: Vec<Grid>, slots: Vec<u32>) -> Document {
    layered(1, frames, cels, slots)
}

/// A document of `layers` layers; `slots[frame * layers + layer]` indexes `cels`.
fn layered(layers: usize, frames: usize, cels: Vec<Grid>, slots: Vec<u32>) -> Document {
    Document::from_parts(DocumentParts {
        cols: 2,
        rows: 1,
        palette: Palette::resurrect_64(),
        font: font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: (0..layers).map(|i| layer(&format!("L{i}"))).collect(),
        frames: vec![Frame { duration_ms: 100 }; frames],
        cels,
        slots: Some(slots),
        tags: Vec::new(),
    })
    .unwrap()
}

/// One layer, five frames; frames 1 to 3 are one block.
fn blocks() -> Document {
    document(
        5,
        vec![grid(None), grid(Some(0)), grid(Some(1))],
        vec![0, 1, 1, 1, 2],
    )
}

/// Applies `edit`, checks the result is a valid document, and returns the inverse.
fn apply(doc: &mut Document, edit: TimelineEdit) -> Op {
    let applied = apply_owned(doc, Op::Timeline(edit)).unwrap();
    assert_eq!(doc.validate(), Ok(()));
    applied.inverse
}

fn undo(doc: &mut Document, inverse: Op) -> Op {
    let applied = apply_owned(doc, inverse).unwrap();
    assert_eq!(doc.validate(), Ok(()));
    applied.inverse
}

fn remove_frame(index: usize) -> TimelineEdit {
    TimelineEdit::Frame {
        index,
        value: None,
        cels: vec![],
        tags: Box::default(),
        motions: None,
    }
}

#[test]
fn removing_the_first_frame_of_a_block_and_undoing_keeps_one_block() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(&mut doc, remove_frame(1));
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 2 }));
    undo(&mut doc, inverse);
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 3 }));
    assert_eq!(doc.cels().len(), 3);
    assert_eq!(doc, before);
}

#[test]
fn removing_a_middle_frame_shortens_the_block() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(&mut doc, remove_frame(2));
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 2 }));
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn removing_the_last_frame_of_a_block_and_undoing_keeps_one_block() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(&mut doc, remove_frame(3));
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 2 }));
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn removing_a_frame_of_its_own_and_undoing_brings_back_its_drawing() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(&mut doc, remove_frame(4));
    assert_eq!(doc.cels().len(), 2);
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn inserting_a_frame_inside_a_block_lengthens_it() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::Frame {
            index: 2,
            value: Some(Frame { duration_ms: 100 }),
            cels: vec![FrameCel::JoinBefore],
            tags: Box::default(),
            motions: None,
        },
    );
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 4 }));
    assert_eq!(doc.cels().len(), 3);
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn joining_after_lengthens_the_next_block_from_its_start() {
    let mut doc = blocks();
    apply(
        &mut doc,
        TimelineEdit::Frame {
            index: 1,
            value: Some(Frame { duration_ms: 100 }),
            cels: vec![FrameCel::JoinAfter],
            tags: Box::default(),
            motions: None,
        },
    );
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 4 }));
    assert_eq!(doc.block(0, 0), Some(Span { start: 0, len: 1 }));
}

#[test]
fn a_drawing_of_its_own_inside_a_block_or_a_join_with_nothing_is_refused() {
    let insert = |index, cel| TimelineEdit::Frame {
        index,
        value: Some(Frame { duration_ms: 100 }),
        cels: vec![cel],
        tags: Box::default(),
        motions: None,
    };
    for (index, cel) in [
        (2, FrameCel::Own(grid(None))),
        (0, FrameCel::JoinBefore),
        (5, FrameCel::JoinAfter),
    ] {
        let mut doc = blocks();
        let refused = apply_owned(&mut doc, Op::Timeline(insert(index, cel)));
        assert_eq!(refused.unwrap_err(), OpError::NoSuchCel, "at {index}");
        assert_eq!(doc, blocks());
    }
}

#[test]
fn moving_a_frame_out_of_a_block_splits_it_and_undo_joins_it() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::MoveFrame {
            from: 2,
            to: 4,
            tags: Box::default(),
            motions: None,
            rows: None,
        },
    );
    assert_eq!(doc.cels().len(), 4);
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 2 }));
    assert_eq!(doc.block(0, 4), Some(Span { start: 4, len: 1 }));
    assert_eq!(doc.cel(0, 1), doc.cel(0, 4), "two equal drawings");
    let after = doc.clone();
    let redo = undo(&mut doc, inverse);
    assert_eq!(doc.cels().len(), 3);
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 3 }));
    assert_eq!(doc, before);
    undo(&mut doc, redo);
    assert_eq!(doc, after);
}

#[test]
fn moving_a_frame_across_a_block_that_runs_past_the_move_undoes_exactly() {
    // A A A B: frame 1 goes to 3, the block of A reaches out of 1..=3 on the left.
    let mut doc = document(4, vec![grid(Some(0)), grid(Some(1))], vec![0, 0, 0, 1]);
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::MoveFrame {
            from: 1,
            to: 3,
            tags: Box::default(),
            motions: None,
            rows: None,
        },
    );
    assert_eq!(doc.block(0, 0), Some(Span { start: 0, len: 2 }));
    assert_eq!(doc.block(0, 3), Some(Span { start: 3, len: 1 }));
    assert_eq!(doc.cels().len(), 3);
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn moving_a_frame_into_a_block_splits_that_block() {
    // A B B B C: frame 4 goes to 2, inside the block of B.
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::MoveFrame {
            from: 4,
            to: 2,
            tags: Box::default(),
            motions: None,
            rows: None,
        },
    );
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 1 }));
    assert_eq!(doc.block(0, 3), Some(Span { start: 3, len: 2 }));
    assert_eq!(doc.cels().len(), 4);
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn runs_replace_whole_blocks_and_refuse_a_cut() {
    let mut doc = blocks();
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::Runs {
            layer: 0,
            start: 1,
            runs: vec![Run {
                len: 4,
                grid: grid(Some(1)),
            }],
        },
    );
    assert_eq!(doc.block(0, 1), Some(Span { start: 1, len: 4 }));
    assert_eq!(doc.cels().len(), 2);
    undo(&mut doc, inverse);
    assert_eq!(doc, before);

    let cut = TimelineEdit::Runs {
        layer: 0,
        start: 2,
        runs: vec![Run {
            len: 2,
            grid: grid(None),
        }],
    };
    let refused = apply_owned(&mut doc, Op::Timeline(cut));
    assert_eq!(refused.unwrap_err(), OpError::NoSuchCel);
    assert_eq!(doc, before);
    let past_the_end = TimelineEdit::Runs {
        layer: 0,
        start: 4,
        runs: vec![Run {
            len: 2,
            grid: grid(None),
        }],
    };
    let refused = apply_owned(&mut doc, Op::Timeline(past_the_end));
    assert_eq!(refused.unwrap_err(), OpError::NoSuchCel);
    assert_eq!(doc, before);
}

#[test]
fn removing_and_restoring_a_layer_keeps_its_blocks() {
    let mut doc = blocks();
    apply(
        &mut doc,
        TimelineEdit::Layer {
            index: 1,
            value: Some(layer("Top")),
            runs: (0..5)
                .map(|_| Run {
                    len: 1,
                    grid: grid(None),
                })
                .collect(),
        },
    );
    let before = doc.clone();
    let inverse = apply(
        &mut doc,
        TimelineEdit::Layer {
            index: 0,
            value: None,
            runs: vec![],
        },
    );
    assert!(doc.is_dense());
    undo(&mut doc, inverse);
    assert_eq!(doc.cel_slots(), before.cel_slots());
    assert_eq!(doc.block(0, 2), Some(Span { start: 1, len: 3 }));
    assert_eq!(doc, before);
}

#[test]
fn moving_a_layer_carries_its_blocks() {
    let mut doc = blocks();
    apply(
        &mut doc,
        TimelineEdit::Layer {
            index: 1,
            value: Some(layer("Top")),
            runs: vec![Run {
                len: 5,
                grid: grid(None),
            }],
        },
    );
    let before = doc.clone();
    let inverse = apply(&mut doc, TimelineEdit::MoveLayer { from: 0, to: 1 });
    assert_eq!(doc.block(1, 2), Some(Span { start: 1, len: 3 }));
    assert_eq!(doc.block(0, 2), Some(Span { start: 0, len: 5 }));
    undo(&mut doc, inverse);
    assert_eq!(doc, before);
}

#[test]
fn inserting_an_empty_frame_in_a_block_from_the_session_lengthens_it_in_one_step() {
    let mut s = Session::new(blocks());
    s.set_frame(2);
    s.insert_frame(false).unwrap();
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 4 }));
    assert_eq!(s.doc().cels().len(), 3);
    s.undo();
    assert_eq!(*s.doc(), blocks());
}

#[test]
fn duplicating_a_frame_inside_a_block_cuts_it_around_the_copy_in_one_step() {
    // A B B B C: the copy of frame 2 goes in at 3, between the two pieces of the block.
    let mut s = Session::new(blocks());
    s.set_frame(2);
    s.insert_frame(true).unwrap();
    assert_eq!(s.doc().frames().len(), 6);
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 2 }));
    assert_eq!(s.doc().block(0, 3), Some(Span { start: 3, len: 1 }));
    assert_eq!(s.doc().block(0, 4), Some(Span { start: 4, len: 1 }));
    assert_eq!(s.doc().cel(0, 3), s.doc().cel(0, 2));
    assert_eq!(s.doc().cels().len(), 5);
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert_eq!(*s.doc(), blocks());
}

#[test]
fn a_copy_next_to_a_block_is_a_drawing_of_its_own() {
    let mut s = Session::new(blocks());
    s.set_frame(3);
    s.insert_frame(true).unwrap();
    assert_eq!(s.doc().block(0, 3), Some(Span { start: 1, len: 3 }));
    assert_eq!(s.doc().block(0, 4), Some(Span { start: 4, len: 1 }));
    assert_eq!(s.doc().cel(0, 4), s.doc().cel(0, 3));
    assert_eq!(s.doc().cels().len(), 4);
}

#[test]
fn duplicating_frames_inside_a_block_cuts_it_around_the_copies() {
    // A B B B C: copies of frames 1 and 2 go in at 3 and 4, each a drawing of its own.
    let mut s = Session::new(blocks());
    s.duplicate_frames(1..=2).unwrap();
    assert_eq!(s.doc().frames().len(), 7);
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 2 }));
    assert_eq!(s.doc().block(0, 3), Some(Span { start: 3, len: 1 }));
    assert_eq!(s.doc().block(0, 4), Some(Span { start: 4, len: 1 }));
    assert_eq!(s.doc().block(0, 5), Some(Span { start: 5, len: 1 }));
    for frame in 3..=5 {
        assert_eq!(s.doc().cel(0, frame), s.doc().cel(0, 1), "frame {frame}");
    }
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert_eq!(*s.doc(), blocks());
}

#[test]
fn duplicating_a_range_that_ends_inside_a_block_shows_the_copied_frames() {
    // E B B B C: the copies of frames 0 and 1 go in at 2 and 3, inside the block of B.
    let mut s = Session::new(blocks());
    s.duplicate_frames(0..=1).unwrap();
    assert_eq!(s.doc().frames().len(), 7);
    assert!(s.doc().cel(0, 2).unwrap().is_blank(), "a copy of frame 0");
    assert_eq!(s.doc().cel(0, 3), s.doc().cel(0, 1), "a copy of frame 1");
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 1 }));
    assert_eq!(s.doc().block(0, 3), Some(Span { start: 3, len: 1 }));
    assert_eq!(s.doc().block(0, 4), Some(Span { start: 4, len: 2 }));
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert_eq!(*s.doc(), blocks());
}

#[test]
fn moving_a_range_that_holds_a_whole_block_keeps_it_one_block_in_one_step() {
    // A B B B C E E: the block of B goes to 4.
    let cels = vec![
        grid(Some(0)),
        grid(Some(1)),
        grid(Some(0)),
        grid(None),
        grid(None),
    ];
    let mut s = Session::new(document(7, cels, vec![0, 1, 1, 1, 2, 3, 4]));
    let before = s.doc().clone();
    s.move_frames(1..=3, 4);
    assert_eq!(s.doc().block(0, 4), Some(Span { start: 4, len: 3 }));
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 1 }));
    assert_eq!(s.doc().cels().len(), 5);
    assert_eq!(s.doc().validate(), Ok(()));
    let after = s.doc().clone();
    s.undo();
    assert_eq!(*s.doc(), before);
    s.redo();
    assert_eq!(*s.doc(), after);
}

#[test]
fn moving_a_range_keeps_the_sharing_inside_it_and_cuts_what_reaches_out() {
    // A A A B: the range 1..=2 goes after B. The moved pair stays one block and the frame left
    // behind is cut from it; moving frame by frame would leave three drawings of A.
    let cels = vec![grid(Some(0)), grid(Some(1))];
    let mut s = Session::new(document(4, cels, vec![0, 0, 0, 1]));
    let before = s.doc().clone();
    s.move_frames(1..=2, 2);
    assert_eq!(s.doc().block(0, 2), Some(Span { start: 2, len: 2 }));
    assert_eq!(s.doc().block(0, 0), Some(Span { start: 0, len: 1 }));
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 1 }));
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert_eq!(*s.doc(), before);
}

/// Undoes every step, then redoes them all: the document stays valid, comes back to `first`,
/// and each redo shows again what the matching undo left.
fn undo_and_redo_all(s: &mut Session, first: &Document) {
    let mut seen = vec![s.doc().clone()];
    while s.can_undo() {
        s.undo();
        assert_eq!(s.doc().validate(), Ok(()), "undo {}", seen.len());
        seen.push(s.doc().clone());
        assert!(seen.len() < 10_000, "undo goes on");
    }
    assert_eq!(s.doc(), first, "everything undone");
    seen.pop();
    while s.can_redo() {
        s.redo();
        assert_eq!(s.doc().validate(), Ok(()), "redo, {} to go", seen.len());
        assert_eq!(Some(s.doc()), seen.pop().as_ref());
    }
    assert!(seen.is_empty(), "every step redone");
}

#[test]
fn redoing_a_move_that_cut_a_block_beside_a_layer_held_throughout_stays_valid() {
    // Layer 0: A B B C; layer 1: one drawing over the four frames.
    let cels = vec![grid(Some(0)), grid(Some(1)), grid(None), grid(Some(1))];
    let first = layered(2, 4, cels, vec![0, 1, 2, 1, 2, 1, 3, 1]);
    let mut s = Session::new(first.clone());
    s.set_frame(1);
    s.move_frame(3);
    let after = s.doc().clone();
    s.undo();
    assert_eq!(*s.doc(), first);
    s.redo();
    assert_eq!(s.doc().validate(), Ok(()));
    assert_eq!(*s.doc(), after);
    undo_and_redo_all(&mut s, &first);
}

#[test]
fn a_mixed_run_of_timeline_edits_undoes_and_redoes_exactly() {
    let mut s = six();
    let first = s.doc().clone();
    let check = |s: &Session, what: &str| assert_eq!(s.doc().validate(), Ok(()), "{what}");
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 3)), "stretch");
    check(&s, "stretch");
    s.begin_block_edit();
    assert!(s.resize_block(0, 0, span(0, 2)));
    assert!(s.resize_block(0, 0, span(0, 4)));
    s.finish_block_edit();
    check(&s, "live pull");
    s.insert_layer().unwrap();
    draw(&mut s, 1, 1);
    assert!(s.resize_block(1, 1, span(1, 3)));
    check(&s, "a block on the second layer");
    s.move_frames(0..=1, 3);
    check(&s, "move frames");
    s.duplicate_frames(2..=4).unwrap();
    check(&s, "duplicate");
    s.delete_frames(1..=2);
    check(&s, "delete range");
    s.set_frame(2);
    s.insert_frame(false).unwrap();
    check(&s, "insert");
    s.set_layer(0);
    let frames = s.doc().frames().len();
    let block = s.block(0, 0).unwrap();
    let free = (block.end() + 1..frames)
        .find(|&f| (f..f + block.len).all(|g| g < frames && s.doc().cel(0, g).unwrap().is_blank()));
    if let Some(start) = free {
        assert!(s.move_block(0, 0, start, true), "copy-move");
    }
    check(&s, "copy-move");
    s.merge_identical(0);
    check(&s, "merge");
    s.resize_canvas(3, 1, Anchor::TOP_LEFT).unwrap();
    check(&s, "resize");
    assert_eq!(s.extend_block(0, 0), Ok(true));
    check(&s, "extend");
    s.set_frame(1);
    s.move_frame(s.doc().frames().len() - 1);
    check(&s, "move frame");
    s.set_layer(1);
    s.move_layer(0);
    check(&s, "move layer");
    undo_and_redo_all(&mut s, &first);
}

#[test]
fn a_fill_on_every_frame_writes_a_block_once() {
    let filler = |all_frames| {
        let mut s = Session::new(document(3, vec![grid(Some(0))], vec![0, 0, 0]));
        s.brush.glyph = Some(GlyphId(1));
        s.tool = Tool::Fill;
        s.fill.everywhere = true;
        s.fill.all_frames = all_frames;
        s
    };
    let (mut s, mut one_frame) = (filler(true), filler(false));
    let before = s.doc().clone();
    let (start, start_one) = (s.history_bytes(), one_frame.history_bytes());
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    one_frame.pointer_down(1, 0);
    one_frame.pointer_up(1, 0);
    assert!(inked(&s, 2, 1));
    assert_eq!(
        *s.doc(),
        *one_frame.doc(),
        "one drawing behind the three frames"
    );
    assert_eq!(
        s.history_bytes() - start,
        one_frame.history_bytes() - start_one,
        "the block's drawing is recorded once"
    );
    s.undo();
    assert_eq!(*s.doc(), before);
}

fn move_frame(from: usize, to: usize) -> TimelineEdit {
    TimelineEdit::MoveFrame {
        from,
        to,
        tags: Box::default(),
        motions: None,
        rows: None,
    }
}

/// The blocks a move's inverse keeps, as (layer, start, lengths).
fn kept(inverse: &Op) -> Option<Vec<(usize, usize, Vec<usize>)>> {
    let Op::Timeline(TimelineEdit::MoveFrame { rows, .. }) = inverse else {
        panic!("not a move: {inverse:?}");
    };
    rows.as_ref().map(|rows| {
        rows.iter()
            .map(|row| {
                let lens = row.runs.iter().map(|run| run.len).collect();
                (row.layer, row.start, lens)
            })
            .collect()
    })
}

#[test]
fn moving_a_frame_of_one_frame_blocks_keeps_no_drawing_for_undo() {
    let dense = (0..6).map(|x| grid(Some(x % 2))).collect();
    let mut doc = document(6, dense, (0..6).collect());
    let before = doc.clone();
    let inverse = apply(&mut doc, move_frame(0, 5));
    assert_eq!(kept(&inverse), None);
    let after = doc.clone();
    let redo = undo(&mut doc, inverse);
    assert_eq!(kept(&redo), None);
    assert_eq!(doc, before);
    undo(&mut doc, redo);
    assert_eq!(doc, after);
}

#[test]
fn a_move_away_from_blocks_or_in_place_keeps_no_drawing() {
    // A B B B C D: frame 5 to 4 meets only one-frame blocks.
    let mut doc = document(
        6,
        vec![grid(None), grid(Some(0)), grid(Some(1)), grid(None)],
        vec![0, 1, 1, 1, 2, 3],
    );
    assert_eq!(kept(&apply(&mut doc, move_frame(5, 4))), None);
    assert_eq!(kept(&apply(&mut doc, move_frame(2, 2))), None);
}

#[test]
fn only_the_layers_with_a_block_in_the_move_keep_their_drawings() {
    let mut doc = blocks();
    apply(
        &mut doc,
        TimelineEdit::Layer {
            index: 1,
            value: Some(layer("Top")),
            runs: (0..5)
                .map(|_| Run {
                    len: 1,
                    grid: grid(None),
                })
                .collect(),
        },
    );
    let before = doc.clone();
    let inverse = apply(&mut doc, move_frame(2, 4));
    assert_eq!(kept(&inverse), Some(vec![(0, 1, vec![3, 1])]));
    let after = doc.clone();
    let redo = undo(&mut doc, inverse);
    assert_eq!(doc, before);
    undo(&mut doc, redo);
    assert_eq!(doc, after);
}

#[test]
fn moving_a_frame_at_the_edge_of_a_block_undoes_and_redoes_exactly() {
    // A B B B C: the first frame of the block goes before A, the last one after C.
    for (from, to) in [(1, 0), (3, 4)] {
        let mut doc = blocks();
        let before = doc.clone();
        let inverse = apply(&mut doc, move_frame(from, to));
        assert_eq!(doc.cels().len(), 4, "{from} -> {to}");
        let after = doc.clone();
        let redo = undo(&mut doc, inverse);
        assert_eq!(doc, before, "{from} -> {to}");
        undo(&mut doc, redo);
        assert_eq!(doc, after, "{from} -> {to}");
    }
}

// Block gestures of the session: each is one undo step, and a refused one changes nothing.

/// A session on one layer of six empty frames, the brush on glyph 1.
fn six() -> Session {
    let empty = (0..6).map(|_| grid(None)).collect();
    let mut s = Session::new(document(6, empty, (0..6).collect()));
    s.brush.glyph = Some(GlyphId(1));
    s
}

/// Draws glyph 1 at column `x` of frame `frame`.
fn draw(s: &mut Session, frame: usize, x: i32) {
    s.set_frame(frame);
    s.pointer_down(x, 0);
    s.pointer_up(x, 0);
}

fn span(start: usize, len: usize) -> Span {
    Span { start, len }
}

/// Whether the drawing of layer 0 in `frame` has a glyph at column `x`.
fn inked(s: &Session, frame: usize, x: i32) -> bool {
    s.doc()
        .cel(0, frame)
        .unwrap()
        .get(x, 0)
        .unwrap()
        .ink
        .is_some()
}

fn blank(s: &Session, frame: usize) -> bool {
    s.doc().cel(0, frame).unwrap().is_blank()
}

#[test]
fn stretching_a_drawing_holds_it_over_the_frames() {
    let mut s = six();
    draw(&mut s, 0, 0);
    let before = s.doc().clone();
    assert!(s.resize_block(0, 0, span(0, 4)));
    assert_eq!(s.doc().flatten(3), s.doc().flatten(0));
    assert_eq!(s.block(0, 2), Some(span(0, 4)));
    let drawn = s.doc().cels().iter().filter(|g| !g.is_blank()).count();
    assert_eq!(drawn, 1, "one drawing stored for the block");
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert!(blank(&s, 3));
    assert_eq!(*s.doc(), before);
}

#[test]
fn a_block_stops_at_a_drawn_frame() {
    let mut s = six();
    draw(&mut s, 0, 0);
    draw(&mut s, 2, 1);
    let before = s.doc().clone();
    assert!(!s.resize_block(0, 0, span(0, 4)));
    assert_eq!(*s.doc(), before);
    assert!(s.resize_block(0, 0, span(0, 2)));
    assert_eq!(s.block(0, 1), Some(span(0, 2)));
}

#[test]
fn shrinking_frees_frames_and_a_longer_empty_block_touched_in_part_is_shortened() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 4)));
    assert!(s.resize_block(0, 1, span(0, 2)));
    assert_eq!(s.block(0, 0), Some(span(0, 2)));
    assert_eq!(
        s.block(0, 2),
        Some(span(2, 1)),
        "a freed frame is empty and alone"
    );
    assert!(blank(&s, 2) && blank(&s, 3));
    // A drawing, an empty frame, then an empty block of two frames.
    let cels = vec![grid(Some(0)), grid(None), grid(None)];
    let mut s = Session::new(document(4, cels, vec![0, 1, 2, 2]));
    assert!(s.resize_block(0, 0, span(0, 3)));
    assert_eq!(s.block(0, 3), Some(span(3, 1)));
    assert_eq!(s.doc().validate(), Ok(()));
    assert!(!s.resize_block(0, 0, span(0, 3)), "nothing to do");
    assert!(!s.resize_block(0, 0, span(0, 5)), "past the last frame");
    assert!(!s.resize_block(0, 0, span(0, 0)), "an empty span");
}

#[test]
fn a_live_edge_drag_is_one_undo_step() {
    let mut s = six();
    draw(&mut s, 0, 0);
    let before = s.doc().clone();
    s.begin_block_edit();
    assert!(s.resize_block(0, 0, span(0, 2)));
    assert!(s.resize_block(0, 0, span(0, 4)));
    assert!(s.resize_block(0, 0, span(0, 3)));
    s.finish_block_edit();
    assert_eq!(s.block(0, 0), Some(span(0, 3)));
    s.undo();
    assert_eq!(s.block(0, 0), Some(span(0, 1)));
    assert_eq!(*s.doc(), before);
}

#[test]
fn drawing_on_any_frame_of_a_block_changes_every_frame() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 3)));
    s.set_frame(2);
    s.pointer_down(1, 0);
    s.pointer_up(1, 0);
    for frame in 0..3 {
        assert!(inked(&s, frame, 1), "frame {frame}");
    }
    assert!(!inked(&s, 3, 1));
}

#[test]
fn split_make_unique_clear_and_merge() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 4)));
    assert!(!s.split_block(0, 0), "a cut at the start of the block");
    assert!(s.split_block(0, 2));
    assert_eq!(s.block(0, 0), Some(span(0, 2)));
    assert_eq!(s.block(0, 2), Some(span(2, 2)));
    draw(&mut s, 3, 1);
    assert!(!inked(&s, 1, 1), "the two halves are drawings of their own");
    s.undo();
    assert!(s.merge_identical(0));
    assert_eq!(s.block(0, 0), Some(span(0, 4)));
    assert_eq!(s.block(0, 4), Some(span(4, 1)), "empty frames stay alone");
    assert!(!s.merge_identical(0), "nothing left to merge");
    assert!(s.make_unique(0, 1));
    assert_eq!(s.block(0, 1), Some(span(1, 1)));
    assert_eq!(s.block(0, 0), Some(span(0, 1)));
    assert_eq!(s.block(0, 2), Some(span(2, 2)));
    assert!(inked(&s, 1, 0) && inked(&s, 2, 0));
    assert!(!s.make_unique(0, 1), "already a block of one frame");
    assert!(s.clear_block(0, 2));
    assert!(blank(&s, 2) && blank(&s, 3));
    assert_eq!(s.block(0, 2), Some(span(2, 1)));
    assert_eq!(s.block(0, 3), Some(span(3, 1)));
    assert!(!s.clear_block(0, 4), "an empty frame alone");
    assert_eq!(s.doc().validate(), Ok(()));
}

#[test]
fn moving_and_copying_a_block() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 3)));
    let before = s.doc().clone();
    assert!(!s.move_block(0, 0, 4, false), "past the last frame");
    assert!(!s.move_block(0, 0, 0, false), "nothing to do");
    assert!(s.move_block(0, 0, 3, false));
    for frame in 0..3 {
        assert!(blank(&s, frame), "frame {frame}");
        assert_eq!(s.block(0, frame), Some(span(frame, 1)));
    }
    assert_eq!(s.block(0, 3), Some(span(3, 3)));
    assert!(inked(&s, 5, 0));
    s.undo();
    assert_eq!(*s.doc(), before);

    assert!(!s.move_block(0, 0, 2, true), "a copy over its own frames");
    assert!(s.move_block(0, 0, 3, true));
    assert_eq!(s.block(0, 0), Some(span(0, 3)));
    assert_eq!(s.block(0, 3), Some(span(3, 3)));
    draw(&mut s, 4, 1);
    assert!(!inked(&s, 1, 1), "the copy is a drawing of its own");
    assert!(inked(&s, 3, 1));
    assert_eq!(s.doc().validate(), Ok(()));
}

#[test]
fn a_block_moves_only_onto_empty_frames() {
    let mut s = six();
    draw(&mut s, 0, 0);
    draw(&mut s, 4, 1);
    let before = s.doc().clone();
    assert!(!s.move_block(0, 0, 4, false));
    assert!(!s.move_block(0, 0, 4, true));
    assert_eq!(*s.doc(), before);
    assert!(s.move_block(0, 0, 3, false));
    assert!(blank(&s, 0) && inked(&s, 3, 0));
}

#[test]
fn extend_inserts_a_frame_when_the_next_one_is_drawn() {
    let mut s = six();
    draw(&mut s, 0, 0);
    draw(&mut s, 1, 1);
    let before = s.doc().clone();
    assert_eq!(s.extend_block(0, 0), Ok(true));
    assert_eq!(s.doc().frames().len(), 7);
    assert_eq!(s.block(0, 0), Some(span(0, 2)));
    assert_eq!(s.block(0, 2), Some(span(2, 1)));
    assert!(inked(&s, 2, 1), "the drawn frame moves on");
    s.undo();
    assert_eq!(*s.doc(), before, "one undo step");
    // The next frame is empty: the block grows over it.
    assert_eq!(s.extend_block(0, 1), Ok(true));
    assert_eq!(s.doc().frames().len(), 6);
    assert_eq!(s.block(0, 1), Some(span(1, 2)));
}

#[test]
fn extend_at_the_last_frame_adds_one_with_its_duration() {
    let mut s = six();
    draw(&mut s, 5, 0);
    s.set_frame_duration(250);
    assert_eq!(s.extend_block(0, 5), Ok(true));
    assert_eq!(s.doc().frames().len(), 7);
    assert_eq!(s.doc().frames()[6].duration_ms, 250);
    assert_eq!(s.block(0, 6), Some(span(5, 2)));
    s.set_cell_budget(14);
    assert!(s.extend_block(0, 6).is_err(), "past the cell budget");
    assert_eq!(s.doc().frames().len(), 7);
}

#[test]
fn a_locked_layer_refuses_every_block_gesture() {
    // Two equal blocks, {0, 2} and {2, 2}, then empty frames 4 and 5: every gesture would act.
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 4)));
    assert!(s.split_block(0, 2));
    s.update_layer(Layer {
        locked: true,
        group: None,
        depth: 0,
        motion: Box::default(),
        ..layer("Base")
    });
    let before = s.doc().clone();
    assert!(!s.resize_block(0, 0, span(0, 1)));
    assert!(!s.move_block(0, 2, 4, false));
    assert!(!s.split_block(0, 3));
    assert!(!s.make_unique(0, 3));
    assert!(!s.clear_block(0, 0));
    assert_eq!(s.extend_block(0, 2), Ok(false));
    assert!(!s.merge_identical(0));
    assert_eq!(*s.doc(), before);
}

#[test]
fn out_of_range_gestures_are_refused() {
    let mut s = six();
    let before = s.doc().clone();
    assert!(!s.resize_block(1, 0, span(0, 2)));
    assert!(!s.resize_block(0, 6, span(5, 1)));
    assert!(!s.move_block(0, 6, 0, false));
    assert!(!s.split_block(0, 9));
    assert!(!s.make_unique(3, 0));
    assert!(!s.clear_block(0, 6));
    assert_eq!(s.extend_block(0, 6), Ok(false));
    assert!(!s.merge_identical(1));
    assert_eq!(s.block(0, 6), None);
    assert_eq!(*s.doc(), before);
}

#[test]
fn resizing_the_canvas_keeps_blocks_shared() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 3)));
    let count = s.doc().cels().len();
    s.resize_canvas(4, 2, Anchor::TOP_LEFT).unwrap();
    assert_eq!(s.block(0, 0), Some(span(0, 3)));
    assert_eq!(s.doc().cels().len(), count);
    assert!(inked(&s, 2, 0));
    s.undo();
    assert_eq!(s.block(0, 0), Some(span(0, 3)));
    assert_eq!(s.doc().cels().len(), count);
    assert_eq!(s.doc().cols(), 2);
}

#[test]
fn a_font_change_remaps_each_stored_drawing_once() {
    let mut s = six();
    draw(&mut s, 0, 0);
    assert!(s.resize_block(0, 0, span(0, 3)));
    let mut other = Font::new(1, 1).unwrap();
    other.insert(GlyphId(1), Some('b'), vec![true]).unwrap();
    s.begin_font_trial();
    s.try_font(&other).unwrap();
    let lacking: Vec<_> = s
        .lacking_glyphs()
        .unwrap()
        .iter()
        .map(|(&id, &n)| (id, n))
        .collect();
    assert_eq!(lacking, [(GlyphId(1), 1)], "one drawing, not three frames");
}

#[test]
fn random_runs_of_gestures_keep_the_blocks_valid_and_undo_exactly() {
    for seed in 0..40 {
        let mut s = six();
        let first = s.doc().clone();
        let mut rng = gestures::Lcg::new(seed);
        for step in 0..60 {
            gestures::gesture(&mut s, &mut rng);
            assert_eq!(s.doc().validate(), Ok(()), "seed {seed}, step {step}");
        }
        undo_and_redo_all(&mut s, &first);
    }
}

#[test]
fn moving_a_frame_out_of_a_block_of_a_moving_layer_undoes_and_redoes_exactly() {
    use asciitect_core::{Property, Value};
    let mut doc = blocks();
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    assert!(motion.set(Property::Position, Some(0), Value::Point((0, 0))));
    assert!(motion.set(Property::Position, Some(2), Value::Point((1, 0))));
    assert!(motion.set(Property::Position, Some(4), Value::Point((0, 1))));
    let mut s = Session::new(doc);
    let before = s.doc().clone();
    // Frame 2 leaves the block 1..=3 for the end: the block is cut, the key goes with it.
    s.move_frames(2..=2, 4);
    let after = s.doc().clone();
    assert_eq!(after.block(0, 1), Some(Span { start: 1, len: 2 }));
    assert_eq!(after.block(0, 4), Some(Span { start: 4, len: 1 }));
    let motion = &after.layers()[0].motion;
    assert_eq!(
        motion.key(Property::Position, 4).map(|key| key.value),
        Some(Value::Point((1, 0))),
        "the key moved with its frame"
    );
    assert!(after.validate().is_ok());
    s.undo();
    assert_eq!(*s.doc(), before);
    s.redo();
    assert_eq!(*s.doc(), after);
    s.undo();
    assert_eq!(*s.doc(), before);
}

#[test]
fn painting_a_block_of_a_moving_layer_redraws_everything() {
    use asciitect_core::{CellChange, Dirty, Property, Value};
    let paint = |doc: &mut Document, frame| {
        let changes = vec![CellChange {
            x: 1,
            y: 0,
            cell: grid(Some(1)).get(1, 0).unwrap(),
        }];
        let op = Op::SetCells {
            layer: 0,
            frame,
            changes,
        };
        apply_owned(doc, op).unwrap().dirty
    };
    let one_cell = Dirty::Cells(asciitect_core::CellRect {
        x: 1,
        y: 0,
        w: 1,
        h: 1,
    });
    let still = blocks();
    assert_eq!(paint(&mut still.clone(), 2), one_cell, "a still layer");
    let mut moving = still;
    let motion = &mut moving.layer_mut(0).unwrap().motion;
    assert!(motion.set(Property::Position, Some(0), Value::Point((0, 0))));
    assert!(motion.set(Property::Position, Some(4), Value::Point((0, 0))));
    assert_eq!(
        paint(&mut moving.clone(), 0),
        one_cell,
        "a drawing of one frame shows where it is drawn"
    );
    assert_eq!(
        paint(&mut moving, 2),
        Dirty::All,
        "the other frames of the block show it elsewhere"
    );
}
