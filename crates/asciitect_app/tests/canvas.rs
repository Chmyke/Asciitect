mod common;

use asciitect_app::canvas::TOO_LARGE;
use asciitect_app::editor::Editor;
use asciitect_core::{Document, Font, Tool};
use common::*;
use eframe::egui::{Event, Modifiers, MouseWheelUnit, PointerButton, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;

#[test]
fn a_pencil_stroke_paints_every_cell_it_crosses_and_undoes_in_one_step() {
    let mut window = window();
    drag(&mut window, &[(2, 3), (3, 3), (6, 3)]);
    for x in 2..=6 {
        assert_eq!(char_at(&window, x, 3), Some('#'), "cell {x}, 3");
    }
    assert_eq!(painted(&window), 5);
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0);
}

#[test]
fn a_click_paints_one_cell() {
    let mut window = window();
    click(&mut window, 6, 2);
    assert_eq!(painted(&window), 1);
    assert_eq!(char_at(&window, 6, 2), Some('#'));
}

#[test]
fn a_press_and_release_in_the_same_frame_still_paints() {
    let mut window = window();
    let pos = cell_center(&window, 7, 4);
    send(&mut window, [Event::PointerMoved(pos)]);
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, true));
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, false));
    window.step();
    assert_eq!(char_at(&window, 7, 4), Some('#'));
}

#[test]
fn the_line_tool_previews_while_dragging_and_draws_on_release() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Line;
    let (from, to) = (cell_center(&window, 1, 1), cell_center(&window, 5, 1));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert_eq!(window.state().editor.session.preview().len(), 5);
    assert_eq!(painted(&window), 0, "nothing is drawn before release");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(painted(&window), 5);
    assert!(window.state().editor.session.preview().is_empty());
}

#[test]
fn gestures_that_leave_the_canvas_are_clipped() {
    let mut window = window();
    let inside = cell_center(&window, 14, 6);
    drag_points(&mut window, &[inside, pos2(1235.0, 815.0)]);
    assert!(painted(&window) >= 1, "the stroke runs to the edge");
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the clipped stroke is one undo step");
    drag_points(&mut window, &[pos2(5.0, 5.0), pos2(8.0, 9.0)]);
    assert_eq!(
        painted(&window),
        0,
        "a press outside the canvas paints nothing"
    );
}

#[test]
fn the_wheel_zooms_around_the_pointer() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    let pos = cell_center(&window, 3, 2);
    let wheel = Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, 1.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    send(&mut window, [Event::PointerMoved(pos), wheel]);
    assert_eq!(window.state().editor.view.zoom, zoom + 1);
    assert_eq!(
        window.state().editor.hover,
        Some((3, 2)),
        "same cell under the pointer"
    );
}

#[test]
fn the_middle_button_pans() {
    let mut window = window();
    let from = cell_center(&window, 8, 4);
    let to = from + vec2(-40.0, 25.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Middle, true),
            Event::PointerMoved(to),
            button(to, PointerButton::Middle, false),
        ],
    );
    assert_eq!(window.state().editor.view.pan, vec2(-40.0, 25.0));
    assert_eq!(painted(&window), 0, "panning does not paint");
}

#[test]
fn a_canvas_too_large_to_display_says_so() {
    let mut window = window();
    let doc = Document::new(1024, 1024, Font::new(16, 16).unwrap()).unwrap();
    window.state_mut().editor = Editor::new(doc);
    window.run();
    window.get_by_label(TOO_LARGE);
    drag_points(&mut window, &[pos2(600.0, 400.0), pos2(650.0, 420.0)]);
    assert_eq!(painted(&window), 0);
}
