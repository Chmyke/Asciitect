use crate::common::*;
use asciitect_core::{Button, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2};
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

/// The events of a gesture of `lead` from `start` to `end` that the other button taps twice
/// on the way, at `taps`.
fn tapped_twice(
    lead: PointerButton,
    other: PointerButton,
    start: Pos2,
    taps: [Pos2; 2],
    end: Pos2,
) -> Vec<Event> {
    let mut events = vec![Event::PointerMoved(start), button(start, lead, true)];
    for tap in taps {
        events.extend([
            Event::PointerMoved(tap),
            button(tap, other, true),
            button(tap, other, false),
        ]);
    }
    events.extend([Event::PointerMoved(end), button(end, lead, false)]);
    events
}

#[test]
fn a_tap_of_the_other_button_does_not_end_the_gesture() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Rect;
    let at = |window: &Window, x| cell_center(window, x, 1);
    let (start, end) = (at(&window, 1), at(&window, 5));
    let taps = [at(&window, 3), at(&window, 4)];
    let events = tapped_twice(
        PointerButton::Primary,
        PointerButton::Secondary,
        start,
        taps,
        end,
    );
    send(&mut window, events);
    for x in 1..=5 {
        assert_eq!(char_at(&window, x, 1), Some('#'), "cell {x}, 1");
    }
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the rectangle is one step");
}

#[test]
fn a_tap_of_the_left_button_does_not_end_a_right_gesture() {
    let mut window = window();
    let session = &mut window.state_mut().editor.session;
    assert!(session.set_right_tool(Tool::Pencil));
    session.tool = Tool::Eraser;
    let at = |window: &Window, x| cell_center(window, x, 2);
    let (start, end) = (at(&window, 1), at(&window, 6));
    let taps = [at(&window, 3), at(&window, 4)];
    let events = tapped_twice(
        PointerButton::Secondary,
        PointerButton::Primary,
        start,
        taps,
        end,
    );
    send(&mut window, events);
    for x in 1..=6 {
        assert_eq!(char_at(&window, x, 2), Some('#'), "cell {x}, 2");
    }
    assert_eq!(painted(&window), 6, "nothing is erased");
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the stroke is one step");
}

#[test]
fn after_escape_a_right_press_with_the_left_button_held_starts_no_left_gesture() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Rect;
    let (start, middle) = (cell_center(&window, 1, 1), cell_center(&window, 4, 1));
    let escape = |pressed| Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    send(
        &mut window,
        [
            Event::PointerMoved(start),
            button(start, PointerButton::Primary, true),
            Event::PointerMoved(middle),
            escape(true),
            escape(false),
            button(middle, PointerButton::Secondary, true),
            button(middle, PointerButton::Secondary, false),
            Event::PointerMoved(start),
            button(start, PointerButton::Primary, false),
        ],
    );
    assert_eq!(
        painted(&window),
        0,
        "the cancelled rectangle stays cancelled"
    );
    assert_eq!(window.state().editor.session.gesture_button(), None);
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
    // Pressed on the size in the status bar, then dragged over the canvas.
    let elsewhere = window.get_by_label("16 × 8 cells").rect().center();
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

#[test]
fn right_clicking_a_tool_button_sets_the_right_click_tool() {
    let mut window = window();
    let button_rect =
        |window: &Window, name: &str| window.get_by_role_and_label(Role::Button, name).rect();
    let badge = |window: &Window| window.get_by_label(&ToolText::RightBadge.show()).rect();
    assert!(button_rect(&window, "Eraser").contains_rect(badge(&window)));
    window
        .get_by_role_and_label(Role::Button, "Fill")
        .click_secondary();
    window.run();
    let session = &window.state().editor.session;
    assert_eq!(session.right_tool(), Tool::Fill);
    assert_eq!(session.tool, Tool::Pencil);
    for name in ["Rectangle selection", "Text"] {
        window
            .get_by_role_and_label(Role::Button, name)
            .click_secondary();
        window.run();
        assert_eq!(window.state().editor.session.right_tool(), Tool::Fill);
    }
    assert!(button_rect(&window, "Fill").contains_rect(badge(&window)));
    assert!(!button_rect(&window, "Eraser").intersects(badge(&window)));
}

#[test]
fn the_badge_does_not_take_the_click_of_its_button() {
    let mut window = window();
    assert_eq!(window.state().editor.session.tool, Tool::Pencil);
    window.get_by_label(&ToolText::RightBadge.show()).click();
    window.run();
    assert_eq!(window.state().editor.session.tool, Tool::Eraser);
}
