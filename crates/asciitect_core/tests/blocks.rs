//! Timeline edits on a document whose drawings serve several frames: each edit keeps, grows,
//! shrinks or splits the blocks, and its inverse brings back the exact sharing.
use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Font, Frame, FrameCel, GlyphId, Grid, Ink,
    Layer, Mirror, Op, OpError, Palette, Run, Session, Span, TimelineEdit, apply_owned,
};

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
    }
}

fn document(frames: usize, cels: Vec<Grid>, slots: Vec<u32>) -> Document {
    Document::from_parts(DocumentParts {
        cols: 2,
        rows: 1,
        palette: Palette::resurrect_64(),
        font: font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: vec![layer("Base")],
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
        tags: vec![],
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
            tags: vec![],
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
            tags: vec![],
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
        tags: vec![],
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
            tags: vec![],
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
            tags: vec![],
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
            tags: vec![],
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
fn inserting_a_frame_in_a_block_from_the_session_lengthens_it_in_one_step() {
    for duplicate in [false, true] {
        let mut s = Session::new(blocks());
        s.set_frame(2);
        s.insert_frame(duplicate).unwrap();
        assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 4 }));
        assert_eq!(s.doc().cels().len(), 3);
        s.undo();
        assert_eq!(*s.doc(), blocks());
    }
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
fn duplicating_frames_inside_a_block_lengthens_it() {
    let mut s = Session::new(blocks());
    s.duplicate_frames(1..=2).unwrap();
    assert_eq!(s.doc().block(0, 1), Some(Span { start: 1, len: 5 }));
    assert_eq!(s.doc().validate(), Ok(()));
    s.undo();
    assert_eq!(*s.doc(), blocks());
}
