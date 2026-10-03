//! Lot 1 is done when a person draws a still image in color with a built-in font,
//! saves it, opens it again and exports it as PNG. This test does exactly that,
//! through the window only.

mod common;

use std::path::PathBuf;

use asciitect_app::colors::swatch_name;
use asciitect_app::files::Picker;
use asciitect_core::ColorId;
use asciitect_io::DEFAULT_FONT_CREDIT;
use asciitect_render::render_frame;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::Queryable;

struct Files {
    project: PathBuf,
    png: PathBuf,
}

impl Picker for Files {
    fn open_project(&self) -> Option<PathBuf> {
        Some(self.project.clone())
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        Some(self.project.clone())
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        Some(self.png.clone())
    }
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn key(window: &mut Window, modifiers: Modifiers, key: Key) {
    window.key_press_modifiers(modifiers, key);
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

#[test]
fn draw_save_reopen_and_export() {
    let dir = tempfile::tempdir().unwrap();
    let files = Files {
        project: dir.path().join("sprite.asciitect"),
        png: dir.path().join("sprite.png"),
    };
    let (project, png) = (files.project.clone(), files.png.clone());
    let mut window = window();
    window.state_mut().picker = Box::new(files);

    // A yellow "@" outline on a blue background, then a red "A".
    press(&mut window, "Glyph @");
    press(&mut window, &swatch_name(ColorId(14)));
    right_click(&mut window, &swatch_name(ColorId(1)));
    key(&mut window, Modifiers::NONE, Key::U);
    drag(&mut window, &[(1, 1), (6, 4)]);
    press(&mut window, "Glyph A");
    press(&mut window, &swatch_name(ColorId(12)));
    press(&mut window, "None");
    key(&mut window, Modifiers::NONE, Key::B);
    click(&mut window, 3, 2);
    assert_eq!(char_at(&window, 1, 1), Some('@'));
    assert_eq!(char_at(&window, 3, 2), Some('A'));
    let drawn = window.state().editor.session.doc().clone();

    key(&mut window, Modifiers::COMMAND, Key::S);
    assert_eq!(window.state().editor.title(), "sprite");

    key(&mut window, Modifiers::COMMAND, Key::N);
    press(&mut window, "Create");
    assert_eq!(painted(&window), 0);

    key(&mut window, Modifiers::COMMAND, Key::O);
    assert_eq!(window.state().editor.session.doc(), &drawn);

    key(&mut window, Modifiers::COMMAND, Key::E);
    press(&mut window, "Export");
    let bytes = std::fs::read(&png).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    let expected = render_frame(&drawn, 0, 4).unwrap();
    assert_eq!((info.width, info.height), (expected.width, expected.height));
    assert!(
        rgba == expected.rgba,
        "the PNG holds the drawing, pixel for pixel"
    );
    assert!(project.exists());
}

#[test]
fn help_lists_the_shortcuts_and_credits_the_font() {
    let mut window = window();
    key(&mut window, Modifiers::NONE, Key::F1);
    window.get_by_label("Ctrl+Shift+S");
    window.get_by_label(DEFAULT_FONT_CREDIT);
    press(&mut window, "Close");
    assert!(window.state().dialog.is_none());
}
