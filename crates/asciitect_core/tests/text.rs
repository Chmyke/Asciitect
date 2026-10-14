use asciitect_core::{Document, Font, GlyphId, Rgb, Session, Tool, Well};

fn session(locked: bool) -> Session {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(5), Some('A'), vec![true]).unwrap();
    let mut doc = Document::new(2, 2, font).unwrap();
    doc.layer_mut(0).unwrap().locked = locked;
    let mut session = Session::new(doc);
    session.tool = Tool::Text;
    session.pointer_down(1, 0);
    session.pointer_up(1, 0);
    session.set_free_color(Well::Glyph, Rgb::new(1, 2, 3));
    session
}

#[test]
fn unknown_characters_and_locked_text_do_not_materialize_pending_colors() {
    for locked in [false, true] {
        let mut session = session(locked);
        let before = session.doc().clone();
        session.paste_text(if locked { "A\nA" } else { "?\u{1f642}" });
        assert_eq!(session.doc(), &before);
        assert!(!session.can_undo());
    }
}

#[test]
fn clipped_text_does_not_add_a_color_until_a_character_can_be_written() {
    let mut session = session(false);
    session.move_text_cursor(1, 0);
    let before = session.doc().clone();
    session.type_char('A');
    assert_eq!(session.doc(), &before);
    session.text_newline();
    session.type_char('A');
    assert_eq!(session.doc().palette.len(), before.palette.len() + 1);
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(1, 1)
            .unwrap()
            .ink
            .is_some()
    );
}

#[test]
fn backspace_erases_left_of_the_original_text_origin_and_stops_at_column_zero() {
    let doc = Document::new(6, 2, session(false).doc().font.clone()).unwrap();
    let mut session = Session::new(doc);
    session.set_tool(Tool::Text);
    session.pointer_down(4, 0);
    session.pointer_up(4, 0);
    session.move_text_cursor(-3, 0);
    session.type_char('A');
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(1, 0)
            .unwrap()
            .ink
            .is_some()
    );
    session.text_backspace();
    assert!(
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .get(1, 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(session.text_cursor().unwrap().x, 1);
    session.move_text_cursor(-1, 0);
    let state = session.state_id();
    session.text_backspace();
    assert_eq!(session.text_cursor().unwrap().x, 0);
    assert_eq!(session.state_id(), state);
    session.text_home();
    assert_eq!(session.text_cursor().unwrap().x, 4);
    session.text_newline();
    assert_eq!(
        (
            session.text_cursor().unwrap().x,
            session.text_cursor().unwrap().y
        ),
        (4, 1)
    );
}

#[test]
fn ending_a_line_without_a_cursor_starts_no_text_entry() {
    let mut session = Session::new(session(false).doc().clone());
    session.set_tool(Tool::Text);
    session.text_end();
    assert_eq!(session.text_cursor(), None);
    assert!(!session.accepts_text());
}
