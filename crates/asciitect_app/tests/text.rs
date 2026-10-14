mod common;

use common::*;
use eframe::egui::{Event, Key};

#[test]
fn external_multiline_text_pastes_at_the_text_cursor_as_one_edit() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 1, 1);
    send(&mut window, [Event::Paste("AB\r\nC\u{1f642}D".into())]);
    assert_eq!(char_at(&window, 1, 1), Some('A'));
    assert_eq!(char_at(&window, 2, 1), Some('B'));
    assert_eq!(char_at(&window, 1, 2), Some('C'));
    assert_eq!(char_at(&window, 2, 2), Some('D'));
    window.state_mut().editor.session.undo();
    assert_eq!(painted(&window), 0, "a pasted block undoes in one step");
}

#[test]
fn arrow_keys_move_the_text_cursor_without_switching_tools() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 2, 1);
    send(&mut window, [Event::Text("AB".into())]);
    window.key_press(Key::ArrowLeft);
    window.run();
    send(&mut window, [Event::Text("C".into())]);
    assert_eq!(char_at(&window, 3, 1), Some('C'));
    assert_eq!(char_at(&window, 4, 1), None);
}

#[test]
fn home_end_and_vertical_arrows_navigate_existing_text() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 2, 1);
    send(&mut window, [Event::Paste("ABC\nDE".into())]);
    window.key_press(Key::ArrowUp);
    window.key_press(Key::Home);
    window.run();
    send(&mut window, [Event::Text("X".into())]);
    assert_eq!(char_at(&window, 2, 1), Some('X'));
    window.key_press(Key::End);
    window.run();
    send(&mut window, [Event::Text("Y".into())]);
    assert_eq!(char_at(&window, 5, 1), Some('Y'));
    window.key_press(Key::ArrowDown);
    window.key_press(Key::Home);
    window.run();
    send(&mut window, [Event::Text("Z".into())]);
    assert_eq!(char_at(&window, 2, 2), Some('Z'));
}

#[test]
fn backspace_erases_the_letter_before_the_cursor_and_the_right_arrow_steps_over_one() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 2, 1);
    send(&mut window, [Event::Text("AB".into())]);
    window.key_press(Key::Backspace);
    window.run();
    assert_eq!(char_at(&window, 3, 1), None, "B is gone");
    window.key_press(Key::ArrowLeft);
    window.key_press(Key::ArrowRight);
    window.run();
    send(&mut window, [Event::Text("C".into())]);
    assert_eq!(char_at(&window, 2, 1), Some('A'));
    assert_eq!(char_at(&window, 3, 1), Some('C'));
}
