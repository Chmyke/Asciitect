use asciitect_core::{Channel, Document, Font, GlyphId, Refused, Rgb, Session, Tool, Well};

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

type Typing = fn(&mut Session);

/// Each way of typing, run on the text tool with the cursor on (1, 0).
const TYPING: [(&str, Typing); 3] = [
    ("a typed character", |s| s.type_char('A')),
    ("a backspace", |s| s.text_backspace()),
    ("a paste", |s| s.paste_text("A\nA")),
];

#[test]
fn typing_on_a_locked_layer_moves_nothing_and_says_why() {
    for (what, type_it) in TYPING {
        let mut session = session(true);
        let cursor = session.text_cursor();
        let (revision, state) = (session.revision(), session.state_id());
        let before = session.doc().clone();
        assert_eq!(session.refused(), None, "{what}: nothing is refused yet");

        type_it(&mut session);

        assert_eq!(session.text_cursor(), cursor, "{what}: the cursor moved");
        assert_eq!(session.doc(), &before, "{what}: a cell was written");
        assert_eq!(session.revision(), revision, "{what}");
        assert_eq!(session.state_id(), state, "{what}");
        assert!(!session.can_undo(), "{what}");
        assert_eq!(session.refused(), Some(Refused::LayerLocked), "{what}");

        // Once the layer is unlocked (which ends text entry), typing works again and nothing is
        // refused any more.
        let mut layer = session.doc().layers()[0].clone();
        layer.locked = false;
        session.update_layer(layer);
        session.pointer_down(1, 0);
        session.pointer_up(1, 0);
        session.type_char('A');
        assert_eq!(session.refused(), None, "{what}: after unlocking");
        assert_eq!(session.text_cursor().unwrap().x, 2, "{what}");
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
    }
}

#[test]
fn a_locked_backspace_blames_the_lock_and_not_the_mask() {
    let mut session = session(true);
    // With only Color on, a backspace on an unlocked layer would erase nothing and say so; on a
    // locked layer it gives the lock as the reason and no erase notice beside it.
    for channel in [Channel::Glyph, Channel::Background] {
        assert!(session.toggle_channel(channel));
    }
    session.text_backspace();
    assert_eq!(session.refused(), Some(Refused::LayerLocked));
    assert!(!session.erased_nothing(), "one reason is enough");
}

#[test]
fn the_locked_layer_notice_ends_when_the_layer_or_the_frame_changes() {
    type Move = fn(&mut Session) -> bool;
    let moves: [(&str, Move, Move); 2] = [
        ("layer", |s| s.set_layer(1), |s| s.set_layer(0)),
        ("frame", |s| s.set_frame(1), |s| s.set_frame(0)),
    ];
    for (what, away, back) in moves {
        let mut doc = session(true).into_document();
        doc.add_layer("Top");
        doc.add_frame(100);
        let mut session = Session::new(doc);
        session.set_tool(Tool::Text);
        session.pointer_down(1, 0);
        session.pointer_up(1, 0);
        session.type_char('A');
        assert_eq!(session.refused(), Some(Refused::LayerLocked), "{what}");

        // Choosing the cel already chosen is no change.
        assert!(back(&mut session));
        assert_eq!(
            session.refused(),
            Some(Refused::LayerLocked),
            "{what}: same"
        );

        assert!(away(&mut session));
        assert_eq!(session.refused(), None, "{what}: another one");
        assert!(back(&mut session));
        assert_eq!(
            session.refused(),
            None,
            "{what}: coming back revives nothing"
        );
    }
}
