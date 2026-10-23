//! A drawing with square cells: the canvas, the clicks and the export window follow the shape,
//! and the size panel asks for it.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_core::{CellShape, Document, Tool};
use asciitect_text::{CommonText, Phrase, ToolText};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, Key, Modifiers, PointerButton, Rect, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// The usual window, a new 16 x 8 drawing in the 8 x 16 font with its cells native: taller than
/// wide. Nothing was done to it yet, so there is nothing to undo.
fn tall() -> Window {
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, tall_font()).unwrap());
    window_of(app)
}

/// The usual window, 16 x 8 cells, in the 8 x 16 font with its cells square.
fn tall_square() -> Window {
    let mut window = tall();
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

fn shape(window: &Window) -> CellShape {
    window.state().editor.session.doc().cell_shape()
}

fn zoom(window: &Window) -> f32 {
    window.state().editor.view.zoom
}

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

/// Opens the cell shape panel from the size bar.
fn open_panel(window: &mut Window) {
    press(window, &ToolText::CellShape.show());
    assert!(window.state().panels.resize.open);
}

fn click_square_cells(window: &mut Window) {
    window.get_by_label(&ToolText::SquareCells.show()).click();
    window.run();
}

/// Whether the Square cells box is checked.
fn square_cells_checked(window: &Window) -> bool {
    window
        .get_by_label(&ToolText::SquareCells.show())
        .accesskit_node()
        .toggled()
        == Some(Toggled::True)
}

fn square_cells_disabled(window: &Window) -> bool {
    window
        .get_by_label(&ToolText::SquareCells.show())
        .accesskit_node()
        .is_disabled()
}

/// Opens the panel, checks Square cells and applies, in the usual window.
fn make_square(window: &mut Window) {
    open_panel(window);
    click_square_cells(window);
    press(window, &CommonText::Apply.show());
}

/// Gives the drawing the built-in font whose glyphs are 8 pixels wide and 16 high.
fn use_tall_font(window: &mut Window) {
    let tall = tall_font();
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

#[test]
fn the_panel_offers_square_cells_with_the_cell_size() {
    let mut window = tall();
    open_panel(&mut window);
    window.get_by_label(&ToolText::SquareCells.show());
    window.get_by_label("Each cell: 8 × 16 pixels");
    assert!(!square_cells_checked(&window));
    assert!(!square_cells_disabled(&window));
}

#[test]
fn checking_previews_without_changing_the_drawing() {
    let mut window = tall();
    open_panel(&mut window);
    click_square_cells(&mut window);
    assert!(square_cells_checked(&window));
    assert_eq!(window.state().editor.shown_shape(), CellShape::Square);
    assert_eq!(shape(&window), CellShape::Native);
    window.get_by_label("Each cell: 16 × 16 pixels (glyphs stay 8 × 16, centered)");
    assert_cell_spans(&window, cell_rect(&window, 3, 2), 16.0);
    assert!(!window.state().editor.session.can_undo());
    // Unchecking shows the native cells again.
    click_square_cells(&mut window);
    assert_eq!(window.state().editor.shown_shape(), CellShape::Native);
    let cell = cell_rect(&window, 3, 2);
    assert!(
        (cell.height() - 2.0 * cell.width()).abs() < 0.01,
        "a native cell is {} by {}, twice as tall as wide",
        cell.width(),
        cell.height()
    );
}

#[test]
fn apply_makes_square_cells_in_one_undo_step() {
    let mut window = tall();
    make_square(&mut window);
    assert_eq!(shape(&window), CellShape::Square);
    assert!(window.state().editor.title().ends_with(" *"));
    assert!(!window.state().panels.resize.open);
    assert_eq!(window.state().editor.resize_preview, None);
    window.state_mut().editor.session.undo();
    assert_eq!(shape(&window), CellShape::Native);
    assert!(
        !window.state().editor.session.can_undo(),
        "the shape was one step"
    );
}

#[test]
fn size_and_square_cells_are_two_undo_steps() {
    let mut window = tall();
    window
        .get_by_role_and_label(Role::SpinButton, "Canvas columns")
        .focus();
    window.run();
    window.event(Event::Text("20".to_owned()));
    window.run();
    window.key_press(Key::Enter);
    window.run();
    make_square(&mut window);
    let doc = window.state().editor.session.doc();
    assert_eq!(
        (doc.cols(), doc.rows(), doc.cell_shape()),
        (20, 8, CellShape::Square)
    );
    window.state_mut().editor.session.undo();
    let doc = window.state().editor.session.doc();
    assert_eq!(
        (doc.cols(), doc.rows(), doc.cell_shape()),
        (20, 8, CellShape::Native),
        "the shape was a step of its own"
    );
    window.state_mut().editor.session.undo();
    assert_eq!(window.state().editor.session.doc().cols(), 16);
}

#[test]
fn escape_keeps_native_cells() {
    let mut window = tall();
    open_panel(&mut window);
    click_square_cells(&mut window);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().panels.resize.open);
    assert_eq!(shape(&window), CellShape::Native);
    assert_eq!(window.state().editor.shown_shape(), CellShape::Native);
    assert!(!window.state().editor.session.can_undo());
    // The next time the panel opens, the box shows the drawing's shape again.
    open_panel(&mut window);
    assert!(!square_cells_checked(&window));
}

#[test]
fn a_click_outside_keeps_native_cells() {
    let mut window = tall();
    open_panel(&mut window);
    click_square_cells(&mut window);
    // The last cell lies far from the panel, in the shape the canvas shows.
    let outside = cell_center(&window, 15, 7);
    send(
        &mut window,
        [
            Event::PointerMoved(outside),
            button(outside, PointerButton::Primary, true),
            button(outside, PointerButton::Primary, false),
        ],
    );
    assert!(!window.state().panels.resize.open);
    assert_eq!(shape(&window), CellShape::Native);
    assert_eq!(window.state().editor.shown_shape(), CellShape::Native);
    assert_eq!(painted(&window), 0, "the click only closed the panel");
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn with_a_square_font_the_box_is_greyed_and_says_why() {
    let mut window = window();
    open_panel(&mut window);
    window.get_by_label(&ToolText::AlreadySquare.show());
    assert!(square_cells_disabled(&window));
    click_square_cells(&mut window);
    assert!(!window.state().panels.resize.square);
    assert_eq!(window.state().editor.shown_shape(), CellShape::Native);
    assert_eq!(shape(&window), CellShape::Native);
}

#[test]
fn a_square_drawing_with_a_square_font_can_be_unchecked() {
    let mut window = tall_square();
    window
        .state_mut()
        .editor
        .session
        .use_font(asciitect_io::default_font())
        .unwrap();
    window.run();
    open_panel(&mut window);
    assert!(square_cells_checked(&window));
    assert!(!square_cells_disabled(&window));
    window.get_by_label(&ToolText::AlreadySquare.show());
    click_square_cells(&mut window);
    assert!(!square_cells_checked(&window));
    assert!(
        !square_cells_disabled(&window),
        "the drawing is still square: the box can be checked again"
    );
    click_square_cells(&mut window);
    assert!(square_cells_checked(&window));
    let before = window.state().editor.session.state_id();
    press(&mut window, &CommonText::Apply.show());
    assert_eq!(shape(&window), CellShape::Square);
    assert_eq!(
        window.state().editor.session.state_id(),
        before,
        "nothing changed, so nothing was recorded"
    );

    open_panel(&mut window);
    click_square_cells(&mut window);
    press(&mut window, &CommonText::Apply.show());
    assert_eq!(shape(&window), CellShape::Native);
}

/// The width of the sentence under the fields, once the grey line `line` is seen to stay inside
/// it. The panel is as wide as that sentence rounded up to a whole point, hence the point of
/// leeway.
fn hint_width_with_line_inside(window: &Window, line: &str) -> f32 {
    let hint = window.get_by_label(&ToolText::BorderHint.show()).rect();
    let line = window.get_by_label(line).rect();
    assert!(
        line.right() <= hint.right() + 1.0,
        "the grey line ends at {}, past the hint at {}",
        line.right(),
        hint.right()
    );
    hint.width()
}

#[test]
fn the_panel_keeps_one_width_whatever_the_box_and_the_drawing() {
    let native_line = "Each cell: 8 × 16 pixels";
    let square_line = "Each cell: 16 × 16 pixels (glyphs stay 8 × 16, centered)";
    let mut window = tall();
    open_panel(&mut window);
    let native = hint_width_with_line_inside(&window, native_line);
    click_square_cells(&mut window);
    let checked = hint_width_with_line_inside(&window, square_line);
    assert!(
        (native - checked).abs() < 0.01,
        "checking moved the width from {native} to {checked}"
    );
    // A drawing that is square when the panel opens gets the same width.
    let mut window = tall_square();
    open_panel(&mut window);
    let at_open = hint_width_with_line_inside(&window, square_line);
    assert!(
        (native - at_open).abs() < 0.01,
        "a square drawing opens the panel at {at_open}, not {native}"
    );
}

#[test]
fn enter_on_the_focused_box_toggles_it_and_applies_nothing() {
    let mut window = tall();
    open_panel(&mut window);
    window.get_by_label(&ToolText::SquareCells.show()).focus();
    window.run();
    window.key_press(Key::Space);
    window.run();
    assert!(square_cells_checked(&window), "Space checked the box");
    window.key_press(Key::Enter);
    window.run();
    assert!(window.state().panels.resize.open, "Enter did not apply");
    assert!(!square_cells_checked(&window), "Enter toggled the box");
    assert_eq!(shape(&window), CellShape::Native);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn applying_a_new_shape_fits_the_view_but_undo_does_not() {
    let mut window = tall();
    window.state_mut().editor.view.zoom = 8.0;
    window.run();
    make_square(&mut window);
    let fitted = zoom(&window);
    assert_ne!(fitted, 8.0, "the view was fitted again");
    assert!(fitted < 5.0, "the zoom that fits is small: {fitted}");
    press(&mut window, &Action::ZoomFit.label());
    assert_eq!(zoom(&window), fitted, "the fit of Fit to window");

    // Larger than the zoom that fits either shape, so that a fit would show.
    window.state_mut().editor.view.zoom = 5.0;
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert_eq!(shape(&window), CellShape::Native, "the shortcut undid it");
    assert_eq!(zoom(&window), 5.0, "undo leaves the view alone");
    window.key_press_modifiers(Modifiers::COMMAND, Key::Y);
    window.run();
    assert_eq!(shape(&window), CellShape::Square, "the shortcut redid it");
    assert_eq!(zoom(&window), 5.0, "redo leaves the view alone");
}

#[test]
fn applying_the_same_shape_keeps_the_zoom() {
    let mut window = tall();
    // Larger than the zoom that fits, so that a fit would show.
    window.state_mut().editor.view.zoom = 6.0;
    window.run();
    open_panel(&mut window);
    press(&mut window, &CommonText::Apply.show());
    assert_eq!(zoom(&window), 6.0);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn the_selection_survives_square_cells() {
    let mut window = tall();
    let session = &mut window.state_mut().editor.session;
    session.tool = Tool::Select;
    session.pointer_down(2, 1);
    session.pointer_drag(5, 3);
    session.pointer_up(5, 3);
    let selection = session.selection().cloned();
    assert!(selection.is_some());
    window.run();
    make_square(&mut window);
    assert_eq!(shape(&window), CellShape::Square);
    assert_eq!(
        window.state().editor.session.selection().cloned(),
        selection
    );
}
