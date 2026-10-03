mod common;

use asciitect_app::App;
use asciitect_app::canvas::TOO_LARGE;
use asciitect_app::editor::Editor;
use asciitect_app::resize::{APPLY, anchor_name, size_label};
use asciitect_core::Anchor;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn size(window: &Window) -> (u32, u32) {
    let doc = window.state().editor.session.doc();
    (doc.cols(), doc.rows())
}

/// Opens the size panel and asks for `cols` by `rows`.
fn ask(window: &mut Window, cols: u32, rows: u32) {
    let (now_cols, now_rows) = size(window);
    press(window, &size_label(now_cols, now_rows));
    let panel = &mut window.state_mut().panels.resize;
    assert!(panel.open);
    panel.cols = cols;
    panel.rows = rows;
    window.run();
}

/// Opens the size panel with the keyboard: focus the button, press Enter.
fn ask_keyboard(window: &mut Window) {
    let (cols, rows) = size(window);
    window
        .get_by_role_and_label(Role::Button, &size_label(cols, rows))
        .focus();
    window.run();
    window.key_press(Key::Enter);
    window.run();
}

#[test]
fn the_size_button_opens_a_panel_that_resizes_in_one_undo_step() {
    let mut window = window();
    click(&mut window, 15, 7);
    ask(&mut window, 20, 10);
    let preview = window.state().editor.resize_preview.unwrap();
    assert_eq!(
        (preview.cols, preview.rows, preview.anchor),
        (20, 10, Anchor::CENTER)
    );
    press(&mut window, APPLY);
    assert_eq!(size(&window), (20, 10));
    assert!(!window.state().panels.resize.open);
    assert_eq!(window.state().editor.resize_preview, None);
    assert_eq!(painted(&window), 1);
    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (16, 8));
}

#[test]
fn the_anchor_buttons_choose_what_stays() {
    let mut window = window();
    click(&mut window, 0, 0);
    ask(&mut window, 4, 4);
    press(&mut window, anchor_name(Anchor::TOP_LEFT));
    press(&mut window, APPLY);
    assert_eq!(size(&window), (4, 4));
    assert_eq!(painted(&window), 1, "the top-left cell was kept");
}

#[test]
fn escape_closes_the_panel_without_resizing() {
    let mut window = window();
    ask(&mut window, 20, 10);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().panels.resize.open);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(window.state().editor.resize_preview, None);
}

#[test]
fn cutting_content_says_so_until_the_next_edit() {
    let mut window = window();
    click(&mut window, 15, 7);
    ask(&mut window, 4, 4);
    press(&mut window, anchor_name(Anchor::TOP_LEFT));
    press(&mut window, APPLY);
    assert!(window.query_by_label_contains("Cropped").is_some());
    click(&mut window, 1, 1);
    assert!(window.query_by_label_contains("Cropped").is_none());
    let mut window = common::window();
    ask(&mut window, 20, 10);
    press(&mut window, APPLY);
    assert!(
        window.query_by_label_contains("Cropped").is_none(),
        "growing cuts nothing"
    );
}

#[test]
fn a_canvas_too_large_to_display_can_still_be_shrunk() {
    let mut app = App::new();
    app.editor = Editor::blank(257, 1).unwrap();
    let mut window = window_of(app);
    assert!(window.query_by_label(TOO_LARGE).is_some());
    ask(&mut window, 100, 1);
    press(&mut window, APPLY);
    assert_eq!(size(&window), (100, 1));
    assert!(window.query_by_label("Canvas").is_some());
}

#[test]
fn enter_applies_the_size() {
    let mut window = window();
    ask(&mut window, 20, 10);
    window.key_press(Key::Enter);
    window.run();
    assert_eq!(size(&window), (20, 10));
    assert!(!window.state().panels.resize.open);
}

#[test]
fn a_click_outside_closes_the_panel_without_resizing() {
    let mut window = window();
    ask(&mut window, 20, 10);
    let outside = cell_center(&window, 0, 0);
    send(
        &mut window,
        [
            Event::PointerMoved(outside),
            button(outside, PointerButton::Primary, true),
            button(outside, PointerButton::Primary, false),
        ],
    );
    assert!(!window.state().panels.resize.open);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(window.state().editor.resize_preview, None);
    assert_eq!(painted(&window), 0, "the click only closed the panel");
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn enter_on_the_focused_size_button_opens_the_panel_without_applying() {
    let mut window = window();
    ask_keyboard(&mut window);
    assert!(window.state().panels.resize.open);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn enter_on_a_focused_anchor_picks_it_without_applying() {
    let mut window = window();
    ask_keyboard(&mut window);
    window.state_mut().panels.resize.cols = 4;
    window.state_mut().panels.resize.rows = 4;
    window.run();
    window
        .get_by_role_and_label(Role::Button, anchor_name(Anchor::TOP_LEFT))
        .focus();
    window.run();
    window.key_press(Key::Enter);
    window.run();
    assert!(window.state().panels.resize.open);
    assert_eq!(window.state().panels.resize.anchor, Anchor::TOP_LEFT);
    assert_eq!(size(&window), (16, 8));
}
