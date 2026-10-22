//! Rectangle and Ellipse in the window: Shift on the canvas, and the Filled and Mirror
//! controls of the tool options line.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Document, Mirror, Tool, ellipse_cells};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Toggled;
use eframe::egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};
use std::collections::BTreeSet;

/// What the tooltip of the greyed Filled toggle says.
const FILLED_GREYED_TIP: &str =
    "Choose Rectangle or Ellipse, on either mouse button, to fill their inside";

/// The window on a blank 16 x 8 drawing in the 8 x 16 font.
fn tall() -> Window {
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, tall_font()).unwrap());
    window_of(app)
}

/// The cells of the first layer and frame that hold something.
fn written(window: &Window) -> BTreeSet<(i32, i32)> {
    let doc = window.state().editor.session.doc();
    let cel = doc.cel(0, 0).unwrap();
    let cols = cel.cols() as usize;
    cel.cells()
        .iter()
        .enumerate()
        .filter(|(_, cell)| !cell.is_empty())
        .map(|(i, _)| ((i % cols) as i32, (i / cols) as i32))
        .collect()
}

/// A left drag between two cells with Shift held on every frame of it.
fn shift_drag(window: &mut Window, from: (i32, i32), to: (i32, i32)) {
    let (a, b) = (
        cell_center(window, from.0, from.1),
        cell_center(window, to.0, to.1),
    );
    send(
        window,
        [
            Event::ModifiersChanged(Modifiers::SHIFT),
            Event::PointerMoved(a),
            button(a, PointerButton::Primary, true),
            Event::PointerMoved(b),
            button(b, PointerButton::Primary, false),
            Event::ModifiersChanged(Modifiers::NONE),
        ],
    );
}

#[test]
fn shift_drag_writes_a_circle_on_tall_cells() {
    let mut window = tall();
    window.state_mut().perform(Action::Ellipse);
    window.run();
    shift_drag(&mut window, (0, 0), (5, 3));
    let expected: BTreeSet<_> = ellipse_cells((0, 0), (7, 3)).into_iter().collect();
    assert_eq!(written(&window), expected);
}

#[test]
fn a_drag_without_shift_keeps_the_dragged_frame() {
    let mut window = tall();
    window.state_mut().perform(Action::Ellipse);
    window.run();
    drag(&mut window, &[(0, 0), (5, 3)]);
    let expected: BTreeSet<_> = ellipse_cells((0, 0), (5, 3)).into_iter().collect();
    assert_eq!(written(&window), expected);
}

fn filled_is_greyed(window: &Window) -> bool {
    window
        .get_by_label(&ToolText::Filled.show())
        .accesskit_node()
        .is_disabled()
}

#[test]
fn filled_is_greyed_until_rectangle_or_ellipse_is_on_a_button() {
    let mut window = window();
    assert!(filled_is_greyed(&window), "greyed with the pencil");
    window.state_mut().perform(Action::Rect);
    window.run();
    assert!(!filled_is_greyed(&window), "Rectangle on the left");
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(filled_is_greyed(&window));
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Ellipse)
    );
    window.run();
    assert!(!filled_is_greyed(&window), "Ellipse on the right");
}

#[test]
fn the_greyed_filled_toggle_says_why() {
    let mut window = window();
    window.get_by_label(&ToolText::Filled.show()).hover();
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    assert!(
        window.query_by_label(FILLED_GREYED_TIP).is_some(),
        "the tooltip is shown"
    );
}

#[test]
fn filled_makes_the_session_fill_shapes() {
    let mut window = window();
    window.state_mut().perform(Action::Rect);
    window.run();
    window.get_by_label(&ToolText::Filled.show()).click();
    window.run();
    assert!(window.state().editor.session.filled);
    drag(&mut window, &[(1, 1), (4, 3)]);
    assert_eq!(written(&window).len(), 12, "the whole frame");
}

fn toggled(window: &Window, name: &str) -> Option<Toggled> {
    window.get_by_label(name).accesskit_node().toggled()
}

#[test]
fn mirror_toggles_set_the_axes_in_the_middle() {
    let mut window = window();
    window
        .get_by_label(&ToolText::MirrorLeftRight.show())
        .click();
    window.run();
    assert_eq!(
        window.state().editor.session.mirror(),
        Mirror {
            vertical: Some(16),
            horizontal: None
        }
    );
    assert_eq!(
        toggled(&window, &ToolText::MirrorLeftRight.show()),
        Some(Toggled::True)
    );
    window
        .get_by_label(&ToolText::MirrorTopBottom.show())
        .click();
    window.run();
    assert_eq!(
        window.state().editor.session.mirror(),
        Mirror {
            vertical: Some(16),
            horizontal: Some(8)
        }
    );
    window
        .get_by_label(&ToolText::MirrorLeftRight.show())
        .click();
    window.run();
    assert_eq!(window.state().editor.session.mirror().vertical, None);
    assert_eq!(
        toggled(&window, &ToolText::MirrorLeftRight.show()),
        Some(Toggled::False)
    );
    // One undo step each: Ctrl+Z lights it again.
    send(
        &mut window,
        [Event::Key {
            key: Key::Z,
            physical_key: Some(Key::Z),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    assert_eq!(window.state().editor.session.mirror().vertical, Some(16));
    assert_eq!(
        toggled(&window, &ToolText::MirrorLeftRight.show()),
        Some(Toggled::True)
    );
}

#[test]
fn the_mirror_toggles_are_live_with_any_tool() {
    let mut window = window();
    window.state_mut().perform(Action::Select);
    window.run();
    for name in [
        &ToolText::MirrorLeftRight.show(),
        &ToolText::MirrorTopBottom.show(),
    ] {
        assert!(!window.get_by_label(name).accesskit_node().is_disabled());
    }
}
