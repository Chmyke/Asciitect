//! The Settings panel and the language it switches. A test binary of its own: switching the
//! language is meant for the whole process, which would change the texts the other window tests
//! look for while they run in parallel.

#[path = "../ui/common/mod.rs"]
mod common;

use asciitect_app::shortcuts::Action;
use asciitect_text::{Lang, Phrase, set_lang};
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key};
use egui_kittest::kittest::Queryable;

/// One test, its steps in order: they share the language of the process.
#[test]
fn the_settings_switch_the_language_at_once_and_remember_it() {
    set_lang(Lang::En);
    let mut window = window();

    // The gear opens the panel, named Settings, with the two languages each in its own.
    window
        .get_by_role_and_label(Role::Button, &Action::Settings.label())
        .click();
    window.run();
    // The gear and the heading of the panel.
    assert_eq!(window.query_all_by_label("Settings").count(), 2);
    window.get_by_label("Language");
    window.get_by_label("Français");

    // French at the next frame, the panel still open, the bar behind it in French too.
    window.get_by_label("Français").click();
    window.run();
    assert_eq!(window.query_all_by_label("Réglages").count(), 2);
    window.get_by_label("Langue");
    window.get_by_label("English");
    window.get_by_label("Grille");
    assert_eq!(window.state().language.as_deref(), Some("fr"));
    assert_eq!(asciitect_text::ShortcutText::ActionGrid.show(), "Grille");

    // Escape closes it; the gear's tooltip and the shortcut list name it in French.
    window.key_press(Key::Escape);
    window.run();
    assert!(window.query_by_label("Langue").is_none());
    assert_eq!(Action::Settings.label(), "Réglages");

    // Back to English through the panel: nothing is left in French.
    window
        .get_by_role_and_label(Role::Button, "Réglages")
        .click();
    window.run();
    window.get_by_label("English").click();
    window.run();
    window.get_by_label("Grid");
    assert_eq!(window.state().language.as_deref(), Some("en"));

    // The Close button closes it as well.
    window.get_by_role_and_label(Role::Button, "Close").click();
    window.run();
    assert!(window.query_by_label("Language").is_none());

    // The gear took the place of the shortcuts button: the panel leads to them.
    window
        .get_by_role_and_label(Role::Button, &Action::Settings.label())
        .click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, &Action::Shortcuts.label())
        .click();
    window.run();
    window.get_by_label("Search shortcuts");
    assert!(window.query_by_label("Language").is_none());
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().dialog.is_none());
    send(&mut window, [Event::PointerGone]);
    set_lang(Lang::En);
}
