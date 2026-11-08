//! Drawing with the keyboard: the arrows move a cell cursor, Enter presses the left button on it
//! and Enter again releases it, Shift+Enter does the same with the right button.

use crate::common::*;
use asciitect_core::{Button, Tool};
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn shifted(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::SHIFT, key);
    window.run();
}

/// The mouse rests over cell (`x`, `y`), then a key puts the cursor there: the first step
/// starts at the mouse and goes nowhere.
fn cursor_at(window: &mut Window, x: i32, y: i32) {
    let pos = cell_center(window, x, y);
    send(window, [Event::PointerMoved(pos)]);
    key(window, Key::ArrowDown);
    assert_eq!(window.state().editor.key_cursor.at, Some((x, y)));
}

fn with_tool(tool: Tool) -> Window {
    let mut window = window();
    window.state_mut().editor.session.tool = tool;
    window.run();
    window
}

#[test]
fn enter_arrows_enter_draws_a_rectangle() {
    let mut window = with_tool(Tool::Rect);
    cursor_at(&mut window, 2, 2);
    key(&mut window, Key::Enter);
    for _ in 0..3 {
        key(&mut window, Key::ArrowRight);
    }
    for _ in 0..2 {
        key(&mut window, Key::ArrowDown);
    }
    assert_eq!(window.state().editor.key_cursor.at, Some((5, 4)));
    key(&mut window, Key::Enter);
    assert_eq!(painted(&window), 10, "the border of a 4 x 3 rectangle");
    for (x, y) in [(2, 2), (5, 2), (2, 4), (5, 4), (3, 2), (4, 4)] {
        assert!(char_at(&window, x, y).is_some(), "({x}, {y})");
    }
    assert!(char_at(&window, 3, 3).is_none(), "the inside stays empty");
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn fill_acts_on_the_first_enter() {
    let mut window = with_tool(Tool::Fill);
    cursor_at(&mut window, 4, 4);
    key(&mut window, Key::Enter);
    assert!(painted(&window) > 0, "the fill painted");
    let editor = &window.state().editor;
    assert_eq!(editor.session.gesture_button(), None);
    assert_eq!(editor.key_cursor.pressed, None, "nothing stays held");
}

#[test]
fn shift_enter_uses_the_right_button() {
    let mut window = with_tool(Tool::Pencil);
    cursor_at(&mut window, 1, 1);
    shifted(&mut window, Key::Enter);
    assert_eq!(
        window.state().editor.session.gesture_button(),
        Some(Button::Right)
    );
    shifted(&mut window, Key::Enter);
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn escape_cancels_a_held_press() {
    let mut window = with_tool(Tool::Pencil);
    cursor_at(&mut window, 1, 1);
    key(&mut window, Key::Enter);
    assert_eq!(
        window.state().editor.session.gesture_button(),
        Some(Button::Left)
    );
    key(&mut window, Key::Escape);
    let editor = &window.state().editor;
    assert_eq!(editor.session.gesture_button(), None);
    assert_eq!(editor.key_cursor.pressed, None);
}

#[test]
fn a_held_press_draws_as_the_cursor_moves() {
    let mut window = with_tool(Tool::Pencil);
    cursor_at(&mut window, 1, 1);
    key(&mut window, Key::Enter);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::Enter);
    assert_eq!(painted(&window), 3);
}

#[test]
fn a_mouse_press_releases_the_key_press() {
    let mut window = with_tool(Tool::Rect);
    cursor_at(&mut window, 1, 1);
    key(&mut window, Key::Enter);
    assert!(window.state().editor.key_cursor.pressed.is_some());
    click(&mut window, 6, 5);
    let editor = &window.state().editor;
    assert_eq!(editor.key_cursor.pressed, None);
    assert_eq!(editor.key_cursor.at, None, "the mouse has the canvas");
    assert_eq!(editor.session.gesture_button(), None);
}

#[test]
fn enter_with_text_places_the_caret_then_typing_writes() {
    let mut window = with_tool(Tool::Text);
    let pos = cell_center(&window, 1, 1);
    send(&mut window, [Event::PointerMoved(pos)]);
    key(&mut window, Key::Enter);
    assert!(window.state().editor.session.text_cursor().is_some());
    play_events(&mut window, vec![Event::Text("h".into())]);
    play_events(&mut window, vec![Event::Text("i".into())]);
    assert_eq!(char_at(&window, 1, 1), Some('h'));
    assert_eq!(char_at(&window, 2, 1), Some('i'));
}

#[test]
fn the_view_follows_the_cursor() {
    let mut window = window();
    {
        let editor = &mut window.state_mut().editor;
        editor.view.zoom = 20.0;
        editor.view.pan = Default::default();
        editor.key_cursor.at = Some((8, 4));
    }
    window.run();
    shifted(&mut window, Key::ArrowRight);
    assert_eq!(window.state().editor.key_cursor.at, Some((15, 4)));
    let area = window.get_by_label("Canvas").rect();
    let cell = cell_rect(&window, 15, 4);
    assert!(area.contains_rect(cell), "{cell:?} is outside {area:?}");
}

#[test]
fn the_text_caret_is_the_cell_cursor() {
    let mut window = with_tool(Tool::Text);
    cursor_at(&mut window, 1, 1);
    key(&mut window, Key::Enter);
    assert!(window.state().editor.session.accepts_text());
    assert_eq!(window.state().editor.key_cursor.at, Some((1, 1)));
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowDown);
    let editor = &window.state().editor;
    let caret = editor.session.text_cursor().expect("a caret");
    assert_eq!((caret.x, caret.y), (3, 2));
    assert_eq!(
        editor.key_cursor.at,
        Some((3, 2)),
        "one cursor: it follows the caret"
    );
}

#[test]
fn arrows_extend_a_held_press_on_a_selection_instead_of_nudging_it() {
    let mut window = with_tool(Tool::Select);
    drag(&mut window, &[(2, 2), (4, 3)]);
    let bounds = |window: &Window| window.state().editor.session.selection().unwrap().bounds();
    let before = bounds(&window);
    // A press inside the selection holds it to move it.
    window.state_mut().editor.key_cursor.at = Some((3, 2));
    window.run();
    key(&mut window, Key::Enter);
    assert!(window.state().editor.key_cursor.pressed.is_some());
    key(&mut window, Key::ArrowRight);
    assert_eq!(window.state().editor.key_cursor.at, Some((4, 2)));
    assert_eq!(
        bounds(&window).x,
        before.x,
        "the arrow went to the gesture, it did not nudge the selection"
    );
}

#[test]
fn the_cursor_comes_back_into_a_smaller_drawing() {
    let mut window = window();
    window.state_mut().editor.key_cursor.at = Some((14, 7));
    window.run();
    window
        .state_mut()
        .editor
        .session
        .resize_canvas(8, 4, asciitect_core::Anchor::TOP_LEFT)
        .unwrap();
    window.run();
    assert_eq!(window.state().editor.key_cursor.at, Some((7, 3)));
}
