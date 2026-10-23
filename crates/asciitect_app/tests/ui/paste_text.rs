//! A text copied in another program is a drawing to paste, and in a page a cut, a copy or a
//! paste acts once, though the page sends both the key and the event.

use crate::common::*;
use asciitect_core::{ColorId, Well};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

const NOT_IN_THE_FONT: &str = "1 character not in the font: left empty";

/// The key a page sends first, before the event the browser then raises for the same gesture.
fn ctrl(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }
}

fn press_key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn floating(window: &Window) -> bool {
    window.state().editor.session.has_floating_selection()
}

fn revision(window: &Window) -> u64 {
    window.state().editor.session.floating_revision()
}

/// How many cells of the first layer and frame show `ch`.
fn count_of(window: &Window, ch: char) -> usize {
    let doc = window.state().editor.session.doc();
    (0..doc.rows() as i32)
        .flat_map(|y| (0..doc.cols() as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| char_at(window, x, y) == Some(ch))
        .count()
}

/// Draws an A in the top-left cell, selects that cell and copies it: the session now holds a
/// clipboard of its own.
fn copy_an_a(window: &mut Window) {
    glyph_tab(window, "Letters");
    window
        .get_by_role_and_label(Role::Button, "Glyph A")
        .click();
    window.run();
    click(window, 0, 0);
    press_key(window, Key::M);
    click(window, 0, 0);
    send(window, [Event::Copy]);
}

#[test]
fn a_text_from_another_program_floats_under_the_pointer_and_enter_lays_it() {
    let mut window = window();
    let target = cell_center(&window, 2, 1);
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste("/\\\r\n_".into())],
    );
    assert!(floating(&window));
    assert_eq!(painted(&window), 0, "a paste is only a preview until Enter");
    press_key(&mut window, Key::Enter);
    assert_eq!(char_at(&window, 2, 1), Some('/'));
    assert_eq!(char_at(&window, 3, 1), Some('\\'));
    assert_eq!(char_at(&window, 2, 2), Some('_'));
    assert_eq!(painted(&window), 3);
}

#[test]
fn a_text_from_an_editor_lands_without_an_invisible_margin() {
    let mut window = window();
    let target = cell_center(&window, 2, 1);
    // Line ends of Windows with a last one, a tab, blanks at the end of a line, and a
    // no-break space.
    let text = " \t/\\  \r\n\u{a0}_ \r\n";
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste(text.into())],
    );
    let outline = window
        .state()
        .editor
        .session
        .selection_outline()
        .unwrap()
        .bounds();
    assert_eq!(
        (outline.x, outline.y, outline.w, outline.h),
        (2, 1, 9, 2),
        "the blank margin and the blank last line are not part of the drawing"
    );
    press_key(&mut window, Key::Enter);
    // The slash is on column 8 of its line and the underscore on column 1 of the next.
    assert_eq!(char_at(&window, 9, 1), Some('/'));
    assert_eq!(char_at(&window, 10, 1), Some('\\'));
    assert_eq!(char_at(&window, 2, 2), Some('_'));
    assert_eq!(painted(&window), 3);
}

#[test]
fn a_huge_text_is_cut_to_the_largest_canvas_and_the_status_bar_says_so() {
    let mut window = window();
    let line = "x".repeat(2000);
    let text = vec![line; 2000].join("\n");
    send(&mut window, [Event::Paste(text)]);
    let outline = window
        .state()
        .editor
        .session
        .selection_outline()
        .unwrap()
        .bounds();
    assert_eq!((outline.w, outline.h), (1024, 1024));
    assert!(window.query_by_label("Cut to 1024 × 1024").is_some());
    press_key(&mut window, Key::Enter);
    assert_eq!(painted(&window), 16 * 8, "what the canvas shows of it");
    assert!(window.query_by_label("Cut to 1024 × 1024").is_none());
}

#[test]
fn a_copy_made_here_comes_back_with_its_colours() {
    let mut window = window();
    let session = &mut window.state_mut().editor.session;
    assert!(session.set_brush_color(Well::Glyph, ColorId(14)));
    assert!(session.set_brush_color(Well::Background, ColorId(1)));
    click(&mut window, 0, 0);
    press_key(&mut window, Key::M);
    click(&mut window, 0, 0);
    let copied = copied_texts(&mut window, [Event::Copy]);
    assert_eq!(copied.len(), 1, "one copy command per frame");
    let target = cell_center(&window, 5, 5);
    // A system clipboard may add a line end to what it holds.
    send(
        &mut window,
        [
            Event::PointerMoved(target),
            Event::Paste(copied[0].clone() + "\r\n"),
        ],
    );
    press_key(&mut window, Key::Enter);
    let doc = window.state().editor.session.doc();
    let cel = doc.cel(0, 0).unwrap();
    let (home, pasted) = (cel.get(0, 0).unwrap(), cel.get(5, 5).unwrap());
    assert_eq!(
        home.bg,
        Some(ColorId(1)),
        "the copied cell has its background"
    );
    assert_eq!(
        pasted, home,
        "its glyph, its colour and its background come back"
    );
}

#[test]
fn the_status_bar_says_what_was_lost_until_the_paste_is_laid() {
    let mut window = window();
    send(&mut window, [Event::Paste("/\u{1f600}".into())]);
    assert!(floating(&window));
    assert!(window.query_by_label(NOT_IN_THE_FONT).is_some());
    press_key(&mut window, Key::Enter);
    assert!(window.query_by_label(NOT_IN_THE_FONT).is_none());
}

#[test]
fn a_text_with_nothing_to_draw_is_told_and_floats_nothing() {
    let mut window = window();
    send(&mut window, [Event::Paste(" \t \r\n".into())]);
    assert!(!floating(&window));
    assert!(
        window
            .query_by_label("Nothing to paste from this text")
            .is_some()
    );
}

#[test]
fn in_a_page_the_paste_key_then_the_paste_event_paste_once() {
    let mut window = window();
    copy_an_a(&mut window);
    let before = revision(&window);
    let target = cell_center(&window, 6, 6);
    send(
        &mut window,
        [
            Event::PointerMoved(target),
            ctrl(Key::V),
            Event::Paste("/".into()),
        ],
    );
    assert_eq!(
        revision(&window) - before,
        1,
        "one paste floated, not one for the key and one for the event"
    );
    press_key(&mut window, Key::Enter);
    assert_eq!(char_at(&window, 6, 6), Some('/'));
    assert_eq!(
        count_of(&window, 'A'),
        1,
        "the A is still only where it was"
    );
    assert_eq!(char_at(&window, 0, 0), Some('A'));
}

#[test]
fn in_a_page_cut_keeps_what_it_cut() {
    let mut window = window();
    copy_an_a(&mut window);
    let copied = copied_texts(&mut window, [ctrl(Key::X), Event::Cut]);
    assert_eq!(char_at(&window, 0, 0), None, "the cell is empty");
    assert_eq!(copied.last().map(String::as_str), Some("A"));
    let target = cell_center(&window, 4, 4);
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste("A".into())],
    );
    press_key(&mut window, Key::Enter);
    assert_eq!(char_at(&window, 4, 4), Some('A'));
}

#[test]
fn in_a_page_the_text_tool_types_a_pasted_text() {
    let mut window = window();
    copy_an_a(&mut window);
    press_key(&mut window, Key::T);
    click(&mut window, 1, 1);
    send(&mut window, [ctrl(Key::V), Event::Paste("ab".into())]);
    assert_eq!(char_at(&window, 1, 1), Some('a'));
    assert_eq!(char_at(&window, 2, 1), Some('b'));
    assert!(!floating(&window), "the key did not float the clipboard");
    assert_eq!(painted(&window), 3, "the A and the two letters");
}
