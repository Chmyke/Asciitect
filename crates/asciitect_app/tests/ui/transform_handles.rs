//! The handles of the Select tool in the window: pulling a side stretches the selected cells,
//! which float until Enter places them; pulling it past the opposite side mirrors them; Escape
//! gives them back; a turn keeps each character as it is.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_app::transform_handles::{Frame, Grip};
use asciitect_core::Tool;
use eframe::egui::{Key, Pos2};

/// The glyph of the current layer at `(x, y)`, if any.
fn glyph(window: &Window, x: i32, y: i32) -> Option<u32> {
    let cel = window.state().editor.session.doc().cel(0, 0).unwrap();
    cel.get(x, y)
        .and_then(|cell| cell.ink)
        .map(|ink| ink.glyph.0)
}

/// The frame of the handles as the window shows it.
fn frame(window: &Window) -> Frame {
    let editor = &window.state().editor;
    let image = editor.canvas_image.unwrap();
    Frame::of(
        editor.session.transform_frame().unwrap(),
        &editor.session,
        image,
    )
}

/// A window with a cell drawn at (2, 2) and (3, 2), both selected with the Select tool.
fn selected_pair() -> Window {
    let mut window = window();
    click(&mut window, 2, 2);
    window.state_mut().editor.session.set_tool(Tool::Pencil);
    window.state_mut().editor.session.brush.glyph = Some(asciitect_core::GlyphId(b'#'.into()));
    click(&mut window, 3, 2);
    window.state_mut().perform(Action::Select);
    window.run();
    drag(&mut window, &[(2, 2), (3, 2)]);
    window
}

fn pull(window: &mut Window, from: Pos2, to: Pos2) {
    drag_points(window, &[from, from.lerp(to, 0.5), to]);
}

#[test]
fn pulling_the_right_side_stretches_the_cells_until_enter_places_them() {
    let mut window = selected_pair();
    let before = window.state().editor.session.doc().clone();
    let frame = frame(&window);
    let handle = frame.handle(1, 0);
    assert_eq!(frame.grip_at(handle), Some(Grip::Scale(1, 0)));
    // Two cells further right: the pair becomes four cells wide.
    pull(
        &mut window,
        handle,
        handle + eframe::egui::vec2(2.0 * frame.cell.x, 0.0),
    );
    let session = &window.state().editor.session;
    assert!(session.is_transforming());
    assert_eq!(session.doc(), &before, "nothing written while it floats");
    window.key_press(Key::Enter);
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    let filled: Vec<i32> = (0..10)
        .filter(|&x| glyph(&window, x, 2).is_some())
        .collect();
    assert_eq!(filled, [2, 3, 4, 5], "the left side stays where it was");
}

#[test]
fn pulling_a_side_past_the_other_mirrors_and_escape_gives_it_back() {
    let mut window = selected_pair();
    let before = window.state().editor.session.doc().clone();
    let first = glyph(&window, 2, 2);
    let frame = frame(&window);
    let handle = frame.handle(1, 0);
    // From the right side to two cells left of it: past the left side, the same width.
    pull(
        &mut window,
        handle,
        handle - eframe::egui::vec2(4.0 * frame.cell.x, 0.0),
    );
    let preview = |x| {
        window
            .state()
            .editor
            .session
            .selection_preview_at(x, 2)
            .and_then(|cell| cell.ink)
            .map(|ink| ink.glyph.0)
    };
    assert_eq!(
        preview(1),
        first,
        "the first cell is now on the right of the mirror"
    );
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().editor.session.has_floating_selection());
    assert_eq!(window.state().editor.session.doc(), &before);
}

#[test]
fn a_press_outside_the_box_places_the_transformation() {
    let mut window = selected_pair();
    let frame = frame(&window);
    let handle = frame.handle(1, 0);
    pull(
        &mut window,
        handle,
        handle + eframe::egui::vec2(2.0 * frame.cell.x, 0.0),
    );
    click(&mut window, 8, 6);
    let session = &window.state().editor.session;
    assert!(!session.has_floating_selection());
    assert!(glyph(&window, 5, 2).is_some(), "placed");
}

/// The point at `distance` from the middle of `frame`, `degrees` clockwise from the right.
fn around(frame: &Frame, degrees: f32, distance: f32) -> Pos2 {
    let a = degrees.to_radians();
    frame.center + eframe::egui::vec2(a.cos(), a.sin()) * distance
}

#[test]
fn turning_near_a_corner_stands_the_pair_up_and_keeps_its_characters() {
    let mut window = selected_pair();
    let glyphs = [glyph(&window, 2, 2), glyph(&window, 3, 2)];
    let frame = frame(&window);
    // Just outside the top right corner, then a quarter turn about the middle.
    let corner = frame.corners()[1];
    let start = corner + (corner - frame.center).normalized() * 8.0;
    assert_eq!(frame.grip_at(start), Some(Grip::Rotate));
    let distance = start.distance(frame.center);
    let from = (start - frame.center).angle().to_degrees();
    let path: Vec<Pos2> = (0..=6)
        .map(|step| around(&frame, from + step as f32 * 15.0, distance))
        .collect();
    drag_points(&mut window, &path);
    window.key_press(Key::Enter);
    window.run();
    let column: Vec<Option<u32>> = (0..6)
        .map(|y| (0..10).find_map(|x| glyph(&window, x, y)))
        .filter(Option::is_some)
        .collect();
    assert_eq!(column.len(), 2, "one above the other");
    let mut kept: Vec<Option<u32>> = column.clone();
    kept.sort();
    let mut before = glyphs.to_vec();
    before.sort();
    assert_eq!(kept, before, "the same characters, none turned");
}
