//! The cell budget: a drawing holds layers x frames x columns x rows cells, and a command that
//! would grow it past the budget is refused and changes nothing but the notice of the refusal.

use asciitect_core::{
    Anchor, Button, DESKTOP_MAX_CELLS, DocError, Document, Font, GlyphId, MAX_CELLS, Refused,
    Region, Session, StateId, TextCursor, Tool, WEB_MAX_CELLS, cell_count, check_cells,
};

/// A 3 by 2 drawing, one layer and one frame (6 cells), with a glyph painted at (0, 0).
fn session() -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut session = Session::new(Document::new(3, 2, font).unwrap());
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session
}

fn cells(session: &Session) -> u64 {
    let doc = session.doc();
    cell_count(
        doc.layers().len(),
        doc.frames().len(),
        doc.cols(),
        doc.rows(),
    )
}

/// Everything a refused command must leave alone.
#[derive(Debug, PartialEq)]
struct Seen {
    doc: Document,
    revision: u64,
    state: StateId,
    cel: (usize, usize),
    selection: Option<Region>,
    floating: bool,
    led_by: Option<Button>,
    text: Option<TextCursor>,
    can_undo: bool,
}

fn seen(session: &Session) -> Seen {
    Seen {
        doc: session.doc().clone(),
        revision: session.revision(),
        state: session.state_id(),
        cel: (session.layer(), session.frame()),
        selection: session.selection().cloned(),
        floating: session.has_floating_selection(),
        led_by: session.gesture_button(),
        text: session.text_cursor(),
        can_undo: session.can_undo(),
    }
}

/// Pasted cells float over the drawing, not yet placed.
fn float_a_paste(session: &mut Session) {
    session.set_tool(Tool::Select);
    session.pointer_down(0, 0);
    session.pointer_up(1, 0);
    session.copy();
    session.paste(1, 1);
    assert!(session.has_floating_selection());
}

/// A pencil stroke is under way: the button is still down.
fn hold_a_stroke(session: &mut Session) {
    session.set_tool(Tool::Pencil);
    session.pointer_down(2, 1);
    assert_eq!(session.gesture_button(), Some(Button::Left));
}

/// The text cursor waits on a cell.
fn start_typing(session: &mut Session) {
    session.set_tool(Tool::Text);
    session.pointer_down(0, 1);
    session.pointer_up(0, 1);
    assert!(session.text_cursor().is_some());
}

type Setup = fn(&mut Session);
type Command = fn(&mut Session) -> Result<(), DocError>;

const SETUPS: [(&str, Setup); 3] = [
    ("a floating paste", float_a_paste),
    ("a stroke in progress", hold_a_stroke),
    ("text entry", start_typing),
];

/// Each command that grows the drawing, with the cells it would make from 6.
const GROWING: [(&str, Command, u64); 5] = [
    ("an empty frame", |s| s.insert_frame(false), 12),
    ("a duplicate frame", |s| s.insert_frame(true), 12),
    ("duplicated frames", |s| s.duplicate_frames(0..=0), 12),
    ("a layer", |s| s.insert_layer(), 12),
    (
        "a larger canvas",
        |s| s.resize_canvas(4, 2, Anchor::TOP_LEFT).map(drop),
        8,
    ),
];

#[test]
fn the_budget_is_fifty_million_cells_on_the_desktop_and_twenty_in_the_browser() {
    assert_eq!(DESKTOP_MAX_CELLS, 50_000_000);
    assert_eq!(WEB_MAX_CELLS, 20_000_000);
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(MAX_CELLS, DESKTOP_MAX_CELLS);
    #[cfg(target_arch = "wasm32")]
    assert_eq!(MAX_CELLS, WEB_MAX_CELLS);
}

#[test]
fn cells_are_counted_without_overflow() {
    assert_eq!(cell_count(2, 3, 4, 5), 120);
    assert_eq!(cell_count(usize::MAX, 2, 1024, 1024), u64::MAX);
    assert_eq!(
        cell_count(usize::MAX, usize::MAX, u32::MAX, u32::MAX),
        u64::MAX
    );
    assert_eq!(cell_count(0, 5, 1024, 1024), 0);
    assert_eq!(check_cells(1, 1, 5000, 10_000, 50_000_000), Ok(()));
    // One cell over is already too many.
    assert_eq!(
        check_cells(50_000_001, 1, 1, 1, 50_000_000),
        Err(DocError::TooManyCells {
            cells: 50_000_001,
            limit: 50_000_000
        })
    );
    assert_eq!(
        check_cells(1, 1, 5000, 10_001, 50_000_000),
        Err(DocError::TooManyCells {
            cells: 50_005_000,
            limit: 50_000_000
        })
    );
    assert_eq!(
        check_cells(usize::MAX, 2, 1024, 1024, 50_000_000),
        Err(DocError::TooManyCells {
            cells: u64::MAX,
            limit: 50_000_000
        })
    );
}

#[test]
fn each_refusal_says_how_many_cells_and_the_limit() {
    let over = "52,428,800 is over the limit of 50,000,000 (layers × frames × width × height)";
    let desktop = (52_428_800, DESKTOP_MAX_CELLS);
    assert_eq!(
        DocError::TooManyCells {
            cells: desktop.0,
            limit: desktop.1
        }
        .to_string(),
        format!("too many cells: {over}")
    );
    assert_eq!(
        Refused::TooManyCells {
            cells: desktop.0,
            limit: desktop.1
        }
        .to_string(),
        format!("Too many cells: {over}")
    );

    // In the browser, the message points at the larger desktop limit.
    let over = "52,428,800 is over the limit of 20,000,000 (layers × frames × width × height); \
                the desktop app allows 50,000,000";
    assert_eq!(
        DocError::TooManyCells {
            cells: 52_428_800,
            limit: WEB_MAX_CELLS
        }
        .to_string(),
        format!("too many cells: {over}")
    );
    assert_eq!(
        Refused::TooManyCells {
            cells: 52_428_800,
            limit: WEB_MAX_CELLS
        }
        .to_string(),
        format!("Too many cells: {over}")
    );

    // Small numbers carry no separator, and any other limit no suffix.
    assert_eq!(
        DocError::TooManyCells {
            cells: 1_000,
            limit: 999
        }
        .to_string(),
        "too many cells: 1,000 is over the limit of 999 (layers × frames × width × height)"
    );
    assert_eq!(
        Refused::LayerLocked.to_string(),
        "Layer locked: unlock it to type"
    );
}

#[test]
fn a_command_past_the_budget_is_refused_and_nothing_else_changes() {
    for (setup_name, setup) in SETUPS {
        for (command_name, command, wanted) in GROWING {
            let mut s = session();
            s.set_cell_budget(cells(&s));
            setup(&mut s);
            let before = seen(&s);
            let limit = cells(&s);
            let why = format!("{command_name} during {setup_name}");

            let refusal = DocError::TooManyCells {
                cells: wanted,
                limit,
            };
            assert_eq!(command(&mut s), Err(refusal), "{why}");

            assert_eq!(seen(&s), before, "{why}: the refusal changed something");
            assert_eq!(
                s.refused(),
                Some(Refused::TooManyCells {
                    cells: wanted,
                    limit
                }),
                "{why}"
            );

            // The next edit ends the notice.
            s.set_frame_duration(250);
            assert_ne!(s.revision(), before.revision, "{why}: the edit did nothing");
            assert_eq!(s.refused(), None, "{why}");
        }
    }
}

#[test]
fn no_refusal_is_noted_before_one_happens_or_by_a_command_that_succeeds() {
    let mut s = session();
    assert_eq!(s.refused(), None);
    s.insert_frame(false).unwrap();
    s.insert_layer().unwrap();
    s.resize_canvas(4, 4, Anchor::CENTER).unwrap();
    assert_eq!(s.refused(), None);
}

#[test]
fn raising_the_budget_lets_the_refused_command_through() {
    let mut s = session();
    s.set_cell_budget(cells(&s));
    assert!(s.insert_frame(false).is_err());
    assert!(s.refused().is_some());
    s.set_cell_budget(2 * cells(&s));
    assert_eq!(s.insert_frame(false), Ok(()));
    assert_eq!(s.doc().frames().len(), 2);
    assert_eq!(s.refused(), None, "the new frame is a change");
}

#[test]
fn reaching_the_budget_exactly_is_allowed_and_shrinking_always_is() {
    for (name, command, wanted) in GROWING {
        let mut s = session();
        s.set_cell_budget(wanted);
        assert_eq!(command(&mut s), Ok(()), "{name}");
        assert_eq!(cells(&s), wanted, "{name}");
        assert_eq!(s.refused(), None, "{name}");
    }

    // At the budget, a smaller canvas is fine, even when one side grows to make it.
    let mut s = session();
    s.set_cell_budget(cells(&s));
    assert_eq!(s.resize_canvas(2, 2, Anchor::TOP_LEFT), Ok(false));
    assert_eq!(s.resize_canvas(4, 1, Anchor::TOP_LEFT), Ok(false));
    assert_eq!(cells(&s), 4);
    assert_eq!(s.refused(), None);

    // Deleting always works, then the room it frees can be used again.
    let mut s = session();
    s.insert_frame(false).unwrap();
    s.set_cell_budget(cells(&s));
    assert!(s.insert_frame(false).is_err());
    s.delete_frame();
    assert_eq!(s.insert_frame(false), Ok(()));
}

#[test]
fn a_refused_resize_keeps_the_size_checks_first() {
    let mut s = session();
    s.set_cell_budget(1);
    // A canvas that cannot exist is not a budget matter, and the same size is not a change.
    assert_eq!(
        s.resize_canvas(0, 2, Anchor::TOP_LEFT),
        Err(DocError::BadCanvasSize)
    );
    assert_eq!(s.resize_canvas(3, 2, Anchor::TOP_LEFT), Ok(false));
    assert_eq!(s.refused(), None);
}

#[test]
fn the_budget_counts_every_layer_and_frame() {
    let mut s = session();
    s.insert_layer().unwrap();
    s.insert_frame(false).unwrap();
    assert_eq!(cells(&s), 24);
    s.set_cell_budget(24);
    assert_eq!(
        s.insert_layer(),
        Err(DocError::TooManyCells {
            cells: 36,
            limit: 24
        })
    );
    assert_eq!(
        s.insert_frame(true),
        Err(DocError::TooManyCells {
            cells: 36,
            limit: 24
        })
    );
    assert_eq!(
        s.resize_canvas(3, 3, Anchor::TOP_LEFT),
        Err(DocError::TooManyCells {
            cells: 36,
            limit: 24
        })
    );
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn the_desktop_budget_holds_47_frames_of_1024_by_1024() {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(1024, 1024, font).unwrap());
    for _ in 0..46 {
        s.insert_frame(true).unwrap();
    }
    assert_eq!(s.doc().frames().len(), 47);
    assert_eq!(cells(&s), 49_283_072);
    assert_eq!(
        s.doc().validate(),
        Ok(()),
        "what the session allows is valid"
    );
    let refusal = DocError::TooManyCells {
        cells: 50_331_648,
        limit: DESKTOP_MAX_CELLS,
    };
    assert_eq!(s.insert_frame(true), Err(refusal.clone()));
    assert_eq!(s.insert_frame(false), Err(refusal));
    assert_eq!(s.doc().frames().len(), 47);
    assert_eq!(
        s.refused(),
        Some(Refused::TooManyCells {
            cells: 50_331_648,
            limit: DESKTOP_MAX_CELLS
        })
    );
}

#[test]
fn pasting_never_grows_the_drawing() {
    let mut s = session();
    let before = cells(&s);
    s.set_cell_budget(before);
    // Pasted at the edge, half outside the canvas, then on a canvas smaller than the clip.
    float_a_paste(&mut s);
    s.paste(2, 1);
    s.commit_floating();
    assert_eq!(cells(&s), before);
    assert_eq!(s.refused(), None);

    s.set_tool(Tool::Select);
    s.select_all();
    s.copy();
    s.resize_canvas(2, 1, Anchor::TOP_LEFT).unwrap();
    let smaller = cells(&s);
    s.paste(1, 0);
    assert!(s.has_floating_selection());
    s.commit_floating();
    assert_eq!((s.doc().cols(), s.doc().rows()), (2, 1));
    assert_eq!(cells(&s), smaller);
    assert_eq!(s.refused(), None);
    assert_eq!(s.doc().validate(), Ok(()));
}

#[test]
fn a_refusal_ends_when_another_frame_is_chosen() {
    let mut s = session();
    s.insert_frame(false).unwrap();
    s.set_cell_budget(cells(&s));
    assert!(s.insert_frame(false).is_err());
    assert!(s.refused().is_some());

    // Still on the same frame: nothing has changed.
    assert!(s.set_frame(s.frame()));
    assert!(s.refused().is_some());

    let other = 1 - s.frame();
    assert!(s.set_frame(other));
    assert_eq!(s.refused(), None);
    assert!(s.set_frame(1 - other));
    assert_eq!(s.refused(), None, "coming back revives nothing");
}

#[test]
fn the_session_tells_the_budget_it_holds() {
    let mut session = session();
    assert_eq!(session.cell_budget(), MAX_CELLS);
    session.set_cell_budget(100);
    assert_eq!(session.cell_budget(), 100);
}
