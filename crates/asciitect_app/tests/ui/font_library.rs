//! The fonts a person keeps on this computer. The program hands the window the folder they live
//! in, so each test gives the window a folder of its own: the real one is never read.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use crate::common::*;
use asciitect_app::shortcuts::Action;
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::{NodeT, Queryable};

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
    font_row_menu(&mut window, "Document font");
    assert!(query_menu_entry(&window, "Export .asciifont…").is_some());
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

/// A window that keeps "Ant" (cells of 3) and "Bee" (cells of 4) in `library`, its font panel
/// open.
fn panel_with_ant_and_bee(library: &Path) -> Window {
    keep(library, "Ant", &font('a', 3));
    keep(library, "Bee", &font('b', 4));
    font_panel(library)
}

/// The names of the files of `dir`, sorted.
fn files_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Whether the row called `name` is the one shown on the drawing.
fn row_shown(window: &Window, name: &str) -> bool {
    window
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .toggled()
        == Some(Toggled::True)
}

/// Whether a field that shows `text` is open.
fn field_shows(window: &Window, text: &str) -> bool {
    window
        .query_all(egui_kittest::kittest::By::new().role(Role::TextInput))
        .any(|node| node.accesskit_node().value().as_deref() == Some(text))
}

/// Types `name` over what the open name field holds, then presses `key`.
fn type_name(window: &mut Window, name: &str, key: Key) {
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(name.into())]);
    window.key_press(key);
    window.run();
}

/// Two clicks in a row on the row called `name`, once time has passed since the last click: a
/// double-click.
fn double_click(window: &mut Window, name: &str) {
    window.get_by_label(name).scroll_to_me();
    window.run();
    for _ in 0..40 {
        window.step();
    }
    let pos = window.get_by_label(name).rect().center();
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

#[test]
fn rename_from_the_menu_from_a_double_click_and_from_f2() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Rename");
    assert!(field_shows(&window, "Ant"), "the name becomes a field");
    type_name(&mut window, "Cat", Key::Enter);
    assert_eq!(files_in(&library), ["Bee.asciifont", "Cat.asciifont"]);
    double_click(&mut window, "Bee");
    assert!(field_shows(&window, "Bee"));
    type_name(&mut window, "Dog", Key::Enter);
    assert_eq!(files_in(&library), ["Cat.asciifont", "Dog.asciifont"]);
    press(&mut window, "Cat");
    window.key_press(Key::F2);
    window.run();
    assert!(field_shows(&window, "Cat"), "F2 renames the row shown");
    type_name(&mut window, "Eel", Key::Enter);
    assert_eq!(files_in(&library), ["Dog.asciifont", "Eel.asciifont"]);
    window.get_by_role_and_label(Role::Button, "Eel");
    assert!(font_panel_open(&window));
}

#[test]
fn enter_keeps_the_name_escape_drops_it() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Rename");
    type_name(&mut window, "Cat", Key::Escape);
    assert!(!field_shows(&window, "Cat"));
    assert!(font_panel_open(&window), "Escape leaves the panel open");
    assert_eq!(files_in(&library), ["Ant.asciifont", "Bee.asciifont"]);
    window.get_by_role_and_label(Role::Button, "Ant");
    // A click elsewhere drops it too.
    font_row_menu(&mut window, "Bee");
    menu_entry(&mut window, "Rename");
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(&mut window, [Event::Text("Zed".into())]);
    press(&mut window, "Font8x8");
    assert!(!field_shows(&window, "Zed"));
    assert_eq!(files_in(&library), ["Ant.asciifont", "Bee.asciifont"]);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Rename");
    type_name(&mut window, "Cat", Key::Enter);
    assert_eq!(files_in(&library), ["Bee.asciifont", "Cat.asciifont"]);
}

#[test]
fn a_refused_name_keeps_the_field_open_and_says_why() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Rename");
    type_name(&mut window, "Bee", Key::Enter);
    assert!(field_shows(&window, "Bee"), "the field stays open");
    window.get_by_label("Choose a different name for this font.");
    type_name(&mut window, "a/b", Key::Enter);
    assert!(field_shows(&window, "a/b"));
    window.get_by_label(
        "Use a short font name with letters, numbers, spaces, dashes or underscores.",
    );
    assert_eq!(files_in(&library), ["Ant.asciifont", "Bee.asciifont"]);
    // Still typed in: the field kept the keyboard.
    type_name(&mut window, "Cat", Key::Enter);
    assert_eq!(files_in(&library), ["Bee.asciifont", "Cat.asciifont"]);
}

#[test]
fn renaming_the_font_shown_keeps_it_shown_under_its_new_name() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    window.get_by_label("Ant").scroll_to_me();
    window.run();
    press(&mut window, "Ant");
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 3);
    window.key_press(Key::F2);
    window.run();
    // Sorted after Bee from now on.
    type_name(&mut window, "Zed", Key::Enter);
    assert!(row_shown(&window, "Zed"));
    assert!(!row_shown(&window, "Bee"));
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 3);
    font_apply(&window).click();
    window.run();
    assert_eq!(window.state().editor.session.doc().font.cell_w(), 3);
}

/// The question asked before a font is deleted.
const DELETE_ANT: &str =
    "Delete the font Ant from your fonts? Drawings that use it keep their copy.";

#[test]
fn delete_asks_first_then_removes_the_file() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Delete");
    window.get_by_label(DELETE_ANT);
    assert_eq!(files_in(&library), ["Ant.asciifont", "Bee.asciifont"]);
    live_button(&window, "Delete").click();
    window.run();
    assert_eq!(files_in(&library), ["Bee.asciifont"]);
    assert!(window.query_by_label("Ant").is_none());
    assert!(window.query_by_label(DELETE_ANT).is_none());
    assert!(font_panel_open(&window), "the buttons are back");
}

#[test]
fn deleting_the_font_shown_shows_the_document_font() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    let own = window.state().editor.session.doc().font.clone();
    window.get_by_label("Ant").scroll_to_me();
    window.run();
    press(&mut window, "Ant");
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Delete");
    live_button(&window, "Delete").click();
    window.run();
    assert!(row_shown(&window, "Document font"));
    assert_eq!(window.state().editor.session.doc().font, own);
}

#[test]
fn cancel_in_the_question_deletes_nothing() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = panel_with_ant_and_bee(&library);
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Delete");
    live_button(&window, "Cancel").click();
    window.run();
    assert!(window.query_by_label(DELETE_ANT).is_none());
    assert!(font_panel_open(&window));
    // Escape drops the question, not the panel.
    font_row_menu(&mut window, "Ant");
    menu_entry(&mut window, "Delete");
    window.key_press(Key::Escape);
    window.run();
    assert!(window.query_by_label(DELETE_ANT).is_none());
    assert!(font_panel_open(&window));
    assert_eq!(files_in(&library), ["Ant.asciifont", "Bee.asciifont"]);
    window.get_by_role_and_label(Role::Button, "Ant");
}

#[test]
fn keep_in_my_fonts_saves_the_drawing_font_as_my_font_and_opens_its_name() {
    let data = tempfile::tempdir().unwrap();
    let library = data.path().join("fonts");
    let mut window = font_panel(&library);
    let own = window.state().editor.session.doc().font.clone();
    font_row_menu(&mut window, "Document font");
    menu_entry(&mut window, "Keep in my fonts");
    assert_eq!(files_in(&library), ["My font.asciifont"]);
    let kept = std::fs::read_to_string(library.join("My font.asciifont")).unwrap();
    assert_eq!(asciitect_io::read_font_file(&kept).unwrap(), own);
    assert!(field_shows(&window, "My font"), "its name is open at once");
    type_name(&mut window, "Castle", Key::Enter);
    assert_eq!(files_in(&library), ["Castle.asciifont"]);
    assert!(row_shown(&window, "Castle"));
    // Kept again: the next free name.
    font_row_menu(&mut window, "Document font");
    menu_entry(&mut window, "Keep in my fonts");
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(
        files_in(&library),
        ["Castle.asciifont", "My font.asciifont"]
    );
}

#[test]
fn keep_in_my_fonts_is_offered_only_with_a_folder() {
    let mut window = window();
    press(&mut window, "Fonts…");
    font_row_menu(&mut window, "Document font");
    assert!(query_menu_entry(&window, "Keep in my fonts").is_none());
    assert!(query_menu_entry(&window, "Export .asciifont…").is_some());
}

#[test]
fn built_in_rows_have_no_menu() {
    let data = tempfile::tempdir().unwrap();
    let mut window = panel_with_ant_and_bee(&data.path().join("fonts"));
    font_row_menu(&mut window, "Font8x8");
    for entry in ["Export .asciifont…", "Rename", "Delete", "Keep in my fonts"] {
        assert!(query_menu_entry(&window, entry).is_none(), "{entry}");
    }
    // A kept font has one.
    font_row_menu(&mut window, "Ant");
    for entry in ["Export .asciifont…", "Rename", "Delete"] {
        assert!(query_menu_entry(&window, entry).is_some(), "{entry}");
    }
    assert!(query_menu_entry(&window, "Remove from list").is_none());
}
