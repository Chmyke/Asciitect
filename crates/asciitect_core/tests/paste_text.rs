//! Pasting the text of the system clipboard: a copy made here comes back as it was, a text from
//! another program becomes a drawing that floats, and what was lost is said while it floats.

use asciitect_core::{
    Cell, CellRect, ColorId, Document, Font, GlyphId, Ink, PasteNotice, Region, Rgb, Session, Tool,
    Well,
};

const SLASH: GlyphId = GlyphId(3);
const BACKSLASH: GlyphId = GlyphId(4);
const UNDERSCORE: GlyphId = GlyphId(5);
const SPACE: GlyphId = GlyphId(6);
const A: GlyphId = GlyphId(7);

/// A 1 x 1 font whose glyph ids are not the code points.
fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(SLASH, Some('/'), vec![true]).unwrap();
    font.insert(BACKSLASH, Some('\\'), vec![true]).unwrap();
    font.insert(UNDERSCORE, Some('_'), vec![true]).unwrap();
    font.insert(SPACE, Some(' '), vec![false]).unwrap();
    font.insert(A, Some('A'), vec![true]).unwrap();
    font
}

/// The `A` cell of a copy made here: colour 1 on colour 4.
fn colourful_a() -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: A,
            fg: ColorId(1),
        }),
        bg: Some(ColorId(4)),
    }
}

/// A 6 x 4 session whose cells (0, 0) and (1, 0) are `colourful_a`, selected and copied.
fn session_with_copy() -> Session {
    let mut doc = Document::new(6, 4, font()).unwrap();
    for x in 0..2 {
        doc.cel_mut(0, 0).unwrap().set(x, 0, colourful_a());
    }
    session_copying(doc)
}

fn session_copying(doc: Document) -> Session {
    let mut s = Session::new(doc);
    s.set_tool(Tool::Select);
    s.pointer_down(0, 0);
    s.pointer_up(1, 0);
    assert_eq!(
        s.selection(),
        Some(&Region::from(CellRect {
            x: 0,
            y: 0,
            w: 2,
            h: 1
        }))
    );
    s.copy();
    s
}

fn cell_at(s: &Session, x: i32, y: i32) -> Cell {
    s.doc().cel(0, 0).unwrap().get(x, y).unwrap()
}

/// The cell `brush.fg` paints: `glyph` in the glyph colour of the brush, without background.
fn brush_cell(s: &Session, glyph: GlyphId) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph,
            fg: s.brush.fg,
        }),
        bg: None,
    }
}

#[test]
fn a_text_from_elsewhere_floats_where_asked_and_lands_in_one_step() {
    let mut s = session_with_copy();
    s.set_tool(Tool::Pencil);
    let start = s.doc().clone();
    let revision = s.floating_revision();
    s.paste_system_text("/\\\r\n_\r\n", 2, 1);
    assert!(s.has_floating_selection());
    assert_eq!(s.tool, Tool::Select);
    let outline = s.selection_outline().unwrap().bounds();
    assert_eq!((outline.x, outline.y, outline.w, outline.h), (2, 1, 2, 2));
    assert_eq!(s.doc(), &start, "a floating paste writes nothing yet");
    assert!(s.floating_revision() > revision);
    assert_eq!(
        s.clipboard_text().as_deref(),
        Some("AA"),
        "the clip of this session is not replaced"
    );

    s.commit_floating();
    assert_eq!(cell_at(&s, 2, 1), brush_cell(&s, SLASH));
    assert_eq!(cell_at(&s, 3, 1), brush_cell(&s, BACKSLASH));
    assert_eq!(cell_at(&s, 2, 2), brush_cell(&s, UNDERSCORE));
    assert_eq!(cell_at(&s, 3, 2), Cell::EMPTY);
    s.undo();
    assert_eq!(s.doc(), &start, "one undo takes the whole paste back");
}

#[test]
fn a_copy_made_here_comes_back_with_its_colours_even_with_crlf() {
    let mut s = session_with_copy();
    let text = s.clipboard_text().unwrap().replace('\n', "\r\n") + "\r\n";
    s.paste_system_text(&text, 2, 2);
    assert!(s.has_floating_selection());
    s.commit_floating();
    assert_eq!(cell_at(&s, 2, 2), colourful_a());
    assert_eq!(cell_at(&s, 3, 2), colourful_a());
}

#[test]
fn a_colour_not_yet_in_the_palette_joins_it_for_the_paste() {
    let mut s = session_with_copy();
    let rgb = Rgb::new(1, 2, 3);
    assert_eq!(s.doc().palette.find(rgb), None);
    s.set_free_color(Well::Glyph, rgb);
    s.paste_system_text("/", 0, 3);
    s.commit_floating();
    let fg = cell_at(&s, 0, 3).ink.unwrap().fg;
    assert_eq!(s.doc().palette.get(fg), Some(rgb));
}

#[test]
fn a_text_with_nothing_to_draw_does_not_take_a_colour_from_the_palette() {
    let mut s = session_with_copy();
    let colours = s.doc().palette.len();
    s.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    s.paste_system_text("é", 0, 3);
    assert_eq!(s.doc().palette.len(), colours);
}

#[test]
fn the_notice_says_what_was_lost_while_the_paste_floats() {
    let mut s = session_with_copy();
    assert_eq!(s.paste_notice(), None);
    s.paste_system_text("/é😀", 0, 2);
    assert!(s.has_floating_selection());
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 2,
            cut: false
        })
    );
    s.commit_floating();
    assert_eq!(s.paste_notice(), None);

    s.paste_system_text("/é😀", 0, 2);
    assert!(s.paste_notice().is_some());
    s.clear_selection();
    assert!(!s.has_floating_selection());
    assert_eq!(s.paste_notice(), None);
}

#[test]
fn the_notice_says_when_the_text_was_cut() {
    let mut s = session_with_copy();
    s.paste_system_text(&"/".repeat(1030), 0, 0);
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 0,
            cut: true
        })
    );
    s.paste_system_text(&format!("é{}", "/".repeat(1030)), 0, 0);
    assert_eq!(
        s.paste_notice(),
        Some(PasteNotice::Lost {
            missing: 1,
            cut: true
        })
    );
}

#[test]
fn a_new_paste_forgets_the_notice_of_the_one_before() {
    let mut s = session_with_copy();
    s.paste_system_text("/é", 0, 2);
    assert!(s.paste_notice().is_some());
    s.paste_system_text("/", 0, 2);
    assert_eq!(s.paste_notice(), None);
    s.paste_system_text("/é", 0, 2);
    assert!(s.paste_notice().is_some());
    let own = s.clipboard_text().unwrap();
    s.paste_system_text(&own, 0, 2);
    assert_eq!(
        s.paste_notice(),
        None,
        "pasting a copy of this session says nothing"
    );
}

#[test]
fn a_text_with_nothing_to_draw_floats_nothing_and_says_so() {
    let mut s = session_with_copy();
    let saved = s.state_id();
    s.paste_system_text("é", 0, 0);
    assert!(!s.has_floating_selection());
    assert_eq!(s.paste_notice(), Some(PasteNotice::Nothing));
    assert_eq!(s.state_id(), saved);
    s.pointer_down(5, 3);
    assert_eq!(s.paste_notice(), None);
}

#[test]
fn a_text_whose_painted_cells_all_fall_past_the_cut_floats_nothing_and_says_so() {
    let mut s = session_with_copy();
    let saved = s.state_id();
    let colours = s.doc().palette.len();
    s.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    let mut lines = vec![String::new(); 1501];
    lines[0] = format!("{}/", " ".repeat(1500));
    lines[1500] = "/".to_owned();
    s.paste_system_text(&lines.join("\n"), 0, 0);
    assert!(!s.has_floating_selection());
    assert_eq!(s.paste_notice(), Some(PasteNotice::Nothing));
    assert_eq!(s.state_id(), saved);
    assert_eq!(
        s.doc().palette.len(),
        colours,
        "the free colour stays pending"
    );
}

#[test]
fn the_nothing_notice_ends_with_the_next_gesture_whatever_it_is() {
    let mut s = session_with_copy();
    s.paste_system_text("é", 0, 0);
    assert_eq!(s.paste_notice(), Some(PasteNotice::Nothing));
    s.clear_selection();
    assert_eq!(s.paste_notice(), None, "Esc");

    s.paste_system_text("é", 0, 0);
    assert_eq!(s.paste_notice(), Some(PasteNotice::Nothing));
    s.set_tool(Tool::Pencil);
    assert_eq!(s.paste_notice(), None, "a tool change");

    s.paste_system_text("é", 0, 0);
    s.undo();
    assert_eq!(s.paste_notice(), None, "undo");

    s.paste_system_text("é", 0, 0);
    s.redo();
    assert_eq!(s.paste_notice(), None, "redo");

    s.paste_system_text("é", 0, 0);
    s.insert_frame(false).unwrap();
    assert_eq!(s.paste_notice(), None, "a frame change");
}

/// What a view of the floating paste depends on: its outline, its revision and its notice.
fn floating_state(s: &Session) -> (Option<Region>, u64, Option<PasteNotice>) {
    (
        s.selection_outline(),
        s.floating_revision(),
        s.paste_notice(),
    )
}

#[test]
fn a_text_with_nothing_to_draw_leaves_a_floating_paste_and_its_notice_alone() {
    let mut s = session_with_copy();
    s.paste_system_text("/é", 0, 2);
    let lost = Some(PasteNotice::Lost {
        missing: 1,
        cut: false,
    });
    assert_eq!(s.paste_notice(), lost);
    let before = floating_state(&s);
    s.paste_system_text("é", 3, 3);
    assert!(s.has_floating_selection());
    assert_eq!(floating_state(&s), before);
    assert_eq!(s.paste_notice(), lost);
}

#[test]
fn a_blank_copy_of_this_session_leaves_a_floating_paste_and_its_notice_alone() {
    let mut s = session_with_copy();
    // Two empty cells: the copy reads "  " and has nothing to float.
    s.pointer_down(4, 2);
    s.pointer_up(5, 2);
    s.copy();
    let blank = s.clipboard_text().unwrap();
    assert_eq!(blank, "  ");
    s.paste_system_text("/é", 0, 2);
    let lost = Some(PasteNotice::Lost {
        missing: 1,
        cut: false,
    });
    assert_eq!(s.paste_notice(), lost);
    let before = floating_state(&s);
    s.paste_system_text(&blank, 3, 3);
    assert!(s.has_floating_selection());
    assert_eq!(floating_state(&s), before);
    assert_eq!(s.paste_notice(), lost);
}

#[test]
fn nothing_is_pasted_on_a_locked_layer() {
    let mut doc = Document::new(6, 4, font()).unwrap();
    doc.layer_mut(0).unwrap().locked = true;
    for x in 0..2 {
        doc.cel_mut(0, 0).unwrap().set(x, 0, colourful_a());
    }
    let mut s = session_copying(doc);
    let start = s.doc().clone();
    let own = s.clipboard_text().unwrap();
    for text in ["/\\", own.as_str()] {
        s.paste_system_text(text, 2, 1);
        assert!(!s.has_floating_selection(), "{text:?}");
        assert_eq!(s.paste_notice(), None, "{text:?}");
        assert_eq!(s.doc(), &start, "{text:?}");
    }
}
