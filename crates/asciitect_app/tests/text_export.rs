mod common;

use std::path::PathBuf;

use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::{App, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Ink};
use asciitect_io::default_font;
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Answers the text file dialog; `None` is a cancelled dialog.
struct Destination(Option<PathBuf>);
impl Picker for Destination {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_text(&self, _: &str) -> Option<PathBuf> {
        self.0.clone()
    }
}

/// Writes `text` on one row of the first layer and frame.
fn write(doc: &mut Document, x: i32, y: i32, text: &str) {
    for (offset, ch) in text.chars().enumerate() {
        let cell = Cell {
            ink: Some(Ink {
                glyph: doc.font.by_char(ch).unwrap(),
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(x + offset as i32, y, cell);
    }
}

/// "Hi!" on the first row and "ok" on the third.
fn greeting() -> Document {
    let mut doc = Document::new(6, 4, default_font()).unwrap();
    write(&mut doc, 0, 0, "Hi!");
    write(&mut doc, 0, 2, "ok");
    doc
}

fn window_exporting(doc: Document, destination: Option<PathBuf>) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    app.picker = Box::new(Destination(destination));
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window
}

fn choose(window: &mut Window, format: &str) {
    window.get_by_role_and_label(Role::Button, format).click();
    window.run_steps(3);
}

fn prepared(window: &Window) -> String {
    let Some(Dialog::Export { text, .. }) = &window.state().dialog else {
        panic!("export dialog missing");
    };
    text.prepared_text().unwrap().to_owned()
}

#[test]
fn the_text_format_previews_and_saves_the_same_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.txt");
    let mut window = window_exporting(greeting(), Some(path.clone()));
    assert!(window.query_all_by_label("Scale").count() > 0);
    choose(&mut window, "TXT");
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: ExportFormat::Text,
            ..
        })
    ));
    assert_eq!(window.query_all_by_label("Scale").count(), 0);
    window.get_by_label("Hi!");
    window.get_by_label("ok");
    window.get_by_label_contains("Characters only");
    window.get_by_label("8 bytes");
    assert_eq!(window.query_all_by_label_contains("written as").count(), 0);
    let shown = prepared(&window);
    assert_eq!(shown, "Hi!\n\nok\n");
    choose(&mut window, "Export");
    assert!(window.state().dialog.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), shown.as_bytes());
}

#[test]
fn glyphs_without_a_character_are_counted_and_written_as_question_marks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.txt");
    let mut doc = Document::new(3, 1, default_font()).unwrap();
    write(&mut doc, 0, 0, "A");
    write(&mut doc, 2, 0, "?");
    let bits = vec![true; (doc.font.cell_w() * doc.font.cell_h()) as usize];
    let invented = doc.font.push(None, bits).unwrap();
    let cell = Cell {
        ink: Some(Ink {
            glyph: invented,
            fg: ColorId(0),
        }),
        bg: None,
    };
    doc.cel_mut(0, 0).unwrap().set(1, 0, cell);
    let mut window = window_exporting(doc, Some(path.clone()));
    choose(&mut window, "TXT");
    window.get_by_label("Glyphs without a character: 1 cell(s), written as ?");
    choose(&mut window, "Export");
    assert_eq!(std::fs::read(&path).unwrap(), b"A??\n");
}

#[test]
fn an_extension_is_added_to_a_bare_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window_exporting(greeting(), Some(dir.path().join("art")));
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert_eq!(
        std::fs::read(dir.path().join("art.txt")).unwrap(),
        b"Hi!\n\nok\n"
    );
}

#[test]
fn cancelling_the_file_dialog_writes_nothing_and_shows_no_error() {
    let mut window = window_exporting(greeting(), None);
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_destination_that_cannot_be_written_shows_an_error_naming_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("art.txt");
    let mut window = window_exporting(greeting(), Some(path));
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Error(message)) if message.contains("art.txt")
    ));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn an_empty_frame_says_the_file_will_be_empty() {
    let doc = Document::new(6, 4, default_font()).unwrap();
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    window.get_by_label_contains("frame is empty");
    window.get_by_label("0 bytes");
}

#[test]
fn switching_formats_keeps_each_preview_and_the_scale() {
    let mut window = window_exporting(greeting(), None);
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
    }
    // A new scale resizes the preview; the centered modal follows a frame later.
    window.run_steps(3);
    choose(&mut window, "TXT");
    window.get_by_label("Hi!");
    assert!(window.query_by_label("PNG preview").is_none());
    choose(&mut window, "GIF");
    assert_eq!(window.query_all_by_label("Hi!").count(), 0);
    choose(&mut window, "PNG");
    assert!(window.query_by_label("PNG preview").is_some());
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: ExportFormat::Png,
            scale: 2,
            ..
        })
    ));
    choose(&mut window, "TXT");
    window.get_by_label("Hi!");
}

#[test]
fn only_the_visible_lines_of_a_tall_drawing_are_built() {
    let mut doc = Document::new(4, 400, default_font()).unwrap();
    for y in 0..400 {
        write(&mut doc, 0, y, &format!("r{y:03}"));
    }
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    assert_eq!(window.query_all_by_label("r000").count(), 1);
    assert_eq!(window.query_all_by_label("r399").count(), 0);
    assert!(prepared(&window).ends_with("r399\n"));
}

#[test]
fn the_text_format_fits_the_smallest_window() {
    use asciitect_app::layout::MIN_WINDOW;
    use eframe::egui::vec2;
    let mut doc = Document::new(300, 100, default_font()).unwrap();
    for y in 0..100 {
        write(&mut doc, 0, y, &"x".repeat(300));
    }
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.state_mut().perform(Action::Export);
    window.run();
    choose(&mut window, "TXT");
    for label in ["TXT", "Export", "Cancel"] {
        let rect = window.get_by_role_and_label(Role::Button, label).rect();
        assert!(
            rect.min.x >= 0.0
                && rect.min.y >= 0.0
                && rect.max.x <= MIN_WINDOW[0]
                && rect.max.y <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
    }
}
