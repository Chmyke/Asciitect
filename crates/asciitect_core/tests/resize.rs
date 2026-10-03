use asciitect_core::{
    Align, Anchor, ColorId, DocError, Document, Font, GlyphId, MAX_CANVAS, Rgb, Session, Tool,
};

fn document() -> Document {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(4, 3, font).unwrap();
    doc.add_layer("Top");
    doc.add_frame(100);
    doc
}

/// A session with one cell painted at (`x`, `y`) on every layer and frame.
fn painted(x: i32, y: i32) -> Session {
    let mut session = Session::new(document());
    for frame in 0..2 {
        for layer in 0..2 {
            assert!(session.set_frame(frame) && session.set_layer(layer));
            session.pointer_down(x, y);
            session.pointer_up(x, y);
        }
    }
    session
}

fn has(session: &Session, layer: usize, frame: usize, x: i32, y: i32) -> bool {
    let cell = session.doc().cel(layer, frame).unwrap().get(x, y);
    cell.is_some_and(|cell| !cell.is_empty())
}

fn count(session: &Session) -> usize {
    let cels = session.doc().cels();
    cels.iter()
        .flat_map(|grid| grid.cells())
        .filter(|cell| !cell.is_empty())
        .count()
}

const ALIGNS: [Align; 3] = [Align::Start, Align::Center, Align::End];

#[test]
fn every_anchor_resizes_every_cel_and_undoes_exactly() {
    for h in ALIGNS {
        for v in ALIGNS {
            for (cols, rows) in [(7, 5), (2, 2), (7, 2)] {
                let mut session = painted(1, 1);
                let original = session.doc().clone();
                session.resize_canvas(cols, rows, Anchor { h, v }).unwrap();
                let doc = session.doc();
                assert_eq!((doc.cols(), doc.rows()), (cols, rows));
                assert_eq!(doc.cels().len(), 4);
                assert!(
                    doc.cels()
                        .iter()
                        .all(|g| (g.cols(), g.rows()) == (cols, rows))
                );
                assert_eq!(doc.validate(), Ok(()));
                let resized = doc.clone();
                session.undo();
                assert_eq!(*session.doc(), original, "{h:?} {v:?} {cols}x{rows}");
                session.redo();
                assert_eq!(*session.doc(), resized);
            }
        }
    }
}

#[test]
fn the_anchor_says_where_the_drawing_stays() {
    for (anchor, at) in [
        (Anchor::TOP_LEFT, (1, 1)),
        (Anchor::CENTER, (3, 3)),
        (
            Anchor {
                h: Align::End,
                v: Align::End,
            },
            (5, 5),
        ),
    ] {
        let mut session = painted(1, 1);
        assert_eq!(session.resize_canvas(8, 7, anchor), Ok(false));
        for frame in 0..2 {
            for layer in 0..2 {
                assert!(has(&session, layer, frame, at.0, at.1), "{anchor:?}");
            }
        }
        assert_eq!(count(&session), 4);
    }
}

#[test]
fn shrinking_reports_cut_content_and_undo_brings_it_back() {
    let mut session = painted(3, 2);
    assert_eq!(session.resize_canvas(2, 2, Anchor::TOP_LEFT), Ok(true));
    assert_eq!(count(&session), 0);
    session.undo();
    assert!(has(&session, 1, 1, 3, 2));
    let mut kept = painted(0, 0);
    assert_eq!(kept.resize_canvas(2, 2, Anchor::TOP_LEFT), Ok(false));
    assert_eq!(count(&kept), 4);
}

#[test]
fn sizes_outside_the_limits_are_refused_without_a_change() {
    let mut session = painted(1, 1);
    let (original, revision) = (session.doc().clone(), session.revision());
    for (cols, rows) in [(0, 3), (4, 0), (MAX_CANVAS + 1, 3), (4, MAX_CANVAS + 1)] {
        assert_eq!(
            session.resize_canvas(cols, rows, Anchor::CENTER),
            Err(DocError::BadCanvasSize)
        );
    }
    assert_eq!(*session.doc(), original);
    assert_eq!(session.revision(), revision);
    assert!(session.resize_canvas(MAX_CANVAS, 1, Anchor::CENTER).is_ok());
}

#[test]
fn the_same_size_is_not_an_undo_step() {
    let mut session = Session::new(document());
    assert_eq!(session.resize_canvas(4, 3, Anchor::CENTER), Ok(false));
    assert!(!session.can_undo());
    assert_eq!(session.revision(), 0);
}

#[test]
fn a_resize_drops_the_selection_the_text_cursor_and_a_running_stroke() {
    let mut session = Session::new(document());
    session.select_all();
    session.tool = Tool::Text;
    session.pointer_down(3, 2);
    session.pointer_up(3, 2);
    assert!(session.accepts_text());
    session.resize_canvas(2, 2, Anchor::TOP_LEFT).unwrap();
    assert_eq!(session.selection(), None);
    assert!(!session.accepts_text());

    let mut session = Session::new(document());
    let blank = session.doc().clone();
    session.pointer_down(0, 0);
    session.resize_canvas(6, 6, Anchor::TOP_LEFT).unwrap();
    session.pointer_drag(5, 5);
    assert_eq!(count(&session), 1, "the stroke ended with the resize");
    session.undo();
    session.undo();
    assert_eq!(*session.doc(), blank);
}

#[test]
fn undoing_a_resize_drops_a_selection_that_no_longer_fits() {
    let mut session = Session::new(document());
    session.resize_canvas(8, 7, Anchor::TOP_LEFT).unwrap();
    session.select_all();
    session.undo();
    assert_eq!(session.selection(), None);
}

#[test]
fn a_resize_during_a_palette_edit_finishes_it_and_two_undos_restore_both() {
    let mut session = Session::new(document());
    let id = ColorId(3);
    let original = session.doc().palette.get(id).unwrap();
    let edited = Rgb::new(1, 2, 3);
    assert!(session.begin_palette_edit(id));
    session.preview_palette_edit(edited);
    session.resize_canvas(7, 5, Anchor::CENTER).unwrap();
    assert_eq!(session.palette_edit(), None, "the edit was finished first");
    assert_eq!(session.doc().palette.get(id), Some(edited));
    assert_eq!((session.doc().cols(), session.doc().rows()), (7, 5));
    session.undo();
    assert_eq!((session.doc().cols(), session.doc().rows()), (4, 3));
    assert_eq!(session.doc().palette.get(id), Some(edited));
    session.undo();
    assert_eq!(session.doc().palette.get(id), Some(original));
    assert!(!session.can_undo());
}
