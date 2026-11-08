//! The shortcut editor: a slot is clicked, the next key is its key, Escape cancels, Backspace
//! empties, a taken key is offered with "Use it here", the filters count, one action or all of
//! them are reset, and a page refuses what the browser keeps.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::shortcuts::{Action, Binding, is_default};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

const SEARCH: &str = "Search an action or a key";

fn open(window: &mut Window) {
    window.state_mut().perform(Action::CustomizeShortcuts);
    window.run();
}

fn is_open(window: &Window) -> bool {
    matches!(window.state().dialog, Some(Dialog::Shortcuts(_)))
}

fn search(window: &mut Window, query: &str) {
    window.event(Event::Text(query.to_owned()));
    window.run();
}

/// Clicks the slot (0 = Key, 1 = Other key) of `name`, the row being on screen.
fn click_slot(window: &mut Window, name: &str, slot: usize) {
    let column = if slot == 0 { "Key" } else { "Other key" };
    window
        .get_by_role_and_label(Role::Button, &format!("{name}: {column}"))
        .click();
    window.run();
}

fn press(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn press_with(window: &mut Window, modifiers: Modifiers, key: Key) {
    window.key_press_modifiers(modifiers, key);
    window.run();
}

fn key_of(action: Action, slot: usize) -> Key {
    match action.keys()[slot] {
        Some(Binding::Key { key, .. }) => key,
        other => panic!("{action:?} slot {slot} holds {other:?}"),
    }
}

fn plain(key: Key) -> Option<Binding> {
    Some(Binding::Key {
        key,
        command: false,
        shift: false,
    })
}

fn chip_count(window: &Window, name: &str) -> String {
    window
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

#[test]
fn the_action_and_the_settings_button_open_the_editor() {
    let mut window = window();
    assert!(!is_open(&window));
    open(&mut window);
    assert!(is_open(&window));
    press(&mut window, Key::Escape);
    assert!(!is_open(&window));
    window.state_mut().perform(Action::Settings);
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Customize shortcuts…")
        .click();
    window.run();
    assert!(is_open(&window));
}

#[test]
fn the_search_field_has_the_focus_when_the_editor_opens() {
    let mut window = window();
    open(&mut window);
    assert!(
        window
            .get_by_role_and_label(Role::TextInput, SEARCH)
            .accesskit_node()
            .is_focused()
    );
}

#[test]
fn clicking_a_key_then_pressing_one_changes_it() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    click_slot(&mut window, "Pencil", 1);
    // Nothing changes by waiting, nor by a modifier alone.
    assert_eq!(Action::Pencil.keys(), was);
    press(&mut window, Key::F9);
    assert_eq!(Action::Pencil.keys(), [was[0], plain(Key::F9)]);
    assert!(!is_default(Action::Pencil));
    assert!(is_open(&window));
    // The new key works in the window at once.
    press(&mut window, Key::Escape);
    window.state_mut().perform(Action::Eraser);
    window.key_press(Key::F9);
    window.run();
    assert_eq!(
        window.state().editor.session.tool,
        asciitect_core::Tool::Pencil
    );
}

#[test]
fn a_changed_key_is_kept_for_the_preferences() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::F9);
    let kept = asciitect_app::shortcuts::overrides();
    assert_eq!(kept.0.len(), 1);
    assert_eq!(kept.0[0].0, Action::Pencil);
}

#[test]
fn escape_cancels_backspace_clears() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::Escape);
    assert_eq!(Action::Pencil.keys(), was);
    assert!(
        is_open(&window),
        "Escape cancels the capture, not the window"
    );
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::Backspace);
    assert_eq!(Action::Pencil.keys(), [None, was[1]]);
    assert!(is_open(&window));
    // Idle, Escape closes the window.
    press(&mut window, Key::Escape);
    assert!(!is_open(&window));
}

#[test]
fn alt_and_tab_are_refused_with_a_message_and_the_slot_keeps_waiting() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    click_slot(&mut window, "Pencil", 0);
    press_with(
        &mut window,
        Modifiers {
            alt: true,
            ..Modifiers::NONE
        },
        Key::G,
    );
    window.get_by_label("Alt can't be used in shortcuts.");
    press(&mut window, Key::Tab);
    window.get_by_label("Tab can't be a shortcut.");
    assert_eq!(Action::Pencil.keys(), was);
    // Still waiting: the next key is taken.
    press(&mut window, Key::F9);
    assert_eq!(Action::Pencil.keys()[0], plain(Key::F9));
    assert!(window.query_by_label("Tab can't be a shortcut.").is_none());
}

#[test]
fn a_taken_key_offers_use_it_here_and_cancel() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    let fill = Action::Fill.keys();
    click_slot(&mut window, "Pencil", 1);
    press(&mut window, key_of(Action::Fill, 0));
    // Nothing changed yet.
    assert_eq!(Action::Pencil.keys(), was);
    assert_eq!(Action::Fill.keys(), fill);
    window.get_by_role_and_label(
        Role::Label,
        &format!(
            "{} is used by Fill.",
            asciitect_app::shortcuts::describe(fill[0].unwrap())
        ),
    );
    window.get_by_role_and_label(Role::Button, "Use it here");
    window.get_by_role_and_label(Role::Button, "Cancel").click();
    window.run();
    assert_eq!(Action::Pencil.keys(), was);
    assert_eq!(Action::Fill.keys(), fill);
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Use it here")
            .is_none()
    );
    assert!(is_open(&window));
}

#[test]
fn escape_cancels_the_offer_without_closing_the_window() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    click_slot(&mut window, "Pencil", 1);
    press(&mut window, key_of(Action::Fill, 0));
    window.get_by_role_and_label(Role::Button, "Use it here");
    press(&mut window, Key::Escape);
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Use it here")
            .is_none()
    );
    assert!(is_open(&window));
}

#[test]
fn use_it_here_leaves_the_holder_without_the_key() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let fill = Action::Fill.keys();
    click_slot(&mut window, "Pencil", 1);
    press(&mut window, key_of(Action::Fill, 0));
    window
        .get_by_role_and_label(Role::Button, "Use it here")
        .click();
    window.run();
    assert_eq!(Action::Pencil.keys()[1], fill[0]);
    assert_eq!(Action::Fill.keys(), [None, fill[1]]);
    assert!(
        window
            .query_by_role_and_label(Role::Button, "Use it here")
            .is_none()
    );
}

#[test]
fn the_offer_is_taken_with_the_keyboard_alone() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let fill = Action::Fill.keys();
    click_slot(&mut window, "Pencil", 1);
    press(&mut window, key_of(Action::Fill, 0));
    // "Use it here" has the focus: Enter takes the key.
    press(&mut window, Key::Enter);
    assert_eq!(Action::Pencil.keys()[1], fill[0]);
    assert_eq!(Action::Fill.keys()[0], None);
}

#[test]
fn a_shift_variant_of_a_cursor_key_counts_as_taken() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    click_slot(&mut window, "Pencil", 1);
    press_with(&mut window, Modifiers::SHIFT, Key::ArrowRight);
    assert_eq!(Action::Pencil.keys(), was);
    window.get_by_role_and_label(
        Role::Label,
        "Shift+→ comes with Cursor right (→). Using it here removes → from Cursor right.",
    );
    window
        .get_by_role_and_label(Role::Button, "Use it here")
        .click();
    window.run();
    assert_eq!(
        Action::Pencil.keys()[1],
        Some(Binding::Key {
            key: Key::ArrowRight,
            command: false,
            shift: true
        })
    );
    // The holder loses the key whose Shift variant was taken: no key means no variant.
    assert_eq!(Action::CursorRight.keys()[0], None);
}

#[test]
fn filters_count_changed_and_no_key() {
    let mut window = window();
    open(&mut window);
    let without = asciitect_app::shortcuts::Keyboard::DESKTOP
        .actions()
        .filter(|action| action.keys() == [None, None])
        .count();
    assert!(without > 0, "some action comes without a key");
    assert_eq!(chip_count(&window, "Changed"), "0");
    assert_eq!(chip_count(&window, "No key"), without.to_string());
    search(&mut window, "pencil");
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::Backspace);
    // Pencil keeps its other key, if it has one: it is changed, and maybe without a key.
    assert_eq!(chip_count(&window, "Changed"), "1");
    // The filter keeps what changed: the search of the field is cleared first.
    window
        .get_by_role_and_label(Role::Button, "Changed")
        .click();
    window.run();
    window.get_by_role_and_label(Role::Label, "Pencil");
    window.get_by_role_and_label(Role::Button, "All").click();
    window.run();
    window.get_by_role_and_label(Role::Label, "Pencil");
}

#[test]
fn the_changed_filter_lists_only_the_changed_actions() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::F9);
    // Clear the query: select all of it, type nothing over it.
    window
        .get_by_role_and_label(Role::TextInput, SEARCH)
        .click();
    window.run();
    press_with(&mut window, Modifiers::COMMAND, Key::A);
    press(&mut window, Key::Backspace);
    window
        .get_by_role_and_label(Role::Button, "Changed")
        .click();
    window.run();
    window.get_by_role_and_label(Role::Label, "Pencil");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Eraser")
            .is_none()
    );
    window.get_by_role_and_label(Role::Button, "No key").click();
    window.run();
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Pencil")
            .is_none()
    );
}

#[test]
fn reset_one_and_reset_all() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "pencil");
    let was = Action::Pencil.keys();
    // Greyed while the keys are the default ones.
    assert!(
        window
            .get_by_role_and_label(Role::Button, "Reset: Pencil")
            .accesskit_node()
            .is_disabled()
    );
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::F9);
    assert_ne!(Action::Pencil.keys(), was);
    window
        .get_by_role_and_label(Role::Button, "Reset: Pencil")
        .click();
    window.run();
    assert_eq!(Action::Pencil.keys(), was);
    // All of them: Cancel keeps, Reset restores.
    click_slot(&mut window, "Pencil", 0);
    press(&mut window, Key::F9);
    window
        .get_by_role_and_label(Role::Button, "Reset all")
        .click();
    window.run();
    window.get_by_label("Reset every shortcut?");
    assert_eq!(Action::Pencil.keys()[0], plain(Key::F9));
    window.get_by_role_and_label(Role::Button, "Cancel").click();
    window.run();
    assert!(window.query_by_label("Reset every shortcut?").is_none());
    assert_eq!(Action::Pencil.keys()[0], plain(Key::F9));
    window
        .get_by_role_and_label(Role::Button, "Reset all")
        .click();
    window.run();
    window.get_by_role_and_label(Role::Button, "Reset").click();
    window.run();
    assert_eq!(Action::Pencil.keys(), was);
    assert!(asciitect_app::shortcuts::overrides().0.is_empty());
}

#[test]
fn search_finds_by_name_and_by_key() {
    let mut window = window();
    open(&mut window);
    search(&mut window, "ERASER");
    window.get_by_role_and_label(Role::Label, "Eraser");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Pencil")
            .is_none()
    );
    // By key, without caring for capitals or spaces.
    window
        .get_by_role_and_label(Role::TextInput, SEARCH)
        .click();
    window.run();
    press_with(&mut window, Modifiers::COMMAND, Key::A);
    search(&mut window, "ctrl + z");
    window.get_by_role_and_label(Role::Label, "Undo");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Eraser")
            .is_none()
    );
    // Nothing matches.
    press_with(&mut window, Modifiers::COMMAND, Key::A);
    search(&mut window, "zzzzqq");
    window.get_by_label("No action matches.");
}

#[test]
fn in_a_page_new_and_save_as_are_absent() {
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    open(&mut page);
    search(&mut page, "save");
    page.get_by_role_and_label(Role::Label, "Save");
    assert!(
        page.query_by_role_and_label(Role::Label, "Save as")
            .is_none()
    );
    let mut desktop = window();
    open(&mut desktop);
    search(&mut desktop, "save");
    desktop.get_by_role_and_label(Role::Label, "Save as");
    // New: the page has no Ctrl+N and does not list the action.
    for (window, found) in [(&mut page, false), (&mut desktop, true)] {
        window
            .get_by_role_and_label(Role::TextInput, SEARCH)
            .click();
        window.run();
        press_with(window, Modifiers::COMMAND, Key::A);
        search(window, "new");
        assert_eq!(
            window.query_by_role_and_label(Role::Label, "New").is_some(),
            found
        );
    }
}

#[test]
fn a_page_refuses_the_keys_the_browser_keeps() {
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    open(&mut page);
    search(&mut page, "pencil");
    let was = Action::Pencil.keys();
    click_slot(&mut page, "Pencil", 1);
    press_with(&mut page, Modifiers::COMMAND, Key::W);
    page.get_by_label("The browser keeps this key.");
    assert_eq!(Action::Pencil.keys(), was);
    // The window of the desktop takes it.
    let mut desktop = window();
    open(&mut desktop);
    search(&mut desktop, "pencil");
    click_slot(&mut desktop, "Pencil", 1);
    press_with(&mut desktop, Modifiers::COMMAND, Key::W);
    assert_eq!(
        Action::Pencil.keys()[1],
        Some(Binding::Key {
            key: Key::W,
            command: true,
            shift: false
        })
    );
}

#[test]
fn a_key_and_its_shift_variant_held_by_two_actions_are_both_named_and_both_lost() {
    use asciitect_app::shortcuts::take;
    let mut window = window();
    let f9 = plain(Key::F9).unwrap();
    take(Action::Eraser, 0, f9);
    take(Action::Fill, 0, f9.shifted().unwrap());
    open(&mut window);
    search(&mut window, "cursor left");
    click_slot(&mut window, "Cursor left", 1);
    press(&mut window, Key::F9);
    window.get_by_role_and_label(Role::Label, "F9 is used by Eraser.");
    window.get_by_role_and_label(Role::Label, "Shift+F9 is used by Fill.");
    // Nothing is lost before the choice.
    assert_eq!(Action::Eraser.keys()[0], Some(f9));
    window
        .get_by_role_and_label(Role::Button, "Use it here")
        .click();
    window.run();
    assert_eq!(Action::CursorLeft.keys()[1], Some(f9));
    assert_eq!(Action::Eraser.keys()[0], None);
    assert_eq!(Action::Fill.keys()[0], None);
}

#[test]
fn the_arrows_go_down_the_list_and_enter_changes_the_key_there() {
    let mut window = window();
    open(&mut window);
    // The search field, the three filters, then the first slot.
    for _ in 0..4 {
        press(&mut window, Key::Tab);
    }
    for _ in 0..3 {
        press(&mut window, Key::ArrowDown);
    }
    let actions: Vec<Action> = asciitect_app::shortcuts::Keyboard::DESKTOP
        .actions()
        .collect();
    press(&mut window, Key::Enter);
    press(&mut window, Key::F9);
    assert_eq!(actions[3].keys()[0], plain(Key::F9), "{:?}", actions[3]);
    // And back up: the arrow keeps the column.
    press(&mut window, Key::ArrowUp);
    press(&mut window, Key::Enter);
    press(&mut window, Key::F8);
    assert_eq!(actions[2].keys()[0], plain(Key::F8), "{:?}", actions[2]);
}
