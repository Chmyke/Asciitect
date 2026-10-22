use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::resize::{HANDLE_GUTTER, Handle, size_label};
use asciitect_app::shortcuts::Action;
use asciitect_app::view::MIN_ZOOM;
use asciitect_core::Anchor;
use asciitect_text::{CommonText, Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton, Pos2, Rect, Vec2, vec2};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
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
    press(&mut window, &CommonText::Apply.show());
    assert_eq!(size(&window), (20, 10));
    assert!(!window.state().panels.resize.open);
    assert_eq!(window.state().editor.resize_preview, None);
    assert_eq!(painted(&window), 1);
    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (16, 8));
}

#[test]
fn the_size_panel_has_no_anchor_picker() {
    let mut window = window();
    ask(&mut window, 4, 4);
    assert!(window.query_by_label("Anchor top left").is_none());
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
    press(&mut window, &CommonText::Apply.show());
    assert!(window.query_by_label_contains("Cropped").is_some());
    click(&mut window, 1, 1);
    assert!(window.query_by_label_contains("Cropped").is_none());
    let mut window = crate::common::window();
    ask(&mut window, 20, 10);
    press(&mut window, &CommonText::Apply.show());
    assert!(
        window.query_by_label_contains("Cropped").is_none(),
        "growing cuts nothing"
    );
}

#[test]
fn a_canvas_wider_than_one_texture_is_shown_reduced_and_can_be_shrunk() {
    let mut app = App::new();
    app.editor = Editor::blank(257, 1).unwrap();
    let mut window = window_of(app);
    assert!(
        window
            .query_by_label(&ToolText::CannotDisplay.show())
            .is_none()
    );
    assert!(window.query_by_label("Canvas").is_some());
    ask(&mut window, 100, 1);
    press(&mut window, &CommonText::Apply.show());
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
fn dragging_a_border_away_from_its_handle_changes_only_that_edge() {
    let mut window = roomy();
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Right) - vec2(0.0, cell.y * 2.0);
    drag_points(&mut window, &[from, from + vec2(cell.x * 3.0, 0.0)]);
    assert_eq!(size(&window), (19, 8));
    assert_eq!(painted(&window), 0, "grabbing the border never paints");
    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (16, 8));
}

/// Width and height of one cell on screen, in points.
fn cell_size(window: &Window) -> Vec2 {
    cell_center(window, 1, 1) - cell_center(window, 0, 0)
}

fn handle_center(window: &Window, handle: Handle) -> Pos2 {
    window.get_by_label(&handle.name().show()).rect().center()
}

/// The usual window at a small zoom, so the handles stay in view while the canvas grows.
fn roomy() -> Window {
    let mut window = window();
    window.state_mut().editor.view.zoom = 2.0;
    window.run();
    window
}

#[test]
fn dragging_a_handle_resizes_from_that_side() {
    let mut window = roomy();
    click(&mut window, 0, 0);
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Right);
    drag_points(&mut window, &[from, from + vec2(cell.x * 3.0, 0.0)]);
    assert_eq!(size(&window), (19, 8));
    assert_eq!(
        char_at(&window, 0, 0),
        Some('#'),
        "growing on the right moves nothing"
    );

    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Left);
    drag_points(&mut window, &[from, from - vec2(cell.x * 2.0, 0.0)]);
    assert_eq!(size(&window), (21, 8));
    assert_eq!(
        char_at(&window, 2, 0),
        Some('#'),
        "growing on the left pushes the drawing right"
    );

    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (19, 8), "one undo step per gesture");
    assert_eq!(window.state().editor.resize_preview, None);
}

#[test]
fn the_handles_sit_outside_the_drawing() {
    let window = roomy();
    let first = cell_center(&window, 0, 0);
    let last = cell_center(&window, 15, 7);
    let cell = cell_size(&window);
    let image = Rect::from_min_max(first - cell / 2.0, last + cell / 2.0);
    for handle in Handle::ALL {
        let rect = window.get_by_label(&handle.name().show()).rect();
        assert!(!image.intersects(rect), "{handle:?} covers a cell");
    }
}

#[test]
fn escape_closing_the_panel_keeps_the_selection() {
    let mut window = window();
    window.state_mut().editor.session.select_all();
    ask(&mut window, 20, 10);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().panels.resize.open);
    assert!(
        window.state().editor.session.selection().is_some(),
        "the Escape was the panel's"
    );
}

#[test]
fn escape_cancelling_a_handle_drag_keeps_the_selection() {
    let mut window = roomy();
    window.state_mut().editor.session.select_all();
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Bottom);
    let to = from + vec2(0.0, cell.y * 4.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert!(window.state().editor.handle_drag.is_some());
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.resize_preview, None);
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(window.state().editor.handle_drag, None);
    assert!(
        window.state().editor.session.selection().is_some(),
        "the Escape was the drag's"
    );
    assert_eq!(size(&window), (16, 8));
}

#[test]
fn escape_during_a_handle_drag_cancels_it() {
    let mut window = roomy();
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Bottom);
    let to = from + vec2(0.0, cell.y * 4.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    let preview = window.state().editor.resize_preview.unwrap();
    assert_eq!((preview.cols, preview.rows), (16, 12));
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.resize_preview, None);
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

/// How many of the eight handles the window shows.
fn handles_shown(window: &Window) -> usize {
    Handle::ALL
        .iter()
        .filter(|handle| window.query_by_label(&handle.name().show()).is_some())
        .count()
}

#[test]
fn every_handle_exists_at_the_fit_zoom() {
    let mut fitting = 0;
    let windows = [vec2(1240.0, 820.0), vec2(MIN_WINDOW[0], MIN_WINDOW[1])];
    let mut documents = vec![(80, 25), (16, 8), (10, 40), (150, 20), (150, 10), (250, 10)];
    // Widths for which the image comes within a handle of the edge of the canvas area.
    documents.extend((20..=100).step_by(2).map(|cols| (cols, 10)));
    for size in windows {
        for &(cols, rows) in &documents {
            let mut app = App::new();
            app.editor = Editor::blank(cols, rows).unwrap();
            let mut window = window_sized(app, size);
            press(&mut window, &Action::ZoomFit.label());
            let area = window.get_by_label("Canvas").rect();
            // The zoom stops at a quarter: an image wider than the area even then has no
            // room for the handles on that axis, and panning brings them back.
            let cell = Vec2::splat(8.0);
            let at_min =
                vec2(cols as f32, rows as f32) * cell * MIN_ZOOM + Vec2::splat(2.0 * HANDLE_GUTTER);
            if at_min.x <= area.width() && at_min.y <= area.height() {
                fitting += 1;
                assert_eq!(
                    handles_shown(&window),
                    8,
                    "{cols} x {rows} in {size:?}: zoom {}",
                    window.state().editor.view.zoom
                );
            }
        }
    }
    assert!(fitting >= 40, "the check covers many documents: {fitting}");
}

#[test]
fn a_drawing_that_overflows_even_at_a_quarter_still_shows_and_zooms() {
    let mut app = App::new();
    // 1600 pixels wide: more than four times the smallest canvas area.
    app.editor = Editor::blank(200, 10).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    press(&mut window, &Action::ZoomFit.label());
    assert_eq!(window.state().editor.view.zoom, MIN_ZOOM);
    assert!(
        window
            .query_by_label(&ToolText::CannotDisplay.show())
            .is_none()
    );
    press(&mut window, &Action::ZoomIn.label());
    assert_eq!(window.state().editor.view.zoom, 0.5);
}

#[test]
fn the_handles_are_inert_while_the_size_panel_is_open() {
    let mut window = roomy();
    assert_eq!(handles_shown(&window), 8);
    ask(&mut window, 20, 10);
    assert_eq!(
        handles_shown(&window),
        0,
        "no handle to grab behind the panel"
    );
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(handles_shown(&window), 8, "they are back once it closes");
}

#[test]
fn each_handle_shows_the_resize_cursor_of_its_direction() {
    use eframe::egui::CursorIcon;
    let mut window = roomy();
    for (handle, cursor) in [
        (Handle::Left, CursorIcon::ResizeHorizontal),
        (Handle::Bottom, CursorIcon::ResizeVertical),
        (Handle::TopLeft, CursorIcon::ResizeNwSe),
        (Handle::BottomRight, CursorIcon::ResizeNwSe),
        (Handle::TopRight, CursorIcon::ResizeNeSw),
        (Handle::BottomLeft, CursorIcon::ResizeNeSw),
    ] {
        let at = handle_center(&window, handle);
        send(&mut window, [Event::PointerMoved(at)]);
        assert_eq!(
            window.output().platform_output.cursor_icon,
            cursor,
            "{handle:?}"
        );
    }
}
