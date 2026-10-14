//! Opening a drawing in a page: the browser's chooser, the file that arrives later, the same
//! checks and messages as File > Open on the desktop.

mod common;

use asciitect_app::browser::{Arrival, Browser, FileKind, MAX_FILE_BYTES};
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_io::write_project;
use common::fake_browser::FakeBrowser;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

/// A drawing other than the blank one the window starts with, as the text of its file.
fn castle() -> (asciitect_core::Document, String) {
    let mut other = Editor::blank(4, 3).unwrap();
    other.session.pointer_down(1, 1);
    other.session.pointer_up(1, 1);
    let doc = other.session.doc().clone();
    let text = write_project(&doc);
    (doc, text)
}

fn error_of(window: &Window) -> String {
    match &window.state().dialog {
        Some(Dialog::Error(message)) => message.clone(),
        _ => panic!("an error dialog should be open"),
    }
}

#[test]
fn ctrl_o_asks_for_a_project_with_the_size_limit_and_changes_nothing_until_it_arrives() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    let before = window.state().editor.session.doc().clone();
    ctrl(&mut window, Key::O);
    assert_eq!(
        *browser.requests.borrow(),
        [(FileKind::Project, 64 * 1024 * 1024)]
    );
    assert_eq!(MAX_FILE_BYTES, 64 * 1024 * 1024);
    window.run_steps(10);
    assert_eq!(window.state().editor.session.doc(), &before);
    assert!(
        window.state().dialog.is_none(),
        "a chooser nobody answers is not an error"
    );
    assert_eq!(window.state().editor.title(), "Untitled");
}

#[test]
fn the_button_asks_too_and_the_chosen_project_is_shown_under_its_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    // The drawing is modified, so the confirmation comes first.
    press(&mut window, "Open");
    assert!(
        browser.requests.borrow().is_empty(),
        "asked after the answer"
    );
    press(&mut window, "Discard changes");
    assert_eq!(browser.requests.borrow().len(), 1);
    let (doc, text) = castle();
    browser.deliver_file("castle.asciitect", text);
    window.run();
    let state = window.state();
    assert_eq!(state.editor.session.doc(), &doc);
    assert_eq!(state.editor.title(), "castle");
    assert_eq!(state.window_title(), "castle — Asciitect");
    assert!(!state.editor.is_modified());
    window.get_by_label("4 × 3 cells");
    assert_eq!(
        *browser.leaving.borrow(),
        [true, false],
        "nothing left to lose"
    );
}

#[test]
fn a_modified_drawing_asks_before_the_chooser_and_cancelling_keeps_it() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::O);
    assert!(matches!(
        window.state().dialog,
        Some(Dialog::Unsaved { .. })
    ));
    assert!(browser.requests.borrow().is_empty());
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert!(browser.requests.borrow().is_empty());
    assert!(window.state().editor.is_modified());
}

#[test]
fn a_file_nobody_asked_for_is_not_opened() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    let before = window.state().editor.session.doc().clone();
    browser.deliver_file("castle.asciitect", castle().1);
    window.run();
    assert_eq!(window.state().editor.session.doc(), &before);
    assert!(
        browser.take_arrival().is_none(),
        "the app took the file nobody asked for, it did not leave it waiting"
    );
    // It does not wait for the next request either.
    ctrl(&mut window, Key::O);
    window.run();
    assert_eq!(window.state().editor.session.doc(), &before);
}

#[test]
fn a_file_that_is_not_a_project_names_the_file_with_the_desktop_message_and_keeps_the_drawing() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    let before = window.state().editor.session.doc().clone();
    let broken = "asciitect 1\ncanvas x 2\n";
    // What File > Open of the desktop says about the same file.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, broken).unwrap();
    let desktop = Editor::open(&path).err().unwrap();
    let desktop_tail = desktop.strip_prefix(&path.display().to_string()).unwrap();
    window.state_mut().perform(Action::Open);
    window.run();
    press(&mut window, "Discard changes");
    browser.deliver_file("broken.asciitect", broken);
    window.run();
    assert_eq!(error_of(&window), format!("broken.asciitect{desktop_tail}"));
    assert!(error_of(&window).contains("line 2"));
    assert_eq!(
        window.state().editor.session.doc(),
        &before,
        "nothing changed"
    );
    assert_eq!(window.state().editor.title(), "Untitled *");
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
}

#[test]
fn bytes_that_are_not_text_are_refused_by_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    let before = window.state().editor.session.doc().clone();
    ctrl(&mut window, Key::O);
    browser.deliver_file("image.asciitect", vec![0x89, b'P', b'N', b'G', 0xff, 0x00]);
    window.run();
    let message = error_of(&window);
    assert!(message.starts_with("image.asciitect: "), "{message}");
    assert_eq!(window.state().editor.session.doc(), &before);
    assert_eq!(window.state().editor.title(), "Untitled");
}

#[test]
fn an_empty_file_is_refused_by_name_and_the_modified_drawing_stays_as_it_was() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    let before = window.state().editor.session.doc().clone();
    window.state_mut().perform(Action::Open);
    window.run();
    press(&mut window, "Discard changes");
    browser.deliver_file("empty.asciitect", "");
    window.run();
    let message = error_of(&window);
    assert!(message.starts_with("empty.asciitect: "), "{message}");
    assert_eq!(window.state().editor.session.doc(), &before);
    assert!(window.state().editor.is_modified());
    assert_eq!(window.state().editor.title(), "Untitled *");
}

#[test]
fn a_second_request_while_one_waits_is_made_and_one_file_opens_the_drawing_once() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    ctrl(&mut window, Key::O);
    window.run_steps(5);
    ctrl(&mut window, Key::O);
    assert_eq!(
        browser.requests.borrow().len(),
        2,
        "the second request reaches the browser while the first is pending"
    );
    let (doc, text) = castle();
    browser.deliver_file("castle.asciitect", text);
    window.run();
    assert_eq!(window.state().editor.session.doc(), &doc);
    assert_eq!(window.state().editor.title(), "castle");
    // Only one file answers the requests: a second one has nobody waiting for it.
    let mut other = Editor::blank(5, 2).unwrap();
    other.session.pointer_down(0, 0);
    other.session.pointer_up(0, 0);
    browser.deliver_file("other.asciitect", write_project(other.session.doc()));
    window.run();
    assert_eq!(window.state().editor.session.doc(), &doc);
    assert_eq!(window.state().editor.title(), "castle");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_file_above_the_limit_is_refused_by_name_and_changes_nothing() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    let before = window.state().editor.session.doc().clone();
    ctrl(&mut window, Key::O);
    browser.deliver(Arrival::TooLarge {
        name: "huge.asciitect".into(),
        size: MAX_FILE_BYTES + 1,
    });
    window.run();
    assert_eq!(
        error_of(&window),
        "huge.asciitect: Project file exceeds the 64 MiB limit."
    );
    assert_eq!(window.state().editor.session.doc(), &before);
}

#[test]
fn a_file_the_browser_could_not_read_is_refused_by_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    ctrl(&mut window, Key::O);
    browser.deliver(Arrival::Unreadable {
        name: "moved.asciitect".into(),
        reason: "the file could not be read".into(),
    });
    window.run();
    assert_eq!(
        error_of(&window),
        "moved.asciitect: the file could not be read"
    );
}
