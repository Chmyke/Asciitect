mod common;

use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

#[test]
fn the_grid_is_a_view_option_and_does_not_edit_the_drawing() {
    let mut window = window();
    let before = window.state().editor.session.doc().clone();
    window.get_by_role_and_label(Role::Button, "Grid").click();
    window.run();
    assert!(window.state().panels.surface.grid);
    assert_eq!(*window.state().editor.session.doc(), before);
    assert!(!window.state().editor.is_modified());
    assert!(!window.state().editor.session.can_undo());
}

/// How many grid lines the last frame drew.
fn grid_lines(window: &Window) -> usize {
    use eframe::egui::{Color32, Shape};
    fn count(shape: &Shape) -> usize {
        match shape {
            Shape::Vec(shapes) => shapes.iter().map(count).sum(),
            Shape::LineSegment { stroke, .. } => {
                usize::from(stroke.color == Color32::from_white_alpha(28))
            }
            _ => 0,
        }
    }
    window
        .output()
        .shapes
        .iter()
        .map(|clipped| count(&clipped.shape))
        .sum()
}

#[test]
fn the_grid_draws_lines_between_cells_large_enough_to_see_and_none_between_smaller_ones() {
    let mut window = window();
    window.get_by_role_and_label(Role::Button, "Grid").click();
    window.run();
    // 16 x 8 cells: 17 lines down and 9 across.
    assert_eq!(grid_lines(&window), 26);
    // Fitted, 250 columns are a quarter of their size: 2 points a cell.
    window.state_mut().editor = asciitect_app::editor::Editor::blank(250, 10).unwrap();
    window
        .get_by_role_and_label(Role::Button, "Fit to window")
        .click();
    window.run();
    assert!(window.state().panels.surface.grid);
    assert_eq!(grid_lines(&window), 0);
}
