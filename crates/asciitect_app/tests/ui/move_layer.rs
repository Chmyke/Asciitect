//! The Move layer tool on the canvas: a drag moves the layer, Shift turns it, Ctrl scales it,
//! and each drag is one undo step.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_core::Tool;
use eframe::egui::{Event, Modifiers, PointerButton};

/// A window on a blank 16 x 8 document with the Move layer tool chosen.
fn moving() -> Window {
    let mut window = window();
    window.state_mut().perform(Action::MoveLayerTool);
    window.run();
    assert_eq!(window.state().editor.session.tool, Tool::MoveLayer);
    window
}

/// A drag of the left button through `path` with `held` down for all of it.
fn drag_holding(window: &mut Window, held: Modifiers, path: &[(i32, i32)]) {
    let points: Vec<_> = path
        .iter()
        .map(|&(x, y)| cell_center(window, x, y))
        .collect();
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut events = vec![
        Event::ModifiersChanged(held),
        Event::PointerMoved(first),
        Event::PointerButton {
            pos: first,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: held,
        },
    ];
    events.extend(points[1..].iter().map(|&pos| Event::PointerMoved(pos)));
    events.push(button(last, PointerButton::Primary, false));
    events.push(Event::ModifiersChanged(Modifiers::NONE));
    send(window, events);
}

fn motion(window: &Window) -> asciitect_core::Motion {
    (*window.state().editor.session.doc().layers()[0].motion).clone()
}

#[test]
fn dragging_moves_the_layer_and_undo_takes_it_back() {
    let mut window = moving();
    drag(&mut window, &[(2, 2), (3, 2), (4, 3)]);
    assert_eq!(motion(&window).position.value, (2, 1));
    window.state_mut().perform(Action::Undo);
    window.run();
    assert!(motion(&window).is_neutral());
}

#[test]
fn shift_turns_and_ctrl_scales() {
    let mut window = moving();
    // The pivot is the middle of the canvas, between cells (7, 3) and (8, 4): a drag from the
    // right of it to below it is about a quarter turn clockwise.
    drag_holding(&mut window, Modifiers::SHIFT, &[(14, 4), (8, 7)]);
    let turned = motion(&window).rotation.value;
    assert!((60..=120).contains(&turned), "{turned}");
    assert_eq!(motion(&window).position.value, (0, 0));
    drag_holding(&mut window, Modifiers::COMMAND, &[(12, 4), (15, 4)]);
    let scale = motion(&window).scale.value;
    assert!(scale > 100, "{scale}");
    assert_eq!(motion(&window).position.value, (0, 0));
}
