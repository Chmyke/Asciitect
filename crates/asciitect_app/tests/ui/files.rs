use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use crate::common::*;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::files::{Ask, Picker};
use asciitect_io::{read_project, write_project};
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::{NodeT, Queryable};

/// Answers file dialogs with paths chosen by the test; `None` is a cancelled dialog.
#[derive(Clone, Default)]
struct Answers {
    open: Option<PathBuf>,
    save: Option<PathBuf>,
    png: Option<PathBuf>,
}

impl Picker for Answers {
    fn open_project(&self) -> Option<PathBuf> {
        self.open.clone()
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        self.save.clone()
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        self.png.clone()
    }
}

fn answer_with(window: &mut Window, answers: Answers) {
    window.state_mut().picker = Box::new(answers);
}

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn dialog_is(window: &Window, expected: fn(&Dialog) -> bool) -> bool {
    window.state().dialog.as_ref().is_some_and(expected)
}

fn project(path: &Path) -> asciitect_core::Document {
    read_project(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn save_asks_for_a_file_once_then_saves_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "Save");
    let saved = dir.path().join("art.asciitect");
    assert_eq!(
        &project(&saved),
        window.state().editor.session.doc(),
        "the extension is added"
    );
    assert_eq!(window.state().editor.title(), "art");
    answer_with(&mut window, Answers::default());
    click(&mut window, 3, 2);
    assert_eq!(window.state().editor.title(), "art *");
    ctrl(&mut window, Key::S);
    assert_eq!(
        project(&saved)
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .filter(|c| !c.is_empty())
            .count(),
        2
    );
    assert!(!window.state().editor.is_modified());
}

#[test]
fn open_replaces_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("small.asciitect");
    let mut other = Editor::blank(4, 3).unwrap();
    other.session.pointer_down(1, 1);
    other.session.pointer_up(1, 1);
    std::fs::write(&path, write_project(other.session.doc())).unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            open: Some(path.clone()),
            ..Answers::default()
        },
    );
    ctrl(&mut window, Key::O);
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), other.session.doc());
    assert_eq!(editor.path.as_deref(), Some(path.as_path()));
    window.get_by_label("4 × 3 cells");
}

#[test]
fn a_broken_file_shows_a_message_and_keeps_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "asciitect 1\ncanvas x 2\n").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            open: Some(path),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from("drawing.asciitect"));
    ctrl(&mut window, Key::O);
    match &window.state().dialog {
        Some(Dialog::Error(message)) => {
            assert!(message.contains("broken.asciitect"), "{message}");
            assert!(message.contains("line 2"), "{message}");
        }
        _ => panic!("expected an error message"),
    }
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
    assert_eq!(painted(&window), 1, "the open document is untouched");
}

#[test]
fn unsaved_changes_are_confirmed_before_a_new_document() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "New");
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    press(&mut window, "Cancel");
    assert_eq!(painted(&window), 1);
    press(&mut window, "New");
    press(&mut window, "Discard changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
    press(&mut window, "Create");
    let doc = window.state().editor.session.doc();
    assert_eq!((doc.cols(), doc.rows()), (80, 25));
    assert_eq!(painted(&window), 0);
}

#[test]
fn save_first_keeps_the_work_then_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kept.asciitect");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "New");
    press(&mut window, "Save changes");
    assert!(path.exists());
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
}

#[test]
fn a_cancelled_save_does_not_go_on() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "New");
    answer_with(&mut window, Answers::default());
    press(&mut window, "Save changes");
    assert!(
        window.state().dialog.is_none(),
        "nothing was saved, nothing replaced"
    );
    assert_eq!(painted(&window), 1);
    assert!(window.state().editor.is_modified());
}

#[test]
fn a_cancelled_png_export_closes_the_dialog_without_a_word() {
    let mut window = window();
    answer_with(&mut window, Answers::default());
    click(&mut window, 2, 2);
    press(&mut window, "Export…");
    press(&mut window, "Export");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_png_export_that_cannot_be_written_names_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("missing").join("frame.png");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    press(&mut window, "Export…");
    press(&mut window, "Export");
    match &window.state().dialog {
        Some(Dialog::Error(message)) => assert!(message.contains("frame.png"), "{message}"),
        _ => panic!("expected an error dialog"),
    }
    assert!(!png.exists());
}

#[test]
fn export_writes_the_frame_at_the_chosen_scale() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("frame.png");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "Export…");
    window.get_by_label("512 × 256 pixels");
    window.get_by_label("PNG preview");
    press(&mut window, "Export");
    let bytes = std::fs::read(&png).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let info = decoder.read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (512, 256));
}

#[test]
fn an_export_too_large_explains_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("huge.png");
    let mut window = window();
    window.state_mut().editor = Editor::blank(1024, 1024).unwrap();
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    press(&mut window, "Export…");
    window.get_by_label_contains("image is too large");
    window.get_by_label("PNG preview");
    assert!(
        window
            .get_by_role_and_label(Role::Button, "Export")
            .accesskit_node()
            .is_disabled()
    );
    press(&mut window, "Export");
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Export { .. })));
    assert!(!png.exists());
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 1;
    }
    window.run();
    assert!(
        !window
            .get_by_role_and_label(Role::Button, "Export")
            .accesskit_node()
            .is_disabled()
    );
}

/// Asks the window to close, as the system close button does. Returns whether the frame that
/// handled the request refused it with `CancelClose`.
fn close_button(window: &mut Window) -> bool {
    let input = window.input_mut();
    input
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    let refused = sent(window, &ViewportCommand::CancelClose);
    // The request lasts one frame, as with a real window.
    let root = window.input_mut().viewports.get_mut(&ViewportId::ROOT);
    root.unwrap().events.clear();
    window.run();
    refused
}

fn sent(window: &Window, command: &ViewportCommand) -> bool {
    window.output().viewport_output[&ViewportId::ROOT]
        .commands
        .contains(command)
}

#[test]
fn closing_while_a_dialog_is_open_closes_it_and_asks_about_the_changes() {
    for (key, open) in [
        (
            Key::F1,
            (|d: &Dialog| matches!(d, Dialog::HelpMenu { .. })) as fn(&Dialog) -> bool,
        ),
        (Key::N, |d: &Dialog| matches!(d, Dialog::Unsaved { .. })),
    ] {
        let mut window = window();
        click(&mut window, 2, 2);
        let modifiers = if key == Key::N {
            Modifiers::COMMAND
        } else {
            Modifiers::NONE
        };
        window.key_press_modifiers(modifiers, key);
        window.run();
        assert!(dialog_is(&window, open), "{key:?} opens its dialog");
        assert!(close_button(&mut window), "the request is refused");
        assert!(dialog_is(&window, |d| matches!(
            d,
            Dialog::Unsaved {
                then: asciitect_app::dialogs::Pending::Close,
                ..
            }
        )));
        window
            .get_by_role_and_label(Role::Button, "Discard changes")
            .click();
        window.step();
        window.step();
        assert!(sent(&window, &ViewportCommand::Close), "{key:?}");
    }
}

#[test]
fn closing_with_unsaved_changes_asks_first() {
    let mut window = window();
    click(&mut window, 2, 2);
    assert!(close_button(&mut window), "the request is refused");
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    assert!(
        !sent(&window, &ViewportCommand::Close),
        "nothing closes before the person answers"
    );
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    // From now on every frame asks the window to close: step rather than wait for calm.
    window.step();
    window.step();
    assert!(sent(&window, &ViewportCommand::Close));
}

#[test]
fn the_window_title_names_the_document() {
    let mut window = window();
    click(&mut window, 2, 2);
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from("castle.asciitect"));
    window.run();
    assert_eq!(window.state().window_title(), "castle - Asciitect");
    click(&mut window, 3, 2);
    assert_eq!(window.state().window_title(), "castle * - Asciitect");
}

#[test]
fn cancelling_the_close_keeps_the_window_and_the_work() {
    let mut window = window();
    click(&mut window, 2, 2);
    assert!(close_button(&mut window), "the request is refused");
    press(&mut window, "Cancel");
    window.step();
    window.step();
    assert!(!sent(&window, &ViewportCommand::Close));
    assert!(window.state().dialog.is_none());
    assert!(window.state().editor.is_modified());
    assert_eq!(painted(&window), 1);
}

#[test]
fn closing_without_changes_is_not_held_back() {
    let mut window = window();
    assert!(!close_button(&mut window), "nothing to protect");
    assert!(window.state().dialog.is_none());
}

#[test]
fn closing_saves_first_when_asked_then_closes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kept.asciitect");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    assert!(close_button(&mut window), "the request is refused");
    window
        .get_by_role_and_label(Role::Button, "Save changes")
        .click();
    // From now on every frame asks the window to close: step rather than wait for calm.
    window.step();
    window.step();
    assert_eq!(&project(&path), window.state().editor.session.doc());
    assert!(sent(&window, &ViewportCommand::Close));
}

#[test]
fn a_failed_save_keeps_the_work_and_goes_no_further() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("no-such-folder").join("lost.asciitect");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(missing.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "New");
    press(&mut window, "Save changes");
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Error(_))));
    assert!(!missing.exists());
    assert!(window.state().editor.is_modified());
    assert_eq!(painted(&window), 1, "nothing was replaced");
    press(&mut window, "OK");
    assert!(
        window.state().dialog.is_none(),
        "no new document was offered"
    );
}

#[test]
fn opening_over_unsaved_changes_asks_then_opens_the_chosen_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("small.asciitect");
    let other = Editor::blank(4, 3).unwrap();
    std::fs::write(&path, write_project(other.session.doc())).unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            open: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::O);
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    assert_eq!(painted(&window), 1, "nothing opens before the answer");
    press(&mut window, "Discard changes");
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), other.session.doc());
    assert_eq!(editor.path.as_deref(), Some(path.as_path()));
}

#[test]
fn cancelling_the_new_document_dialog_keeps_the_drawing() {
    let mut window = window();
    press(&mut window, "New");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    let doc = window.state().editor.session.doc();
    assert_eq!((doc.cols(), doc.rows()), (16, 8));
}

#[test]
fn a_file_opened_from_outside_asks_about_the_changes_then_opens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.asciitect");
    let other = Editor::blank(5, 3).unwrap();
    std::fs::write(&path, write_project(other.session.doc())).unwrap();
    let mut window = window();
    window.state_mut().open_file(path.clone());
    window.run();
    assert_eq!(
        window.state().editor.session.doc().cols(),
        5,
        "nothing to ask"
    );
    click(&mut window, 2, 2);
    window.state_mut().open_file(path.clone());
    window.run();
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    window.run();
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.path.as_deref(), Some(path.as_path()));
    assert!(!window.state().editor.is_modified());
}

/// A drawing of about 6 MB, read in a dozen slices.
fn large_project(dir: &Path) -> (PathBuf, asciitect_core::Document) {
    let mut doc = asciitect_core::Document::new(1000, 800, asciitect_io::default_font()).unwrap();
    let hash = doc.font.by_char('#').unwrap();
    for y in 0..800 {
        for x in 0..1000 {
            let ink = Some(asciitect_core::Ink {
                glyph: hash,
                fg: asciitect_core::ColorId(x as u32 % 7),
            });
            doc.cel_mut(0, 0)
                .unwrap()
                .set(x, y, asciitect_core::Cell { ink, bg: None });
        }
    }
    let path = dir.join("large.asciitect");
    std::fs::write(&path, write_project(&doc)).unwrap();
    (path, doc)
}

#[test]
fn a_large_project_opens_a_slice_a_frame_and_can_be_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let (path, doc) = large_project(dir.path());
    let mut window = window();
    window.state_mut().pilot = asciitect_app::work::Pilot::InFrame { budget: 1 };
    answer_with(
        &mut window,
        Answers {
            open: Some(path.clone()),
            ..Answers::default()
        },
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::O);
    window.step();
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Working(_))));
    window.step();
    window.get_by_label("Opening project");
    live_button(&window, "Cancel").click();
    window.step();
    window.step();
    assert!(window.state().dialog.is_none());
    assert_eq!(
        window.state().editor.session.doc().cols(),
        16,
        "the blank drawing stays"
    );
    ctrl(&mut window, Key::O);
    for _ in 0..100 {
        if window.state().dialog.is_none() {
            break;
        }
        window.step();
    }
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc(), &doc);
    assert_eq!(window.state().editor.path.as_deref(), Some(path.as_path()));
    assert!(!window.state().editor.is_modified());
}

/// Found on the Windows check of 2026-10-23: the window stayed on "Opening project 100 %" until
/// the mouse moved, and a click on its Cancel button, gone already, drew on the canvas.
#[test]
fn the_frame_that_ends_a_work_asks_for_the_next_one() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = large_project(dir.path());
    let mut window = window();
    // As on the desktop: the worker thread ends the work between two frames, with no input.
    window.state_mut().pilot = asciitect_app::work::Pilot::Background;
    answer_with(
        &mut window,
        Answers {
            open: Some(path),
            ..Answers::default()
        },
    );
    window.key_press_modifiers(Modifiers::COMMAND, Key::O);
    window.step();
    for _ in 0..500 {
        if window.state().dialog.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
        window.step();
    }
    assert!(window.state().dialog.is_none(), "the project never opened");
    assert!(
        window.ctx.has_requested_repaint(),
        "the progress window just closed: the next frame must show it gone"
    );
}

#[test]
fn closing_while_a_large_project_opens_waits_for_it_then_closes() {
    let dir = tempfile::tempdir().unwrap();
    let (path, doc) = large_project(dir.path());
    let mut window = window();
    window.state_mut().pilot = asciitect_app::work::Pilot::InFrame { budget: 1 };
    answer_with(
        &mut window,
        Answers {
            open: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    window.key_press_modifiers(Modifiers::COMMAND, Key::O);
    window.step();
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    window.step();
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Working(_))));
    let input = window.input_mut();
    input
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
    assert!(
        dialog_is(&window, |d| matches!(d, Dialog::Working(_))),
        "the opening goes on"
    );
    for _ in 0..100 {
        window.step();
        if sent(&window, &ViewportCommand::Close) {
            break;
        }
    }
    assert!(
        sent(&window, &ViewportCommand::Close),
        "nothing left to ask about"
    );
    assert_eq!(window.state().editor.session.doc(), &doc);
}

#[test]
fn closing_during_the_png_export_of_a_saved_drawing_waits_for_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let png = dir.path().join("art.png");
    let mut app = asciitect_app::App::new();
    app.editor = Editor::blank(100, 80).unwrap();
    let mut window = window_of(app);
    window.state_mut().editor.save(&saved).unwrap();
    window.state_mut().pilot = asciitect_app::work::Pilot::InFrame { budget: 1 };
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::Export);
    window.run();
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.step();
    window.step();
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Working(_))));
    window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    assert!(
        sent(&window, &ViewportCommand::CancelClose),
        "the export goes on"
    );
    window
        .input_mut()
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .events
        .clear();
    for _ in 0..200 {
        window.step();
        if sent(&window, &ViewportCommand::Close) {
            break;
        }
    }
    assert!(
        sent(&window, &ViewportCommand::Close),
        "then the window closes"
    );
    assert!(png.exists(), "with the file written");
}

#[test]
fn a_png_export_over_a_project_is_refused_before_it_starts() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("other.asciitect");
    std::fs::write(&other, "asciitect 1\n").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            png: Some(other.clone()),
            ..Answers::default()
        },
    );
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::Export);
    window.run();
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.step();
    match &window.state().dialog {
        Some(Dialog::Error(message)) => assert!(message.contains("refusing"), "{message}"),
        _ => panic!("refused at once, before any export"),
    }
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "asciitect 1\n");
}

/// Makes the file what another program leaves behind: other bytes, and a modification time ten
/// seconds on, so that no clock granularity can mistake it for the file Asciitect wrote.
fn change_from_outside(path: &Path, bytes: &[u8]) {
    let before = std::fs::metadata(path).unwrap().modified().unwrap();
    std::fs::write(path, bytes).unwrap();
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(before + Duration::from_secs(10))
        .unwrap();
}

/// A window that saved its drawing in `dir` as `art.asciitect`, and was drawn on since.
fn saved_then_drawn_on(dir: &Path) -> Window {
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.join("art")),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    assert!(dir.join("art.asciitect").exists());
    click(&mut window, 3, 2);
    window
}

#[test]
fn ctrl_s_on_a_file_changed_on_disk_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    change_from_outside(&saved, b"written by someone else");
    ctrl(&mut window, Key::S);
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ChangedOnDisk { .. }
    )));
    window.get_by_label("The file changed on disk");
    window.get_by_label(
        "Another program changed art.asciitect after Asciitect last opened or saved it.",
    );
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert_eq!(std::fs::read(&saved).unwrap(), b"written by someone else");
    assert_eq!(window.state().editor.title(), "art *");

    // Replace writes over it, and asks nothing more.
    ctrl(&mut window, Key::S);
    press(&mut window, "Replace");
    assert!(window.state().dialog.is_none());
    assert_eq!(&project(&saved), window.state().editor.session.doc());
    assert_eq!(window.state().editor.title(), "art");

    // Save as… keeps the other program's file and writes the drawing elsewhere.
    click(&mut window, 4, 2);
    change_from_outside(&saved, b"changed once more");
    ctrl(&mut window, Key::S);
    let other = dir.path().join("other.asciitect");
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.path().join("other")),
            ..Answers::default()
        },
    );
    press(&mut window, "Save as…");
    assert_eq!(&project(&other), window.state().editor.session.doc());
    assert_eq!(std::fs::read(&saved).unwrap(), b"changed once more");
    assert_eq!(window.state().editor.path.as_deref(), Some(other.as_path()));
    assert!(!window.state().editor.is_modified());
}

#[test]
fn a_touched_file_saves_without_asking() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    // The same bytes under a later date: a backup tool or a sync client did that, not a person.
    change_from_outside(&saved, &std::fs::read(&saved).unwrap());
    ctrl(&mut window, Key::S);
    assert!(window.state().dialog.is_none());
    assert_eq!(&project(&saved), window.state().editor.session.doc());
    assert!(!window.state().editor.is_modified());
}

#[test]
fn a_file_removed_from_the_disk_is_saved_again_without_asking() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    std::fs::remove_file(&saved).unwrap();
    ctrl(&mut window, Key::S);
    assert!(window.state().dialog.is_none());
    assert_eq!(&project(&saved), window.state().editor.session.doc());
}

#[test]
fn closing_with_a_file_changed_on_disk_asks_and_cancel_keeps_the_window() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    change_from_outside(&saved, b"written by someone else");
    assert!(close_button(&mut window), "the request is refused");
    press(&mut window, "Save changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ChangedOnDisk { .. }
    )));
    press(&mut window, "Cancel");
    window.step();
    window.step();
    assert!(!sent(&window, &ViewportCommand::Close));
    assert!(window.state().dialog.is_none());
    assert!(window.state().editor.is_modified());
    assert_eq!(std::fs::read(&saved).unwrap(), b"written by someone else");

    // Replace goes on with the close that was asked.
    assert!(close_button(&mut window), "the request is refused");
    press(&mut window, "Save changes");
    window
        .get_by_role_and_label(Role::Button, "Replace")
        .click();
    window.step();
    window.step();
    assert_eq!(&project(&saved), window.state().editor.session.doc());
    assert!(sent(&window, &ViewportCommand::Close));
}

#[test]
fn a_project_opened_step_by_step_knows_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let (path, doc) = large_project(dir.path());
    // Untouched since it was read, the file is saved without a question; changed, it asks.
    for changed in [false, true] {
        let mut window = window();
        window.state_mut().pilot = asciitect_app::work::Pilot::InFrame { budget: 1 };
        answer_with(
            &mut window,
            Answers {
                open: Some(path.clone()),
                ..Answers::default()
            },
        );
        window.key_press_modifiers(Modifiers::COMMAND, Key::O);
        window.step();
        assert!(dialog_is(&window, |d| matches!(d, Dialog::Working(_))));
        for _ in 0..100 {
            if window.state().dialog.is_none() {
                break;
            }
            window.step();
        }
        assert_eq!(window.state().editor.session.doc(), &doc);
        if changed {
            change_from_outside(&path, b"written by someone else");
        }
        ctrl(&mut window, Key::S);
        assert_eq!(
            dialog_is(&window, |d| matches!(d, Dialog::ChangedOnDisk { .. })),
            changed
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), b"written by someone else");
}

#[test]
fn a_project_opened_at_launch_knows_its_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    std::fs::write(
        &path,
        write_project(Editor::blank(5, 3).unwrap().session.doc()),
    )
    .unwrap();
    // Untouched since it was read, the file is saved without a question; changed, it asks.
    for changed in [false, true] {
        let mut window = window_of(asciitect_app::App::new().with_document(&path));
        if changed {
            change_from_outside(&path, b"written by someone else");
        }
        ctrl(&mut window, Key::S);
        assert_eq!(
            dialog_is(&window, |d| matches!(d, Dialog::ChangedOnDisk { .. })),
            changed
        );
    }
    assert_eq!(std::fs::read(&path).unwrap(), b"written by someone else");
}

#[test]
fn save_as_does_not_ask_about_a_file_changed_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    change_from_outside(&saved, b"written by someone else");
    let other = dir.path().join("other.asciitect");
    answer_with(
        &mut window,
        Answers {
            save: Some(other.clone()),
            ..Answers::default()
        },
    );
    window.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    window.run();
    assert!(window.state().dialog.is_none(), "straight to the picker");
    assert_eq!(&project(&other), window.state().editor.session.doc());
    assert_eq!(std::fs::read(&saved).unwrap(), b"written by someone else");
    assert_eq!(window.state().editor.path.as_deref(), Some(other.as_path()));
}

#[test]
fn escape_on_a_file_changed_on_disk_cancels_and_drops_what_waited() {
    let dir = tempfile::tempdir().unwrap();
    let saved = dir.path().join("art.asciitect");
    let mut window = saved_then_drawn_on(dir.path());
    change_from_outside(&saved, b"written by someone else");
    assert!(close_button(&mut window), "the request is refused");
    press(&mut window, "Save changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ChangedOnDisk { .. }
    )));
    window.key_press(Key::Escape);
    window.run();
    window.step();
    window.step();
    assert!(window.state().dialog.is_none());
    assert!(
        !sent(&window, &ViewportCommand::Close),
        "the close is given up"
    );
    assert_eq!(std::fs::read(&saved).unwrap(), b"written by someone else");
    assert!(window.state().editor.is_modified());
}

#[test]
fn escape_on_a_file_to_replace_cancels_and_drops_what_waited() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.asciitect");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.path().join("castle")),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ReplaceExisting { .. }
    )));
    window.key_press(Key::Escape);
    window.run();
    assert!(
        window.state().dialog.is_none(),
        "no new document is offered"
    );
    assert_eq!(std::fs::read(&existing).unwrap(), b"mine");
    assert!(window.state().editor.is_modified());
}

#[test]
fn a_png_that_would_be_refused_is_refused_without_asking_to_replace_it() {
    let dir = tempfile::tempdir().unwrap();
    // The open project is called castle.png: a PNG typed as "castle" gets the same name.
    let project_file = dir.path().join("castle.png");
    let mut window = window();
    window.state_mut().editor.save(&project_file).unwrap();
    let saved = std::fs::read(&project_file).unwrap();
    answer_with(
        &mut window,
        Answers {
            png: Some(dir.path().join("castle")),
            ..Answers::default()
        },
    );
    press(&mut window, "Export…");
    press(&mut window, "Export");
    match &window.state().dialog {
        Some(Dialog::Error(message)) => assert!(message.contains("refusing"), "{message}"),
        _ => panic!("refused at once, with no question"),
    }
    assert_eq!(std::fs::read(&project_file).unwrap(), saved);
}

#[test]
fn a_name_typed_without_extension_asks_before_replacing() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.asciitect");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.path().join("castle")),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ReplaceExisting { .. }
    )));
    window.get_by_label("Replace castle.asciitect?");
    window.get_by_label("A file with this name already exists in this folder.");
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert_eq!(std::fs::read(&existing).unwrap(), b"mine");
    assert!(window.state().editor.is_modified());

    ctrl(&mut window, Key::S);
    press(&mut window, "Replace");
    assert!(window.state().dialog.is_none());
    assert_eq!(&project(&existing), window.state().editor.session.doc());
    assert_eq!(window.state().editor.title(), "castle");
}

#[test]
fn replacing_a_file_named_without_extension_goes_on_with_the_step_that_waited() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.asciitect");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.path().join("castle")),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ReplaceExisting { .. }
    )));
    press(&mut window, "Cancel");
    assert_eq!(std::fs::read(&existing).unwrap(), b"mine");
    assert!(window.state().dialog.is_none(), "the step is given up");
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    press(&mut window, "Replace");
    assert_eq!(&project(&existing), window.state().editor.session.doc());
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
}

#[test]
fn a_png_named_without_extension_asks_before_replacing_too() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.png");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            png: Some(dir.path().join("castle")),
            ..Answers::default()
        },
    );
    press(&mut window, "Export…");
    press(&mut window, "Export");
    window.get_by_label("Replace castle.png?");
    press(&mut window, "Cancel");
    assert_eq!(std::fs::read(&existing).unwrap(), b"mine");
    assert!(window.state().dialog.is_none());

    press(&mut window, "Export…");
    press(&mut window, "Export");
    press(&mut window, "Replace");
    assert!(std::fs::read(&existing).unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn a_full_name_or_a_new_name_asks_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.asciitect");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    // The whole name was typed: the system's dialog asked about it already.
    answer_with(
        &mut window,
        Answers {
            save: Some(existing.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    assert!(window.state().dialog.is_none());
    assert_eq!(&project(&existing), window.state().editor.session.doc());
    // A name no file has once the extension is added.
    answer_with(
        &mut window,
        Answers {
            save: Some(dir.path().join("fresh")),
            ..Answers::default()
        },
    );
    window.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    window.run();
    assert!(window.state().dialog.is_none());
    assert!(dir.path().join("fresh.asciitect").exists());
}

/// A picker whose dialogs open beside the window, as on Linux: each one waits for the test to
/// answer it, and the test keeps what was asked.
#[derive(Clone, Default)]
struct Beside {
    asked: Rc<RefCell<Vec<Ask>>>,
    open: Rc<RefCell<Option<Sender<Option<PathBuf>>>>>,
    folder: Rc<RefCell<Option<PathBuf>>>,
    failed: Rc<Cell<bool>>,
}

impl Beside {
    /// What the dialogs opened so far asked for, oldest first.
    fn asked(&self) -> Vec<Ask> {
        self.asked.borrow().clone()
    }

    /// Answers the dialog that is open; `None` is a dialog closed without a choice.
    fn answer(&self, path: Option<PathBuf>) {
        let sender = self.open.borrow_mut().take().expect("no dialog is open");
        sender.send(path).unwrap();
    }

    /// Ends the dialog's thread without an answer.
    fn lose(&self) {
        drop(self.open.borrow_mut().take().expect("no dialog is open"));
    }

    /// The system could not open the dialog: the thread ends with nothing, and says why.
    fn break_down(&self) {
        self.failed.set(true);
        self.answer(None);
    }
}

impl Picker for Beside {
    fn open_project(&self) -> Option<PathBuf> {
        unreachable!("a dialog beside the window never answers at once")
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        unreachable!("a dialog beside the window never answers at once")
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        unreachable!("a dialog beside the window never answers at once")
    }

    fn directory(&self) -> Option<PathBuf> {
        self.folder.borrow().clone()
    }

    fn remember_directory(&self, dir: &Path) {
        *self.folder.borrow_mut() = Some(dir.to_path_buf());
    }

    fn could_not_open(&self) -> bool {
        self.failed.replace(false)
    }

    fn ask_apart(&self, ask: &Ask) -> Option<Receiver<Option<PathBuf>>> {
        let (sender, receiver) = channel();
        self.asked.borrow_mut().push(ask.clone());
        *self.open.borrow_mut() = Some(sender);
        Some(receiver)
    }
}

/// Makes the window's file dialogs open beside it, and hands back the picker that holds them.
fn open_beside(window: &mut Window) -> Beside {
    let beside = Beside::default();
    window.state_mut().picker = Box::new(beside.clone());
    beside
}

fn waiting(window: &Window) -> bool {
    dialog_is(window, |d| matches!(d, Dialog::Choosing(_)))
}

const WAITING: &str = "Waiting for the file dialog…";

#[test]
fn the_drawing_waits_for_the_file_dialog() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    window.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    window.run();
    assert!(waiting(&window));
    window.get_by_label(WAITING);
    assert_eq!(beside.asked(), [Ask::SaveProject("Untitled".into())]);
    // The drawing behind takes no stroke and no shortcut, and the dialog has no way out of its
    // own: the file dialog beside it is the one to answer.
    click(&mut window, 3, 2);
    ctrl(&mut window, Key::Z);
    window.key_press(Key::Escape);
    window.run();
    assert!(waiting(&window), "still waiting");
    assert_eq!(painted(&window), 1, "nothing painted, nothing undone");
    assert!(window.state().editor.is_modified());
    beside.answer(Some(dir.path().join("art")));
    window.run();
    let saved = dir.path().join("art.asciitect");
    assert_eq!(&project(&saved), window.state().editor.session.doc());
    assert_eq!(window.state().editor.title(), "art");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_dialog_that_answers_later_goes_on_with_what_was_asked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kept.asciitect");
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    assert!(waiting(&window));
    assert!(!path.exists(), "nothing is written before the answer");
    beside.answer(Some(path.clone()));
    window.run();
    assert!(path.exists());
    assert!(!window.state().editor.is_modified());
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
}

/// A dialog that ends without a file, for whatever reason, leaves everything as it was.
fn assert_nothing_changed(window: &Window, dir: &Path) {
    assert!(window.state().dialog.is_none(), "no dialog, no error");
    assert_eq!(
        std::fs::read_dir(dir).unwrap().count(),
        0,
        "nothing written"
    );
    assert!(window.state().editor.is_modified());
    assert_eq!(painted(window), 1, "nothing replaced");
}

#[test]
fn a_dialog_closed_without_a_choice_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    assert!(waiting(&window));
    beside.answer(None);
    window.run();
    assert_nothing_changed(&window, dir.path());
}

#[test]
fn a_dialog_whose_thread_died_counts_as_cancelled() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::N);
    press(&mut window, "Save changes");
    assert!(waiting(&window));
    beside.lose();
    window.run();
    assert_nothing_changed(&window, dir.path());
}

const NO_DIALOG: &str =
    "No file dialog could open. Install xdg-desktop-portal or zenity, then try again.";

fn error_is(window: &Window, expected: &str) -> bool {
    matches!(&window.state().dialog, Some(Dialog::Error(message)) if message == expected)
}

#[test]
fn a_file_dialog_that_could_not_open_says_what_to_install() {
    let mut window = window();
    let beside = open_beside(&mut window);
    ctrl(&mut window, Key::O);
    assert!(waiting(&window));
    beside.break_down();
    window.run();
    assert!(error_is(&window, NO_DIALOG));
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_file_dialog_closed_by_the_person_says_nothing() {
    let mut window = window();
    let beside = open_beside(&mut window);
    ctrl(&mut window, Key::O);
    beside.answer(None);
    window.run();
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_dialog_that_did_open_is_not_blamed_for_an_earlier_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    std::fs::write(
        &path,
        write_project(Editor::blank(4, 3).unwrap().session.doc()),
    )
    .unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    // The system tried a service that is not there, logged it, and then served the dialog.
    beside.failed.set(true);
    ctrl(&mut window, Key::O);
    beside.answer(Some(path));
    window.run();
    assert!(window.state().dialog.is_none());
    ctrl(&mut window, Key::O);
    beside.answer(None);
    window.run();
    assert!(
        window.state().dialog.is_none(),
        "the person closed this one, whatever the first one logged"
    );
}

#[test]
fn a_window_asked_to_close_while_a_dialog_is_open_waits_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    window.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
    window.run();
    assert!(close_button(&mut window), "the request is refused");
    assert!(waiting(&window), "the file dialog beside it is not dropped");
    beside.answer(Some(dir.path().join("art")));
    // Saved, nothing left to lose: the close that was asked goes through.
    for _ in 0..3 {
        window.step();
    }
    assert!(sent(&window, &ViewportCommand::Close));
    assert!(dir.path().join("art.asciitect").exists());
}

#[test]
fn the_folder_of_a_file_chosen_later_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    ctrl(&mut window, Key::S);
    beside.answer(None);
    window.run();
    assert_eq!(beside.directory(), None, "a closed dialog moves no folder");
    ctrl(&mut window, Key::S);
    beside.answer(Some(dir.path().join("art")));
    window.run();
    assert_eq!(beside.directory().as_deref(), Some(dir.path()));
}

#[test]
fn a_name_chosen_later_without_extension_asks_before_replacing_too() {
    let dir = tempfile::tempdir().unwrap();
    let existing = dir.path().join("castle.asciitect");
    std::fs::write(&existing, "mine").unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    click(&mut window, 2, 2);
    ctrl(&mut window, Key::S);
    beside.answer(Some(dir.path().join("castle")));
    window.run();
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::ReplaceExisting { .. }
    )));
    assert_eq!(std::fs::read(&existing).unwrap(), b"mine");
    press(&mut window, "Replace");
    assert_eq!(&project(&existing), window.state().editor.session.doc());
}

#[test]
fn a_project_chosen_later_opens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("small.asciitect");
    let other = Editor::blank(4, 3).unwrap();
    std::fs::write(&path, write_project(other.session.doc())).unwrap();
    let mut window = window();
    let beside = open_beside(&mut window);
    ctrl(&mut window, Key::O);
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::OpenProject]);
    beside.answer(Some(path.clone()));
    window.run();
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), other.session.doc());
    assert_eq!(editor.path.as_deref(), Some(path.as_path()));
}

#[test]
fn a_png_chosen_later_is_exported_at_the_chosen_scale() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("frame.png");
    let mut window = window();
    let beside = open_beside(&mut window);
    press(&mut window, "Export…");
    press(&mut window, "Export");
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::SavePng("Untitled".into())]);
    assert!(!png.exists());
    beside.answer(Some(png.clone()));
    window.run();
    assert!(window.state().dialog.is_none());
    let decoder = png::Decoder::new(std::io::Cursor::new(std::fs::read(&png).unwrap()));
    let info = decoder.read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (512, 256));
}

/// Two frames, so that the GIF page has an animation to prepare.
fn animation() -> asciitect_core::Document {
    let mut doc =
        asciitect_core::Document::new(3, 1, asciitect_core::Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(125);
    doc
}

#[test]
fn a_gif_chosen_later_is_the_previewed_animation() {
    let dir = tempfile::tempdir().unwrap();
    let gif = dir.path().join("animation.gif");
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(animation());
    let mut window = window_of(app);
    let beside = open_beside(&mut window);
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    window.step();
    window.step();
    wait_for_the_gif(&mut window);
    let Some(Dialog::Export { gif: prepared, .. }) = &window.state().dialog else {
        panic!("the export dialog is closed");
    };
    let prepared = prepared.prepared_bytes().unwrap().to_vec();
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.step();
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::SaveGif("Untitled".into())]);
    beside.answer(Some(gif.clone()));
    window.run();
    assert_eq!(std::fs::read(&gif).unwrap(), prepared);
}

#[test]
fn a_text_chosen_later_is_the_previewed_text() {
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("art.txt");
    let mut doc = asciitect_core::Document::new(3, 1, asciitect_io::default_font()).unwrap();
    let cell = asciitect_core::Cell {
        ink: Some(asciitect_core::Ink {
            glyph: doc.font.by_char('H').unwrap(),
            fg: asciitect_core::ColorId(0),
        }),
        bg: None,
    };
    doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(doc);
    let mut window = window_of(app);
    let beside = open_beside(&mut window);
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::Export);
    window.run();
    window.get_by_role_and_label(Role::Button, "TXT").click();
    window.run_steps(3);
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.run_steps(3);
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::SaveText("Untitled".into())]);
    beside.answer(Some(text.clone()));
    window.run();
    assert_eq!(std::fs::read_to_string(&text).unwrap(), "H\n");
}

/// A font of one glyph, written in `dir`.
fn font_file(dir: &Path) -> PathBuf {
    let mut font = asciitect_core::Font::new(2, 2).unwrap();
    font.insert(
        asciitect_core::GlyphId(900),
        Some('#'),
        vec![true, false, false, true],
    )
    .unwrap();
    let path = dir.join("source.asciifont");
    std::fs::write(&path, asciitect_io::write_font_file(&font)).unwrap();
    path
}

#[test]
fn a_font_chosen_later_is_opened_in_the_panel() {
    let dir = tempfile::tempdir().unwrap();
    let source = font_file(dir.path());
    let mut window = window();
    let beside = open_beside(&mut window);
    window.get_by_label("Fonts…").click();
    window.run();
    window.get_by_label("Import…").click();
    window.run();
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::OpenFont]);
    beside.answer(Some(source));
    window.run();
    assert!(window.state().dialog.is_none());
    font_apply(&window).click();
    window.run();
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
}

#[test]
fn a_font_name_chosen_later_receives_the_document_font() {
    let dir = tempfile::tempdir().unwrap();
    let exported = dir.path().join("exported.asciifont");
    let mut window = window();
    let beside = open_beside(&mut window);
    window.get_by_label("Fonts…").click();
    window.run();
    font_row_menu(&mut window, "Document font");
    menu_entry(&mut window, "Export .asciifont…");
    assert!(waiting(&window));
    assert_eq!(beside.asked(), [Ask::SaveFont("Untitled".into())]);
    beside.answer(Some(exported.clone()));
    window.run();
    let restored =
        asciitect_io::read_font_file(&std::fs::read_to_string(exported).unwrap()).unwrap();
    assert_eq!(restored, window.state().editor.session.doc().font);
}

/// A font of "Yours" is proposed under its own name, and the font written is its own, even
/// when the answer comes later.
#[test]
fn a_kept_font_exported_later_is_proposed_under_its_name_and_written_as_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("fonts");
    std::fs::create_dir_all(&library).unwrap();
    let source = font_file(dir.path());
    let font = asciitect_io::read_font_file(&std::fs::read_to_string(&source).unwrap()).unwrap();
    std::fs::copy(&source, library.join("Castle font.asciifont")).unwrap();
    let exported = dir.path().join("exported.asciifont");
    let mut window = window_with_font_folder(&library);
    let beside = open_beside(&mut window);
    window.get_by_label("Fonts…").click();
    window.run();
    font_row_menu(&mut window, "Castle font");
    menu_entry(&mut window, "Export .asciifont…");
    assert_eq!(beside.asked(), [Ask::SaveFont("Castle font".into())]);
    beside.answer(Some(exported.clone()));
    window.run();
    let written =
        asciitect_io::read_font_file(&std::fs::read_to_string(exported).unwrap()).unwrap();
    assert_eq!(written, font);
    assert_ne!(written, window.state().editor.session.doc().font);
}
