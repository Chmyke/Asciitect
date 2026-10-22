//! The mirror axes on the canvas: each one painted where it lies, and moved by its handle in
//! half cells.

use asciitect_text::{Phrase, ToolText};
use std::path::PathBuf;

use crate::common::*;
use asciitect_app::editor::Editor;
use asciitect_app::files::Picker;
use asciitect_app::mirror_axis::Axis;
use asciitect_app::resize::Handle;
use asciitect_app::shortcuts::Action;
use asciitect_app::{App, dialogs::Dialog, theme};
use asciitect_core::{Mirror, Session};
use eframe::egui::accesskit::Role;
use eframe::egui::{CursorIcon, Event, Key, Modifiers, PointerButton, Pos2, Shape, Vec2, vec2};
use egui_kittest::kittest::Queryable;

/// A window on a blank 16 x 8 drawing whose axes are already at `mirror`, with nothing to undo.
fn mirrored(mirror: Mirror) -> Window {
    let mut session = Session::new(Editor::blank(16, 8).unwrap().session.doc().clone());
    assert!(session.set_mirror(mirror));
    let mut app = App::new();
    app.editor = Editor::new(session.doc().clone());
    let mut window = window_of(app);
    // Large enough for half a cell to be several points, small enough for every handle to show.
    window.state_mut().editor.view.zoom = 4.0;
    window.run();
    window
}

/// Both axes in the middle of the 16 x 8 drawing.
const MIDDLE: Mirror = Mirror {
    vertical: Some(16),
    horizontal: Some(8),
};

/// The dashes the last frame drew in violet, as (from, to).
fn violet_lines(window: &Window) -> Vec<(Pos2, Pos2)> {
    fn collect(shape: &Shape, found: &mut Vec<(Pos2, Pos2)>) {
        match shape {
            Shape::LineSegment {
                points: [from, to],
                stroke,
            } if stroke.color == theme::VIOLET => found.push((*from, *to)),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found
}

/// The x of the vertical violet dashes, and the y of the horizontal ones, each listed once.
fn axis_places(window: &Window) -> (Vec<f32>, Vec<f32>) {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for (from, to) in violet_lines(window) {
        if from.x == to.x && !xs.contains(&from.x) {
            xs.push(from.x);
        } else if from.y == to.y && !ys.contains(&from.y) {
            ys.push(from.y);
        }
    }
    (xs, ys)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn mirror(window: &Window) -> Mirror {
    window.state().editor.session.mirror()
}

fn size(window: &Window) -> (u32, u32) {
    let doc = window.state().editor.session.doc();
    (doc.cols(), doc.rows())
}

fn handle_center(window: &Window, axis: Axis) -> Pos2 {
    window.get_by_label(&axis.name().show()).rect().center()
}

/// Width and height of one cell on screen, in points.
fn cell_size(window: &Window) -> Vec2 {
    cell_center(window, 1, 1) - cell_center(window, 0, 0)
}

#[test]
fn an_axis_on_is_painted_where_it_lies() {
    // Between two columns, then through the middle of a column; the same for the rows.
    for (vertical, horizontal) in [(16, 8), (15, 7)] {
        let window = mirrored(Mirror {
            vertical: Some(vertical),
            horizontal: Some(horizontal),
        });
        let (xs, ys) = axis_places(&window);
        let x = if vertical % 2 == 0 {
            cell_rect(&window, vertical as i32 / 2, 0).left()
        } else {
            cell_center(&window, vertical as i32 / 2, 0).x
        };
        let y = if horizontal % 2 == 0 {
            cell_rect(&window, 0, horizontal as i32 / 2).top()
        } else {
            cell_center(&window, 0, horizontal as i32 / 2).y
        };
        assert_eq!(xs.len(), 1, "one vertical axis: {xs:?}");
        assert!(near(xs[0], x), "vertical {vertical}: {} for {x}", xs[0]);
        assert_eq!(ys.len(), 1, "one horizontal axis: {ys:?}");
        assert!(near(ys[0], y), "horizontal {horizontal}: {} for {y}", ys[0]);
        // Over the whole image, and no farther.
        let top = cell_rect(&window, 0, 0).top();
        let bottom = cell_rect(&window, 0, 7).bottom();
        let lines = violet_lines(&window);
        let span = lines
            .iter()
            .filter(|(from, to)| from.x == to.x)
            .fold((f32::MAX, f32::MIN), |(low, high), (from, to)| {
                (low.min(from.y).min(to.y), high.max(from.y).max(to.y))
            });
        assert!(span.0 >= top - 0.01 && span.1 <= bottom + 0.01, "{span:?}");
        assert!(span.1 - span.0 > (bottom - top) * 0.9, "{span:?}");
    }
    let window = mirrored(Mirror {
        vertical: Some(16),
        horizontal: None,
    });
    assert_eq!(axis_places(&window).1, Vec::<f32>::new(), "an axis off");
    assert!(
        window
            .query_by_label(&Axis::Horizontal.name().show())
            .is_none()
    );
}

#[test]
fn dragging_the_handle_moves_the_axis_by_half_cells() {
    let mut window = mirrored(MIDDLE);
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Vertical);
    // One cell and a half to the right, wandering down a little: three half cells.
    let to = from + vec2(cell.x * 1.5, 3.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    let drag = window
        .state()
        .editor
        .axis_drag
        .expect("the axis is dragged");
    assert_eq!((drag.axis, drag.from, drag.at), (Axis::Vertical, 16, 19));
    assert_eq!(
        mirror(&window),
        MIDDLE,
        "nothing is applied before the release"
    );
    assert_eq!(
        window.output().platform_output.cursor_icon,
        CursorIcon::ResizeHorizontal
    );
    // The painted axis follows the pointer.
    let (xs, _) = axis_places(&window);
    assert!(near(xs[0], cell_center(&window, 9, 0).x), "{xs:?}");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(window.state().editor.axis_drag, None);
    assert_eq!(mirror(&window).vertical, Some(19));
    assert_eq!(mirror(&window).horizontal, Some(8));
    assert!(window.state().editor.is_modified());
    // The other axis moves up and down.
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Horizontal);
    drag_points(&mut window, &[from, from - vec2(2.0, cell.y)]);
    assert_eq!(mirror(&window).horizontal, Some(6));
    // One undo step for each drag.
    window.state_mut().editor.session.undo();
    assert_eq!(mirror(&window).horizontal, Some(8));
    window.state_mut().editor.session.undo();
    assert_eq!(mirror(&window), MIDDLE);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn the_handle_tells_what_it_does() {
    let mut window = mirrored(MIDDLE);
    let at = handle_center(&window, Axis::Horizontal);
    send(&mut window, [Event::PointerMoved(at)]);
    assert_eq!(
        window.output().platform_output.cursor_icon,
        CursorIcon::ResizeVertical
    );
    // Tooltips wait for the pointer to rest.
    for _ in 0..40 {
        window.step();
    }
    window.run();
    assert!(
        window
            .query_by_label(&ToolText::DragAxisTip.show())
            .is_some()
    );
}

#[test]
fn the_axis_stays_inside_the_image() {
    let mut window = mirrored(MIDDLE);
    let from = handle_center(&window, Axis::Vertical);
    drag_points(&mut window, &[from, from + vec2(2000.0, 0.0)]);
    assert_eq!(mirror(&window).vertical, Some(31));
    let from = handle_center(&window, Axis::Vertical);
    drag_points(&mut window, &[from, from - vec2(4000.0, 0.0)]);
    assert_eq!(mirror(&window).vertical, Some(1));
    let from = handle_center(&window, Axis::Horizontal);
    drag_points(&mut window, &[from, from + vec2(0.0, 3000.0)]);
    assert_eq!(mirror(&window).horizontal, Some(15));
}

#[test]
fn escape_puts_the_axis_back_without_a_step() {
    let mut window = mirrored(MIDDLE);
    window.state_mut().editor.session.select_all();
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Vertical);
    let to = from + vec2(cell.x * 3.0, 0.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert!(window.state().editor.axis_drag.is_some());
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.axis_drag, None);
    let (xs, _) = axis_places(&window);
    assert!(near(xs[0], cell_rect(&window, 8, 0).left()), "back: {xs:?}");
    send(
        &mut window,
        [
            Event::PointerMoved(to + vec2(cell.x, 0.0)),
            button(to + vec2(cell.x, 0.0), PointerButton::Primary, false),
        ],
    );
    assert_eq!(mirror(&window), MIDDLE);
    assert!(!window.state().editor.session.can_undo());
    assert!(
        window.state().editor.session.selection().is_some(),
        "the Escape was the drag's"
    );
}

#[test]
fn a_drag_that_ends_where_it_began_adds_no_step() {
    let mut window = mirrored(MIDDLE);
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Vertical);
    drag_points(
        &mut window,
        &[from, from + vec2(cell.x * 2.0, 0.0), from + vec2(1.0, 0.0)],
    );
    assert_eq!(mirror(&window), MIDDLE);
    assert!(!window.state().editor.session.can_undo());
    assert!(!window.state().editor.is_modified());
}

#[test]
fn the_handle_takes_the_drag_over_the_middle_resize_grip() {
    let mut window = mirrored(MIDDLE);
    let grip = window.get_by_label(&Handle::Top.name().show()).rect();
    let triangle = window.get_by_label(&Axis::Vertical.name().show()).rect();
    assert!(
        grip.intersects(triangle),
        "the axis in the middle sits on the grip"
    );
    let cell = cell_size(&window);
    // Up and right from the triangle: the axis moves, the canvas keeps its size.
    let from = triangle.center();
    drag_points(&mut window, &[from, from + vec2(cell.x, -cell.y * 2.0)]);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(mirror(&window).vertical, Some(18));
    // Elsewhere along the band, the top side still resizes.
    let from = cell_center(&window, 3, 0) - vec2(0.0, cell.y / 2.0 + 9.0);
    drag_points(&mut window, &[from, from - vec2(0.0, cell.y * 2.0)]);
    assert_eq!(size(&window), (16, 10));
}

#[test]
fn no_handle_when_its_edge_is_off_screen() {
    let mut window = mirrored(MIDDLE);
    assert!(
        window
            .query_by_label(&Axis::Vertical.name().show())
            .is_some()
    );
    assert!(
        window
            .query_by_label(&Axis::Horizontal.name().show())
            .is_some()
    );
    window.state_mut().editor.view.zoom = 32.0;
    window.run();
    assert!(
        window
            .query_by_label(&Axis::Vertical.name().show())
            .is_none()
    );
    assert!(
        window
            .query_by_label(&Axis::Horizontal.name().show())
            .is_none()
    );
    let (xs, ys) = axis_places(&window);
    assert_eq!((xs.len(), ys.len()), (1, 1), "the axes still show");
}

struct Files(PathBuf);
impl Picker for Files {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

#[test]
fn an_exported_png_has_no_axis() {
    let directory = tempfile::tempdir().unwrap();
    let png = directory.path().join("mirrored.png");
    let mut window = mirrored(MIDDLE);
    click(&mut window, 2, 2);
    window.state_mut().picker = Box::new(Files(png.clone()));
    window.state_mut().perform(Action::Export);
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 1;
    }
    window.run();
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.run();
    let mut reader = png::Decoder::new(std::io::Cursor::new(std::fs::read(png).unwrap()))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    // The same drawing with its axes off.
    let mut plain = Session::new(window.state().editor.session.doc().clone());
    assert!(plain.set_mirror(Mirror::OFF));
    let expected = asciitect_render::render_frame(plain.doc(), 0, 1).unwrap();
    assert_eq!((info.width, info.height), (expected.width, expected.height));
    assert!(pixels[..info.buffer_size()] == expected.rgba);
    let violet = theme::VIOLET;
    assert!(
        !pixels[..info.buffer_size()]
            .chunks(4)
            .any(|p| p[..3] == [violet.r(), violet.g(), violet.b()]),
        "no violet pixel"
    );
}

/// Ctrl+Z, with the command modifier, as one event.
fn undo_key() -> Event {
    Event::Key {
        key: Key::Z,
        physical_key: Some(Key::Z),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }
}

#[test]
fn undo_during_an_axis_drag_wins() {
    let mut window = mirrored(Mirror {
        vertical: None,
        horizontal: Some(8),
    });
    // "Mirror left-right" turned on: the step Ctrl+Z takes back.
    assert!(window.state_mut().editor.session.set_mirror(MIDDLE));
    window.run();
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Vertical);
    let to = from + vec2(cell.x * 2.0, 0.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert!(window.state().editor.axis_drag.is_some());
    send(&mut window, [undo_key()]);
    assert_eq!(mirror(&window).vertical, None, "the undo turned it off");
    assert_eq!(axis_places(&window).0, Vec::<f32>::new(), "no axis painted");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(window.state().editor.axis_drag, None);
    assert_eq!(
        mirror(&window).vertical,
        None,
        "the release turns nothing on"
    );
    assert!(window.state().editor.session.can_redo(), "the redo is kept");
    window.state_mut().editor.session.redo();
    assert_eq!(mirror(&window), MIDDLE);
}

#[test]
fn the_release_frame_moves_the_axis_to_the_pointer() {
    let mut window = mirrored(MIDDLE);
    let cell = cell_size(&window);
    let from = handle_center(&window, Axis::Vertical);
    // Half a cell: one half cell, and the drag has begun.
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(from + vec2(cell.x * 0.5, 0.0)),
        ],
    );
    assert_eq!(
        window.state().editor.axis_drag.map(|drag| drag.at),
        Some(17)
    );
    // One frame moves the pointer a cell further and releases it there.
    let to = from + vec2(cell.x * 1.5, 0.0);
    window.input_mut().events.extend([
        Event::PointerMoved(to),
        button(to, PointerButton::Primary, false),
    ]);
    window.run();
    assert_eq!(window.state().editor.axis_drag, None);
    assert_eq!(mirror(&window).vertical, Some(19));
}
