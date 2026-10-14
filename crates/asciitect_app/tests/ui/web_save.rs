//! Saving in a page: the small "Save drawing" window asks for a name at every save, and the
//! drawing is downloaded as `<name>.asciitect`.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::browser::FileKind;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::Tool;
use asciitect_io::{read_project, write_project};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

const FORBIDDEN_REASON: &str = "A name cannot contain any of these: \\ / : * ? \" < > |";

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn type_text(window: &mut Window, text: &str) {
    window.event(Event::Text(text.to_owned()));
    window.run();
}

fn enter(window: &mut Window) {
    window.key_press(Key::Enter);
    window.run();
}

/// What the name field holds, from the window's own state.
fn name_in_window(window: &Window) -> String {
    match &window.state().dialog {
        Some(Dialog::SaveDrawing { name, .. }) => name.clone(),
        _ => panic!("the Save drawing window should be open"),
    }
}

fn set_name(window: &mut Window, new: &str) {
    match &mut window.state_mut().dialog {
        Some(Dialog::SaveDrawing { name, .. }) => *name = new.to_owned(),
        _ => panic!("the Save drawing window should be open"),
    }
    window.run();
}

fn download_is_greyed(window: &Window) -> bool {
    window
        .get_by_role_and_label(Role::Button, "Download")
        .accesskit_node()
        .is_disabled()
}

#[test]
fn ctrl_s_opens_the_window_with_the_current_name_and_it_is_selected() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    window.get_by_label("Save drawing");
    assert_eq!(name_in_window(&window), "Untitled");
    assert!(
        browser.downloads.borrow().is_empty(),
        "nothing downloaded yet"
    );
    // Typing replaces what is selected: the name was selected and the field had the focus.
    type_text(&mut window, "castle");
    assert_eq!(name_in_window(&window), "castle");
}

#[test]
fn enter_downloads_one_file_with_the_text_of_the_project_and_the_drawing_takes_its_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "my art");
    enter(&mut window);
    let doc = window.state().editor.session.doc().clone();
    {
        let downloads = browser.downloads.borrow();
        assert_eq!(downloads.len(), 1, "one download");
        assert_eq!(downloads[0].0, "my art.asciitect");
        assert_eq!(downloads[0].1, write_project(&doc).into_bytes());
        assert_eq!(
            read_project(std::str::from_utf8(&downloads[0].1).unwrap()).unwrap(),
            doc
        );
    }
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.title(), "my art");
    assert_eq!(window.state().window_title(), "my art — Asciitect");
    assert!(!window.state().editor.is_modified());
    assert_eq!(*browser.leaving.borrow(), [true, false]);
}

#[test]
fn a_typed_project_extension_is_not_doubled() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "x.asciitect");
    enter(&mut window);
    assert_eq!(browser.download_names(), ["x.asciitect"]);
    assert_eq!(window.state().editor.title(), "x");
    ctrl(&mut window, Key::S);
    assert_eq!(
        name_in_window(&window),
        "x",
        "the next window starts from the stem"
    );
}

#[test]
fn every_typed_project_extension_is_dropped_and_the_next_window_starts_from_the_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "x.ASCIITECT.asciitect");
    enter(&mut window);
    assert_eq!(browser.download_names(), ["x.asciitect"]);
    ctrl(&mut window, Key::S);
    assert_eq!(name_in_window(&window), "x");
}

#[test]
fn spaces_around_a_name_are_dropped() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "  a b  ");
    enter(&mut window);
    assert_eq!(browser.download_names(), ["a b.asciitect"]);
    assert_eq!(window.state().editor.title(), "a b");
}

#[test]
fn the_window_opens_at_every_save_with_the_name_the_drawing_has_by_then() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "first");
    enter(&mut window);
    // A saved drawing is saved again all the same: nothing is written over the first file.
    ctrl(&mut window, Key::S);
    assert_eq!(name_in_window(&window), "first");
    assert_eq!(browser.downloads.borrow().len(), 1);
    enter(&mut window);
    assert_eq!(
        browser.download_names(),
        ["first.asciitect", "first.asciitect"]
    );
}

#[test]
fn the_toolbar_button_does_the_same_as_ctrl_s() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    press(&mut window, "Save");
    window.get_by_label("Save drawing");
    assert_eq!(name_in_window(&window), "Untitled");
}

#[test]
fn a_name_that_is_empty_or_forbidden_cannot_be_confirmed_and_says_why() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    for bad in ["", "   "] {
        set_name(&mut window, bad);
        assert!(download_is_greyed(&window), "{bad:?}");
        window.get_by_label("Enter a name.");
    }
    for bad in [
        "a\\b", "a/b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b",
    ] {
        set_name(&mut window, bad);
        assert!(download_is_greyed(&window), "{bad}");
        window.get_by_label(FORBIDDEN_REASON);
    }
    // Enter and the greyed button do nothing with such a name.
    set_name(&mut window, "a/b");
    enter(&mut window);
    // The field kept the focus: what is typed next still goes into it.
    type_text(&mut window, "z");
    assert_ne!(
        name_in_window(&window),
        "a/b",
        "the field took the character"
    );
    assert!(name_in_window(&window).contains('z'));
    set_name(&mut window, "a/b");
    window
        .get_by_role_and_label(Role::Button, "Download")
        .click();
    window.run();
    assert!(browser.downloads.borrow().is_empty());
    assert!(matches!(
        window.state().dialog,
        Some(Dialog::SaveDrawing { .. })
    ));
    assert!(window.state().editor.is_modified());
    // A usable name is accepted, and the reason goes.
    set_name(&mut window, "a b.c");
    assert!(!download_is_greyed(&window));
    assert!(window.query_by_label("Enter a name.").is_none());
    assert!(window.query_by_label(FORBIDDEN_REASON).is_none());
    // Typing a forbidden character is caught as well.
    set_name(&mut window, "");
    window
        .get_by_role_and_label(Role::TextInput, "Name")
        .click();
    window.run();
    type_text(&mut window, "x/y");
    assert!(download_is_greyed(&window));
    window.get_by_label(FORBIDDEN_REASON);
}

#[test]
fn escape_and_cancel_save_nothing_and_the_drawing_stays_modified() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().dialog.is_none(), "Escape closes the window");
    ctrl(&mut window, Key::S);
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert!(browser.downloads.borrow().is_empty());
    assert!(window.state().editor.is_modified());
    assert_eq!(window.state().editor.title(), "Untitled *");
}

#[test]
fn save_and_continue_goes_through_the_same_window_and_then_goes_on() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::O);
    press(&mut window, "Save changes");
    window.get_by_label("Save drawing");
    assert!(
        browser.requests.borrow().is_empty(),
        "not before the download"
    );
    type_text(&mut window, "kept");
    enter(&mut window);
    assert_eq!(browser.download_names(), ["kept.asciitect"]);
    assert_eq!(browser.requests.borrow().len(), 1);
    assert_eq!(browser.requests.borrow()[0].0, FileKind::Project);
    // The same for a new document.
    click(&mut window, 3, 3);
    window.state_mut().perform(Action::New);
    window.run();
    press(&mut window, "Save changes");
    enter(&mut window);
    assert_eq!(browser.downloads.borrow().len(), 2);
    assert!(matches!(
        window.state().dialog,
        Some(Dialog::NewDocument { .. })
    ));
}

#[test]
fn cancelling_the_window_gives_up_the_action_that_was_waiting() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    let drawn = window.state().editor.session.doc().clone();
    ctrl(&mut window, Key::O);
    press(&mut window, "Save changes");
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().dialog.is_none());
    assert!(browser.requests.borrow().is_empty(), "no chooser");
    assert!(browser.downloads.borrow().is_empty());
    assert_eq!(window.state().editor.session.doc(), &drawn);
    assert!(window.state().editor.is_modified());
    // Same for New.
    window.state_mut().perform(Action::New);
    window.run();
    press(&mut window, "Save changes");
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none(), "no New document dialog");
}

#[test]
fn saving_puts_a_floating_selection_down_first() {
    let browser = FakeBrowser::new();
    let mut drawn = Editor::blank(6, 4).unwrap();
    drawn.session.pointer_down(0, 0);
    drawn.session.pointer_up(0, 0);
    let mut app = asciitect_app::App::new().with_browser(browser.clone());
    app.editor = Editor::new(drawn.session.doc().clone());
    app.editor.session.tool = Tool::Select;
    app.editor.session.pointer_down(0, 0);
    app.editor.session.pointer_up(0, 0);
    app.editor.session.copy();
    app.editor.session.paste(2, 1);
    let mut window = window_of(app);
    assert_eq!(painted(&window), 1);
    ctrl(&mut window, Key::S);
    assert!(!window.state().editor.session.has_floating_selection());
    enter(&mut window);
    let downloads = browser.downloads.borrow();
    let saved = read_project(std::str::from_utf8(&downloads[0].1).unwrap()).unwrap();
    let cells = saved.cel(0, 0).unwrap().cells();
    assert_eq!(cells.iter().filter(|cell| !cell.is_empty()).count(), 2);
}

#[test]
fn the_download_button_downloads_the_drawing_under_the_typed_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    type_text(&mut window, "castle");
    press(&mut window, "Download");
    assert_eq!(browser.download_names(), ["castle.asciitect"]);
    assert!(window.state().dialog.is_none());
    assert!(!window.state().editor.is_modified());
}

#[test]
fn a_download_that_cannot_start_says_so_and_the_drawing_stays_modified() {
    let browser = FakeBrowser::new();
    browser.download_refused.set(true);
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::O);
    press(&mut window, "Save changes");
    type_text(&mut window, "lost");
    enter(&mut window);
    match &window.state().dialog {
        Some(Dialog::Error(message)) => assert_eq!(
            message,
            "lost.asciitect: the browser could not start the download"
        ),
        _ => panic!("the failure should be shown"),
    }
    assert!(window.state().editor.is_modified(), "the star stays");
    assert_eq!(window.state().editor.title(), "Untitled *");
    assert_eq!(
        *browser.leaving.borrow(),
        [true],
        "leaving the page still warns"
    );
    assert!(
        browser.requests.borrow().is_empty(),
        "the open that was waiting is dropped"
    );
}
