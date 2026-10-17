//! The browser's backup copy of the drawing: written every ten seconds while the drawing has
//! unsaved changes, deleted as soon as it has none, and offered with "Recover" when the page opens
//! again. The rules are tried against the stand-in browser; the page's own storage comes later.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::browser::backup::INTERVAL;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::Document;
use asciitect_io::write_project;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

const NO_ROOM: &str = "the browser has no room left for it";

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

/// Runs one frame with the clock at `seconds` since the page began.
fn at(window: &mut Window, seconds: f64) {
    window.input_mut().time = Some(seconds);
    window.step();
    window.input_mut().time = None;
}

/// Runs one frame a little more than a copy interval after the last, as if the page had been left
/// alone that long: the next check is due.
fn past_the_interval(window: &mut Window) {
    let now = window.ctx.input(|input| input.time);
    at(window, now + INTERVAL + 1.0);
}

/// A drawing of `cols` x `rows` cells with one cell drawn at `(x, y)`.
fn drawn(cols: u32, rows: u32, x: i32, y: i32) -> Document {
    let mut editor = Editor::blank(cols, rows).unwrap();
    editor.session.pointer_down(x, y);
    editor.session.pointer_up(x, y);
    editor.session.into_document()
}

/// The browser holds two copies left by tabs that went: the first of `drawn(5, 2, 1, 0)`, the
/// second, more recent, of `drawn(5, 2, 3, 1)`. They are returned in that order.
fn browser_with_two_copies() -> (std::rc::Rc<FakeBrowser>, Document, Document) {
    let browser = FakeBrowser::new();
    let (first, second) = (drawn(5, 2, 1, 0), drawn(5, 2, 3, 1));
    browser.leave_backup("tab-1", 1_000.0, &write_project(&first));
    browser.leave_backup("tab-2", 2_000.0, &write_project(&second));
    (browser, first, second)
}

fn offered(window: &Window) -> bool {
    matches!(window.state().dialog, Some(Dialog::RecoverOnline { .. }))
}

fn confirming(window: &Window) -> bool {
    matches!(
        window.state().dialog,
        Some(Dialog::RecoverOnline {
            confirming: true,
            ..
        })
    )
}

fn error_of(window: &Window) -> String {
    match &window.state().dialog {
        Some(Dialog::Error(message)) => message.clone(),
        _ => panic!("an error should be shown"),
    }
}

#[test]
fn a_modified_drawing_is_copied_every_ten_seconds() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    assert!(browser.stores.borrow().is_empty(), "not at once");
    past_the_interval(&mut window);
    {
        let stores = browser.stores.borrow();
        assert_eq!(stores.len(), 1);
        assert_eq!(
            stores[0],
            write_project(window.state().editor.session.doc())
        );
    }
    assert_eq!(
        *browser.backup.borrow(),
        Some(browser.stores.borrow()[0].clone())
    );
    // Nothing changed in ten seconds more: the copy is already the drawing.
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 1);
    // A change is copied at the next check, and replaces the copy.
    click(&mut window, 4, 4);
    assert_eq!(browser.stores.borrow().len(), 1, "waits for the check");
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 2);
    assert_eq!(
        *browser.backup.borrow(),
        Some(write_project(window.state().editor.session.doc()))
    );
}

#[test]
fn nothing_is_copied_before_ten_seconds() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    at(&mut window, INTERVAL - 1.0);
    assert!(browser.stores.borrow().is_empty());
    at(&mut window, INTERVAL + 0.5);
    assert_eq!(browser.stores.borrow().len(), 1);
}

#[test]
fn a_drawing_nobody_changed_is_never_copied() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    past_the_interval(&mut window);
    past_the_interval(&mut window);
    assert!(browser.stores.borrow().is_empty());
    assert_eq!(*browser.backup.borrow(), None);
}

#[test]
fn a_downloaded_drawing_loses_its_copy_at_once() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    past_the_interval(&mut window);
    assert!(browser.backup.borrow().is_some());
    ctrl(&mut window, Key::S);
    window.event(Event::Text("castle".to_owned()));
    window.run();
    press(&mut window, "Download");
    assert_eq!(browser.download_names(), ["castle.asciitect"]);
    // No check is due yet: a tab closed now must leave no stale copy.
    assert_eq!(*browser.backup.borrow(), None);
    assert_eq!(browser.stores.borrow().len(), 1);
    past_the_interval(&mut window);
    assert_eq!(*browser.backup.borrow(), None);
    assert_eq!(browser.stores.borrow().len(), 1, "nothing to copy again");
}

#[test]
fn a_drawing_back_to_its_saved_state_loses_its_copy_at_once() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    past_the_interval(&mut window);
    assert!(browser.backup.borrow().is_some());
    window.state_mut().perform(Action::Undo);
    window.run();
    assert!(!window.state().editor.is_modified());
    assert_eq!(*browser.backup.borrow(), None);
}

#[test]
fn another_drawing_in_the_window_leaves_no_copy_of_the_one_before() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    past_the_interval(&mut window);
    assert!(browser.backup.borrow().is_some());
    window.state_mut().perform(Action::New);
    window.run();
    press(&mut window, "Discard changes");
    press(&mut window, "Create");
    assert_eq!(*browser.backup.borrow(), None);
    // And the new, untouched drawing is not copied on its own.
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 1);
}

#[test]
fn no_earlier_copy_asks_nothing() {
    let browser = FakeBrowser::new();
    let window = window_in_browser(&browser);
    assert!(window.state().dialog.is_none());
}

#[test]
fn earlier_copies_are_offered_and_the_most_recent_opens() {
    let (browser, _first, second) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    assert!(offered(&window));
    window.get_by_label("Recover unsaved work");
    window.get_by_label(
        "This browser kept 2 backups of drawings that were not downloaded; the most recent opens, the others wait.",
    );
    window.get_by_label("A backup is a safety net, not a file: download the drawing to keep it.");
    press(&mut window, "Recover");
    assert!(window.state().dialog.is_none());
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), &second);
    assert_eq!(editor.title(), "Untitled *", "recovered work needs saving");
    assert_eq!(*browser.adopted.borrow(), ["tab-2"]);
    // The copy is this tab's now, and it already is the drawing: nothing is written again.
    assert_eq!(*browser.backup.borrow(), Some(write_project(&second)));
    past_the_interval(&mut window);
    assert!(browser.stores.borrow().is_empty());
    assert_eq!(*browser.backup.borrow(), Some(write_project(&second)));
    // The older copy waits in the browser.
    assert_eq!(browser.earlier_backups_left(), ["tab-1"]);
}

#[test]
fn one_copy_is_worded_in_the_singular() {
    let browser = FakeBrowser::new();
    browser.leave_backup("tab-1", 1_000.0, &write_project(&drawn(5, 2, 1, 0)));
    let mut window = window_in_browser(&browser);
    window.get_by_label("This browser kept a backup of a drawing that was not downloaded.");
    window.get_by_label("A backup is a safety net, not a file: download the drawing to keep it.");
    for label in ["Recover", "Discard backups", "Later"] {
        window.get_by_role_and_label(Role::Button, label);
    }
    press(&mut window, "Discard backups");
    window.get_by_label("Discard the backup?");
    window.get_by_label("It cannot be recovered afterwards.");
    for label in ["Discard backups", "Back"] {
        window.get_by_role_and_label(Role::Button, label);
    }
}

#[test]
fn many_copies_are_counted_in_the_confirmation() {
    let (browser, _, _) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    press(&mut window, "Discard backups");
    window.get_by_label("Discard 2 backups?");
    window.get_by_label("They cannot be recovered afterwards.");
}

#[test]
fn later_keeps_every_copy() {
    let (browser, _, _) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    press(&mut window, "Later");
    assert!(window.state().dialog.is_none());
    assert!(browser.discarded.borrow().is_empty());
    assert!(browser.adopted.borrow().is_empty());
    assert_eq!(browser.earlier_backups_left(), ["tab-1", "tab-2"]);
    // Offered once per page: it does not come back.
    past_the_interval(&mut window);
    assert!(window.state().dialog.is_none());
}

#[test]
fn discard_asks_then_deletes() {
    let (browser, _, _) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    press(&mut window, "Discard backups");
    assert!(confirming(&window));
    assert!(
        browser.discarded.borrow().is_empty(),
        "nothing before the yes"
    );
    // Back returns to the offer, and so does Escape.
    press(&mut window, "Back");
    assert!(offered(&window) && !confirming(&window));
    window.get_by_label("Recover unsaved work");
    press(&mut window, "Discard backups");
    assert!(confirming(&window));
    window.key_press(Key::Escape);
    window.run();
    assert!(offered(&window) && !confirming(&window), "Escape goes back");
    assert!(browser.discarded.borrow().is_empty());
    // Only the second Discard backups deletes, every copy that was offered.
    press(&mut window, "Discard backups");
    press(&mut window, "Discard backups");
    assert!(window.state().dialog.is_none());
    assert_eq!(*browser.discarded.borrow(), ["tab-1", "tab-2"]);
    assert!(browser.earlier_backups_left().is_empty());
    assert!(browser.adopted.borrow().is_empty());
}

#[test]
fn escape_on_the_offer_is_later() {
    let (browser, _, _) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().dialog.is_none());
    assert!(browser.discarded.borrow().is_empty());
    assert_eq!(browser.earlier_backups_left(), ["tab-1", "tab-2"]);
}

/// Opens the offer of `count` copies in a window of `size`, goes to the question and back, and
/// checks in every frame that the window and its buttons stay where they are.
fn the_two_steps_keep_their_place(count: usize, size: eframe::egui::Vec2) {
    let browser = FakeBrowser::new();
    for number in 0..count {
        let text = write_project(&drawn(5, 2, number as i32 % 5, 0));
        browser.leave_backup(&format!("tab-{number}"), number as f64, &text);
    }
    let mut app = asciitect_app::App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, size);
    let question = if count == 1 {
        "Discard the backup?".to_owned()
    } else {
        format!("Discard {count} backups?")
    };
    let heading = |window: &Window, label: &str| window.query_by_label(label).map(|n| n.rect().min);
    let button_row = |window: &Window| {
        window
            .get_by_role_and_label(Role::Button, "Discard backups")
            .rect()
            .min
            .y
    };
    let top = heading(&window, "Recover unsaved work").expect("the offer is shown");
    let row = button_row(&window);
    window
        .get_by_role_and_label(Role::Button, "Discard backups")
        .click();
    // A window is placed from its size in the frame before: every frame counts.
    let mut seen = false;
    for frame in 0..6 {
        window.step();
        if let Some(moved) = heading(&window, &question) {
            seen = true;
            assert_eq!(
                moved, top,
                "{count} copies, frame {frame}: the window moved"
            );
            assert_eq!(
                button_row(&window),
                row,
                "{count} copies, frame {frame}: the buttons moved"
            );
        }
    }
    assert!(seen, "the question was never shown");
    window.get_by_role_and_label(Role::Button, "Back").click();
    let mut back = false;
    for frame in 0..6 {
        window.step();
        if let Some(moved) = heading(&window, "Recover unsaved work") {
            back = true;
            assert_eq!(
                moved, top,
                "{count} copies, frame {frame}: the window moved back"
            );
            assert_eq!(
                button_row(&window),
                row,
                "{count} copies, frame {frame}: the buttons moved back"
            );
        }
    }
    assert!(back, "the offer never came back");
}

#[test]
fn the_offer_keeps_its_place_between_its_two_steps() {
    for count in [1, 2, 7] {
        the_two_steps_keep_their_place(count, eframe::egui::vec2(1240.0, 820.0));
    }
}

#[test]
fn the_offer_keeps_its_place_in_a_narrow_window_too() {
    // The text wraps in more lines here, and still both steps take the same room.
    for count in [1, 2] {
        the_two_steps_keep_their_place(count, eframe::egui::vec2(520.0, 640.0));
    }
}

#[test]
fn the_offer_waits_for_the_window_in_the_way() {
    let (browser, _, second) = browser_with_two_copies();
    let mut app = asciitect_app::App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    app.dialog = Some(Dialog::Error("Something else.".to_owned()));
    let mut window = window_of(app);
    assert!(matches!(window.state().dialog, Some(Dialog::Error(_))));
    press(&mut window, "OK");
    assert!(offered(&window), "offered once the way is clear");
    press(&mut window, "Recover");
    assert_eq!(window.state().editor.session.doc(), &second);
}

#[test]
fn a_copy_that_cannot_be_kept_says_so_while_the_drawing_has_changes() {
    let browser = FakeBrowser::new();
    *browser.problem.borrow_mut() = Some(NO_ROOM.to_owned());
    let mut window = window_in_browser(&browser);
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none(),
        "nothing to keep, nothing to say"
    );
    click(&mut window, 2, 2);
    window.get_by_label(&format!("Automatic backup failed: {NO_ROOM}"));
    // The drawing is downloaded: there is nothing left to keep.
    ctrl(&mut window, Key::S);
    press(&mut window, "Download");
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none()
    );
}

/// A browser that refuses within the call itself (the page's store settles later: see the next test).
#[test]
fn a_copy_refused_within_the_call_is_tried_again_at_the_next_check() {
    let browser = FakeBrowser::new();
    *browser.problem.borrow_mut() = Some(NO_ROOM.to_owned());
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 1);
    // Still refused at the next check: the same drawing is tried again.
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 2);
    // Room came back and the second try was kept: that is what makes the message go.
    *browser.problem.borrow_mut() = None;
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 2, "kept: left alone");
    window.run();
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none()
    );
}

#[test]
fn a_copy_the_browser_refuses_later_is_tried_again_without_a_new_edit() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 1);
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none(),
        "the call went well as far as the window could tell"
    );
    // The page's store is asynchronous: its refusal arrives after the frame that asked for the copy.
    *browser.problem.borrow_mut() = Some(NO_ROOM.to_owned());
    window.run();
    window.get_by_label(&format!("Automatic backup failed: {NO_ROOM}"));
    // The drawing was not touched, and the next check tries again.
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 2);
    // Room came back and the second try was kept: the message goes and the copy is left alone.
    *browser.problem.borrow_mut() = None;
    past_the_interval(&mut window);
    assert_eq!(browser.stores.borrow().len(), 2, "kept: left alone");
    window.run();
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none()
    );
}

#[test]
fn a_recovered_drawing_whose_copy_the_browser_could_not_take_is_copied_at_the_next_check() {
    let (browser, _, second) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    press(&mut window, "Recover");
    assert_eq!(*browser.backup.borrow(), Some(write_project(&second)));
    past_the_interval(&mut window);
    assert!(browser.stores.borrow().is_empty(), "taken over as it is");
    // The page's transaction that takes the earlier copy over failed after the call returned.
    *browser.problem.borrow_mut() = Some(NO_ROOM.to_owned());
    past_the_interval(&mut window);
    assert_eq!(*browser.stores.borrow(), [write_project(&second)]);
}

#[test]
fn a_failure_is_forgotten_once_the_drawing_has_nothing_to_save() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    *browser.problem.borrow_mut() = Some(NO_ROOM.to_owned());
    past_the_interval(&mut window);
    window.get_by_label(&format!("Automatic backup failed: {NO_ROOM}"));
    ctrl(&mut window, Key::S);
    press(&mut window, "Download");
    // The next drawing starts clean: nothing has failed for it yet.
    click(&mut window, 4, 4);
    assert!(
        window
            .query_by_label_contains("Automatic backup failed")
            .is_none()
    );
}

#[test]
fn a_copy_gone_meanwhile_says_so() {
    let (browser, _, _) = browser_with_two_copies();
    let mut window = window_in_browser(&browser);
    // The browser lost the copy between the offer and the answer.
    browser
        .earlier
        .borrow_mut()
        .retain(|(copy, _)| copy.id != "tab-2");
    press(&mut window, "Recover");
    assert_eq!(error_of(&window), "This backup is no longer available.");
    assert!(
        !window.state().editor.is_modified(),
        "the drawing is left as it was"
    );
    assert!(browser.adopted.borrow().is_empty());
}

#[test]
fn an_unreadable_copy_says_why() {
    let browser = FakeBrowser::new();
    browser.leave_backup("tab-1", 1_000.0, "not a project");
    let mut window = window_in_browser(&browser);
    press(&mut window, "Recover");
    let message = error_of(&window);
    assert!(
        message.starts_with("The browser's backup cannot be read: "),
        "{message}"
    );
    assert!(!window.state().editor.is_modified());
    assert!(browser.adopted.borrow().is_empty());
    assert_eq!(browser.earlier_backups_left(), ["tab-1"], "kept, not lost");
}

#[test]
fn the_page_copies_at_the_desktop_rhythm() {
    assert_eq!(
        asciitect_app::browser::backup::INTERVAL,
        asciitect_app::recovery::INTERVAL
    );
}
