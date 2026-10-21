use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::common::*;
use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::files::Picker;
use asciitect_app::recovery::INTERVAL;
use asciitect_io::{Recovery, write_project};
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;

/// Real time a backup written on its thread may take to land.
const PATIENCE: Duration = Duration::from_secs(20);

/// Answers the save dialog with a path chosen by the test.
struct SaveTo(PathBuf);

impl Picker for SaveTo {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
}

/// A blank 16 x 8 document that backs up into `dir`. Its frames last as long as a screen's: a
/// backup thread still running asks for one every few hundredths of a second, which longer
/// frames would turn into one at once, so `run` would add them, and their time, until the
/// thread ends.
fn backed_up_window(dir: &Path) -> Window {
    let mut app = App::new().with_recovery(dir.to_owned());
    app.editor = Editor::blank(16, 8).unwrap();
    window_of(app)
}

/// Runs one frame a little more than a backup interval after the last, as if the window had
/// been left alone that long: the next backup check is due.
fn past_the_interval(window: &mut Window) {
    let now = window.ctx.input(|input| input.time);
    window.input_mut().time = Some(now + INTERVAL + 1.0);
    window.step();
    window.input_mut().time = None;
}

/// Runs past one backup interval, then frames until `done` holds: the backup is written on a
/// thread, which the frames do not wait for. The clock stands still while they wait, so a
/// thread slowed by a busy machine never lets the next check come before the test goes on.
fn past_the_interval_until(window: &mut Window, what: &str, done: impl Fn(&Window) -> bool) {
    past_the_interval(window);
    let now = window.ctx.input(|input| input.time);
    window.input_mut().time = Some(now);
    let deadline = Instant::now() + PATIENCE;
    while !done(window) {
        assert!(Instant::now() < deadline, "still waiting for {what}");
        std::thread::sleep(Duration::from_millis(5));
        window.step();
    }
    window.input_mut().time = None;
}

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
    window.get_by_label("Discard 2 backups?");
    window.get_by_label("They cannot be recovered afterwards.");
    assert_eq!(files(dir.path()).len(), 2, "the first click only asks");
    press(&mut window, "Discard backups");
    assert!(window.state().dialog.is_none());
    assert!(files(dir.path()).is_empty());
}

#[test]
fn one_backup_is_asked_about_in_the_singular() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Discard backups");
    window.get_by_label("Discard the backup?");
    window.get_by_label("It cannot be recovered afterwards.");
}

#[test]
fn back_keeps_the_backups() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    crashed_run(dir.path(), "session-two");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Discard backups");
    press(&mut window, "Back");
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    window.get_by_label("2 backups were found; the most recent opens, the others wait.");
    assert_eq!(files(dir.path()).len(), 2);
    // Escape does the same as Back: it never discards.
    press(&mut window, "Discard backups");
    window.key_press(Key::Escape);
    window.run();
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    assert_eq!(files(dir.path()).len(), 2);
    // And the offer still works: the most recent opens.
    press(&mut window, "Recover");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.title(), "Untitled *");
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
fn another_live_window_keeps_ownership_of_its_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut owner = backed_up_window(dir.path());
    click(&mut owner, 2, 2);
    past_the_interval_until(&mut owner, "the backup", |_| files(dir.path()).len() == 1);
    let second = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(second.state().dialog.is_none());
    drop(owner);
    let next = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(matches!(next.state().dialog, Some(Dialog::Recover(_))));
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

#[test]
fn a_drawing_is_backed_up_while_the_window_runs() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = backed_up_window(dir.path());
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the backup", |_| files(dir.path()).len() == 1);
    let backups = Recovery::new(dir.path()).list();
    assert_eq!(backups.len(), 1);
    let text = std::fs::read_to_string(&backups[0]).unwrap();
    assert_eq!(
        &asciitect_io::read_project(&text).unwrap(),
        window.state().editor.session.doc()
    );
}

#[test]
fn saving_removes_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let saved = tempfile::tempdir().unwrap();
    let mut window = backed_up_window(dir.path());
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the backup", |_| files(dir.path()).len() == 1);
    window.state_mut().picker = Box::new(SaveTo(saved.path().join("art")));
    press(&mut window, "Save");
    past_the_interval_until(&mut window, "the backup to go", |_| {
        files(dir.path()).is_empty()
    });
    assert!(saved.path().join("art.asciitect").exists());
}

#[test]
fn closing_without_saving_removes_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = backed_up_window(dir.path());
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the backup", |_| files(dir.path()).len() == 1);
    window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    window
        .input_mut()
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .events
        .clear();
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    // From now on every frame asks the window to close: step rather than wait for calm.
    window.step();
    window.step();
    assert!(
        window.output().viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::Close)
    );
    assert!(files(dir.path()).is_empty());
}

#[test]
fn a_panic_of_the_window_keeps_the_unsaved_work_for_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = backed_up_window(dir.path());
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the backup", |_| files(dir.path()).len() == 1);
    let backup = Recovery::new(dir.path()).list().remove(0);
    let bytes = std::fs::read(&backup).unwrap();
    let lock = backup.with_extension("lock");
    assert!(lock.exists());
    // The window dies the way `eframe::run_native` ends in the program: the panic unwinds and
    // the app, with its `Autosave`, is dropped on the way (see `failure`).
    let app = std::mem::replace(window.state_mut(), App::new());
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _app = app;
        panic!("simulated crash of the window");
    }));
    assert!(panic.is_err());
    assert_eq!(std::fs::read(&backup).unwrap(), bytes);
    assert!(lock.exists(), "the lock of a kept backup stays");
    // The next launch offers it.
    let next = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(matches!(next.state().dialog, Some(Dialog::Recover(_))));
}

#[test]
fn a_failed_backup_stays_in_the_status_bar() {
    let dir = tempfile::tempdir().unwrap();
    let not_a_folder = dir.path().join("recovery");
    std::fs::write(&not_a_folder, "x").unwrap();
    let mut window = backed_up_window(&not_a_folder);
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the failure", |window| {
        window
            .query_by_label_contains("Automatic backup failed")
            .is_some()
    });
    past_the_interval(&mut window);
    window.run();
    window.get_by_label_contains("Automatic backup failed");
    assert_eq!(painted(&window), 1, "the drawing goes on");
}

#[test]
fn closing_right_after_saving_leaves_no_backup() {
    let dir = tempfile::tempdir().unwrap();
    let saved = tempfile::tempdir().unwrap();
    let mut window = backed_up_window(dir.path());
    click(&mut window, 2, 2);
    past_the_interval_until(&mut window, "the backup", |_| files(dir.path()).len() == 1);
    window.state_mut().picker = Box::new(SaveTo(saved.path().join("art")));
    press(&mut window, "Save");
    // No time for the next backup check: the close request itself must tidy up.
    assert_eq!(files(dir.path()).len(), 1, "the backup is still there");
    window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    assert!(
        !window.output().viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::CancelClose),
        "saved work closes at once"
    );
    assert!(files(dir.path()).is_empty());
}

#[test]
fn a_backup_that_cannot_be_discarded_says_so() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-stuck");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    // Something took the backup's place since it was offered.
    let stuck = dir.path().join("session-stuck.asciitect");
    std::fs::remove_file(&stuck).unwrap();
    std::fs::create_dir(&stuck).unwrap();
    press(&mut window, "Discard backups");
    press(&mut window, "Discard backups");
    match &window.state().dialog {
        Some(Dialog::Error(message)) => {
            assert!(
                message.starts_with("Could not remove a backup: "),
                "{message}"
            );
        }
        _ => panic!("expected an error dialog"),
    }
    assert!(stuck.exists());
}
