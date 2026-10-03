mod common;

use std::path::Path;

use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_io::{Recovery, write_project};
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Leaves a backup in `dir` as a run that crashed would, and returns its document.
fn crashed_run(dir: &Path, name: &str) -> asciitect_core::Document {
    let mut editor = Editor::blank(5, 2).unwrap();
    editor.session.pointer_down(3, 1);
    editor.session.pointer_up(3, 1);
    let doc = editor.session.into_document();
    Recovery::new(dir)
        .store(name, &write_project(&doc))
        .unwrap();
    doc
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn files(dir: &Path) -> Vec<String> {
    Recovery::new(dir)
        .list()
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn work_left_by_a_crash_is_offered_and_recovered() {
    let dir = tempfile::tempdir().unwrap();
    let lost = crashed_run(dir.path(), "session-crashed");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    press(&mut window, "Recover");
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), &lost);
    assert_eq!(
        editor.title(),
        "Untitled *",
        "recovered work still needs saving"
    );
    let left = files(dir.path());
    assert_eq!(left.len(), 1);
    assert_ne!(
        left[0], "session-crashed.asciitect",
        "the backup now belongs to this run"
    );
}

#[test]
fn backups_can_be_discarded() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    crashed_run(dir.path(), "session-two");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    window.get_by_label("2 backups were found; the most recent opens, the others wait.");
    press(&mut window, "Discard backups");
    assert!(window.state().dialog.is_none());
    assert!(files(dir.path()).is_empty());
}

#[test]
fn later_keeps_the_backups_for_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Later");
    assert!(window.state().dialog.is_none());
    assert_eq!(files(dir.path()), vec!["session-one.asciitect"]);
}

#[test]
fn without_backups_nothing_is_asked() {
    let dir = tempfile::tempdir().unwrap();
    let window = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(window.state().dialog.is_none());
}

#[test]
fn an_unreadable_backup_says_so_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    Recovery::new(dir.path())
        .store("session-broken", "not a project")
        .unwrap();
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Recover");
    assert!(matches!(window.state().dialog, Some(Dialog::Error(_))));
    assert_eq!(files(dir.path()), vec!["session-broken.asciitect"]);
}
