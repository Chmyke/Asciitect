mod common;

use asciitect_core::Tool;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn tool(window: &Window) -> Tool {
    window.state().editor.session.tool
}

#[test]
fn tool_buttons_and_keys_choose_the_tool() {
    let mut window = window();
    press(&mut window, "Eraser");
    assert_eq!(tool(&window), Tool::Eraser);
    press(&mut window, "Rectangle");
    assert_eq!(tool(&window), Tool::Rect);
    key(&mut window, Key::G);
    assert_eq!(tool(&window), Tool::Fill);
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil);
}

#[test]
fn undo_and_redo_work_from_buttons_and_keys() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "Undo");
    assert_eq!(painted(&window), 0);
    ctrl(&mut window, Key::Y);
    assert_eq!(painted(&window), 1);
    ctrl(&mut window, Key::Z);
    assert_eq!(painted(&window), 0);
    press(&mut window, "Redo");
    assert_eq!(painted(&window), 1);
}

#[test]
fn typed_text_goes_to_the_canvas_not_to_the_shortcuts() {
    let mut window = window();
    key(&mut window, Key::T);
    click(&mut window, 1, 1);
    // A real key press sends both the key and the character it types.
    window.key_press(Key::B);
    send(&mut window, [Event::Text("b".into())]);
    assert_eq!(
        tool(&window),
        Tool::Text,
        "B typed a letter, it did not pick the pencil"
    );
    assert_eq!(char_at(&window, 1, 1), Some('b'));
    key(&mut window, Key::Enter);
    let cursor = window.state().editor.session.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (1, 2));
    key(&mut window, Key::Escape);
    assert!(!window.state().editor.session.accepts_text());
    key(&mut window, Key::B);
    assert_eq!(
        tool(&window),
        Tool::Pencil,
        "after Escape, keys are shortcuts again"
    );
}

#[test]
fn copy_and_paste_follow_the_pointer() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    send(&mut window, [Event::Copy]);
    let target = cell_center(&window, 5, 3);
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste(String::new())],
    );
    assert_eq!(
        char_at(&window, 6, 4),
        Some('#'),
        "the copy lands under the pointer"
    );
    assert_eq!(painted(&window), 2);
}

#[test]
fn delete_and_escape_act_on_the_selection() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    key(&mut window, Key::Delete);
    assert_eq!(painted(&window), 0);
    assert!(window.state().editor.session.selection().is_some());
    key(&mut window, Key::Escape);
    assert!(window.state().editor.session.selection().is_none());
}

#[test]
fn the_zoom_follows_its_buttons_and_keys() {
    let mut window = window();
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, fitted + 1);
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, fitted);
    key(&mut window, Key::Equals);
    press(&mut window, "Fit to window");
    assert_eq!(window.state().editor.view.zoom, fitted);
}

#[test]
fn the_status_bar_shows_the_size_and_the_cell_under_the_pointer() {
    let mut window = window();
    window.get_by_label("16 × 8 cells");
    let pos = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    window.get_by_label("3, 2");
}
