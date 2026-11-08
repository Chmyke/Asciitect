//! The bar that floats by the selection: its four buttons and the Shift keys flip and turn the
//! selection, and its Apply and Cancel lay or drop a floating paste. It shows only while there is
//! a selection, over the canvas, so that nothing moves when it comes and goes.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::resize::HANDLE_GUTTER;
use asciitect_app::selection_bar::HEIGHT;
use asciitect_app::shortcuts::Action;
use asciitect_core::Tool;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// The four buttons, in the order of the bar.
const BUTTONS: [&str; 4] = [
    "Flip horizontally",
    "Flip vertically",
    "Rotate right",
    "Rotate left",
];

/// The window sizes at which the bar is measured: the smallest, and a wide one.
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

/// The window at `size` with the real theme, as a person sees the bar.
fn themed(app: App, size: [f32; 2]) -> Window {
    let mut window = window_sized(app, vec2(size[0], size[1]));
    asciitect_app::theme::apply(&window.ctx);
    // The harness fitted the drawing in its first frame, under egui's look: fit it again under
    // the program's, as the program, which has its look from the start, does.
    window.state_mut().editor.fit_pending = true;
    window.run();
    window
}

fn shown(window: &Window, label: &str) -> bool {
    window.query_by_label(label).is_some()
}

fn disabled(window: &Window, label: &str) -> bool {
    window.get_by_label(label).accesskit_node().is_disabled()
}

fn floating(window: &Window) -> bool {
    window.state().editor.session.has_floating_selection()
}

/// Floats a copy of the cell (0, 0) with the pointer over the cell (3, 2).
fn float_a_paste(window: &mut Window) {
    click(window, 0, 0);
    window.state_mut().perform(Action::Copy);
    let target = cell_center(window, 3, 2);
    send(window, [Event::PointerMoved(target)]);
    window.state_mut().perform(Action::Paste);
    window.run();
    assert!(floating(window));
}

/// Where the bar is: the union of its buttons.
fn bar(window: &Window) -> Rect {
    BUTTONS
        .iter()
        .map(|label| window.get_by_label(label).rect())
        .fold(Rect::NOTHING, |all, one| all.union(one))
}

#[test]
fn the_four_buttons_show_with_a_selection_and_a_click_flips() {
    let mut window = window_of(app_with(&[(0, 0, '/'), (1, 0, 'A')]));
    for label in BUTTONS {
        assert!(!shown(&window, label), "{label} without a selection");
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
    assert!(shown(&window, "Flip horizontally"), "still selected");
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
fn each_button_says_its_key() {
    let mut window = window_of(app_with(&[(0, 0, '/'), (1, 0, 'A')]));
    drag(&mut window, &[(0, 0), (1, 0)]);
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
fn apply_and_cancel_show_only_while_a_paste_floats_and_say_their_key() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    drag(&mut window, &[(0, 0), (1, 0)]);
    assert!(shown(&window, "Flip horizontally"));
    assert!(!shown(&window, "Apply") && !shown(&window, "Cancel"));
    float_a_paste(&mut window);
    for (button, tip) in [
        ("Apply", "Apply: sets the floating paste down (Enter)"),
        ("Cancel", "Cancel: drops the floating paste (Esc)"),
    ] {
        assert!(!shows_tip(&mut window, "Grid", tip), "no {tip} tip yet");
        assert!(!disabled(&window, button));
        assert!(shows_tip(&mut window, button, tip), "{button} says {tip}");
    }
}

#[test]
fn apply_lays_a_floating_paste_and_the_bar_goes() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    float_a_paste(&mut window);
    assert_eq!(
        char_at(&window, 3, 2),
        None,
        "a floating paste is not laid yet"
    );
    window.get_by_label("Apply").click();
    window.run();
    assert!(!floating(&window));
    assert_eq!(char_at(&window, 3, 2), Some('/'));
    assert!(!shown(&window, "Apply"));
}

#[test]
fn cancel_drops_a_floating_paste_and_lays_nothing() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    float_a_paste(&mut window);
    window.get_by_label("Cancel").click();
    window.run();
    assert!(!floating(&window));
    assert_eq!(char_at(&window, 3, 2), None);
    assert_eq!(painted(&window), 1);
}

/// The bar stays inside the canvas, in line with the selection and off it; on a drawing that
/// leaves the canvas a margin, off every cell, so that it never takes a click meant for one.
#[test]
fn the_bar_lies_in_line_with_the_selection_off_the_drawing() {
    for size in [NARROW, WIDE] {
        for (from, to) in [((2, 1), (4, 2)), ((10, 6), (12, 7)), ((0, 0), (15, 7))] {
            let mut window = themed(app_with(&[]), size);
            drag(&mut window, &[from, to]);
            let canvas = window.get_by_label("Canvas").rect();
            let bar = bar(&window);
            let drawing = cell_rect(&window, 0, 0).union(cell_rect(&window, 15, 7));
            let selected = cell_rect(&window, from.0, from.1).union(cell_rect(&window, to.0, to.1));
            assert!(
                canvas.contains_rect(bar),
                "{size:?} {from:?}: {bar:?} in {canvas:?}"
            );
            // Room for the bar under the drawing, past its resize handles.
            let margin = HANDLE_GUTTER + 6.0;
            let room = drawing.bottom() + margin + HEIGHT <= canvas.bottom() - 6.0;
            // Without room, a selection of the whole drawing is the one the bar has to cover.
            if room || selected != drawing {
                assert!(
                    !bar.intersects(selected),
                    "{size:?} {from:?}: {bar:?} over the selection {selected:?}"
                );
            }
            if room {
                assert!(
                    !bar.intersects(drawing),
                    "{size:?} {from:?}: {bar:?} over the drawing {drawing:?}"
                );
            }
            if canvas
                .shrink(bar.width())
                .x_range()
                .contains(selected.center().x)
            {
                assert!(
                    (bar.center().x - selected.center().x).abs() < 1.0,
                    "{size:?} {from:?}: {bar:?} in line with {selected:?}"
                );
            }
        }
    }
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
fn during_playback_the_bar_goes_and_a_turn_neither_acts_nor_stops_it() {
    let mut window = window_of(app_with(&[(0, 0, '/')]));
    window.state_mut().perform(Action::ToggleTimeline);
    window.run();
    // Two frames with the same drawing, so that a turn would show whichever one plays.
    window.get_by_label("Duplicate frame").click();
    window.run();
    window.get_by_label("Frame 1").click();
    window.run();
    drag(&mut window, &[(0, 0), (1, 0)]);
    assert!(window.state().editor.session.selection().is_some());
    assert!(shown(&window, "Flip horizontally"), "shown before playing");
    window.get_by_label("Play").click();
    window.run_steps(12);
    assert!(window.state().panels.animation.playback.is_playing());
    for label in BUTTONS {
        assert!(!shown(&window, label), "{label} while playing");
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

/// Where the view buttons, the tool options and the first cell are.
fn places(window: &Window) -> Vec<Rect> {
    let mut places: Vec<Rect> = ["Grid", "Transparency", "Zoom in"]
        .into_iter()
        .map(|label| window.get_by_label(label).rect())
        .collect();
    places.push(brush_button(window).rect());
    places.push(cell_rect(window, 0, 0));
    places
}

/// The bars and the drawing keep their places while a selection comes, a paste floats and both
/// go: the bar by the selection lies over the canvas.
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
