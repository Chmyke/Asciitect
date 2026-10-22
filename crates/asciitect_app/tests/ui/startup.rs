//! Launching with a project: what a double-click on a drawing does.
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use crate::common::*;
use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use asciitect_io::{Recovery, write_project};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Frames of a bit more than one backup interval (10 s) at the harness's 60 frames a second.
const PAST_INTERVAL: usize = 660;

/// Saves a 5 x 2 drawing with one painted cell at `path`, and returns its document.
fn saved_drawing(path: &Path) -> asciitect_core::Document {
    let mut editor = Editor::blank(5, 2).unwrap();
    editor.session.pointer_down(3, 1);
    editor.session.pointer_up(3, 1);
    editor.save(path).unwrap();
    editor.session.into_document()
}

/// Leaves a backup in `dir` as a run that crashed would, and returns its document.
fn crashed_run(dir: &Path) -> asciitect_core::Document {
    let mut editor = Editor::blank(7, 3).unwrap();
    editor.session.pointer_down(1, 1);
    editor.session.pointer_up(1, 1);
    let doc = editor.session.into_document();
    Recovery::new(dir)
        .store("session-crashed", &write_project(&doc))
        .unwrap();
    doc
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn error_message(window: &Window) -> String {
    match &window.state().dialog {
        Some(Dialog::Error(message)) => message.clone(),
        _ => panic!("expected an error message"),
    }
}

#[test]
fn a_project_handed_over_at_launch_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dessin été.asciitect");
    let saved = saved_drawing(&path);
    let window = window_of(App::new().with_document(&path));
    let app = window.state();
    assert!(app.dialog.is_none());
    assert_eq!(app.editor.session.doc(), &saved);
    assert_eq!(app.editor.path.as_deref(), Some(path.as_path()));
    assert_eq!(
        app.editor.title(),
        "dessin été",
        "nothing is marked as changed"
    );
    assert_eq!(app.window_title(), "dessin été - Asciitect");
}

#[test]
fn the_dialogs_then_open_next_to_the_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let drawings = dir.path().join("drawings");
    std::fs::create_dir(&drawings).unwrap();
    let path = drawings.join("art.asciitect");
    saved_drawing(&path);
    let file = dir.path().join("preferences.txt");
    let prefs = Preferences {
        last_dir: Some(dir.path().join("elsewhere")),
        ..Preferences::default()
    };
    let app = App::new()
        .with_preferences(prefs, Some(file.clone()))
        .with_document(&path);
    assert_eq!(app.picker.directory(), Some(drawings.clone()));
    let mut window = window_of(app);
    // A second and a half at 60 Hz: the settings settle, then are written.
    for _ in 0..90 {
        window.step();
    }
    assert_eq!(preferences::load(&file).last_dir, Some(drawings));
}

#[test]
fn a_file_that_is_not_a_project_leaves_a_blank_drawing_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.png");
    std::fs::write(&path, "not a project").unwrap();
    let mut window = window_of(App::new().with_document(&path));
    assert!(error_message(&window).contains("photo.png"));
    assert_eq!(window.state().editor.title(), "Untitled");
    assert_eq!(
        window.state().picker.directory(),
        None,
        "a failed launch moves no folder"
    );
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_missing_file_or_a_folder_says_which_one() {
    let dir = tempfile::tempdir().unwrap();
    let window = window_of(App::new().with_document(&dir.path().join("gone.asciitect")));
    assert!(error_message(&window).contains("gone.asciitect"));
    assert_eq!(window.state().editor.title(), "Untitled");
    let folder = dir.path().join("a folder");
    std::fs::create_dir(&folder).unwrap();
    let window = window_of(App::new().with_document(&folder));
    assert!(error_message(&window).contains("a folder"));
}

#[test]
fn waiting_backups_are_offered_over_the_opened_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    let saved = saved_drawing(&path);
    crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    press(&mut window, "Later");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc(), &saved);
    assert_eq!(window.state().editor.title(), "art");
}

#[test]
fn a_recovered_backup_replaces_the_opened_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    saved_drawing(&path);
    let lost = crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    press(&mut window, "Recover");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc(), &lost);
    assert_eq!(window.state().editor.title(), "Untitled *");
}

#[test]
fn an_unreadable_file_and_waiting_backups_both_get_their_say() {
    // Whichever is set up first, the recovery offer shows first and the error after it.
    for recovery_first in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.asciitect");
        std::fs::write(&path, "not a project").unwrap();
        crashed_run(backups.path());
        let app = if recovery_first {
            App::new()
                .with_recovery(backups.path().to_owned())
                .with_document(&path)
        } else {
            App::new()
                .with_document(&path)
                .with_recovery(backups.path().to_owned())
        };
        let mut window = window_of(app);
        assert!(
            matches!(window.state().dialog, Some(Dialog::Recover(_))),
            "the recovery offer comes first"
        );
        press(&mut window, "Later");
        assert!(error_message(&window).contains("broken.asciitect"));
        press(&mut window, "OK");
        assert!(window.state().dialog.is_none());
    }
}

#[test]
fn the_launch_error_still_shows_after_recovering() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "not a project").unwrap();
    let lost = crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    press(&mut window, "Recover");
    assert!(error_message(&window).contains("broken.asciitect"));
    assert_eq!(window.state().editor.session.doc(), &lost);
}

#[test]
fn opening_without_changing_anything_leaves_no_backup() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    saved_drawing(&path);
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    window.run_steps(PAST_INTERVAL);
    assert!(Recovery::new(backups.path()).list().is_empty());
}

#[test]
fn the_installer_sample_is_a_project_this_version_opens() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/sample.asciitect");
    if let Err(message) = Editor::open(&sample) {
        panic!("{message}");
    }
}

#[test]
fn the_window_eframe_runs_draws_the_editor() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = egui_kittest::Harness::builder()
        .with_size(eframe::egui::vec2(1240.0, 820.0))
        .build_ui_state(
            |ui, app: &mut App| eframe::App::ui(app, ui, &mut eframe::Frame::_new_kittest()),
            app,
        );
    window.run();
    window.get_by_label("Canvas");
    window.get_by_label("16 × 8 cells");
}

/// Real time the program may take to answer a question that needs no window. A program that
/// opened its window instead would never end by itself.
const QUICK: Duration = Duration::from_secs(5);

/// Runs the real program with `args` and returns what it printed. No display or data folder is
/// needed: the answer comes before anything of the window is touched.
fn ask_the_program(args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_asciitect"))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let deadline = Instant::now() + QUICK;
    loop {
        if child.try_wait().unwrap().is_some() {
            return child.wait_with_output().unwrap();
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("`asciitect {args:?}` did not answer within {QUICK:?}: it opened its window");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).unwrap()
}

#[test]
fn help_and_version_answer_without_a_window() {
    let version = format!(
        "asciitect {}
",
        env!("CARGO_PKG_VERSION")
    );
    for flag in ["--version", "-V"] {
        let output = ask_the_program(&[flag]);
        assert_eq!(output.status.code(), Some(0), "{flag}");
        assert_eq!(text(&output.stdout), version, "{flag}");
        assert!(output.stderr.is_empty(), "{flag}");
    }
    for flag in ["--help", "-h"] {
        let output = ask_the_program(&[flag]);
        assert_eq!(output.status.code(), Some(0), "{flag}");
        assert!(text(&output.stdout).contains("Usage: asciitect"), "{flag}");
        assert!(output.stderr.is_empty(), "{flag}");
    }
}

#[test]
fn an_unknown_option_is_refused_on_the_error_output_with_status_2() {
    let output = ask_the_program(&["--frobnicate"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = text(&output.stderr);
    assert!(message.contains("--frobnicate"), "{message}");
    assert!(message.contains("--help"), "{message}");
}
