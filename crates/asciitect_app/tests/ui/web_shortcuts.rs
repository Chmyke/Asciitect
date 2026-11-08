//! The shortcuts a page announces: no Ctrl+N for New, no Save as, "Cmd" on a Mac.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::shortcuts::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::os::OperatingSystem;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

/// The tooltip of a button, once the pointer has rested on it: the one label that is not the
/// button itself.
fn tooltip_of(window: &mut Window, button: &str) -> String {
    window.get_by_label(button).hover();
    window.run_steps(60);
    window
        .query_all_by_label_contains(button)
        .map(|node| node.accesskit_node())
        .find(|node| node.role() == Role::Label)
        .and_then(|node| node.value())
        .unwrap_or_else(|| panic!("no tooltip for {button}"))
}

fn open_help(window: &mut Window) {
    window.state_mut().perform(Action::Help);
    window.run();
}

#[test]
fn a_page_does_not_announce_ctrl_n_for_new_but_the_desktop_does() {
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    assert_eq!(tooltip_of(&mut page, "New"), "New: starts a new drawing");
    let mut desktop = window();
    assert_eq!(
        tooltip_of(&mut desktop, "New"),
        "New: starts a new drawing (Ctrl+N)"
    );
}

#[test]
fn the_help_of_a_page_has_no_save_as_and_no_key_for_new() {
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    open_help(&mut page);
    assert!(matches!(page.state().dialog, Some(Dialog::Help { .. })));
    // The rows of the list are labels; the buttons of the bar behind are buttons.
    page.get_by_role_and_label(Role::Label, "New");
    page.get_by_role_and_label(Role::Label, "Save");
    page.get_by_role_and_label(Role::Label, "Ctrl+S");
    assert!(
        page.query_by_role_and_label(Role::Label, "Save as")
            .is_none()
    );
    assert!(page.query_by_label("Ctrl+N").is_none());
    assert!(page.query_by_label("Ctrl+Shift+S").is_none());
    let mut desktop = window();
    open_help(&mut desktop);
    desktop.get_by_role_and_label(Role::Label, "Save as");
    desktop.get_by_label("Ctrl+N");
    desktop.get_by_label("Ctrl+Shift+S");
}

#[test]
fn the_help_tells_the_gestures_of_the_canvas_on_the_desktop_and_in_a_page() {
    let browser = FakeBrowser::new();
    let page = window_in_browser(&browser);
    for mut window in [page, window()] {
        open_help(&mut window);
        window
            .get_by_role_and_label(Role::Button, "Credits")
            .click();
        window.run();
        for (what, how) in [
            ("Zoom", "Wheel"),
            ("Pan", "Space + drag · Middle drag"),
            ("Move the selection", "Drag inside it"),
            ("Cancel a shape or selection", "Esc while dragging"),
            ("New line of text", "Enter"),
            ("Stop typing", "Esc while typing"),
        ] {
            window.get_by_role_and_label(Role::Label, what);
            // The key Enter presses the cell cursor, so more than one row may say "Enter".
            assert!(
                window
                    .query_all_by_role_and_label(Role::Label, how)
                    .next()
                    .is_some(),
                "{how}"
            );
        }
    }
}

#[test]
fn on_a_mac_tooltips_and_help_say_cmd() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.ctx.set_os(OperatingSystem::Mac);
    window.run();
    assert_eq!(
        tooltip_of(&mut window, "Undo"),
        "Undo: takes back the last change (Cmd+Z)"
    );
    open_help(&mut window);
    window.get_by_label("Cmd+S");
    window.get_by_label("Cmd+E");
    assert!(window.query_by_label_contains("Ctrl+").is_none());
}

#[test]
fn ctrl_n_and_ctrl_shift_s_do_nothing_in_a_page() {
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    click(&mut page, 2, 2);
    page.key_press_modifiers(Modifiers::COMMAND, Key::N);
    page.run();
    page.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    page.run();
    assert!(page.state().dialog.is_none(), "neither key does anything");
    assert!(browser.downloads.borrow().is_empty());
    // On the desktop the same keys act: Ctrl+N asks about the unsaved drawing.
    let mut desktop = window();
    click(&mut desktop, 2, 2);
    desktop.key_press_modifiers(Modifiers::COMMAND, Key::N);
    desktop.run();
    assert!(matches!(
        desktop.state().dialog,
        Some(Dialog::Unsaved { .. })
    ));
}

#[test]
fn the_save_as_action_in_a_page_is_the_same_window_as_save() {
    // An action that cannot be reached by a key or a button still must not do something else.
    let browser = FakeBrowser::new();
    let mut page = window_in_browser(&browser);
    page.state_mut().perform(Action::SaveAs);
    page.run();
    assert!(matches!(
        page.state().dialog,
        Some(Dialog::SaveDrawing { .. })
    ));
}
