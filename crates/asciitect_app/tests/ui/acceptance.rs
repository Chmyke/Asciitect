//! Lot 1 is done when a person draws a still image in color with a built-in font,
//! saves it, opens it again and exports it as PNG. This test does exactly that,
//! through the window only.

use asciitect_text::{Phrase, ToolText};
use std::path::PathBuf;

use crate::common::*;
use asciitect_app::colors::swatch_name;
use asciitect_app::dialogs::MOUSE_HELP;
use asciitect_app::files::Picker;
use asciitect_core::{ColorId, DEFAULT_PALETTE_CREDIT};
use asciitect_io::font_credits;
use asciitect_render::render_frame;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, vec2};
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
    glyph_tab(&mut window, "Letters");
    press(&mut window, "Glyph A");
    press(&mut window, &swatch_name(ColorId(12)));
    press(&mut window, &ToolText::NoBackground.show());
    key(&mut window, Modifiers::NONE, Key::B);
    click(&mut window, 3, 2);
    assert_eq!(char_at(&window, 1, 1), Some('@'));
    assert_eq!(char_at(&window, 3, 2), Some('A'));
    let drawn = window.state().editor.session.doc().clone();
    let cell = |x, y| drawn.cel(0, 0).unwrap().get(x, y).unwrap();
    let outline = cell(1, 1);
    assert_eq!(outline.ink.map(|ink| ink.fg), Some(ColorId(14)), "yellow");
    assert_eq!(outline.bg, Some(ColorId(1)), "on blue");
    let letter = cell(3, 2);
    assert_eq!(letter.ink.map(|ink| ink.fg), Some(ColorId(12)), "red");
    assert_eq!(letter.bg, None, "on a transparent background");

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

/// F1 opens the help menu, whose first entry, chosen with Enter, is the list of shortcuts.
fn open_shortcuts(window: &mut Window) {
    key(window, Modifiers::NONE, Key::F1);
    key(window, Modifiers::NONE, Key::Enter);
}

#[test]
fn help_lists_the_shortcuts_and_about_credits_the_font() {
    let mut window = window();
    open_shortcuts(&mut window);
    window.get_by_label("Ctrl+Shift+S");
    press(&mut window, "Close");
    // About is the last entry: up from the first goes round to it.
    key(&mut window, Modifiers::NONE, Key::F1);
    key(&mut window, Modifiers::NONE, Key::ArrowUp);
    key(&mut window, Modifiers::NONE, Key::Enter);
    for credit in font_credits() {
        window.get_by_label(credit);
    }
    window.get_by_label(DEFAULT_PALETTE_CREDIT);
    // At the usual size, and at the smallest size the window can be given.
    for size in [vec2(1240.0, 820.0), vec2(820.0, 560.0)] {
        window.set_size(size);
        window.run();
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let close = window.get_by_role_and_label(Role::Button, "Close").rect();
        assert!(
            screen.contains_rect(close),
            "Close stays inside a {size:?} window: {close:?}"
        );
    }
    press(&mut window, "Close");
    assert!(window.state().dialog.is_none());
}

#[test]
fn the_mouse_and_the_gestures_share_one_section_of_the_help() {
    let mut window = window();
    open_shortcuts(&mut window);
    window.get_by_role_and_label(Role::Button, "Mouse").click();
    window.run();
    let titles: Vec<_> = window.query_all_by_label("Mouse and canvas").collect();
    assert_eq!(titles.len(), 1, "one Mouse and canvas title");
    let title = titles[0].rect().top();
    let rows = MOUSE_HELP.iter().map(|(what, _)| what.to_string()).chain(
        asciitect_app::canvas::GESTURES
            .iter()
            .map(|(what, _)| what.to_string()),
    );
    for what in rows {
        let found: Vec<_> = window.query_all_by_label(&what).collect();
        assert_eq!(found.len(), 1, "{what} is told once");
        assert!(found[0].rect().top() > title, "{what} lies under the title");
    }
}

#[test]
fn help_explains_the_right_click() {
    let mut window = window();
    open_shortcuts(&mut window);
    window.get_by_role_and_label(Role::Button, "Mouse").click();
    window.run();
    for (what, does) in MOUSE_HELP {
        window.get_by_label(&what.to_string());
        window.get_by_label(&does.to_string());
    }
    for size in [vec2(1240.0, 820.0), vec2(820.0, 560.0)] {
        window.set_size(size);
        window.run();
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let close = window.get_by_role_and_label(Role::Button, "Close").rect();
        assert!(
            screen.contains_rect(close),
            "Close stays inside a {size:?} window: {close:?}"
        );
    }
}

#[test]
fn the_help_closes_inside_the_smallest_window() {
    let size = vec2(
        asciitect_app::layout::MIN_WINDOW[0],
        asciitect_app::layout::MIN_WINDOW[1],
    );
    let mut window = window();
    window.set_size(size);
    window.run();
    open_shortcuts(&mut window);
    let screen = Rect::from_min_size(Pos2::ZERO, size);
    let close = window.get_by_role_and_label(Role::Button, "Close").rect();
    assert!(
        screen.contains_rect(close),
        "Close stays inside the smallest window {size:?}: {close:?}"
    );
    press(&mut window, "Close");
    assert!(window.state().dialog.is_none());
}
