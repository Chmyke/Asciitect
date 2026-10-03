mod common;

use asciitect_app::colors::{
    BRUSH_PREVIEW, NO_BACKGROUND, WELL_BACKGROUND, WELL_GLYPH, swatch_name,
};
use asciitect_app::glyphs::NO_GLYPH;
use asciitect_app::shortcuts::Action;
use asciitect_core::{ColorId, Rgb, Tool, Well};
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn right_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Secondary, true),
            button(pos, PointerButton::Secondary, false),
        ],
    );
}

fn double_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

/// Types into the dialog's hex field and confirms.
fn choose_hex(window: &mut Window, hex: &str) {
    window.get_by_role(Role::TextInput).click();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(hex.into())]);
    press(window, "OK");
}

fn color(window: &Window, id: u32) -> Rgb {
    let doc = window.state().editor.session.doc();
    doc.palette.get(ColorId(id)).unwrap()
}

fn click_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

fn brush(window: &Window, well: Well) -> Option<ColorId> {
    window.state().editor.session.brush_entry(well)
}

#[test]
fn palette_clicks_color_the_active_well() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(
        brush(&window, Well::Glyph),
        Some(ColorId(4)),
        "the glyph well starts active"
    );
    click_label(&mut window, WELL_BACKGROUND);
    press(&mut window, &swatch_name(ColorId(12)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(12)));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
    click_label(&mut window, WELL_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(
        brush(&window, Well::Background),
        Some(ColorId(1)),
        "right-click is the background"
    );
    click_label(&mut window, NO_BACKGROUND);
    assert_eq!(brush(&window, Well::Background), None);
}

#[test]
fn x_and_the_button_swap_the_colors() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(
        brush(&window, Well::Glyph),
        Some(ColorId(4)),
        "no background: nothing to swap"
    );
    right_click(&mut window, &swatch_name(ColorId(1)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(1)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(4)));
    press(&mut window, Action::SwapColors.label());
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
}

#[test]
fn x_is_a_letter_while_the_text_tool_types() {
    let mut window = window();
    right_click(&mut window, &swatch_name(ColorId(1)));
    let before = brush(&window, Well::Glyph);
    press(&mut window, Action::Text.label());
    click(&mut window, 2, 2);
    window.key_press(Key::X);
    send(&mut window, [Event::Text("x".into())]);
    assert_eq!(char_at(&window, 2, 2), Some('x'));
    assert_eq!(brush(&window, Well::Glyph), before, "typing does not swap");
}

#[test]
fn the_palette_is_a_table_of_eight_columns() {
    let window = window();
    let at = |id: u32| window.get_by_label(&swatch_name(ColorId(id))).rect();
    assert!(
        (at(0).top() - at(7).top()).abs() < 0.5,
        "eight blocks share a row"
    );
    assert!(
        (at(0).left() - at(8).left()).abs() < 0.5,
        "the ninth starts the next row"
    );
    assert!(at(8).top() > at(0).top());
    assert!(
        (at(1).left() - at(0).right()).abs() < 0.5,
        "the blocks touch"
    );
}

#[test]
fn a_long_palette_scrolls_and_keeps_the_wells_in_view() {
    let mut window = window();
    for value in 0..300u32 {
        let rgb = Rgb::new(1, (value >> 8) as u8, value as u8);
        window.state_mut().editor.session.add_color(rgb);
    }
    window.run();
    let well = window.get_by_label(WELL_GLYPH).rect();
    assert!(
        well.bottom() <= 820.0,
        "the wells stay on screen: {}",
        well.bottom()
    );
    click_label(&mut window, WELL_BACKGROUND);
    assert_eq!(window.state().panels.colors.active, Well::Background);
}

#[test]
fn a_brush_without_a_glyph_still_shows_its_preview() {
    let mut window = window();
    press(&mut window, NO_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(2)));
    assert!(window.query_by_label(BRUSH_PREVIEW).is_some());
}

#[test]
fn editing_a_palette_color_recolors_the_drawing_in_one_undo_step() {
    let mut window = window();
    let ink = window.state().editor.session.brush.fg;
    click(&mut window, 2, 2);
    double_click(&mut window, &swatch_name(ink));
    assert!(window.state().dialog.is_some());
    choose_hex(&mut window, "ff0000");
    assert!(window.state().dialog.is_none());
    assert_eq!(color(&window, ink.0), Rgb::new(255, 0, 0));
    window.state_mut().editor.session.undo();
    assert_eq!(color(&window, ink.0), Rgb::new(255, 255, 255));
    assert_eq!(
        painted(&window),
        1,
        "the cell stays, only its color changed"
    );
}

#[test]
fn a_new_color_joins_the_palette_and_becomes_the_ink() {
    let mut window = window();
    press(&mut window, "+");
    choose_hex(&mut window, "#123456");
    let session = &window.state().editor.session;
    assert_eq!(session.doc().palette.len(), 65);
    assert_eq!(session.brush.fg, ColorId(64));
    assert_eq!(color(&window, 64), Rgb::new(0x12, 0x34, 0x56));
}

#[test]
fn cancel_leaves_the_palette_alone_and_keys_wait_for_the_dialog() {
    let mut window = window();
    press(&mut window, "+");
    window.key_press(Key::E);
    window.run();
    assert_eq!(
        window.state().editor.session.tool,
        Tool::Pencil,
        "shortcuts do not reach the window behind a dialog"
    );
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc().palette.len(), 64);
}

#[test]
fn the_glyph_sheet_puts_a_glyph_on_the_brush() {
    let mut window = window();
    press(&mut window, "Glyph A");
    click(&mut window, 3, 1);
    assert_eq!(char_at(&window, 3, 1), Some('A'));
    press(&mut window, NO_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(2)));
    click(&mut window, 4, 1);
    let cell = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(4, 1)
        .unwrap();
    assert_eq!(
        (cell.ink, cell.bg),
        (None, Some(ColorId(2))),
        "a background without a glyph"
    );
}
