//! The solo of a layer: it shows one layer on the canvas and leaves everything else alone.

use std::path::PathBuf;
use std::sync::Arc;

use crate::common::*;
use asciitect_app::{App, dialogs::Dialog, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Font};
use asciitect_io::GifPlayback;
use eframe::egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};

fn press(w: &mut Window, label: &str) {
    w.get_by_label(label).click();
    w.run();
}

/// A window with a second layer on top of the first.
fn two_layers() -> Window {
    let mut w = window();
    press(&mut w, "Add layer");
    w
}

#[test]
fn every_layer_has_a_solo_button_that_shows_it_alone_and_makes_it_current() {
    let mut w = two_layers();
    assert_eq!(w.state().editor.session.solo(), None);
    press(&mut w, "Layer 1 solo");
    let session = &w.state().editor.session;
    assert_eq!((session.solo(), session.layer()), (Some(0), 0));
    press(&mut w, "Layer 2 solo");
    let session = &w.state().editor.session;
    assert_eq!((session.solo(), session.layer()), (Some(1), 1));
    press(&mut w, "Layer 2 solo");
    assert_eq!(w.state().editor.session.solo(), None);
}

#[test]
fn the_solo_button_says_whether_its_layer_is_in_solo() {
    let mut w = two_layers();
    let on = |w: &Window, label: &str| w.get_by_label(label).accesskit_node().toggled();
    assert_eq!(on(&w, "Layer 1 solo"), Some(Toggled::False));
    press(&mut w, "Layer 1 solo");
    assert_eq!(on(&w, "Layer 1 solo"), Some(Toggled::True));
    assert_eq!(on(&w, "Layer 2 solo"), Some(Toggled::False));
}

#[test]
fn the_solo_leaves_the_eye_and_the_drawing_alone() {
    let mut w = two_layers();
    press(&mut w, "Layer 1 visible");
    let (before, revision) = {
        let session = &w.state().editor.session;
        (session.doc().clone(), session.revision())
    };
    press(&mut w, "Layer 1 solo");
    let session = &w.state().editor.session;
    assert_eq!(session.doc(), &before, "the hidden layer is still hidden");
    assert_eq!(session.revision(), revision);
}

struct Destination {
    png: PathBuf,
    gif: PathBuf,
}

impl Picker for Destination {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        Some(self.png.clone())
    }
    fn save_gif(&self, _: &str) -> Option<PathBuf> {
        Some(self.gif.clone())
    }
}

/// Two layers that each color a cell of their own.
fn layered() -> Document {
    let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(100);
    let top = doc.add_layer("Top");
    let color = |id| Cell {
        ink: None,
        bg: Some(ColorId(id)),
    };
    doc.cel_mut(0, 0).unwrap().set(0, 0, color(1));
    doc.cel_mut(top, 0).unwrap().set(2, 0, color(2));
    doc.cel_mut(top, 1).unwrap().set(2, 0, color(2));
    doc
}

/// A window showing `doc` with its top layer in solo, the exports saved to the returned folder.
fn in_solo(doc: &Document) -> (Window, tempfile::TempDir, Destination) {
    let dir = tempfile::tempdir().unwrap();
    let destination = Destination {
        png: dir.path().join("frame.png"),
        gif: dir.path().join("animation.gif"),
    };
    let mut app = App::new();
    app.editor = Editor::new(doc.clone());
    app.picker = Box::new(Destination {
        png: destination.png.clone(),
        gif: destination.gif.clone(),
    });
    let mut window = window_of(app);
    window.state_mut().editor.session.toggle_solo(1);
    window.run();
    (window, dir, destination)
}

#[test]
fn a_png_export_keeps_every_visible_layer_while_one_is_in_solo() {
    let doc = layered();
    let (mut window, _dir, destination) = in_solo(&doc);
    window.state_mut().perform(Action::Export);
    window.run();
    let scale = window
        .state()
        .dialog
        .as_ref()
        .unwrap()
        .export_settings()
        .unwrap()
        .scale;
    press(&mut window, "Export");
    assert_eq!(
        std::fs::read(&destination.png).unwrap(),
        asciitect_io::export_png(&doc, 0, scale).unwrap()
    );
}

#[test]
fn a_gif_export_keeps_every_visible_layer_while_one_is_in_solo() {
    let doc = layered();
    let (mut window, _dir, destination) = in_solo(&doc);
    window.state_mut().perform(Action::Export);
    window.run();
    press(&mut window, "GIF");
    window.step();
    window.step();
    wait_for_the_gif(&mut window);
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!("the export dialog is open")
    };
    let prepared = gif.prepared_bytes().unwrap().to_vec();
    press(&mut window, "Export");
    assert_eq!(std::fs::read(&destination.gif).unwrap(), prepared);
    let mut playback = GifPlayback::new(Arc::from(prepared)).unwrap();
    for index in [0, 1] {
        assert!(playback.advance().unwrap());
        assert_eq!(
            playback.image(),
            &asciitect_render::render_frame(&doc, index, 4).unwrap()
        );
    }
}
