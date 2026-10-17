use crate::common::*;
use asciitect_core::{Button, Tool};
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::Queryable;

#[test]
fn a_right_drag_erases_with_the_default_right_tool() {
    let mut window = window();
    drag(&mut window, &[(2, 3), (6, 3)]);
    drag_with(&mut window, PointerButton::Secondary, &[(3, 3), (5, 3)]);
    for x in 3..=5 {
        assert_eq!(char_at(&window, x, 3), None, "cell {x}, 3");
    }
    assert_eq!(char_at(&window, 2, 3), Some('#'));
    assert_eq!(char_at(&window, 6, 3), Some('#'));
    assert_eq!(window.state().editor.session.tool, Tool::Pencil);
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 5, "one undo brings the three cells back");
}

#[test]
fn a_quick_right_click_in_one_frame_still_erases() {
    let mut window = window();
    click(&mut window, 7, 4);
    let pos = cell_center(&window, 7, 4);
    send(&mut window, [Event::PointerMoved(pos)]);
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Secondary, true));
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Secondary, false));
    window.step();
    assert_eq!(char_at(&window, 7, 4), None);
}

#[test]
fn a_tap_of_the_other_button_does_not_end_the_gesture() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Line;
    let at = |window: &Window, x| cell_center(window, x, 1);
    let (start, middle, end) = (at(&window, 1), at(&window, 3), at(&window, 5));
    send(
        &mut window,
        [
            Event::PointerMoved(start),
            button(start, PointerButton::Primary, true),
            Event::PointerMoved(middle),
            button(middle, PointerButton::Secondary, true),
            button(middle, PointerButton::Secondary, false),
            Event::PointerMoved(end),
            button(end, PointerButton::Primary, false),
        ],
    );
    for x in 1..=5 {
        assert_eq!(char_at(&window, x, 1), Some('#'), "cell {x}, 1");
    }
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the line is one step");

    // The mirror: the right button leads, a tap of the left one is ignored.
    let session = &mut window.state_mut().editor.session;
    assert!(session.set_right_tool(Tool::Pencil));
    session.tool = Tool::Eraser;
    let at = |window: &Window, x| cell_center(window, x, 2);
    let (start, middle, end) = (at(&window, 1), at(&window, 3), at(&window, 6));
    send(
        &mut window,
        [
            Event::PointerMoved(start),
            button(start, PointerButton::Secondary, true),
            Event::PointerMoved(middle),
            button(middle, PointerButton::Primary, true),
            button(middle, PointerButton::Primary, false),
            Event::PointerMoved(end),
            button(end, PointerButton::Secondary, false),
        ],
    );
    for x in 1..=6 {
        assert_eq!(char_at(&window, x, 2), Some('#'), "cell {x}, 2");
    }
    assert_eq!(painted(&window), 6, "nothing is erased");
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the stroke is one step");
}

#[test]
fn a_fresh_press_after_a_lost_release_draws_no_stray_segment() {
    let mut window = window();
    // The session believes the stroke is open; the window never saw it pressed.
    let session = &mut window.state_mut().editor.session;
    session.pointer_down(1, 1);
    session.pointer_drag(2, 1);
    click(&mut window, 6, 4);
    assert_eq!(painted(&window), 3);
    for (x, y) in [(1, 1), (2, 1), (6, 4)] {
        assert_eq!(char_at(&window, x, y), Some('#'), "cell {x}, {y}");
    }
}

#[test]
fn a_press_in_the_frame_that_finds_a_lost_release_draws_no_stray_segment() {
    let mut window = window();
    let session = &mut window.state_mut().editor.session;
    session.pointer_down(1, 1);
    session.pointer_drag(2, 1);
    // The first frame that routes the pointer already holds a new press.
    let pos = cell_center(&window, 6, 4);
    window.input_mut().events.push(Event::PointerMoved(pos));
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, true));
    window.step();
    send(&mut window, [button(pos, PointerButton::Primary, false)]);
    assert_eq!(painted(&window), 3);
    assert_eq!(char_at(&window, 6, 4), Some('#'));
}

#[test]
fn a_press_elsewhere_after_a_lost_release_does_not_resume_the_old_stroke() {
    let mut window = window();
    let session = &mut window.state_mut().editor.session;
    session.pointer_down(1, 1);
    session.pointer_drag(2, 1);
    // Pressed on the line of help under the canvas, then dragged over the canvas.
    let elsewhere = window
        .get_by_label("Drag to draw · Space + drag pans · Wheel zooms")
        .rect()
        .center();
    window
        .input_mut()
        .events
        .push(Event::PointerMoved(elsewhere));
    window
        .input_mut()
        .events
        .push(button(elsewhere, PointerButton::Primary, true));
    window.step();
    let over = cell_center(&window, 9, 5);
    send(
        &mut window,
        [
            Event::PointerMoved(over),
            button(over, PointerButton::Primary, false),
        ],
    );
    assert_eq!(painted(&window), 2, "only the stroke drawn before");
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn a_lost_right_release_does_not_block_the_left_button() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .pointer_down_by(Button::Right, 1, 1);
    click(&mut window, 5, 3);
    assert_eq!(char_at(&window, 5, 3), Some('#'));
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn a_lost_left_release_does_not_block_the_right_button() {
    let mut window = window();
    window.state_mut().editor.session.pointer_down(1, 1);
    assert_eq!(char_at(&window, 1, 1), Some('#'));
    right_click(&mut window, 1, 1);
    assert_eq!(char_at(&window, 1, 1), None);
    assert_eq!(window.state().editor.session.gesture_button(), None);
}

#[test]
fn a_right_click_ends_text_and_letters_are_shortcuts_again() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 2, 2);
    send(&mut window, [Event::Text("A".into())]);
    assert_eq!(char_at(&window, 2, 2), Some('A'));
    right_click(&mut window, 2, 2);
    assert_eq!(char_at(&window, 2, 2), None);
    window.key_press(Key::B);
    window.run();
    assert_eq!(window.state().editor.session.tool, Tool::Pencil);
    assert_eq!(painted(&window), 0, "the key typed nothing");
}

#[test]
fn a_right_click_does_nothing_while_a_paste_floats() {
    let mut window = window();
    click(&mut window, 1, 1);
    let session = &mut window.state_mut().editor.session;
    session.select_all();
    session.copy();
    session.paste(3, 2);
    window.run();
    let revision = window.state().editor.session.revision();
    right_click(&mut window, 1, 1);
    let session = &window.state().editor.session;
    assert_eq!(session.revision(), revision);
    assert!(session.has_floating_selection());
    assert_eq!(char_at(&window, 1, 1), Some('#'));
}
