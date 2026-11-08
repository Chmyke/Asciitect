//! The same shortcuts on a QWERTY and on an AZERTY keyboard, simulated by the events each sends.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use eframe::egui::{Key, Modifiers};

#[test]
fn on_azerty_the_top_row_is_by_position_and_a_sign_by_its_character() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    // The key 6 types `-`: it chooses a colour (Task 4 performs it), and never zooms out.
    play_events(
        &mut window,
        typed_key(Key::Minus, Some(Key::Num6), Modifiers::NONE, Some("-")),
    );
    assert_eq!(window.state().editor.view.zoom, zoom, "not the zoom");
    // The minus of the keypad has no position on the top row: it zooms out.
    play_events(
        &mut window,
        typed_key(Key::Minus, None, Modifiers::NONE, Some("-")),
    );
    assert!(window.state().editor.view.zoom < zoom);
}

#[test]
fn on_qwerty_shift_3_is_not_the_grid_and_shift_period_is_not_the_next_frame() {
    let mut window = window();
    // Not a toggle of the grid: the grid has no sign key.
    let keyboard = asciitect_app::shortcuts::Keyboard::DESKTOP;
    let events = typed_key(Key::Num3, Some(Key::Num3), Modifiers::SHIFT, Some("#"));
    let hits = keyboard.hits(&events);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].action, Action::BackgroundColor3);
    let events = typed_key(Key::Period, Some(Key::Period), Modifiers::SHIFT, Some(">"));
    assert_eq!(keyboard.hits(&events)[0].action, Action::NextColor);
    play_events(&mut window, events);
    assert_eq!(window.state().editor.session.frame(), 0, "no frame step");
}
