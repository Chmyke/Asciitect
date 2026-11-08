//! A whole drawing made with the keyboard alone: no pointer event is ever sent.

use crate::common::*;
use asciitect_core::ColorId;
use eframe::egui::{Key, Modifiers};

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn shifted(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::SHIFT, key);
    window.run();
}

/// A press of a key of the top row, by its position, with the sign it types.
fn digit(window: &mut Window, key: Key, shift: bool, text: &str) {
    let modifiers = if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::NONE
    };
    play_events(window, typed_key(key, Some(key), modifiers, Some(text)));
}

#[test]
fn a_drawing_made_without_the_mouse() {
    let mut window = window();
    key(&mut window, Key::U); // the Rectangle tool
    key(&mut window, Key::C); // the glyph bubble...
    digit(&mut window, Key::Num3, true, "#"); // ...and the glyph typed in it
    digit(&mut window, Key::Num2, false, "2"); // glyph colour 2
    digit(&mut window, Key::Num3, true, "#"); // background colour 3
    // The first arrow lands in the middle: two far steps reach the corner, two small ones (1, 1).
    shifted(&mut window, Key::ArrowLeft);
    shifted(&mut window, Key::ArrowUp);
    for _ in 0..2 {
        shifted(&mut window, Key::ArrowLeft);
        shifted(&mut window, Key::ArrowUp);
    }
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowDown);
    assert_eq!(window.state().editor.key_cursor.at, Some((1, 1)));
    key(&mut window, Key::Enter);
    for _ in 0..4 {
        key(&mut window, Key::ArrowRight);
    }
    for _ in 0..2 {
        key(&mut window, Key::ArrowDown);
    }
    key(&mut window, Key::Enter);
    key(&mut window, Key::N);

    let session = &window.state().editor.session;
    assert_eq!(session.doc().frames().len(), 2);
    assert_eq!(session.frame(), 1);
    let doc = session.doc();
    let cel = doc.cel(0, 0).unwrap();
    let hash = doc.font.by_char('#').unwrap();
    for x in 1..=5 {
        for y in 1..=3 {
            let cell = cel.get(x, y).unwrap();
            if x == 1 || x == 5 || y == 1 || y == 3 {
                let ink = cell.ink.unwrap_or_else(|| panic!("({x}, {y}) is drawn"));
                assert_eq!(ink.glyph, hash, "({x}, {y})");
                assert_eq!(ink.fg, ColorId(1), "({x}, {y})");
                assert_eq!(cell.bg, Some(ColorId(2)), "({x}, {y})");
            } else {
                assert!(cell.is_empty(), "({x}, {y}) is inside and stays empty");
            }
        }
    }
}
