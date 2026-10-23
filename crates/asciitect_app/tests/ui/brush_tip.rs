//! The Brush group of the tool options: the shape and the size of the pencil tip and of the
//! eraser tip, on the buttons the group follows, and the footprint the hover shows.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_app::stepper::steps_after;
use asciitect_core::{BrushTip, TipShape, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Color32, Event, Key, PointerButton, Rect, Shape};
use egui_kittest::kittest::{By, NodeT, Queryable};

fn text(key: impl std::borrow::Borrow<ToolText>) -> String {
    key.borrow().show().into_owned()
}

fn tip(window: &Window, tool: Tool) -> BrushTip {
    window.state().editor.session.tip(tool).unwrap()
}

/// The name of the shape button while the tip has `shape`.
fn shape_button(shape: ToolText) -> String {
    text(ToolText::BrushShape { name: text(shape) })
}

/// Whether the shape button says the tip has `shape`.
fn shows_shape(window: &Window, shape: ToolText) -> bool {
    window.query_by_label(&shape_button(shape)).is_some()
}

/// Opens the shape menu from the button that shows `current` and picks `shape` in it.
fn choose_shape(window: &mut Window, current: ToolText, shape: ToolText) {
    window.get_by_label(&shape_button(current)).click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, &text(shape))
        .click();
    window.run();
}

fn size_field(window: &Window) -> String {
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

fn is_greyed(window: &Window, name: &str) -> bool {
    window.get_by_label(name).accesskit_node().is_disabled()
}

fn set_tip(window: &mut Window, tool: Tool, shape: TipShape, size: u8) {
    window
        .state_mut()
        .editor
        .session
        .set_tip(tool, BrushTip::new(shape, size));
    window.run();
}

/// Whether a tooltip with `words` shows once the pointer at `at` has rested.
fn tooltip_shows(window: &mut Window, at: eframe::egui::Pos2, words: ToolText) -> bool {
    send(window, [Event::PointerMoved(at)]);
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    let words = text(&words);
    window.query_all(By::new()).any(|node| {
        node.accesskit_node().role() == Role::Label
            && node
                .accesskit_node()
                .value()
                .is_some_and(|value| value.contains(&words))
    })
}

/// Types `typed` in the size field, then presses `end`.
fn type_size(window: &mut Window, typed: &str, end: Key) {
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .focus();
    window.run();
    window.event(Event::Text(typed.to_owned()));
    window.run();
    window.key_press(end);
    window.run();
}

#[test]
fn the_group_has_its_shape_button_and_its_stepper() {
    let window = window();
    assert!(shows_shape(&window, ToolText::BrushRound));
    window.get_by_role_and_label(Role::Button, &text(ToolText::BrushSmaller));
    window.get_by_role_and_label(Role::Button, &text(ToolText::BrushLarger));
    assert_eq!(size_field(&window), "1");
    // The four shapes are in the menu only.
    assert!(
        window
            .query_by_label(&text(ToolText::BrushSquare))
            .is_none()
    );
}

#[test]
fn the_menu_lists_the_four_shapes_and_closes_on_a_choice_escape_or_a_click_outside() {
    let mut window = window();
    let menu_open = |window: &Window| {
        window
            .query_by_label(&text(ToolText::BrushVertical))
            .is_some()
    };
    window
        .get_by_label(&shape_button(ToolText::BrushRound))
        .click();
    window.run();
    for key in [
        ToolText::BrushRound,
        ToolText::BrushSquare,
        ToolText::BrushHorizontal,
        ToolText::BrushVertical,
    ] {
        window.get_by_role_and_label(Role::Button, &text(&key));
    }
    window.key_press(Key::Escape);
    window.run();
    assert!(!menu_open(&window), "Escape closes the menu");
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Round);

    window
        .get_by_label(&shape_button(ToolText::BrushRound))
        .click();
    window.run();
    assert!(menu_open(&window));
    let outside = cell_center(&window, 8, 4);
    send(
        &mut window,
        [
            Event::PointerMoved(outside),
            button(outside, PointerButton::Primary, true),
            button(outside, PointerButton::Primary, false),
        ],
    );
    assert!(!menu_open(&window), "a click outside closes the menu");
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Round);

    choose_shape(&mut window, ToolText::BrushRound, ToolText::BrushVertical);
    assert!(!menu_open(&window), "a choice closes the menu");
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Vertical);
    assert!(shows_shape(&window, ToolText::BrushVertical));
}

#[test]
fn choosing_a_shape_sets_the_pencil_and_the_eraser_keeps_its_own() {
    let mut window = window();
    choose_shape(&mut window, ToolText::BrushRound, ToolText::BrushSquare);
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Square);
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Round);
    assert!(shows_shape(&window, ToolText::BrushSquare));

    // The eraser shows its own tip, which is the one the group then sets.
    set_tip(&mut window, Tool::Pencil, TipShape::Square, 5);
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(shows_shape(&window, ToolText::BrushRound));
    assert_eq!(size_field(&window), "1");
    choose_shape(&mut window, ToolText::BrushRound, ToolText::BrushVertical);
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Vertical);
    assert_eq!(
        tip(&window, Tool::Pencil),
        BrushTip::new(TipShape::Square, 5)
    );
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert_eq!(size_field(&window), "5");
    assert!(shows_shape(&window, ToolText::BrushSquare));
}

#[test]
fn the_group_follows_the_eraser_on_the_right_button_when_the_left_is_not_a_tip_tool() {
    let mut window = window();
    set_tip(&mut window, Tool::Eraser, TipShape::Horizontal, 3);
    window.state_mut().perform(Action::Line);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Eraser)
    );
    window.run();
    assert!(!is_greyed(
        &window,
        &shape_button(ToolText::BrushHorizontal)
    ));
    assert_eq!(size_field(&window), "3");
    choose_shape(
        &mut window,
        ToolText::BrushHorizontal,
        ToolText::BrushSquare,
    );
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Square);
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Round);
}

#[test]
fn with_no_tip_tool_on_a_button_the_group_is_greyed_and_says_why() {
    let mut window = window();
    set_tip(&mut window, Tool::Pencil, TipShape::Square, 4);
    window.state_mut().perform(Action::Line);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Picker)
    );
    window.run();
    for name in [
        shape_button(ToolText::BrushSquare),
        text(ToolText::BrushSmaller),
        text(ToolText::BrushLarger),
        text(ToolText::BrushSizeField),
    ] {
        assert!(is_greyed(&window, &name), "{name}");
    }
    // The pencil tip stays shown.
    assert_eq!(size_field(&window), "4");
    // Clicking the greyed button opens nothing.
    window
        .get_by_label(&shape_button(ToolText::BrushSquare))
        .click();
    window.run();
    assert!(window.query_by_label(&text(ToolText::BrushRound)).is_none());
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Square);
    // In the gap between the button and the stepper, which belongs to the group alone.
    let button = window
        .get_by_label(&shape_button(ToolText::BrushSquare))
        .rect();
    let at = eframe::egui::pos2(button.right() + 1.5, button.center().y);
    assert!(
        tooltip_shows(&mut window, at, ToolText::TipBrushGreyed),
        "the greyed group says why"
    );
}

#[test]
fn the_buttons_grey_at_the_ends_of_the_range_and_say_why() {
    let mut window = window();
    assert!(is_greyed(&window, &text(ToolText::BrushSmaller)));
    assert!(!is_greyed(&window, &text(ToolText::BrushLarger)));
    let at = window
        .get_by_label(&text(ToolText::BrushSmaller))
        .rect()
        .center();
    assert!(tooltip_shows(&mut window, at, ToolText::BrushSmallest));
    set_tip(&mut window, Tool::Pencil, TipShape::Round, 20);
    assert!(!is_greyed(&window, &text(ToolText::BrushSmaller)));
    assert!(is_greyed(&window, &text(ToolText::BrushLarger)));
    let at = window
        .get_by_label(&text(ToolText::BrushLarger))
        .rect()
        .center();
    assert!(tooltip_shows(&mut window, at, ToolText::BrushLargest));
}

#[test]
fn a_tap_steps_once_and_a_held_button_repeats_after_400_ms_then_ten_a_second() {
    let mut window = window();
    live_button(&window, &text(ToolText::BrushLarger)).click();
    window.run();
    assert_eq!(tip(&window, Tool::Pencil).size, 2);
    set_tip(&mut window, Tool::Pencil, TipShape::Round, 1);

    let at = window
        .get_by_label(&text(ToolText::BrushLarger))
        .rect()
        .center();
    window.event(Event::PointerMoved(at));
    window.event(button(at, PointerButton::Primary, true));
    window.step();
    let pressed_at = window.ctx.input(|i| i.time);
    assert_eq!(tip(&window, Tool::Pencil).size, 2, "one step at the press");
    let elapsed = |window: &Window| window.ctx.input(|i| i.time) - pressed_at;
    while elapsed(&window) < 0.3 {
        window.step();
    }
    assert_eq!(tip(&window, Tool::Pencil).size, 2, "nothing before 400 ms");
    while elapsed(&window) < 0.45 {
        window.step();
    }
    assert_eq!(
        tip(&window, Tool::Pencil).size,
        3,
        "a second step after 400 ms"
    );
    while elapsed(&window) < 1.05 {
        window.step();
        let expected = (1 + steps_after(elapsed(&window))).min(20);
        assert_eq!(
            u32::from(tip(&window, Tool::Pencil).size),
            expected,
            "at {}",
            elapsed(&window)
        );
    }
    assert!(tip(&window, Tool::Pencil).size >= 8, "ten a second");
    let held = tip(&window, Tool::Pencil).size;
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(
        tip(&window, Tool::Pencil).size,
        held,
        "letting go keeps the size"
    );
    for _ in 0..30 {
        window.step();
    }
    assert_eq!(tip(&window, Tool::Pencil).size, held, "and it stays");
}

#[test]
fn a_held_button_stops_at_the_limit() {
    let mut window = window();
    set_tip(&mut window, Tool::Pencil, TipShape::Round, 18);
    let at = window
        .get_by_label(&text(ToolText::BrushLarger))
        .rect()
        .center();
    window.event(Event::PointerMoved(at));
    window.event(button(at, PointerButton::Primary, true));
    for _ in 0..90 {
        window.step();
    }
    assert_eq!(tip(&window, Tool::Pencil).size, 20);
    assert!(is_greyed(&window, &text(ToolText::BrushLarger)));
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(tip(&window, Tool::Pencil).size, 20);
}

#[test]
fn a_typed_size_is_taken_at_enter_kept_within_the_range_and_given_up_at_escape() {
    let mut window = window();
    type_size(&mut window, "12", Key::Enter);
    assert_eq!(tip(&window, Tool::Pencil).size, 12);
    assert_eq!(size_field(&window), "12");
    type_size(&mut window, "99", Key::Enter);
    assert_eq!(tip(&window, Tool::Pencil).size, 20);
    assert_eq!(size_field(&window), "20");
    type_size(&mut window, "5", Key::Escape);
    assert_eq!(tip(&window, Tool::Pencil).size, 20);
    assert_eq!(
        size_field(&window),
        "20",
        "Escape gives the old number back"
    );
    type_size(&mut window, "0", Key::Enter);
    assert_eq!(tip(&window, Tool::Pencil).size, 20, "0 is no size");
    // Only the pencil changed.
    assert_eq!(
        tip(&window, Tool::Eraser),
        BrushTip::new(TipShape::Round, 1)
    );
}

/// The cell-sized rectangles the last frame filled on the drawing.
fn cell_fills(window: &Window) -> Vec<Rect> {
    fn collect(shape: &Shape, found: &mut Vec<Rect>) {
        match shape {
            Shape::Rect(rect) if rect.fill != Color32::TRANSPARENT => found.push(rect.rect),
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    let cell = cell_rect(window, 0, 0).size();
    found.retain(|rect| (rect.size() - cell).length() < 0.6);
    found
}

#[test]
fn hovering_the_drawing_previews_every_cell_a_press_writes() {
    let mut window = window();
    let hover = |window: &mut Window| {
        let at = cell_center(window, 8, 4);
        send(window, [Event::PointerMoved(at)]);
        let cells = window.state().editor.session.hover_copies((8, 4));
        (cells, cell_fills(window))
    };
    let (one, fills_of_one) = hover(&mut window);
    assert_eq!(one.len(), 1);
    set_tip(&mut window, Tool::Pencil, TipShape::Round, 7);
    let (copies, fills) = hover(&mut window);
    assert!(copies.len() > 1);
    // Every cell the footprint holds has its fill, and the preview adds nothing but those.
    for ((x, y), _) in &copies {
        let rect = cell_rect(&window, *x, *y);
        assert!(
            fills
                .iter()
                .any(|fill| (fill.min - rect.min).length() < 0.6),
            "no preview on ({x}, {y})"
        );
    }
    assert_eq!(fills.len() - fills_of_one.len(), copies.len() - 1);
    // A press writes just those cells.
    let at = cell_center(&window, 8, 4);
    send(
        &mut window,
        [
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
    assert_eq!(painted(&window), copies.len());
}
