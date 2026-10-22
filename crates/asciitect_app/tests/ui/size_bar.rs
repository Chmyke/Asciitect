//! The size bar of the top bar: a column or a row more or less at the touch of a button, the two
//! numbers typed, and the size in pixels read off the cells.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::size_bar::{Axis, Step, steps_after};
use asciitect_core::{CellShape, Document, MAX_CANVAS};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};

fn size(window: &Window) -> (u32, u32) {
    let doc = window.state().editor.session.doc();
    (doc.cols(), doc.rows())
}

fn press(window: &mut Window, name: ToolText) {
    live_button(window, &name.show()).click();
    window.run();
}

fn is_greyed(window: &Window, name: ToolText) -> bool {
    window
        .get_by_role_and_label(Role::Button, &name.show())
        .accesskit_node()
        .is_disabled()
}

fn undo(window: &mut Window) {
    window.state_mut().editor.session.undo();
}

/// Types `text` in the number called `name`, then presses `end`.
fn type_in(window: &mut Window, name: &str, text: &str, end: Key) {
    window.get_by_role_and_label(Role::SpinButton, name).focus();
    window.run();
    window.event(Event::Text(text.to_owned()));
    window.run();
    window.key_press(end);
    window.run();
}

fn field_value(window: &Window, name: &str) -> String {
    window
        .get_by_role_and_label(Role::SpinButton, name)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

#[test]
fn plus_adds_a_column_on_the_right_and_minus_takes_the_last_one() {
    let mut window = window();
    click(&mut window, 0, 0);
    click(&mut window, 15, 7);
    press(&mut window, ToolText::AddColumn);
    assert_eq!(size(&window), (17, 8));
    assert_eq!(char_at(&window, 0, 0), Some('#'), "nothing moved");
    assert_eq!(char_at(&window, 15, 7), Some('#'), "nothing moved");
    press(&mut window, ToolText::RemoveColumn);
    assert_eq!(size(&window), (16, 8));
    press(&mut window, ToolText::RemoveColumn);
    assert_eq!(size(&window), (15, 8));
    assert_eq!(char_at(&window, 0, 0), Some('#'));
    assert_eq!(painted(&window), 1, "the last column took its cell along");
}

#[test]
fn plus_adds_a_row_at_the_bottom_and_minus_takes_the_last_one() {
    let mut window = window();
    click(&mut window, 0, 0);
    click(&mut window, 15, 7);
    press(&mut window, ToolText::AddRow);
    assert_eq!(size(&window), (16, 9));
    assert_eq!(char_at(&window, 15, 7), Some('#'), "nothing moved");
    press(&mut window, ToolText::RemoveRow);
    press(&mut window, ToolText::RemoveRow);
    assert_eq!(size(&window), (16, 7));
    assert_eq!(char_at(&window, 0, 0), Some('#'));
}

#[test]
fn each_press_is_one_undo_step() {
    let mut window = window();
    press(&mut window, ToolText::AddColumn);
    press(&mut window, ToolText::AddRow);
    undo(&mut window);
    assert_eq!(size(&window), (17, 8));
    undo(&mut window);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn at_one_the_minus_is_greyed_and_at_the_largest_canvas_the_plus_is() {
    let mut app = App::new();
    app.editor = Editor::blank(1, 1).unwrap();
    let window = window_of(app);
    assert!(is_greyed(&window, ToolText::RemoveColumn));
    assert!(is_greyed(&window, ToolText::RemoveRow));
    assert!(!is_greyed(&window, ToolText::AddColumn));
    let mut app = App::new();
    app.editor = Editor::blank(MAX_CANVAS, 1).unwrap();
    let window = window_of(app);
    assert!(is_greyed(&window, ToolText::AddColumn));
    assert!(!is_greyed(&window, ToolText::AddRow));
    assert!(!is_greyed(&window, ToolText::RemoveColumn));
}

#[test]
fn a_full_budget_greys_the_plus_that_would_pass_it() {
    let mut window = window();
    // 16 x 8 = 128 cells: nothing more fits.
    window.state_mut().editor.session.set_cell_budget(128);
    window.run();
    assert!(is_greyed(&window, ToolText::AddColumn));
    assert!(is_greyed(&window, ToolText::AddRow));
    assert!(!is_greyed(&window, ToolText::RemoveColumn));
    // One more row of 16 fits, one more column of 8 too.
    window.state_mut().editor.session.set_cell_budget(8 * 17);
    window.run();
    assert!(!is_greyed(&window, ToolText::AddColumn));
    assert!(is_greyed(&window, ToolText::AddRow));
}

fn hold_on(window: &mut Window, name: ToolText) -> eframe::egui::Pos2 {
    let at = window
        .get_by_role_and_label(Role::Button, &name.show())
        .rect()
        .center();
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
        ],
    );
    at
}

#[test]
fn a_held_button_repeats_and_is_one_undo_step() {
    let mut window = window();
    let at = hold_on(&mut window, ToolText::AddColumn);
    assert_eq!(window.state().panels.resize.bar.held(), Some((17, 8)));
    assert_eq!(size(&window), (16, 8), "applied when let go");
    // The window's clock advances a sixtieth of a second a frame: a quarter of a second in.
    for _ in 0..15 {
        window.step();
    }
    assert_eq!(window.state().panels.resize.bar.held(), Some((17, 8)));
    // A second in.
    for _ in 0..45 {
        window.step();
    }
    let held = window.state().panels.resize.bar.held().unwrap();
    let since = window.state().panels.resize.bar.hold().unwrap().since;
    let now = window.ctx.input(|i| i.time);
    let times = steps_after(now - since);
    assert!(times > 4, "after a second the button repeated: {times}");
    assert_eq!(
        held,
        (16 + times, 8),
        "once at the press, then as the clock says"
    );
    let preview = window.state().editor.resize_preview.unwrap();
    assert_eq!((preview.cols, preview.rows), held);
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(size(&window), held);
    assert_eq!(window.state().panels.resize.bar.held(), None);
    assert_eq!(window.state().editor.resize_preview, None);
    undo(&mut window);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn a_held_button_stops_at_the_limit_in_one_step() {
    let mut app = App::new();
    app.editor = Editor::blank(4, 3).unwrap();
    let mut window = window_of(app);
    let at = hold_on(&mut window, ToolText::RemoveColumn);
    for _ in 0..40 {
        window.step();
    }
    assert!(is_greyed(&window, ToolText::RemoveColumn), "at one column");
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(size(&window), (1, 3));
    undo(&mut window);
    assert_eq!(size(&window), (4, 3));
}

#[test]
fn a_typed_number_resizes_and_a_button_press_after_it_is_another_step() {
    let mut window = window();
    click(&mut window, 0, 0);
    type_in(&mut window, "Canvas columns", "20", Key::Enter);
    assert_eq!(size(&window), (20, 8));
    assert_eq!(char_at(&window, 0, 0), Some('#'));
    assert_eq!(field_value(&window, "Canvas columns"), "20");
    press(&mut window, ToolText::AddColumn);
    assert_eq!(size(&window), (21, 8));
    undo(&mut window);
    assert_eq!(size(&window), (20, 8), "the press was a step of its own");
    undo(&mut window);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(painted(&window), 1);
}

#[test]
fn a_typed_row_count_resizes_at_the_bottom() {
    let mut window = window();
    type_in(&mut window, "Canvas rows", "3", Key::Enter);
    assert_eq!(size(&window), (16, 3));
    assert!(!window.state().panels.resize.bar.is_typing());
}

#[test]
fn escape_gives_the_old_number_back() {
    let mut window = window();
    type_in(&mut window, "Canvas columns", "30", Key::Escape);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(field_value(&window, "Canvas columns"), "16");
    assert!(!window.state().editor.session.can_undo());
    assert!(!window.state().panels.resize.bar.is_typing());
}

#[test]
fn leaving_the_field_applies_the_number() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::SpinButton, "Canvas rows")
        .focus();
    window.run();
    window.event(Event::Text("5".to_owned()));
    window.run();
    assert_eq!(size(&window), (16, 8), "still being typed");
    assert!(window.state().panels.resize.bar.is_typing());
    window
        .get_by_role_and_label(Role::SpinButton, "Canvas columns")
        .focus();
    window.run();
    assert_eq!(size(&window), (16, 5));
}

#[test]
fn a_number_that_is_not_one_changes_nothing() {
    let mut window = window();
    type_in(&mut window, "Canvas columns", "abc", Key::Enter);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(field_value(&window, "Canvas columns"), "16");
    type_in(&mut window, "Canvas rows", "0", Key::Enter);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn a_number_over_the_largest_canvas_is_the_largest_canvas() {
    let mut window = window();
    type_in(&mut window, "Canvas columns", "2000", Key::Enter);
    assert_eq!(size(&window), (MAX_CANVAS, 8));
}

/// The width and the height of a PNG, read off its header.
fn png_size(png: &[u8]) -> (u64, u64) {
    let be = |at: usize| u64::from(u32::from_be_bytes(png[at..at + 4].try_into().unwrap()));
    (be(16), be(20))
}

fn pixels_read(window: &Window) -> (u64, u64) {
    let label = window
        .query_all(egui_kittest::kittest::By::new())
        .filter_map(|node| node.accesskit_node().value())
        .find(|value| value.starts_with('·') && value.ends_with(" px"))
        .expect("the bar reads the size in pixels");
    let numbers: Vec<u64> = label
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|part| part.parse().ok())
        .collect();
    (numbers[0], numbers[1])
}

fn exported(window: &Window) -> (u64, u64) {
    let doc = window.state().editor.session.doc();
    png_size(&asciitect_io::export_png(doc, 0, 1).unwrap())
}

#[test]
fn the_pixels_are_the_size_of_the_png_at_scale_one_native_or_square() {
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, tall_font()).unwrap());
    let mut window = window_of(app);
    assert_eq!(pixels_read(&window), (128, 128));
    assert_eq!(exported(&window), (128, 128));
    window
        .state_mut()
        .editor
        .session
        .set_cell_shape(CellShape::Square);
    window.run();
    assert_eq!(pixels_read(&window), (256, 128));
    assert_eq!(exported(&window), (256, 128));
    press(&mut window, ToolText::AddColumn);
    press(&mut window, ToolText::AddRow);
    assert_eq!(pixels_read(&window), (272, 144));
    assert_eq!(exported(&window), (272, 144));
    // The usual font: 8 x 8 cells, native.
    let window = crate::common::window();
    assert_eq!(pixels_read(&window), (128, 64));
    assert_eq!(exported(&window), (128, 64));
}

#[test]
fn the_pixels_follow_the_size_asked_for_while_a_button_is_held() {
    let mut window = window();
    let at = hold_on(&mut window, ToolText::AddRow);
    assert_eq!(pixels_read(&window), (128, 72));
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(pixels_read(&window), (128, 72));
}

#[test]
fn the_cell_shape_stays_reachable_from_the_bar() {
    let mut window = window();
    press_label(&mut window, &ToolText::CellShape.show());
    assert!(window.state().panels.resize.open);
    window.get_by_label(&ToolText::SquareCells.show());
}

fn press_label(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

#[test]
fn the_steps_name_what_they_do() {
    let names: Vec<String> = [
        Step {
            axis: Axis::Columns,
            grow: true,
        },
        Step {
            axis: Axis::Columns,
            grow: false,
        },
        Step {
            axis: Axis::Rows,
            grow: true,
        },
        Step {
            axis: Axis::Rows,
            grow: false,
        },
    ]
    .map(|step| step.name().to_string())
    .to_vec();
    assert_eq!(
        names,
        [
            "Add a column",
            "Remove a column",
            "Add a row",
            "Remove a row"
        ]
    );
}

/// A drawing of `cols` by `rows` cells of a font whose glyphs are `side` pixels square.
fn drawing(cols: u32, rows: u32, side: u32) -> App {
    let font = asciitect_core::Font::new(side, side).unwrap();
    let mut app = App::new();
    app.editor = Editor::new(Document::new(cols, rows, font).unwrap());
    app
}

#[test]
fn the_bar_and_the_name_fit_beside_the_zoom_at_both_window_sizes() {
    use asciitect_app::layout::MIN_WINDOW;
    for size in [USUAL_SIZE, eframe::egui::vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        // The usual drawing, and the widest readout there is: 1024 cells of 64 pixels.
        let drawings = [
            window_sized(App::new(), size),
            window_sized(drawing(MAX_CANVAS, 1, 64), size),
            window_sized(drawing(MAX_CANVAS, MAX_CANVAS, 64), size),
        ];
        for mut window in drawings {
            // A change shows the unsaved mark after the name.
            window
                .state_mut()
                .editor
                .mark_saved("castle_of_the_kings.asciitect".into());
            click(&mut window, 1, 1);
            let zoom_out = window
                .get_by_role_and_label(Role::Button, "Zoom out")
                .rect();
            let shape = window
                .get_by_role_and_label(Role::Button, &ToolText::CellShape.show())
                .rect();
            let name = window.get_by_label("castle_of_the_kings").rect();
            let mark = window.get_by_label("*").rect();
            assert!(
                shape.right() <= name.left(),
                "{size:?}: the shape button ends at {}, the name starts at {}",
                shape.right(),
                name.left()
            );
            assert!(
                name.width() >= 50.0,
                "{size:?}: the name shows only {} points",
                name.width()
            );
            assert!(
                mark.right() <= zoom_out.left() + 0.5,
                "{size:?}: the mark ends at {}, the zoom starts at {}",
                mark.right(),
                zoom_out.left()
            );
            let screen = eframe::egui::Rect::from_min_size(Default::default(), size);
            assert!(screen.contains_rect(zoom_out), "{size:?}: {zoom_out:?}");
        }
    }
}

#[test]
fn the_readout_comes_before_the_shape_button() {
    let window = window();
    let readout = pixels_node_rect(&window);
    let shape = window
        .get_by_role_and_label(Role::Button, &ToolText::CellShape.show())
        .rect();
    assert!(readout.right() <= shape.left());
}

fn pixels_node_rect(window: &Window) -> eframe::egui::Rect {
    window
        .query_all(egui_kittest::kittest::By::new())
        .find(|node| {
            node.accesskit_node()
                .value()
                .is_some_and(|value| value.starts_with('·') && value.ends_with(" px"))
        })
        .expect("the size in pixels")
        .rect()
}

#[test]
fn a_step_button_reached_by_the_keyboard_acts_once_per_press() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::Button, &ToolText::AddRow.show())
        .focus();
    window.run();
    window.key_press(Key::Enter);
    window.run();
    assert_eq!(size(&window), (16, 9));
    window.key_press(Key::Space);
    window.run();
    assert_eq!(size(&window), (16, 10));
    undo(&mut window);
    assert_eq!(size(&window), (16, 9));
}

#[test]
fn a_hold_ends_as_soon_as_the_pointer_leaves_the_button() {
    let mut window = window();
    let at = hold_on(&mut window, ToolText::AddColumn);
    assert!(window.state().panels.resize.bar.held().is_some());
    // Far from the button: at once, not after a delay.
    let away = at + eframe::egui::vec2(300.0, 200.0);
    send(&mut window, [Event::PointerMoved(away)]);
    assert_eq!(window.state().panels.resize.bar.held(), None);
    assert_eq!(size(&window), (17, 8), "what was asked for is done");
    send(&mut window, [button(away, PointerButton::Primary, false)]);
    undo(&mut window);
    assert_eq!(size(&window), (16, 8), "in one step");
}

#[test]
fn an_undo_during_a_hold_ends_it_and_it_does_not_start_again() {
    let mut window = window();
    type_in(&mut window, "Canvas columns", "20", Key::Enter);
    let at = hold_on(&mut window, ToolText::AddColumn);
    for _ in 0..30 {
        window.step();
    }
    assert!(window.state().panels.resize.bar.held().is_some());
    undo(&mut window);
    for _ in 0..30 {
        window.step();
    }
    assert_eq!(window.state().panels.resize.bar.held(), None);
    assert_eq!(size(&window), (16, 8), "nothing more was applied");
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(size(&window), (16, 8));
}

#[test]
fn a_key_that_repeats_on_a_step_button_is_one_press() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::Button, &ToolText::AddRow.show())
        .focus();
    window.run();
    let key = |pressed, repeat| Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed,
        repeat,
        modifiers: eframe::egui::Modifiers::NONE,
    };
    send(&mut window, [key(true, false)]);
    for _ in 0..5 {
        send(&mut window, [key(true, true)]);
    }
    send(&mut window, [key(false, false)]);
    assert_eq!(size(&window), (16, 9), "a quick hold is one row");
    undo(&mut window);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn an_undo_of_another_edit_during_a_hold_ends_it_too() {
    let mut window = window();
    click(&mut window, 3, 3);
    let at = hold_on(&mut window, ToolText::AddRow);
    assert!(window.state().panels.resize.bar.held().is_some());
    undo(&mut window);
    for _ in 0..30 {
        window.step();
    }
    assert_eq!(window.state().panels.resize.bar.held(), None);
    send(&mut window, [button(at, PointerButton::Primary, false)]);
    assert_eq!(size(&window), (16, 8), "nothing was applied");
}
