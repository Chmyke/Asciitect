//! The four buttons and the Shift keys flip and turn the selection; Apply and Cancel have their
//! place in the strip over the canvas whether or not a paste floats.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::Tool;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, Rect, Shape, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// The four buttons, in the order of the strip.
const BUTTONS: [&str; 4] = [
    "Flip horizontally",
    "Flip vertically",
    "Rotate right",
    "Rotate left",
];

/// The window sizes at which the strip is measured: the smallest, and a wide one.
const NARROW: [f32; 2] = [880.0, 560.0];
const WIDE: [f32; 2] = [1280.0, 800.0];

/// An app on a blank 16 x 8 drawing with the Select tool, `cells` laid on it as (x, y, character).
fn app_with(cells: &[(i32, i32, char)]) -> App {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let session = &mut app.editor.session;
    for &(x, y, ch) in cells {
        session.brush.glyph = session.doc().font.by_char(ch);
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }
    session.tool = Tool::Select;
    app
}

/// The window at `size` with the real theme, as a person sees the strip.
fn themed(app: App, size: [f32; 2]) -> Window {
    let mut window = window_sized(app, vec2(size[0], size[1]));
    asciitect_app::theme::apply(&window.ctx);
    // The harness fitted the drawing in its first frame, under egui's look: fit it again under
    // the program's, as the program, which has its look from the start, does.
    window.state_mut().editor.fit_pending = true;
    window.run();
    window
}

fn disabled(window: &Window, label: &str) -> bool {
    window.get_by_label(label).accesskit_node().is_disabled()
}

fn floating(window: &Window) -> bool {
    window.state().editor.session.has_floating_selection()
}

/// Whether `a` and `b` sit on one line of the strip: a line is much taller than half a point.
fn same_line(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.5
}

#[test]
fn the_four_buttons_are_greyed_without_a_selection_and_a_click_flips() {
    let mut window = window_of(app_with(&[(0, 0, '/'), (1, 0, 'A')]));
    for label in BUTTONS {
        assert!(disabled(&window, label), "{label} without a selection");
    }
    drag(&mut window, &[(0, 0), (1, 0)]);
    assert!(window.state().editor.session.selection().is_some());
    for label in BUTTONS {
        assert!(!disabled(&window, label), "{label} with a selection");
    }
    window.get_by_label("Flip horizontally").click();
    window.run();
    assert_eq!(char_at(&window, 0, 0), Some('A'));
    assert_eq!(char_at(&window, 1, 0), Some('\\'));
    // One undo step, which brings back the drawing and the selection.
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert_eq!(char_at(&window, 0, 0), Some('/'));
    assert_eq!(char_at(&window, 1, 0), Some('A'));
    assert!(!disabled(&window, "Flip horizontally"), "still selected");
}

/// The tooltip of a button, once the pointer has rested on it: the one label that is not the
/// button itself.
fn tooltip_of(window: &mut Window, button: &str) -> String {
    window.get_by_label(button).hover();
    window.run_steps(60);
    window
        .query_all_by_label_contains(button)
        .map(|node| node.accesskit_node())
        .find(|node| node.role() == Role::Label)
        .and_then(|node| node.value())
        .unwrap_or_else(|| panic!("no tooltip for {button}"))
}

#[test]
fn a_greyed_button_still_says_its_key() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    for (label, tip) in [
        (
            "Flip horizontally",
            "Flip horizontally: mirrors the selection left to right (Shift+H)",
        ),
        (
            "Flip vertically",
            "Flip vertically: mirrors the selection top to bottom (Shift+V)",
        ),
        (
            "Rotate right",
            "Rotate right: turns the selection a quarter clockwise (Shift+R)",
        ),
        (
            "Rotate left",
            "Rotate left: turns the selection a quarter counterclockwise (Shift+L)",
        ),
    ] {
        assert!(disabled(&window, label), "{label} starts greyed");
        assert_eq!(tooltip_of(&mut window, label), tip);
    }
}

/// Rests the pointer on `button` and says whether a tooltip reading `tip` is then on show.
fn shows_tip(window: &mut Window, button: &str, tip: &str) -> bool {
    window.get_by_label(button).hover();
    window.run_steps(60);
    window.query_by_label(tip).is_some()
}

#[test]
fn apply_and_cancel_say_their_key_greyed_or_not() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    for (button, tip) in [
        ("Apply", "Apply: sets the floating paste down (Enter)"),
        ("Cancel", "Cancel: drops the floating paste (Esc)"),
    ] {
        assert!(!shows_tip(&mut window, "Grid", tip), "no {tip} tip yet");
        assert!(disabled(&window, button));
        assert!(shows_tip(&mut window, button, tip), "{button} greyed");
    }
    click(&mut window, 0, 0);
    window.state_mut().perform(Action::Copy);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(floating(&window));
    for (button, tip) in [
        ("Apply", "Apply: sets the floating paste down (Enter)"),
        ("Cancel", "Cancel: drops the floating paste (Esc)"),
    ] {
        assert!(!shows_tip(&mut window, "Grid", tip), "no {tip} tip yet");
        assert!(!disabled(&window, button));
        assert!(shows_tip(&mut window, button, tip), "{button} live");
    }
}

#[test]
fn apply_and_cancel_are_greyed_until_a_paste_floats() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    assert!(disabled(&window, "Apply"));
    assert!(disabled(&window, "Cancel"));
    click(&mut window, 0, 0);
    window.state_mut().perform(Action::Copy);
    let target = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(target)]);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(floating(&window));
    assert!(!disabled(&window, "Apply"));
    assert!(!disabled(&window, "Cancel"));
    assert_eq!(
        char_at(&window, 3, 2),
        None,
        "a floating paste is not laid yet"
    );
    window.get_by_label("Apply").click();
    window.run();
    assert!(!floating(&window));
    assert_eq!(char_at(&window, 3, 2), Some('/'));
    assert!(disabled(&window, "Apply"));
    assert!(disabled(&window, "Cancel"));
}

#[test]
fn cancel_drops_a_floating_paste_and_lays_nothing() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    click(&mut window, 0, 0);
    window.state_mut().perform(Action::Copy);
    let target = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(target)]);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(floating(&window));
    window.get_by_label("Cancel").click();
    window.run();
    assert!(!floating(&window));
    assert_eq!(char_at(&window, 3, 2), None);
    assert_eq!(painted(&window), 1);
}

#[test]
fn shift_l_turns_left_and_keeps_the_tool() {
    let mut window = window_of(app_with(&[(0, 0, '/'), (1, 0, 'A')]));
    drag(&mut window, &[(0, 0), (1, 0)]);
    let selected = window.state().editor.session.selection().unwrap().bounds();
    assert_eq!((selected.w, selected.h), (2, 1));
    window.key_press_modifiers(Modifiers::SHIFT, Key::L);
    window.run();
    assert_eq!(window.state().editor.session.tool, Tool::Select);
    let turned = window.state().editor.session.selection().unwrap().bounds();
    assert_eq!((turned.w, turned.h), (1, 2));
}

/// A button the keyboard reached keeps Enter, Space and the arrows for itself, not the letters.
#[test]
fn a_shift_key_turns_while_a_button_has_the_keyboard_focus() {
    let mut window = window_of(app_with(&[(0, 0, '/'), (1, 0, 'A')]));
    drag(&mut window, &[(0, 0), (1, 0)]);
    window.get_by_label("Grid").focus();
    window.run();
    window.key_press_modifiers(Modifiers::SHIFT, Key::L);
    window.run();
    let turned = window.state().editor.session.selection().unwrap().bounds();
    assert_eq!((turned.w, turned.h), (1, 2));
}

/// The character in a cell of the first layer and the frame `frame`.
fn char_in_frame(window: &Window, frame: usize, x: i32, y: i32) -> Option<char> {
    let doc = window.state().editor.session.doc();
    let ink = doc.cel(0, frame).unwrap().get(x, y)?.ink?;
    doc.font.get(ink.glyph)?.ch()
}

#[test]
fn during_playback_the_buttons_are_greyed_and_a_turn_neither_acts_nor_stops_it() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    // Two frames with the same drawing, so that a turn would show whichever one plays.
    window.get_by_label("Duplicate frame").click();
    window.run();
    window.get_by_label("Frame 1").click();
    window.run();
    drag(&mut window, &[(0, 0), (1, 0)]);
    assert!(window.state().editor.session.selection().is_some());
    assert!(
        !disabled(&window, "Flip horizontally"),
        "live before playing"
    );
    window.get_by_label("Play").click();
    window.run_steps(12);
    assert!(window.state().panels.animation.playback.is_playing());
    for label in BUTTONS {
        assert!(disabled(&window, label), "{label} while playing");
    }
    // The playing frames drop the selection; give it back, so that only the playback is in the
    // way of the turn, and ask for it before the next frame is drawn.
    window.state_mut().editor.session.select_all();
    assert!(window.state().editor.session.can_turn_selection());
    window.state_mut().perform(Action::FlipHorizontal);
    assert!(window.state().panels.animation.playback.is_playing());
    for frame in 0..2 {
        assert_eq!(
            char_in_frame(&window, frame, 0, 0),
            Some('/'),
            "frame {frame}"
        );
        assert_eq!(char_in_frame(&window, frame, 15, 0), None, "frame {frame}");
    }
}

#[test]
fn while_typing_shift_h_types_an_h() {
    let mut window = window_of(app_with(&[(3, 3, '/')]));
    drag(&mut window, &[(3, 3), (4, 3)]);
    assert!(window.state().editor.session.selection().is_some());
    window.state_mut().perform(Action::Text);
    window.run();
    click(&mut window, 1, 1);
    assert!(window.state().editor.session.accepts_text());
    send(
        &mut window,
        [
            Event::Key {
                key: Key::H,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::SHIFT,
            },
            Event::Text("H".into()),
        ],
    );
    assert_eq!(char_at(&window, 1, 1), Some('H'));
    assert_eq!(
        char_at(&window, 3, 3),
        Some('/'),
        "the selection did not turn"
    );
}

#[test]
fn the_strip_takes_two_lines_when_narrow_and_one_when_wide() {
    let narrow = themed(App::default(), NARROW);
    let (grid, cancel) = (
        narrow.get_by_label("Grid").rect(),
        narrow.get_by_label("Cancel").rect(),
    );
    assert!(
        cancel.top() > grid.top() + 8.0,
        "narrow: Grid at y {}, Cancel at y {}",
        grid.top(),
        cancel.top()
    );
    let wide = themed(App::default(), WIDE);
    let (grid, cancel) = (
        wide.get_by_label("Grid").rect(),
        wide.get_by_label("Cancel").rect(),
    );
    assert!(
        same_line(grid.top(), cancel.top()),
        "wide: Grid at y {}, Cancel at y {}",
        grid.top(),
        cancel.top()
    );
}

fn top_of(window: &Window, label: &str) -> f32 {
    window.get_by_label(label).rect().top()
}

#[test]
fn at_the_narrowest_size_apply_and_cancel_wrap_together_under_the_four_buttons() {
    let window = themed(App::default(), NARROW);
    let grid = top_of(&window, "Grid");
    assert!(same_line(grid, top_of(&window, "Transparency")));
    for label in BUTTONS {
        let top = top_of(&window, label);
        assert!(same_line(top, grid), "{label} at y {top}, not at y {grid}");
    }
    let apply = top_of(&window, "Apply");
    assert!(
        apply > grid + 8.0,
        "the group wraps whole: Grid at y {grid}, Apply at y {apply}"
    );
    let cancel = top_of(&window, "Cancel");
    assert!(
        same_line(cancel, apply),
        "Cancel at y {cancel}, not at y {apply}"
    );
}

/// The vertical line segments of the last frame, flattened: (x, top, bottom).
fn vertical_lines(window: &Window) -> Vec<(f32, f32, f32)> {
    fn collect(shape: &Shape, found: &mut Vec<(f32, f32, f32)>) {
        match shape {
            Shape::LineSegment { points, .. } if points[0].x == points[1].x => {
                found.push((
                    points[0].x,
                    points[0].y.min(points[1].y),
                    points[0].y.max(points[1].y),
                ));
            }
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

/// The window at the smallest size with the real theme and the Grid and Transparency toggles
/// unselected, as they come: at rest they are drawn without a frame, narrower than when framed.
fn unselected_window() -> Window {
    let window = themed(App::default(), NARROW);
    let surface = &window.state().panels.surface;
    assert!(!surface.grid && !surface.transparency, "unselected toggles");
    window
}

/// The widths of the window, from the smallest to a wide one, a point at a time.
const WIDTHS: std::ops::RangeInclusive<u32> = 880..=1300;

fn resize_to(window: &mut Window, width: u32) {
    window.set_size(vec2(width as f32, NARROW[1]));
    window.run();
}

/// Runs `check` on one window resized to every width in `WIDTHS`.
fn at_every_width(mut check: impl FnMut(&mut Window, u32)) {
    let mut window = unselected_window();
    for width in WIDTHS {
        resize_to(&mut window, width);
        check(&mut window, width);
    }
}

/// At every width from the smallest window to 1300, a group is never cut across two lines, and
/// a separator has a widget on its line on each side: none starts a line and none ends one.
#[test]
fn no_group_splits_and_no_separator_starts_or_ends_a_line_at_every_width_up_to_1300() {
    let mut labels = vec!["Grid", "Transparency"];
    labels.extend(BUTTONS);
    labels.extend(["Apply", "Cancel"]);
    at_every_width(|window, width| {
        let context = format!("at a width of {width}");
        let first = top_of(window, BUTTONS[0]);
        for label in BUTTONS {
            assert!(same_line(top_of(window, label), first), "{label} {context}");
        }
        assert!(
            same_line(top_of(window, "Apply"), top_of(window, "Cancel")),
            "Apply and Cancel {context}"
        );
        assert!(
            same_line(top_of(window, "Grid"), top_of(window, "Transparency")),
            "Grid and Transparency {context}"
        );
        let canvas = window.get_by_label("Canvas").rect();
        let strip_top = top_of(window, "Grid") - 8.0;
        let rects: Vec<Rect> = labels
            .iter()
            .map(|label| window.get_by_label(label).rect())
            .collect();
        // The line of the tool options lies between the strip and the canvas, with a separator
        // of its own: a separator belongs to the strip when its middle is within the strip.
        let strip_bottom = rects.iter().map(Rect::bottom).fold(f32::MIN, f32::max);
        let separators: Vec<_> = vertical_lines(window)
            .into_iter()
            .filter(|&(x, top, bottom)| {
                let middle = (top + bottom) / 2.0;
                x > canvas.left() + 4.0
                    && x < canvas.right() - 4.0
                    && middle >= strip_top
                    && middle <= strip_bottom
            })
            .collect();
        assert!(!separators.is_empty(), "the separators are found {context}");
        for (x, top, bottom) in separators {
            let on_line = |rect: &&Rect| rect.top() < bottom && rect.bottom() > top;
            let before = rects.iter().filter(on_line).any(|rect| rect.right() <= x);
            let after = rects.iter().filter(on_line).any(|rect| rect.left() >= x);
            assert!(
                before && after,
                "the separator at x {x}, y {top}..{bottom} has a widget on each side {context}"
            );
        }
    });
}

/// Whether `label` is on the second line of the strip, below the toggles.
fn on_second_line(window: &Window, label: &str) -> bool {
    top_of(window, label) >= window.get_by_label("Grid").rect().bottom()
}

/// The lines the four buttons and Cancel are on.
fn lines_of_the_groups(window: &Window) -> (bool, bool) {
    (
        on_second_line(window, "Flip horizontally"),
        on_second_line(window, "Cancel"),
    )
}

/// The pointer over an unselected toggle, which is framed then and wider than at rest, leaves the
/// four buttons and Cancel on the line they were on: no state of a widget decides a line break.
/// (The toggle also grows by a point or two when framed, and moves what shares its line by a
/// fraction of that: that is the toggle's own look, and what is checked here is the line.)
#[test]
fn a_hovered_toggle_never_moves_a_group_to_another_line() {
    let away = Event::PointerMoved(pos2(4.0, 4.0));
    let mut window = unselected_window();
    let mut at_rest = Vec::new();
    for width in WIDTHS {
        resize_to(&mut window, width);
        at_rest.push(lines_of_the_groups(&window));
    }
    let mut moved = Vec::new();
    let mut checked = 0;
    for (index, width) in WIDTHS.enumerate() {
        // Only around the widths where a group changes line: a hover is worth a few points.
        let near = at_rest[index.saturating_sub(6)..=(index + 6).min(at_rest.len() - 1)]
            .iter()
            .any(|lines| *lines != at_rest[index]);
        if !near {
            continue;
        }
        checked += 1;
        resize_to(&mut window, width);
        for toggle in ["Grid", "Transparency"] {
            let over = window.get_by_label(toggle).rect().center();
            send(&mut window, [Event::PointerMoved(over)]);
            let hovered = lines_of_the_groups(&window);
            if hovered != at_rest[index] {
                moved.push(format!(
                    "{toggle} at {width}: {:?} then {hovered:?}",
                    at_rest[index]
                ));
            }
            send(&mut window, [away.clone()]);
        }
    }
    assert!(
        checked >= 10,
        "the widths where a group changes line were found"
    );
    assert!(moved.is_empty(), "a hover moved a group: {moved:#?}");
}

/// Where the strip's widgets and the first cell are.
fn places(window: &Window) -> Vec<Rect> {
    let mut labels = vec!["Grid", "Transparency"];
    labels.extend(BUTTONS);
    labels.extend(["Apply", "Cancel"]);
    let mut places: Vec<Rect> = labels
        .into_iter()
        .map(|label| window.get_by_label(label).rect())
        .collect();
    places.push(cell_rect(window, 0, 0));
    places
}

/// The strip and the drawing keep their places while a selection comes, a paste floats and both
/// go.
fn nothing_moves_at(size: [f32; 2]) {
    let mut window = themed(app_with(&[(0, 0, '/'), (1, 0, 'A')]), size);
    let at_rest = places(&window);
    drag(&mut window, &[(0, 0), (1, 0)]);
    assert!(window.state().editor.session.selection().is_some());
    let selected = places(&window);
    window.state_mut().perform(Action::Copy);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(floating(&window));
    let pasted = places(&window);
    window.key_press(Key::Escape);
    window.run();
    assert!(!floating(&window));
    let after = places(&window);
    assert_eq!(selected, at_rest, "{size:?}: a selection moved something");
    assert_eq!(
        pasted, at_rest,
        "{size:?}: a floating paste moved something"
    );
    assert_eq!(after, at_rest, "{size:?}: Escape moved something");
}

#[test]
fn nothing_moves_when_a_selection_comes_floats_and_goes() {
    for size in [NARROW, WIDE] {
        nothing_moves_at(size);
    }
}
