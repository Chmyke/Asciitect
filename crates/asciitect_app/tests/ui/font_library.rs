//! The fonts a person keeps on this computer. The program hands the window the folder they live
//! in, so each test gives the window a folder of its own: the real one is never read.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use crate::common::*;
use asciitect_app::shortcuts::Action;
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

/// The text under "Yours" while it holds no font.
const NONE_YET: &str = "None yet. Import a font to keep it here.";

/// Opens the font panel of a window that keeps its fonts in `library`.
fn font_panel(library: &Path) -> Window {
    let mut window = window_with_font_folder(library);
    press(&mut window, "Fonts…");
    window
}

#[test]
fn a_kept_font_is_listed_and_opens_from_the_list() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel(&library);
    // None kept yet: the list says so.
    window.get_by_label("Yours");
    window.get_by_label(NONE_YET);
    // Kept by another window meanwhile: listed once the list is read again, when the panel
    // opens next.
    keep(&library, "Tiny", &font('t', 3));
    assert!(window.query_by_label("Tiny").is_none());
    live_button(&window, "Cancel").click();
    window.run();
    press(&mut window, "Fonts…");
    window.get_by_label("Tiny");
    assert!(window.query_by_label(NONE_YET).is_none());
    window.get_by_label("Tiny").scroll_to_me();
    window.run();
    press(&mut window, "Tiny");
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 3);
    font_apply(&window).click();
    window.run();
    assert!(!font_panel_open(&window));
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
fn a_listed_font_that_cannot_be_read_is_named_when_chosen() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    keep(&library, "Fine", &font('f', 2));
    std::fs::write(library.join("Broken.asciifont"), "not a font").unwrap();
    let mut window = font_panel(&library);
    let before = window.state().editor.session.doc().font.clone();
    window.get_by_label("Broken").scroll_to_me();
    window.run();
    press(&mut window, "Broken");
    window.get_by_label_contains("Broken.asciifont: ");
    assert_eq!(
        window.state().editor.session.doc().font,
        before,
        "nothing is shown"
    );
}

/// A font gone from the folder once the panel listed it is still the font that was read.
#[test]
fn a_listed_font_whose_file_has_gone_still_shows_as_it_was_read() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    keep(&library, "Gone", &font('g', 2));
    let mut window = font_panel(&library);
    std::fs::remove_file(library.join("Gone.asciifont")).unwrap();
    window.get_by_label("Gone").scroll_to_me();
    window.run();
    press(&mut window, "Gone");
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 2);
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
    window.get_by_label("Yours");
    window.get_by_label(NONE_YET);
    assert!(!library.exists());
}

#[test]
fn a_window_without_a_font_folder_never_reads_the_disk() {
    let mut window = window();
    press(&mut window, "Fonts…");
    // Whatever the machine keeps in its own data folder, the window was not given it: "Yours"
    // lists nothing.
    window.get_by_label("Yours");
    window.get_by_label(NONE_YET);
    // The other way to keep the font does not need a folder.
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
    window.get_by_label("Yours");
    window.get_by_label("Tiny");
}
