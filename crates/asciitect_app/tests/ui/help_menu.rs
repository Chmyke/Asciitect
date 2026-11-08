//! The help menu under the "?" button: the keyboard alone opens it, moves in it, chooses and
//! closes it (rule of the menus, 2026-11-08); the mouse does the same; the website entry asks
//! for the program's page.

use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::help_menu::WEBSITE;
use asciitect_app::shortcuts::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, OutputCommand, vec2};
use egui_kittest::kittest::Queryable;

fn press_key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn menu_open(window: &Window) -> bool {
    matches!(window.state().dialog, Some(Dialog::HelpMenu { .. }))
}

#[test]
fn f1_opens_the_menu_the_arrows_move_and_enter_chooses() {
    let mut window = window();
    press_key(&mut window, Key::F1);
    assert!(menu_open(&window), "F1 opens the menu");
    // Down once: the second entry, What's new.
    press_key(&mut window, Key::ArrowDown);
    press_key(&mut window, Key::Enter);
    assert!(matches!(window.state().dialog, Some(Dialog::WhatsNew)));
    window.get_by_label_contains(asciitect_text::releases()[0].version);
}

#[test]
fn the_arrows_go_round_and_the_entries_reach_every_window() {
    let cases = [
        (vec![], Dialog::help()),
        (vec![Key::ArrowUp], Dialog::About),
        (
            vec![
                Key::ArrowDown,
                Key::ArrowDown,
                Key::ArrowDown,
                Key::ArrowDown,
            ],
            Dialog::help(),
        ),
    ];
    for (moves, expected) in cases {
        let mut window = window();
        press_key(&mut window, Key::F1);
        for key in &moves {
            press_key(&mut window, *key);
        }
        press_key(&mut window, Key::Enter);
        assert_eq!(
            std::mem::discriminant(window.state().dialog.as_ref().unwrap()),
            std::mem::discriminant(&expected),
            "{moves:?}"
        );
    }
}

#[test]
fn escape_or_f1_again_closes_the_menu_and_nothing_else_happens() {
    for closing in [Key::Escape, Key::F1] {
        let mut window = window();
        press_key(&mut window, Key::F1);
        press_key(&mut window, closing);
        assert!(window.state().dialog.is_none(), "{closing:?} closes it");
        assert!(!window.state().editor.is_modified());
    }
}

#[test]
fn the_tools_wait_while_the_menu_is_open() {
    let mut window = window();
    let before = window.state().editor.session.tool;
    press_key(&mut window, Key::F1);
    // E is the eraser's key: the menu takes the keyboard.
    press_key(&mut window, Key::E);
    assert!(menu_open(&window));
    assert_eq!(window.state().editor.session.tool, before);
}

#[test]
fn the_question_mark_button_opens_the_menu_under_it_and_a_click_chooses() {
    let mut window = window();
    let button = window
        .get_by_role_and_label(Role::Button, &Action::Help.label())
        .rect();
    press(&mut window, &Action::Help.label());
    assert!(menu_open(&window));
    let entry = window.get_by_label(&Action::About.label()).rect();
    assert!(
        entry.top() >= button.bottom(),
        "the menu opens under the button"
    );
    assert!(
        window.ctx.content_rect().contains_rect(entry),
        "and stays in the window"
    );
    window.get_by_label(&Action::About.label()).click();
    window.run();
    assert!(matches!(window.state().dialog, Some(Dialog::About)));
}

#[test]
fn the_question_mark_is_the_rightmost_button_even_in_the_smallest_window() {
    let size = vec2(
        asciitect_app::layout::MIN_WINDOW[0],
        asciitect_app::layout::MIN_WINDOW[1],
    );
    let window = window_at(size);
    let help = window
        .get_by_role_and_label(Role::Button, &Action::Help.label())
        .rect();
    let settings = window
        .get_by_role_and_label(Role::Button, &Action::Settings.label())
        .rect();
    assert!(help.left() >= settings.right(), "after the gear");
    assert!(help.right() <= size.x, "inside the window");
}

#[test]
fn the_website_entry_asks_for_the_program_s_page() {
    let mut window = window();
    press_key(&mut window, Key::F1);
    press_key(&mut window, Key::ArrowDown);
    press_key(&mut window, Key::ArrowDown);
    // The press alone, in one frame: the output kept is that frame's.
    window.event(eframe::egui::Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    });
    window.step();
    let asked = window
        .output()
        .platform_output
        .commands
        .iter()
        .any(|command| matches!(command, OutputCommand::OpenUrl(open) if open.url == WEBSITE));
    assert!(asked, "the page is asked for");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_key_given_to_an_entry_reaches_it_directly() {
    let mut window = window();
    asciitect_app::shortcuts::assign(
        Action::WhatsNew,
        0,
        Some(asciitect_app::shortcuts::Binding::Key {
            key: Key::F10,
            command: false,
            shift: false,
        }),
    )
    .unwrap();
    press_key(&mut window, Key::F10);
    assert!(matches!(window.state().dialog, Some(Dialog::WhatsNew)));
    asciitect_app::shortcuts::assign(Action::WhatsNew, 0, None).unwrap();
}
