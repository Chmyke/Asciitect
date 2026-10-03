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
