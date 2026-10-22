//! The search field of the shortcuts window (F1): it has the focus on opening, filters the rows
//! by name or by key, says so when nothing matches, and moves nothing while it does.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Rect};
use egui_kittest::kittest::{NodeT, Queryable};

const SEARCH: &str = "Search shortcuts";
const NO_MATCH: &str = "No shortcut matches";

fn open_help(window: &mut Window) {
    window.state_mut().perform(Action::Help);
    window.run();
}

fn type_query(window: &mut Window, text: &str) {
    window.event(Event::Text(text.to_owned()));
    window.run();
}

fn rect_of(window: &Window, role: Role, label: &str) -> Rect {
    window.get_by_role_and_label(role, label).rect()
}

#[test]
fn the_search_field_has_the_focus_when_the_window_opens() {
    let mut window = window();
    open_help(&mut window);
    assert!(
        window
            .get_by_role_and_label(Role::TextInput, SEARCH)
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn typing_keeps_the_rows_that_match_by_name_or_by_key() {
    let mut window = window();
    open_help(&mut window);
    window.get_by_role_and_label(Role::Label, "Undo");
    window.get_by_role_and_label(Role::Label, "Save");
    type_query(&mut window, "UNDO");
    window.get_by_role_and_label(Role::Label, "Undo");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Save")
            .is_none()
    );
    assert!(window.query_by_label(NO_MATCH).is_none());
}

#[test]
fn the_keys_are_searched_with_plus_and_spaces() {
    let mut window = window();
    open_help(&mut window);
    type_query(&mut window, "ctrl + z");
    window.get_by_role_and_label(Role::Label, "Ctrl+Z");
    window.get_by_role_and_label(Role::Label, "Undo");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Save")
            .is_none()
    );
}

#[test]
fn a_query_that_matches_nothing_says_so_and_keeps_the_credits() {
    let mut window = window();
    open_help(&mut window);
    type_query(&mut window, "zzzzqq");
    window.get_by_label(NO_MATCH);
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Undo")
            .is_none()
    );
    window.get_by_label("Credits");
}

#[test]
fn filtering_moves_neither_the_field_nor_the_close_button() {
    for query in ["undo", "zzzzqq", "ctrl+shift+s"] {
        let mut window = window();
        open_help(&mut window);
        let field = rect_of(&window, Role::TextInput, SEARCH);
        let close = rect_of(&window, Role::Button, "Close");
        let version = window
            .get_by_label_contains(concat!("Asciitect ", env!("CARGO_PKG_VERSION")))
            .rect();
        type_query(&mut window, query);
        for _ in 0..3 {
            window.step();
        }
        assert_eq!(rect_of(&window, Role::TextInput, SEARCH), field, "{query}");
        assert_eq!(rect_of(&window, Role::Button, "Close"), close, "{query}");
        let version_now = window
            .get_by_label_contains(concat!("Asciitect ", env!("CARGO_PKG_VERSION")))
            .rect();
        assert_eq!(version_now, version, "{query}");
    }
}

#[test]
fn closing_and_opening_again_starts_with_an_empty_field() {
    let mut window = window();
    open_help(&mut window);
    type_query(&mut window, "undo");
    window.key_press(eframe::egui::Key::Escape);
    window.run();
    open_help(&mut window);
    window.get_by_role_and_label(Role::Label, "Save");
}
