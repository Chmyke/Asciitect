//! The menu of the selection: a right-click with the Select tool opens it where the pointer is;
//! the keyboard alone opens it, moves in it, chooses and closes it (rule of the menus,
//! 2026-11-08); its entries act on the selection.

use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::shortcuts::Action;
use eframe::egui::{Key, Modifiers};

fn menu_open(window: &Window) -> bool {
    matches!(window.state().dialog, Some(Dialog::SelectionMenu { .. }))
}

fn press_key(window: &mut Window, modifiers: Modifiers, key: Key) {
    window.key_press_modifiers(modifiers, key);
    window.run();
}

/// A window with the Select tool and a selection of the cells (1, 1) to (2, 2).
fn selected() -> Window {
    let mut window = window();
    window.state_mut().perform(Action::Select);
    window.run();
    drag(&mut window, &[(1, 1), (2, 2)]);
    assert!(window.state().editor.session.selection().is_some());
    window
}

#[test]
fn a_right_click_with_select_opens_the_menu_and_erases_nothing() {
    let mut window = window();
    // A cell to erase, if the right button went on erasing.
    click(&mut window, 1, 1);
    window.state_mut().perform(Action::Select);
    window.run();
    drag(&mut window, &[(1, 1), (2, 2)]);
    right_click(&mut window, 1, 1);
    assert!(menu_open(&window), "the right button opens the menu");
    let cell = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(1, 1);
    assert!(!cell.unwrap().is_empty(), "and erases nothing");
    press_key(&mut window, Modifiers::NONE, Key::Escape);
    assert!(!menu_open(&window), "Escape closes it");
    assert!(
        window.state().editor.session.selection().is_some(),
        "and keeps the selection"
    );
}

#[test]
fn the_keyboard_opens_the_menu_moves_chooses_and_closes_it() {
    let mut window = selected();
    press_key(&mut window, Modifiers::SHIFT, Key::F10);
    assert!(menu_open(&window), "Shift+F10 opens it");
    press_key(&mut window, Modifiers::SHIFT, Key::F10);
    assert!(!menu_open(&window), "and closes it");
    press_key(&mut window, Modifiers::SHIFT, Key::F10);
    // Up from the first entry goes round to the last: Rotate left.
    press_key(&mut window, Modifiers::NONE, Key::ArrowUp);
    // Down twice from there: Deselect, then Reselect; up once: Deselect.
    press_key(&mut window, Modifiers::NONE, Key::ArrowDown);
    press_key(&mut window, Modifiers::NONE, Key::ArrowDown);
    press_key(&mut window, Modifiers::NONE, Key::ArrowUp);
    press_key(&mut window, Modifiers::NONE, Key::Enter);
    assert!(!menu_open(&window), "Enter chooses and closes");
    assert!(
        window.state().editor.session.selection().is_none(),
        "Deselect"
    );
}

#[test]
fn layer_via_copy_from_the_menu_makes_a_layer_above() {
    let mut window = selected();
    press_key(&mut window, Modifiers::SHIFT, Key::F10);
    // Deselect, Reselect, Invert, Cut, Copy, Delete, Fill, Layer via copy.
    for _ in 0..7 {
        press_key(&mut window, Modifiers::NONE, Key::ArrowDown);
    }
    press_key(&mut window, Modifiers::NONE, Key::Enter);
    let session = &window.state().editor.session;
    assert_eq!(session.doc().layers().len(), 2);
    assert_eq!(session.layer(), 1);
}

#[test]
fn ctrl_d_deselects_and_ctrl_shift_d_reselects() {
    let mut window = selected();
    let made = window.state().editor.session.selection().cloned();
    press_key(&mut window, Modifiers::COMMAND, Key::D);
    assert!(window.state().editor.session.selection().is_none());
    press_key(&mut window, Modifiers::COMMAND | Modifiers::SHIFT, Key::D);
    assert_eq!(window.state().editor.session.selection().cloned(), made);
}
