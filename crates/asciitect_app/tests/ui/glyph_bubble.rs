//! Picking a glyph by typing it after C, and the character window driven by the keyboard alone.

use crate::common::*;
use asciitect_text::{CommonText, FontsText, Phrase};
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

/// What the keyboard sends for the character `text`, typed on the key `key`.
fn type_char(window: &mut Window, key: Key, modifiers: Modifiers, text: &str) {
    play_events(window, typed_key(key, Some(key), modifiers, Some(text)));
}

fn bubble_open(window: &Window) -> bool {
    window.state().panels.glyph_bubble.is_open()
}

fn brush_char(window: &Window) -> Option<char> {
    let session = &window.state().editor.session;
    let id = session.brush.glyph?;
    session.doc().font.get(id)?.ch()
}

/// A character the default font has no glyph for.
const ABSENT: char = '漢';

#[test]
fn c_then_hash_picks_the_hash_glyph() {
    let mut window = window();
    assert!(
        window
            .state()
            .editor
            .session
            .doc()
            .font
            .by_char('#')
            .is_some()
    );
    key(&mut window, Key::C);
    assert!(bubble_open(&window));
    assert!(
        window
            .query_by_label(&FontsText::TypeAGlyph.show())
            .is_some()
    );
    type_char(&mut window, Key::Num3, Modifiers::SHIFT, "#");
    assert_eq!(brush_char(&window), Some('#'));
    assert!(!bubble_open(&window));
}

#[test]
fn c_then_a_missing_character_says_so_and_stays_open() {
    let mut window = window();
    let before = window.state().editor.session.brush.glyph;
    assert!(
        window
            .state()
            .editor
            .session
            .doc()
            .font
            .by_char(ABSENT)
            .is_none()
    );
    key(&mut window, Key::C);
    play_events(&mut window, vec![Event::Text(ABSENT.to_string())]);
    assert!(bubble_open(&window));
    assert!(
        window
            .query_by_label(&FontsText::NoGlyphForChar { c: ABSENT }.show())
            .is_some()
    );
    assert_eq!(window.state().editor.session.brush.glyph, before);
    // A glyph that exists still works afterwards, and the message goes with the bubble.
    play_events(&mut window, vec![Event::Text("a".into())]);
    assert_eq!(brush_char(&window), Some('a'));
    assert!(!bubble_open(&window));
}

#[test]
fn c_pressed_again_picks_the_glyph_c() {
    let mut window = window();
    key(&mut window, Key::C);
    type_char(&mut window, Key::C, Modifiers::NONE, "c");
    assert_eq!(brush_char(&window), Some('c'));
    assert!(!bubble_open(&window));
}

#[test]
fn c_arrows_enter_picks_the_highlighted_glyph() {
    let mut window = window();
    let font = window.state().editor.session.doc().font.clone();
    let start = window.state().editor.session.brush.glyph;
    key(&mut window, Key::C);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::ArrowDown);
    assert!(bubble_open(&window), "arrows do not close it");
    key(&mut window, Key::Enter);
    assert!(!bubble_open(&window));
    let index = |id| font.glyph_index(id).unwrap();
    let from = start.map_or(0, index);
    // No shortcut fired: the key cursor did not move, and the glyph is two right, one row down.
    assert!(window.state().editor.key_cursor.at.is_none());
    let now = window.state().editor.session.brush.glyph.unwrap();
    assert_eq!(index(now), from + 2 + 16);
}

#[test]
fn c_escape_changes_nothing() {
    let mut window = window();
    let before = window.state().editor.session.brush.glyph;
    key(&mut window, Key::C);
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::Escape);
    assert!(!bubble_open(&window));
    assert_eq!(window.state().editor.session.brush.glyph, before);
}

#[test]
fn the_glyph_window_works_by_keyboard_only() {
    let mut window = window();
    let before = window.state().editor.session.brush.glyph;
    window.key_press_modifiers(Modifiers::SHIFT, Key::K);
    window.run();
    assert!(window.state().panels.glyph_window.is_open());
    key(&mut window, Key::ArrowRight);
    key(&mut window, Key::Enter);
    let after = window.state().editor.session.brush.glyph;
    assert_ne!(after, before, "Enter chose the highlighted glyph");
    assert!(window.state().editor.key_cursor.at.is_none());
    key(&mut window, Key::ArrowDown);
    key(&mut window, Key::ArrowLeft);
    key(&mut window, Key::Enter);
    assert_ne!(window.state().editor.session.brush.glyph, after);
    key(&mut window, Key::Escape);
    assert!(!window.state().panels.glyph_window.is_open());
}

/// Opens the window by its key and moves its highlight one row down, off the brush glyph.
fn window_with_highlight_moved() -> Window {
    let mut window = window();
    window.key_press_modifiers(Modifiers::SHIFT, Key::K);
    window.run();
    assert!(window.state().panels.glyph_window.is_open());
    key(&mut window, Key::ArrowDown);
    assert!(window.state().panels.glyph_window.highlight().is_some());
    window
}

/// Presses Tab until the close button of the window has the focus.
fn tab_to_close_button(window: &mut Window) {
    let name = CommonText::Close.show();
    for _ in 0..300 {
        key(window, Key::Tab);
        if window
            .query_all_by_label(&name)
            .any(|node| node.is_focused())
        {
            return;
        }
    }
    panic!("Tab never reached the close button");
}

#[test]
fn enter_on_the_focused_close_button_only_closes_the_window() {
    let mut window = window_with_highlight_moved();
    let before = window.state().editor.session.brush.glyph;
    let moved = window.state().panels.glyph_window.highlight();
    tab_to_close_button(&mut window);
    assert_eq!(window.state().panels.glyph_window.highlight(), moved);
    key(&mut window, Key::Enter);
    assert!(!window.state().panels.glyph_window.is_open());
    assert_eq!(window.state().editor.session.brush.glyph, before);
}

#[test]
fn the_keys_of_a_focused_widget_do_not_reach_the_canvas_cursor() {
    let mut window = window_with_highlight_moved();
    tab_to_close_button(&mut window);
    key(&mut window, Key::ArrowRight);
    assert!(window.state().editor.key_cursor.at.is_none());
    key(&mut window, Key::Enter);
    assert!(window.state().editor.key_cursor.at.is_none());
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn after_a_click_in_the_window_it_still_takes_the_arrows() {
    let mut window = window_with_highlight_moved();
    let moved = window.state().panels.glyph_window.highlight();
    // A click on a tab of the window: the window stays open.
    let mut tabs: Vec<_> = window.query_all_by_label("Digits").collect();
    tabs.sort_by(|a, b| a.rect().left().total_cmp(&b.rect().left()));
    tabs.first().expect("the Digits tab").click();
    window.run();
    assert!(window.state().panels.glyph_window.is_open());
    let before = window.state().panels.glyph_window.highlight();
    key(&mut window, Key::ArrowRight);
    assert_ne!(
        window.state().panels.glyph_window.highlight(),
        before,
        "{moved:?}"
    );
}
