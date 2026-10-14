mod common;

use asciitect_app::{App, dialogs::Dialog, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::Tool;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use std::path::PathBuf;

fn floating_window() -> Window {
    let mut initial = Editor::blank(6, 4).unwrap();
    initial.session.pointer_down(0, 0);
    initial.session.pointer_up(0, 0);
    let mut app = App::new();
    app.editor = Editor::new(initial.session.doc().clone());
    app.editor.session.tool = Tool::Select;
    app.editor.session.pointer_down(0, 0);
    app.editor.session.pointer_up(0, 0);
    app.editor.session.copy();
    app.editor.session.paste(2, 1);
    window_of(app)
}

#[test]
fn arrows_position_the_paste_enter_confirms_and_escape_cancels() {
    let mut window = floating_window();
    window.key_press(Key::ArrowRight);
    window.key_press(Key::ArrowDown);
    window.run();
    assert_eq!(painted(&window), 1);
    window.key_press(Key::Enter);
    window.run();
    assert_eq!(char_at(&window, 3, 2), Some('#'));
    window.state_mut().editor.session.undo();
    assert_eq!(painted(&window), 1);
    window.state_mut().editor.session.paste(4, 3);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(painted(&window), 1);
}

#[test]
fn escape_cancels_line_and_rectangle_before_pointer_release() {
    for action in [Action::Line, Action::Rect] {
        let mut window = window();
        window.state_mut().perform(action);
        let before = window.state().editor.session.doc().clone();
        let start = cell_center(&window, 2, 2);
        let end = cell_center(&window, 6, 5);
        send(
            &mut window,
            [
                Event::PointerMoved(start),
                button(start, PointerButton::Primary, true),
                Event::PointerMoved(end),
            ],
        );
        assert!(!window.state().editor.session.preview().is_empty());
        window.key_press(Key::Escape);
        window.run();
        send(&mut window, [button(end, PointerButton::Primary, false)]);
        assert!(
            window.state().editor.session.doc() == &before,
            "{action:?} must not paint after Escape"
        );
        assert!(window.state().editor.session.preview().is_empty());
        assert!(!window.state().editor.session.can_undo());
    }
}

#[test]
fn new_and_close_protect_a_floating_paste_even_when_the_document_was_saved() {
    let mut window = floating_window();
    assert!(!window.state().editor.is_modified());
    window.state_mut().perform(Action::New);
    window.run();
    assert!(matches!(
        window.state().dialog,
        Some(Dialog::Unsaved { .. })
    ));
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    let mut window = floating_window();
    window
        .input_mut()
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .events
        .push(ViewportEvent::Close);
    window.run();
    assert!(matches!(
        window.state().dialog,
        Some(Dialog::Unsaved { .. })
    ));
}

struct Files(PathBuf, PathBuf);
impl Picker for Files {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        Some(self.1.clone())
    }
}

#[test]
fn saving_and_exporting_confirm_the_floating_cells() {
    let directory = tempfile::tempdir().unwrap();
    let project = directory.path().join("placed.asciitect");
    let png = directory.path().join("placed.png");
    let mut window = floating_window();
    window.state_mut().picker = Box::new(Files(project.clone(), png.clone()));
    window.state_mut().perform(Action::Save);
    window.run();
    let saved = asciitect_io::read_project(&std::fs::read_to_string(project).unwrap()).unwrap();
    assert!(saved.cel(0, 0).unwrap().get(2, 1).unwrap().ink.is_some());
    assert!(!window.state().editor.is_modified());
    window.state_mut().editor.session.paste(4, 3);
    window.state_mut().perform(Action::Export);
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
    }
    window.run();
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(char_at(&window, 4, 3), Some('#'));
    let mut reader = png::Decoder::new(std::io::Cursor::new(std::fs::read(png).unwrap()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let expected =
        asciitect_render::render_frame(window.state().editor.session.doc(), 0, 2).unwrap();
    assert_eq!((info.width, info.height), (expected.width, expected.height));
    assert!(
        pixels[..info.buffer_size()] == expected.rgba,
        "the exported pixels include the confirmed placement"
    );
}

#[test]
fn the_apply_button_places_a_floating_paste() {
    let mut window = floating_window();
    window
        .get_by_role_and_label(Role::Button, "Apply · Enter")
        .click();
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(char_at(&window, 2, 1), Some('#'));
    assert_eq!(painted(&window), 2);
}
