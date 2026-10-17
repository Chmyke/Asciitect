//! A drawing with square cells: the canvas, the clicks and the export window follow the shape.

use crate::common::*;
use asciitect_core::CellShape;
use eframe::egui::{Key, Modifiers, Rect, vec2};
use egui_kittest::kittest::Queryable;

/// The usual window, 16 x 8 cells, in the 8 x 16 font with its cells square.
fn tall_square() -> Window {
    let mut window = window();
    use_tall_font(&mut window);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_cell_shape(CellShape::Square)
    );
    refit(&mut window);
    window
}

/// Gives the drawing the built-in font whose glyphs are 8 pixels wide and 16 high.
fn use_tall_font(window: &mut Window) {
    let (_, tall) = asciitect_io::builtin_fonts().remove(1);
    window.state_mut().editor.session.use_font(tall).unwrap();
}

/// Fits the zoom to the canvas area again, as the window does for a new document.
fn refit(window: &mut Window) {
    window.state_mut().editor.fit_pending = true;
    window.run();
}

/// Checks that `cell`, as the window drew it, spans `side` pixels of the image on each side.
fn assert_cell_spans(window: &Window, cell: Rect, side: f32) {
    let scale = window.ctx.pixels_per_point() / window.state().editor.view.zoom;
    let (across, down) = (cell.width() * scale, cell.height() * scale);
    assert!(
        (across - side).abs() < 0.01 && (down - side).abs() < 0.01,
        "a cell spans {across} by {down} pixels, not {side} by {side}"
    );
}

#[test]
fn square_cells_are_square_on_screen() {
    let window = tall_square();
    let cell = cell_rect(&window, 3, 2);
    assert!(
        (cell.width() - cell.height()).abs() < 0.01,
        "a cell is {} by {}",
        cell.width(),
        cell.height()
    );
    assert_cell_spans(&window, cell, 16.0);
}

#[test]
fn a_click_in_the_right_half_of_a_square_cell_paints_that_cell() {
    let mut window = tall_square();
    let cell = cell_rect(&window, 3, 2);
    let near_the_right_edge = cell.center() + vec2(0.4 * cell.width(), 0.0);
    drag_points(&mut window, &[near_the_right_edge]);
    assert!(
        char_at(&window, 3, 2).is_some(),
        "the cell that was clicked"
    );
    assert!(char_at(&window, 4, 2).is_none(), "not the next one");
    assert_eq!(painted(&window), 1);
}

#[test]
fn the_export_window_announces_the_square_size() {
    let mut window = tall_square();
    window.key_press_modifiers(Modifiers::COMMAND, Key::E);
    window.run();
    // 16 x 8 cells of 16 pixels, at the default scale of 4.
    window.get_by_label("1024 × 512 pixels");
}

#[test]
fn a_new_font_redraws_with_square_cells() {
    let mut window = window();
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_cell_shape(CellShape::Square)
    );
    refit(&mut window);
    let cell = cell_rect(&window, 3, 2);
    assert_cell_spans(&window, cell, 8.0);

    use_tall_font(&mut window);
    refit(&mut window);
    let cell = cell_rect(&window, 3, 2);
    assert!((cell.width() - cell.height()).abs() < 0.01, "still square");
    assert_cell_spans(&window, cell, 16.0);
    assert_eq!(
        window.state().editor.session.doc().cell_shape(),
        CellShape::Square,
        "a new font leaves the shape alone"
    );
    // The clicks land on the cells that are drawn.
    let near_the_right_edge = cell.center() + vec2(0.4 * cell.width(), 0.0);
    drag_points(&mut window, &[near_the_right_edge]);
    assert!(char_at(&window, 3, 2).is_some());
}
