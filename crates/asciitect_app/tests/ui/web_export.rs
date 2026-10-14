//! Exporting in a page: PNG, GIF and text leave as downloads under the name of the drawing, with
//! the bytes of the export functions, without asking for a name.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_app::work::Pilot;
use asciitect_core::{Cell, ColorId, Document, Ink};
use asciitect_io::{GifOptions, default_font, export_gif, export_png, export_text};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};

const SENTENCE: &str = "File export is available in the desktop app.";

/// "Hi" on the first row of a two-frame drawing.
fn greeting() -> Document {
    let mut doc = Document::new(6, 3, default_font()).unwrap();
    doc.add_frame(125);
    for (x, ch) in "Hi".chars().enumerate() {
        let cell = Cell {
            ink: Some(Ink {
                glyph: doc.font.by_char(ch).unwrap(),
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(x as i32, 0, cell);
    }
    doc.cel_mut(0, 1).unwrap().set(
        5,
        2,
        Cell {
            ink: None,
            bg: Some(ColorId(2)),
        },
    );
    doc
}

/// A page showing `doc` under the name `castle`, with the export dialog open.
fn exporting(doc: Document) -> (Window, std::rc::Rc<FakeBrowser>) {
    exporting_frame(doc, 0)
}

/// The same, with `frame` as the frame being shown.
fn exporting_frame(doc: Document, frame: usize) -> (Window, std::rc::Rc<FakeBrowser>) {
    let browser = FakeBrowser::new();
    let mut app = App::new().with_browser(browser.clone());
    app.editor = Editor::new(doc);
    assert!(app.editor.session.set_frame(frame));
    app.editor.mark_saved_as("castle");
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    // The GIF advances one step a frame, whatever the machine: the test counts frames.
    if let Some(Dialog::Export { gif, .. }) = &mut window.state_mut().dialog {
        gif.set_pilot(Pilot::InFrame { budget: 1 });
    }
    (window, browser)
}

fn choose(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run_steps(3);
}

fn export(window: &mut Window) {
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.run();
}

fn export_is_greyed(window: &Window) -> bool {
    window
        .get_by_role_and_label(Role::Button, "Export")
        .accesskit_node()
        .is_disabled()
}

/// Frames until the GIF is prepared: a frame count, not a duration.
fn prepare_gif(window: &mut Window) {
    for _ in 0..60 {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            window.step();
            return;
        }
    }
    panic!("the GIF was not prepared in 60 frames");
}

#[test]
fn a_png_is_downloaded_under_the_name_of_the_drawing_with_the_bytes_of_the_export() {
    let (mut window, browser) = exporting(greeting());
    assert!(!export_is_greyed(&window));
    assert!(window.query_by_label(SENTENCE).is_none());
    export(&mut window);
    let doc = window.state().editor.session.doc().clone();
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].0, "castle.png");
    // 4 is the scale the dialog opens with.
    assert_eq!(downloads[0].1, export_png(&doc, 0, 4).unwrap());
    drop(downloads);
    assert!(window.state().dialog.is_none(), "no name was asked for");
    assert!(!window.state().editor.is_modified());
}

#[test]
fn an_export_whose_download_cannot_start_says_so() {
    let (mut window, browser) = exporting(greeting());
    browser.download_refused.set(true);
    export(&mut window);
    match &window.state().dialog {
        Some(Dialog::Error(message)) => {
            assert_eq!(
                message,
                "castle.png: the browser could not start the download"
            )
        }
        _ => panic!("the failure should be shown"),
    }
}

#[test]
fn the_png_follows_the_scale_chosen_in_the_dialog() {
    let (mut window, browser) = exporting(greeting());
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
    }
    window.run_steps(3);
    export(&mut window);
    let doc = window.state().editor.session.doc().clone();
    assert_eq!(
        browser.downloads.borrow()[0].1,
        export_png(&doc, 0, 2).unwrap()
    );
}

#[test]
fn a_gif_is_downloaded_with_the_prepared_bytes_and_the_sentence_is_gone() {
    let (mut window, browser) = exporting(greeting());
    choose(&mut window, "GIF");
    assert!(
        window.query_by_label(SENTENCE).is_none(),
        "not even at the first frame"
    );
    assert!(
        export_is_greyed(&window),
        "nothing to export before the end"
    );
    prepare_gif(&mut window);
    assert!(window.query_by_label(SENTENCE).is_none());
    assert!(!export_is_greyed(&window));
    export(&mut window);
    let doc = window.state().editor.session.doc().clone();
    let expected = export_gif(&doc, GifOptions::default()).unwrap().bytes;
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].0, "castle.gif");
    assert_eq!(downloads[0].1, expected);
    assert_eq!(&downloads[0].1[..3], b"GIF");
}

#[test]
fn the_text_is_downloaded_as_the_text_export_writes_it() {
    let (mut window, browser) = exporting(greeting());
    choose(&mut window, "TXT");
    assert!(window.query_by_label(SENTENCE).is_none());
    assert!(!export_is_greyed(&window));
    export(&mut window);
    let doc = window.state().editor.session.doc().clone();
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].0, "castle.txt");
    assert_eq!(
        downloads[0].1,
        export_text(&doc, 0).unwrap().text.into_bytes()
    );
    assert_eq!(downloads[0].1, b"Hi\n");
}

#[test]
fn an_export_is_not_a_save_the_drawing_stays_modified_and_keeps_its_name() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    click(&mut window, 2, 2);
    window.state_mut().perform(Action::Export);
    window.run();
    export(&mut window);
    assert_eq!(browser.download_names(), ["Untitled.png"]);
    assert!(window.state().editor.is_modified());
    assert_eq!(window.state().editor.title(), "Untitled *");
    assert_eq!(browser.leaving.borrow().last(), Some(&true));
}

#[test]
fn the_png_is_the_frame_being_shown_not_the_first_one() {
    let (mut window, browser) = exporting_frame(greeting(), 1);
    export(&mut window);
    let doc = window.state().editor.session.doc().clone();
    let expected = export_png(&doc, 1, 4).unwrap();
    assert_ne!(
        expected,
        export_png(&doc, 0, 4).unwrap(),
        "the two frames of the drawing differ"
    );
    let downloads = browser.downloads.borrow();
    assert_eq!(downloads.len(), 1);
    assert_eq!(downloads[0].0, "castle.png");
    assert_eq!(downloads[0].1, expected);
}

#[test]
fn a_large_png_shows_its_progress_and_can_be_cancelled() {
    // 300 rows of cells at scale 4: several bands, one a frame.
    let doc = Document::new(40, 300, default_font()).unwrap();
    let (mut window, browser) = exporting(doc.clone());
    window.state_mut().pilot = Pilot::InFrame { budget: 1 };
    window.get_by_role_and_label(Role::Button, "Export").click();
    window.step();
    window.step();
    assert!(matches!(window.state().dialog, Some(Dialog::Working(_))));
    window.get_by_label("Exporting PNG");
    window.get_by_role_and_label(Role::Button, "Cancel").click();
    window.run();
    assert!(window.state().dialog.is_none());
    assert!(browser.downloads.borrow().is_empty(), "nothing downloaded");
    // Left to run, the same export ends in the download of the whole file.
    window.state_mut().perform(Action::Export);
    window.run();
    export(&mut window);
    for _ in 0..200 {
        if !browser.downloads.borrow().is_empty() {
            break;
        }
        window.step();
    }
    assert_eq!(
        browser.downloads.borrow()[0].1,
        export_png(&doc, 0, 4).unwrap()
    );
    assert!(window.state().dialog.is_none());
}
