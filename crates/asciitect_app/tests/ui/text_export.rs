use std::path::PathBuf;

use crate::common::*;
use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::{App, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Ink};
use asciitect_io::default_font;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Modifiers, MouseWheelUnit, Pos2, Rect, TouchPhase, Vec2};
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
    choose(&mut window, "Export");
    assert!(window.state().dialog.is_none());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "Hi!\n\nok\n");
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
    window.get_by_label_contains("No characters");
    window.get_by_label("0 bytes");
}

#[test]
fn a_frame_with_only_background_colors_is_not_called_empty() {
    let mut doc = Document::new(6, 4, default_font()).unwrap();
    for x in 0..6 {
        let cell = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        doc.cel_mut(0, 0).unwrap().set(x, 1, cell);
    }
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    window.get_by_label_contains("No characters");
    assert_eq!(window.query_all_by_label_contains("is empty").count(), 0);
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
    // The GIF is prepared on a thread, and the dialog moves once it shows: the next click waits.
    wait_for_the_gif(&mut window);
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
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("tall.txt");
    let mut window = window_exporting(doc, Some(path.clone()));
    choose(&mut window, "TXT");
    assert_eq!(window.query_all_by_label("r000").count(), 1);
    assert_eq!(window.query_all_by_label("r399").count(), 0);
    choose(&mut window, "Export");
    assert!(
        std::fs::read_to_string(&path).unwrap().ends_with("r399\n"),
        "the file has every line"
    );
}

/// Where the first row labelled `label` is drawn.
fn first_row(window: &Window, label: &str) -> Rect {
    window.query_all_by_label(label).next().unwrap().rect()
}

/// Rolls the wheel over `pointer`, then lets the smooth scrolling settle.
fn wheel(window: &mut Window, pointer: Pos2, delta: Vec2) {
    window.event(Event::PointerMoved(pointer));
    window.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    });
    window.run_steps(15);
}

#[test]
fn a_newly_opened_dialog_starts_at_the_top_of_the_preview() {
    let mut doc = Document::new(4, 400, default_font()).unwrap();
    for y in 0..400 {
        write(&mut doc, 0, y, &format!("r{y:03}"));
    }
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    let over_the_preview = window.get_by_label("r000").rect().center();
    wheel(&mut window, over_the_preview, Vec2::new(0.0, -1000.0));
    assert_eq!(
        window.query_all_by_label("r000").count(),
        0,
        "the wheel must scroll the preview for this test to mean anything"
    );
    choose(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    window.state_mut().perform(Action::Export);
    window.run();
    choose(&mut window, "TXT");
    assert_eq!(window.query_all_by_label("r000").count(), 1);
}

#[test]
fn the_preview_box_keeps_its_width_wherever_the_text_is_short() {
    let mut doc = Document::new(4, 400, default_font()).unwrap();
    for y in 0..400 {
        write(&mut doc, 0, y, &format!("r{y:03}"));
    }
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    // Well to the right of the text, but inside the box the preview may take.
    let in_the_box = first_row(&window, "r000").center() + Vec2::new(200.0, 0.0);
    wheel(&mut window, in_the_box, Vec2::new(0.0, -1000.0));
    assert_eq!(window.query_all_by_label("r000").count(), 0);
}

/// Short rows first, then wide ones: the widest line is not in view at the top.
fn short_then_wide() -> Document {
    let mut doc = Document::new(120, 200, default_font()).unwrap();
    for y in 0..200 {
        let row = if y < 100 { "ab" } else { &"x".repeat(100) };
        write(&mut doc, 0, y, row);
    }
    doc
}

#[test]
fn the_preview_scrolls_sideways_as_far_as_the_widest_line() {
    let mut window = window_exporting(short_then_wide(), None);
    choose(&mut window, "TXT");
    let first = first_row(&window, "ab");
    wheel(&mut window, first.center(), Vec2::new(-300.0, 0.0));
    let moved = first_row(&window, "ab");
    assert!(
        moved.min.x < first.min.x - 100.0,
        "{first:?} then {moved:?}"
    );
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
