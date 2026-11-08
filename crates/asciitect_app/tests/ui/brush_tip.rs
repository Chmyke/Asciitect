//! The Brush group of the tool options: one button that shows the shape and the size of the
//! pencil tip and of the eraser tip, the menu it opens (the four shapes and the stepper of the
//! size), the wheel over it, and the footprint the hover shows.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_app::stepper::steps_after;
use asciitect_core::{BrushTip, TipShape, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{
    Color32, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Rect, Shape, TouchPhase, Vec2,
    pos2, vec2,
};
use egui_kittest::kittest::{By, NodeT, Queryable};

fn text(key: impl std::borrow::Borrow<ToolText>) -> String {
    key.borrow().show().into_owned()
}

fn tip(window: &Window, tool: Tool) -> BrushTip {
    window.state().editor.session.tip(tool).unwrap()
}

/// The name of the Brush button while the tip has `shape` and `size`.
fn shape_button(shape: ToolText, size: u8) -> String {
    text(ToolText::BrushShape {
        name: text(shape),
        size,
    })
}

/// Whether the Brush button says the tip has `shape` and `size`.
fn shows(window: &Window, shape: ToolText, size: u8) -> bool {
    window.query_by_label(&shape_button(shape, size)).is_some()
}

/// Whether the shape menu is open: its Vertical row is there.
fn menu_is_open(window: &Window) -> bool {
    window
        .query_by_role_and_label(Role::Button, &text(ToolText::BrushVertical))
        .is_some()
}

/// Opens the shape menu if it is closed.
fn open_menu(window: &mut Window) {
    if !menu_is_open(window) {
        brush_button(window).click();
        window.run();
    }
    assert!(menu_is_open(window), "the menu opens");
}

/// Picks `shape` in the menu, opening it first if need be.
fn choose_shape(window: &mut Window, shape: ToolText) {
    open_menu(window);
    window
        .get_by_role_and_label(Role::Button, &text(shape))
        .click();
    window.run();
}

/// The size field of the open menu.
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

/// Types `typed` in the size field of the menu, then presses `end`.
fn type_size(window: &mut Window, typed: &str, end: Key) {
    open_menu(window);
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .focus();
    window.run();
    window.event(Event::Text(typed.to_owned()));
    window.run();
    window.key_press(end);
    window.run();
}

/// A wheel event of `lines` notches (up is positive).
fn wheel(lines: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, lines),
        phase: TouchPhase::Move,
        modifiers: Default::default(),
    }
}

#[test]
fn the_group_is_one_button_that_shows_the_shape_and_the_size() {
    let window = window();
    assert!(shows(&window, ToolText::BrushRound, 1));
    // The shapes and the stepper are in the menu only.
    for hidden in [
        ToolText::BrushSquare,
        ToolText::BrushSmaller,
        ToolText::BrushLarger,
    ] {
        assert!(window.query_by_label(&text(hidden)).is_none());
    }
    assert!(!menu_is_open(&window));
}

#[test]
fn the_menu_lists_the_four_shapes_and_the_stepper_and_closes_on_escape_or_a_click_outside() {
    let mut window = window();
    open_menu(&mut window);
    for key in [
        ToolText::BrushRound,
        ToolText::BrushSquare,
        ToolText::BrushHorizontal,
        ToolText::BrushVertical,
        ToolText::BrushSmaller,
        ToolText::BrushLarger,
    ] {
        window.get_by_role_and_label(Role::Button, &text(&key));
    }
    assert_eq!(size_field(&window), "1");
    window.key_press(Key::Escape);
    window.run();
    assert!(!menu_is_open(&window), "Escape closes the menu");

    open_menu(&mut window);
    let outside = cell_center(&window, 8, 4);
    send(
        &mut window,
        [
            Event::PointerMoved(outside),
            button(outside, PointerButton::Primary, true),
            button(outside, PointerButton::Primary, false),
        ],
    );
    assert!(!menu_is_open(&window), "a click outside closes the menu");

    // A click on the button itself closes it too.
    open_menu(&mut window);
    brush_button(&window).click();
    window.run();
    assert!(!menu_is_open(&window), "the button toggles the menu");
}

#[test]
fn a_choice_keeps_the_menu_open_so_the_size_can_be_set_too() {
    let mut window = window();
    choose_shape(&mut window, ToolText::BrushVertical);
    assert!(menu_is_open(&window), "a choice leaves the menu open");
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Vertical);
    assert!(shows(&window, ToolText::BrushVertical, 1));
    window
        .get_by_role_and_label(Role::Button, &text(ToolText::BrushLarger))
        .click();
    window.run();
    assert_eq!(
        tip(&window, Tool::Pencil),
        BrushTip::new(TipShape::Vertical, 2)
    );
    assert!(shows(&window, ToolText::BrushVertical, 2));
}

#[test]
fn choosing_a_shape_sets_the_pencil_and_the_eraser_keeps_its_own() {
    let mut window = window();
    choose_shape(&mut window, ToolText::BrushSquare);
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Square);
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Round);
    assert!(shows(&window, ToolText::BrushSquare, 1));

    // The eraser shows its own tip, which is the one the group then sets.
    set_tip(&mut window, Tool::Pencil, TipShape::Square, 5);
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(shows(&window, ToolText::BrushRound, 1));
    choose_shape(&mut window, ToolText::BrushVertical);
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Vertical);
    assert_eq!(
        tip(&window, Tool::Pencil),
        BrushTip::new(TipShape::Square, 5)
    );
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(shows(&window, ToolText::BrushSquare, 5));
}

#[test]
fn the_group_follows_the_eraser_on_the_right_button_when_the_left_is_not_a_tip_tool() {
    let mut window = window();
    set_tip(&mut window, Tool::Eraser, TipShape::Horizontal, 3);
    window.state_mut().perform(Action::Fill);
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
        &shape_button(ToolText::BrushHorizontal, 3)
    ));
    choose_shape(&mut window, ToolText::BrushSquare);
    assert_eq!(tip(&window, Tool::Eraser).shape, TipShape::Square);
    assert_eq!(tip(&window, Tool::Pencil).shape, TipShape::Round);
}

#[test]
fn with_no_tip_tool_on_a_button_the_group_is_greyed_says_why_and_ignores_click_and_wheel() {
    let mut window = window();
    set_tip(&mut window, Tool::Pencil, TipShape::Square, 4);
    window.state_mut().perform(Action::Fill);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Picker)
    );
    window.run();
    // The pencil tip stays shown.
    let name = shape_button(ToolText::BrushSquare, 4);
    assert!(is_greyed(&window, &name));
    window.get_by_label(&name).click();
    window.run();
    assert!(
        !menu_is_open(&window),
        "clicking the greyed button opens nothing"
    );
    let at = window.get_by_label(&name).rect().center();
    send(&mut window, [Event::PointerMoved(at), wheel(1.0)]);
    window.run();
    assert_eq!(
        tip(&window, Tool::Pencil),
        BrushTip::new(TipShape::Square, 4),
        "the wheel does nothing"
    );
    assert!(
        tooltip_shows(&mut window, at, ToolText::TipBrushGreyed),
        "the greyed group says why"
    );
}

#[test]
fn the_buttons_grey_at_the_ends_of_the_range_and_say_why() {
    let mut window = window();
    open_menu(&mut window);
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
    open_menu(&mut window);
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
    open_menu(&mut window);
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
    assert!(
        shows(&window, ToolText::BrushRound, 20),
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

#[test]
fn the_wheel_over_the_closed_button_steps_the_size_by_one_a_notch_within_the_range() {
    let mut window = window();
    let at = brush_button(&window).rect().center();
    send(&mut window, [Event::PointerMoved(at)]);
    let size = |window: &Window| tip(window, Tool::Pencil).size;
    send(&mut window, [wheel(1.0)]);
    assert_eq!(size(&window), 2, "wheel up adds one");
    send(&mut window, [wheel(1.0), wheel(1.0)]);
    assert_eq!(size(&window), 4, "a step a notch");
    send(&mut window, [wheel(-1.0)]);
    assert_eq!(size(&window), 3, "wheel down takes one");
    send(&mut window, [wheel(-30.0)]);
    assert_eq!(size(&window), 1, "kept at the smallest size");
    send(&mut window, [wheel(40.0)]);
    assert_eq!(size(&window), 20, "kept at the largest size");
    assert!(shows(&window, ToolText::BrushRound, 20));
    // The pointer elsewhere: the wheel is not for the button.
    send(
        &mut window,
        [Event::PointerMoved(pos2(2.0, 2.0)), wheel(-1.0)],
    );
    assert_eq!(size(&window), 20);
    // The eraser has its own tip.
    window.state_mut().perform(Action::Eraser);
    window.run();
    let at = brush_button(&window).rect().center();
    send(&mut window, [Event::PointerMoved(at), wheel(1.0)]);
    assert_eq!(tip(&window, Tool::Eraser).size, 2);
    assert_eq!(size(&window), 20);
}

#[test]
fn a_wheel_notch_is_one_step_in_lines_and_in_points() {
    let mut window = window();
    let at = brush_button(&window).rect().center();
    let points = |y: f32| Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, y),
        phase: TouchPhase::Move,
        modifiers: Default::default(),
    };
    send(&mut window, [Event::PointerMoved(at), points(100.0)]);
    assert_eq!(
        tip(&window, Tool::Pencil).size,
        2,
        "a browser notch is 100 points"
    );
    send(&mut window, [points(-100.0)]);
    assert_eq!(tip(&window, Tool::Pencil).size, 1);
    send(&mut window, [wheel(1.0)]);
    assert_eq!(
        tip(&window, Tool::Pencil).size,
        2,
        "a line notch is one step"
    );
}

#[test]
fn escape_closes_the_menu_and_keeps_the_selection() {
    let mut window = window();
    window.state_mut().editor.session.select_all();
    open_menu(&mut window);
    window.key_press(Key::Escape);
    window.run();
    assert!(!menu_is_open(&window));
    assert!(
        window.state().editor.session.selection().is_some(),
        "the Escape was the menu's"
    );
    // With the menu closed, Escape deselects as usual.
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().editor.session.selection().is_none());
}

#[test]
fn the_menu_closes_when_no_tip_tool_is_on_a_button() {
    let mut window = window();
    open_menu(&mut window);
    window.state_mut().perform(Action::Fill);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Picker)
    );
    window.run_steps(3);
    assert!(!menu_is_open(&window), "the greyed group has no menu");
    assert_eq!(tip(&window, Tool::Pencil).size, 1);
}

#[test]
fn the_wheel_over_the_button_scrolls_nothing_else() {
    let mut window = window();
    let at = brush_button(&window).rect().center();
    send(&mut window, [Event::PointerMoved(at), wheel(1.0)]);
    assert_eq!(
        window.ctx.input(|i| i.smooth_scroll_delta),
        Vec2::ZERO,
        "the wheel was taken"
    );
}

#[test]
fn the_wheel_does_nothing_while_the_menu_is_open() {
    let mut window = window();
    open_menu(&mut window);
    let at = brush_button(&window).rect().center();
    send(&mut window, [Event::PointerMoved(at), wheel(1.0)]);
    assert_eq!(tip(&window, Tool::Pencil).size, 1);
}

#[test]
fn the_button_keeps_its_width_from_size_1_to_20() {
    let mut window = window();
    let width = |window: &Window| brush_button(window).rect().width();
    let first = width(&window);
    assert!(first <= 55.0, "{first}");
    for size in 1..=20 {
        set_tip(&mut window, Tool::Pencil, TipShape::Round, size);
        assert!((width(&window) - first).abs() < 0.01, "size {size}");
    }
    for shape in TipShape::ALL {
        set_tip(&mut window, Tool::Pencil, shape, 20);
        assert!((width(&window) - first).abs() < 0.01, "{shape:?}");
    }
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

/// A press of `key` as a keyboard sends it, with the `typed` text a layout makes of it.
fn press(key: Key, modifiers: Modifiers, typed: Option<&str>) -> Vec<Event> {
    let mut events = vec![Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }];
    events.extend(typed.map(|text| Event::Text(text.to_owned())));
    events
}

/// Delivers `events` in one frame, as a browser or a window system hands over what one key press
/// made.
fn batch(window: &mut Window, events: impl IntoIterator<Item = Event>) {
    window.input_mut().events.extend(events);
    window.run();
}

fn pencil_size(window: &Window) -> u8 {
    tip(window, Tool::Pencil).size
}

#[test]
fn the_bracket_keys_shrink_and_grow_the_tip_by_one_within_the_range() {
    let mut window = window();
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(pencil_size(&window), 2);
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(pencil_size(&window), 3);
    batch(
        &mut window,
        press(Key::OpenBracket, Modifiers::NONE, Some("[")),
    );
    assert_eq!(pencil_size(&window), 2);
    assert!(
        shows(&window, ToolText::BrushRound, 2),
        "the button says so"
    );
    for _ in 0..3 {
        batch(
            &mut window,
            press(Key::OpenBracket, Modifiers::NONE, Some("[")),
        );
    }
    assert_eq!(pencil_size(&window), 1, "kept at the smallest size");
    set_tip(&mut window, Tool::Pencil, TipShape::Square, 20);
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(
        tip(&window, Tool::Pencil),
        BrushTip::new(TipShape::Square, 20),
        "kept at the largest size, and the shape stays"
    );
}

#[test]
fn a_key_press_and_its_text_act_once_and_two_presses_act_twice() {
    let mut window = window();
    let mut both = press(Key::CloseBracket, Modifiers::NONE, Some("]"));
    both.extend(press(Key::CloseBracket, Modifiers::NONE, Some("]")));
    batch(&mut window, both);
    assert_eq!(pencil_size(&window), 3, "two presses, one step each");
    // A key press alone (a page without the text event) acts too.
    batch(&mut window, press(Key::CloseBracket, Modifiers::NONE, None));
    assert_eq!(pencil_size(&window), 4);
}

#[test]
fn a_bracket_typed_without_a_known_key_acts_like_the_key() {
    let mut window = window();
    // An AZERTY keyboard: the character comes with no bracket key, or with AltGr on a digit.
    batch(&mut window, [Event::Text("]".into())]);
    assert_eq!(pencil_size(&window), 2);
    let altgr = Modifiers::CTRL | Modifiers::ALT;
    batch(&mut window, press(Key::Num5, altgr, Some("[")));
    assert_eq!(pencil_size(&window), 1, "AltGr+5 writes `[` once");
    batch(
        &mut window,
        [Event::Text("a".into()), Event::Text("[]".into())],
    );
    assert_eq!(pencil_size(&window), 1, "other text sets nothing");
}

#[test]
fn the_keys_follow_the_tool_the_group_follows() {
    let mut window = window();
    window.state_mut().perform(Action::Eraser);
    window.run();
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(tip(&window, Tool::Eraser).size, 2);
    assert_eq!(pencil_size(&window), 1);
    // Another left tool: the right tool decides, and with none of the two, nothing changes.
    window.state_mut().perform(Action::Picker);
    window.run();
    assert_eq!(window.state().editor.session.tip_tool(), Some(Tool::Eraser));
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(tip(&window, Tool::Eraser).size, 3);
    assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
    window.run();
    assert_eq!(window.state().editor.session.tip_tool(), None);
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(tip(&window, Tool::Eraser).size, 3);
    assert_eq!(pencil_size(&window), 1);
}

#[test]
fn typing_a_text_writes_the_bracket_and_sets_nothing() {
    let mut window = window();
    window.key_press(Key::T);
    window.run();
    click(&mut window, 1, 1);
    batch(
        &mut window,
        press(Key::OpenBracket, Modifiers::NONE, Some("[")),
    );
    batch(
        &mut window,
        press(Key::CloseBracket, Modifiers::NONE, Some("]")),
    );
    assert_eq!(char_at(&window, 1, 1), Some('['));
    assert_eq!(char_at(&window, 2, 1), Some(']'));
    assert_eq!(pencil_size(&window), 1);
}

#[test]
fn a_bracket_typed_in_the_size_field_stays_out_and_sets_nothing() {
    let mut window = window();
    type_size(&mut window, "[", Key::Enter);
    assert_eq!(pencil_size(&window), 1);
    open_menu(&mut window);
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .focus();
    window.run();
    for typed in ["1", "[", "2", "]"] {
        window.event(Event::Text(typed.into()));
        window.run();
    }
    assert_eq!(size_field(&window), "12", "only the digits stay");
    assert_eq!(pencil_size(&window), 1, "and no step was taken");
}

#[test]
fn the_shortcuts_window_lists_both_actions_and_the_search_for_brush_finds_them() {
    let mut window = window();
    window.state_mut().perform(Action::Shortcuts);
    window.run();
    // The two actions share one line: the name of the pair and a key cap for each.
    window.get_by_role_and_label(Role::Label, "Brush size");
    window.get_by_role_and_label(Role::Label, "[");
    window.get_by_role_and_label(Role::Label, "]");
    window.event(Event::Text("brush".into()));
    window.run();
    let dim: Vec<String> =
        asciitect_app::shortcut_sheet::dimmed(asciitect_app::shortcuts::Keyboard::DESKTOP, "brush")
            .into_iter()
            .map(|row| row.label)
            .collect();
    assert!(
        !dim.contains(&"Brush size".to_owned()),
        "the search finds the pair"
    );
    assert!(
        dim.contains(&"Undo".to_owned()),
        "the search dims the others"
    );
}

#[test]
fn the_text_before_the_key_or_after_it_is_one_step_as_either_alone() {
    let key = || press(Key::CloseBracket, Modifiers::NONE, None);
    let text = || vec![Event::Text("]".into())];
    // The browser build sends the text first, the desktop the key first.
    let orders: [(&str, Vec<Event>, u8); 4] = [
        ("text then key", [text(), key()].concat(), 2),
        ("key then text", [key(), text()].concat(), 2),
        ("text only", text(), 2),
        ("key only", key(), 2),
    ];
    for (name, events, size) in orders {
        let mut window = window();
        batch(&mut window, events);
        assert_eq!(pencil_size(&window), size, "{name}");
    }
}

#[test]
fn two_presses_in_one_batch_are_two_steps_in_any_order() {
    let key = || press(Key::CloseBracket, Modifiers::NONE, None);
    let text = || vec![Event::Text("]".into())];
    let orders = [
        [text(), key(), text(), key()].concat(),
        [key(), text(), key(), text()].concat(),
        [key(), key(), text(), text()].concat(),
    ];
    for events in orders {
        let mut window = window();
        batch(&mut window, events);
        assert_eq!(pencil_size(&window), 3);
    }
}

#[test]
fn a_size_typed_and_left_by_a_click_outside_is_committed_like_the_size_bar_and_not_kept_for_the_next_menu()
 {
    let mut window = window();
    open_menu(&mut window);
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .focus();
    window.run();
    window.event(Event::Text("12".to_owned()));
    window.run();
    assert_eq!(size_field(&window), "12", "the digits are typed");
    let outside = cell_center(&window, 8, 4);
    send(
        &mut window,
        [
            Event::PointerMoved(outside),
            button(outside, PointerButton::Primary, true),
            button(outside, PointerButton::Primary, false),
        ],
    );
    window.run_steps(3);
    assert!(!menu_is_open(&window), "the click closed the menu");
    let after_click = pencil_size(&window);
    assert_eq!(
        after_click, 12,
        "leaving the field commits, as in the size bar"
    );
    open_menu(&mut window);
    assert_eq!(
        size_field(&window),
        after_click.to_string(),
        "the reopened menu shows the real size, not the stale text"
    );
}

#[test]
fn a_size_typed_when_the_menu_goes_without_a_click_is_not_shown_by_the_next_menu() {
    let mut window = window();
    open_menu(&mut window);
    window
        .get_by_role_and_label(Role::SpinButton, &text(ToolText::BrushSizeField))
        .focus();
    window.run();
    window.event(Event::Text("12".to_owned()));
    window.run();
    // No tip tool on a button: the menu goes while the field holds the digits.
    window.state_mut().perform(Action::Fill);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Picker)
    );
    window.run_steps(3);
    assert!(!menu_is_open(&window));
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Eraser)
    );
    window.run();
    open_menu(&mut window);
    assert_eq!(
        size_field(&window),
        tip(&window, Tool::Eraser).size.to_string(),
        "the reopened menu shows the real size"
    );
}
