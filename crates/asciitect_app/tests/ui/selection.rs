use crate::common::*;
use asciitect_app::view::MIN_ZOOM;
use asciitect_app::{App, dialogs::Dialog, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::Tool;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton, Rect, ViewportEvent, ViewportId, vec2};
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
fn escape_cancels_rectangle_and_ellipse_before_pointer_release() {
    for action in [Action::Rect, Action::Ellipse] {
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
    window.get_by_role_and_label(Role::Button, "Apply").click();
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(char_at(&window, 2, 1), Some('#'));
    assert_eq!(painted(&window), 2);
}

/// Copies the painted cell (1, 1) and zooms right out, so the image has a margin around it.
fn copy_a_cell_and_leave_a_margin(window: &mut Window) {
    click(window, 1, 1);
    window.state_mut().editor.session.tool = Tool::Select;
    click(window, 1, 1);
    window.state_mut().perform(Action::Copy);
    window.state_mut().editor.view.zoom = MIN_ZOOM;
    window.run();
}

#[test]
fn pasting_with_the_pointer_in_the_margin_pastes_inside_the_image() {
    let mut window = window();
    copy_a_cell_and_leave_a_margin(&mut window);
    let (cols, rows) = {
        let doc = window.state().editor.session.doc();
        (doc.cols() as i32, doc.rows() as i32)
    };
    // Above and left of the image, then right of its last cell (the bar of the selection lies
    // in the margin under the image).
    let corners = [
        (cell_rect(&window, 0, 0).min - vec2(20.0, 20.0), (0, 0)),
        (
            cell_rect(&window, cols - 1, rows - 1).right_center() + vec2(20.0, 0.0),
            (cols - 1, rows - 1),
        ),
    ];
    for (pointer, expected) in corners {
        send(&mut window, [Event::PointerMoved(pointer)]);
        let (x, y) = window
            .state()
            .editor
            .hover
            .expect("the pointer is over the canvas");
        assert!(
            x < 0 || y < 0 || x >= cols || y >= rows,
            "the pointer is in the margin, over the cell ({x}, {y})"
        );
        send(&mut window, [Event::Paste("x".into())]);
        let outline = window.state().editor.session.selection_outline();
        let outline = outline.expect("the paste floats").bounds();
        assert_eq!((outline.x, outline.y), expected);
        window.key_press(Key::Escape);
        window.run();
        assert!(!window.state().editor.session.has_floating_selection());
    }
}

/// The paste action does the same as the paste event: the menu and the toolbar ask for it.
#[test]
fn the_paste_action_with_the_pointer_in_the_margin_pastes_inside_the_image() {
    let mut window = window();
    copy_a_cell_and_leave_a_margin(&mut window);
    let pointer = cell_rect(&window, 0, 0).min - vec2(20.0, 20.0);
    send(&mut window, [Event::PointerMoved(pointer)]);
    let (x, y) = window
        .state()
        .editor
        .hover
        .expect("the pointer is over the canvas");
    assert!(x < 0 && y < 0, "the pointer is in the margin: ({x}, {y})");
    window.state_mut().perform(Action::Paste);
    window.run();
    let outline = window.state().editor.session.selection_outline();
    let outline = outline.expect("the paste floats").bounds();
    assert_eq!((outline.x, outline.y), (0, 0));
}

/// The shapes of the last frame that lie inside `area`.
fn shapes_inside(window: &Window, area: Rect) -> usize {
    let shapes = &window.output().shapes;
    let inside = |clipped: &&eframe::egui::epaint::ClippedShape| {
        area.contains_rect(clipped.shape.visual_bounding_rect())
    };
    shapes.iter().filter(inside).count()
}

/// The shapes drawn over a paste of `w` by `h` cells, which floats over the cells from (1, 1).
fn shapes_over_a_paste(w: i32, h: i32) -> usize {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let session = &mut app.editor.session;
    for y in 0..h {
        for x in 0..w {
            session.pointer_down(x, y);
            session.pointer_up(x, y);
        }
    }
    session.tool = Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_drag(w - 1, h - 1);
    session.pointer_up(w - 1, h - 1);
    session.copy();
    session.paste(1, 1);
    let window = window_of(app);
    let area = cell_rect(&window, 1, 1).union(cell_rect(&window, w, h));
    // The outline is drawn around the cells.
    shapes_inside(&window, area.expand(2.0))
}

#[test]
fn a_floating_paste_is_drawn_in_as_few_shapes_whatever_its_size() {
    let small = shapes_over_a_paste(2, 1);
    assert!(small > 0, "the paste is drawn");
    assert_eq!(shapes_over_a_paste(14, 6), small);
}
