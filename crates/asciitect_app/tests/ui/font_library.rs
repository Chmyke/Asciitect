//! The fonts a person keeps on this computer. They live in the user's data folder, so each test
//! runs again in a child process whose environment names a folder of the test's own.
#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

/// Set in the child process that runs the test itself.
const CHILD: &str = "ASCIITECT_FONT_LIBRARY_TEST";

/// In the test process: runs the test `name` again in a child whose data folder is `data`, or
/// without any data folder when `data` is `None`, and fails if the child fails. Returns false
/// there. In the child: returns true, and the test goes on.
fn in_child(name: &str, data: Option<&Path>) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return true;
    }
    // Tests of this file are named after it in the program of the window's tests.
    let test = format!("font_library::{name}");
    let mut child = Command::new(std::env::current_exe().unwrap());
    child
        .args([test.as_str(), "--exact", "--test-threads=1"])
        .env(CHILD, "1");
    for var in ["XDG_DATA_HOME", "HOME", "APPDATA"] {
        match data {
            Some(dir) => child.env(var, dir),
            None => child.env_remove(var),
        };
    }
    let output = child.output().unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && report.contains("1 passed"),
        "{report}{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}

/// Where the library keeps its fonts, for the environment of this process.
fn library() -> PathBuf {
    asciitect_app::recovery::data_dir(|var| std::env::var(var).ok())
        .unwrap()
        .join("fonts")
}

/// A font of one glyph `ch`, in cells of `size` pixels.
fn font(ch: char, size: u32) -> asciitect_core::Font {
    let mut font = asciitect_core::Font::new(size, size).unwrap();
    font.push(Some(ch), vec![true; (size * size) as usize])
        .unwrap();
    font
}

fn keep(name: &str, font: &asciitect_core::Font) {
    std::fs::create_dir_all(library()).unwrap();
    let path = library().join(format!("{name}.asciifont"));
    std::fs::write(path, asciitect_io::write_font_file(font)).unwrap();
}

fn press(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

/// Opens the font panel and its part that keeps the document's font.
fn font_panel() -> Window {
    let mut window = window();
    press(&mut window, "Fonts…");
    press(&mut window, "Save document font");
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
    if !in_child(
        "a_kept_font_is_listed_and_opens_from_the_list",
        Some(data.path()),
    ) {
        return;
    }
    let mut window = font_panel();
    // None kept yet: the list keeps its place, and says so.
    window.get_by_label("Your fonts");
    window.get_by_label("None yet.");
    // Kept by another window meanwhile: listed once the list is read again.
    keep("Tiny", &font('t', 3));
    add_to_library(&mut window, "Kept");
    let kept = std::fs::read_to_string(library().join("Kept.asciifont")).unwrap();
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
    if !in_child(
        "the_list_shows_font_files_only_in_the_order_of_their_names",
        Some(data.path()),
    ) {
        return;
    }
    keep("Zebra", &font('z', 2));
    keep("Ant", &font('a', 3));
    std::fs::write(library().join("notes.txt"), "not a font").unwrap();
    std::fs::create_dir(library().join("Folder.asciifont")).unwrap();
    let window = font_panel();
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
    if !in_child(
        "a_listed_font_that_has_gone_is_named_when_chosen",
        Some(data.path()),
    ) {
        return;
    }
    keep("Gone", &font('g', 2));
    let mut window = font_panel();
    std::fs::remove_file(library().join("Gone.asciifont")).unwrap();
    press(&mut window, "Gone");
    window.get_by_label_contains("Gone.asciifont: ");
}

#[test]
fn a_font_name_that_is_not_a_plain_name_is_refused() {
    let data = tempfile::tempdir().unwrap();
    if !in_child(
        "a_font_name_that_is_not_a_plain_name_is_refused",
        Some(data.path()),
    ) {
        return;
    }
    let mut window = font_panel();
    add_to_library(&mut window, "../outside");
    window.get_by_label(
        "Use a short font name with letters, numbers, spaces, dashes or underscores.",
    );
    assert!(!library().exists(), "nothing was kept");
}

#[test]
fn a_library_that_cannot_be_read_says_so_in_the_panel() {
    let data = tempfile::tempdir().unwrap();
    if !in_child(
        "a_library_that_cannot_be_read_says_so_in_the_panel",
        Some(data.path()),
    ) {
        return;
    }
    std::fs::create_dir_all(library().parent().unwrap()).unwrap();
    std::fs::write(library(), "a file where the folder should be").unwrap();
    let window = font_panel();
    window.get_by_label_contains(&format!("{}: ", library().display()));
}

#[test]
fn without_a_data_folder_there_is_no_library_and_keeping_a_font_says_why() {
    if !in_child(
        "without_a_data_folder_there_is_no_library_and_keeping_a_font_says_why",
        None,
    ) {
        return;
    }
    let mut window = font_panel();
    assert!(window.query_by_label("Your fonts").is_none());
    add_to_library(&mut window, "Kept");
    window.get_by_label("The user font folder is unavailable.");
}
