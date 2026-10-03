mod common;

use asciitect_app::colors::swatch_name;
use asciitect_app::glyphs::NO_GLYPH;
use asciitect_core::{ColorId, Rgb, Tool};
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

#[test]
fn palette_clicks_choose_the_ink_and_the_background() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(window.state().editor.session.brush.fg, ColorId(4));
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(window.state().editor.session.brush.bg, Some(ColorId(1)));
    press(&mut window, "None");
    assert_eq!(window.state().editor.session.brush.bg, None);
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
    assert_eq!(session.doc().palette.len(), 17);
    assert_eq!(session.brush.fg, ColorId(16));
    assert_eq!(color(&window, 16), Rgb::new(0x12, 0x34, 0x56));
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
    assert_eq!(window.state().editor.session.doc().palette.len(), 16);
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
