//! The fonts a person keeps on this computer. The program hands the window the folder they live
//! in, so each test gives the window a folder of its own: the real one is never read.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use crate::common::*;
use asciitect_app::shortcuts::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

/// A font of one glyph `ch`, in cells of `size` pixels.
fn font(ch: char, size: u32) -> asciitect_core::Font {
    let mut font = asciitect_core::Font::new(size, size).unwrap();
    font.push(Some(ch), vec![true; (size * size) as usize])
        .unwrap();
    font
}

/// Keeps `font` in `library` as another window would.
fn keep(library: &Path, name: &str, font: &asciitect_core::Font) {
    std::fs::create_dir_all(library).unwrap();
    let path = library.join(format!("{name}.asciifont"));
    std::fs::write(path, asciitect_io::write_font_file(font)).unwrap();
}

fn press(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

/// Opens the font panel of a window that keeps its fonts in `library`, and scrolls to its part
/// that keeps the document's font, which lies under the list of the built-in library.
fn font_panel(library: &Path) -> Window {
    let mut window = window_with_font_folder(library);
    press(&mut window, "Fonts…");
    window.get_by_label("Export .asciifont…").scroll_to_me();
    window.run();
    window
}

/// Types `name` as the name of the font to keep, then asks to keep it.
fn add_to_library(window: &mut Window, name: &str) {
    window
        .get_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some("My font"))
        .click();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(name.into())]);
    press(window, "Add to library");
}

#[test]
fn a_kept_font_is_listed_and_opens_from_the_list() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel(&library);
    // None kept yet: the list keeps its place, and says so.
    window.get_by_label("Your fonts");
    window.get_by_label("None yet.");
    // Kept by another window meanwhile: listed once the list is read again.
    keep(&library, "Tiny", &font('t', 3));
    add_to_library(&mut window, "Kept");
    let kept = std::fs::read_to_string(library.join("Kept.asciifont")).unwrap();
    assert_eq!(
        asciitect_io::read_font_file(&kept).unwrap(),
        window.state().editor.session.doc().font
    );
    window.get_by_label("Your fonts");
    window.get_by_label("Kept");
    assert!(window.query_by_label("None yet.").is_none());
    press(&mut window, "Tiny");
    window.get_by_label("1 glyphs · 3 × 3 pixels");
    press(&mut window, "Apply font");
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 3);
}

#[test]
fn the_list_shows_font_files_only_in_the_order_of_their_names() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    keep(&library, "Zebra", &font('z', 2));
    keep(&library, "Ant", &font('a', 3));
    std::fs::write(library.join("notes.txt"), "not a font").unwrap();
    std::fs::create_dir(library.join("Folder.asciifont")).unwrap();
    let window = font_panel(&library);
    let listed: Vec<f32> = ["Ant", "Zebra"]
        .iter()
        .map(|name| window.get_by_label(name).rect().top())
        .collect();
    assert!(listed[0] < listed[1], "{listed:?}");
    assert!(window.query_by_label("notes").is_none());
    assert!(window.query_by_label("Folder").is_none());
}

#[test]
fn a_listed_font_that_has_gone_is_named_when_chosen() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    keep(&library, "Gone", &font('g', 2));
    let mut window = font_panel(&library);
    std::fs::remove_file(library.join("Gone.asciifont")).unwrap();
    press(&mut window, "Gone");
    window.get_by_label_contains("Gone.asciifont: ");
}

#[test]
fn a_font_name_that_is_not_a_plain_name_is_refused() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel(&library);
    add_to_library(&mut window, "../outside");
    window.get_by_label(
        "Use a short font name with letters, numbers, spaces, dashes or underscores.",
    );
    assert!(!library.exists(), "nothing was kept");
    assert!(!data.path().join("outside.asciifont").exists());
}

#[test]
fn a_library_that_cannot_be_read_says_so_in_the_panel() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    std::fs::write(&library, "a file where the folder should be").unwrap();
    let window = font_panel(&library);
    window.get_by_label_contains(&format!("{}: ", library.display()));
}

#[test]
fn a_folder_that_is_not_made_yet_is_listed_empty_and_looking_at_it_does_not_make_it() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let window = font_panel(&library);
    window.get_by_label("Your fonts");
    window.get_by_label("None yet.");
    assert!(!library.exists());
}

#[test]
fn a_window_without_a_font_folder_never_reads_the_disk() {
    let mut window = window();
    press(&mut window, "Fonts…");
    // Whatever the machine keeps in its own data folder, the window was not given it.
    assert!(window.query_by_label("Your fonts").is_none());
    assert!(window.query_by_label("Add to library").is_none());
    // The other ways to keep the font do not need a folder.
    press(&mut window, "Save document font");
    window.get_by_label("Export .asciifont…");
}

#[test]
fn a_new_drawing_keeps_the_font_folder_it_was_given() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    keep(&library, "Tiny", &font('t', 3));
    let mut window = window_with_font_folder(&library);
    window.state_mut().perform(Action::New);
    window.run();
    press(&mut window, "Create");
    press(&mut window, "Fonts…");
    window.get_by_label("Your fonts");
    window.get_by_label("Tiny");
}
