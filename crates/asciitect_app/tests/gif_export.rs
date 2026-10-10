mod common;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use asciitect_app::{App, dialogs::Dialog, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Font};
use asciitect_io::GifPlayback;
use common::*;
use egui_kittest::kittest::{NodeT, Queryable};

struct Destination(PathBuf);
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
    fn save_gif(&self, _: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

fn animation() -> Document {
    let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(125);
    doc.cel_mut(0, 0).unwrap().set(
        0,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(1)),
        },
    );
    doc.cel_mut(0, 1).unwrap().set(
        2,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(2)),
        },
    );
    doc
}

fn wait_ready(window: &mut Window) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            break;
        }
        assert!(Instant::now() < deadline, "GIF preparation did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn export_saves_the_previewed_animation_bytes_and_exact_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animation.gif");
    let mut app = App::new();
    let doc = animation();
    app.editor = Editor::new(doc.clone());
    app.picker = Box::new(Destination(path.clone()));
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    window.step();
    window.step();
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: asciitect_app::dialogs::ExportFormat::Gif,
            ..
        })
    ));
    wait_ready(&mut window);
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!()
    };
    let prepared = gif.prepared_bytes().unwrap().to_vec();
    assert!(
        window
            .query_by_label(&format!("{} bytes", prepared.len()))
            .is_some()
    );
    window.get_by_label("Export").click();
    window.step();
    assert_eq!(std::fs::read(&path).unwrap(), prepared);
    let mut playback = GifPlayback::new(Arc::from(prepared)).unwrap();
    for index in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(
            playback.image(),
            &asciitect_render::render_frame(&doc, index, 4).unwrap()
        );
    }
}

#[test]
fn prepared_gif_cannot_overwrite_a_project_even_when_untitled() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.asciitect");
    std::fs::write(&path, "original").unwrap();
    let editor = Editor::new(animation());
    assert!(editor.export_gif_bytes(&path, b"GIF89a").is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"original");
}

#[test]
fn unrepresentable_colors_show_an_error_and_disable_export() {
    use asciitect_core::{Palette, Rgb};
    let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(
        (0..257u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for x in 0..257 {
        doc.cel_mut(0, 0).unwrap().set(
            x,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(x as u32)),
            },
        );
    }
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        window.step();
        if window
            .query_by_label("GIF: too many colors for exact export: at most 256 colors per image")
            .is_some()
        {
            break;
        }
        assert!(Instant::now() < deadline, "missing color error");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(window.get_by_label("Export").accesskit_node().is_disabled());
}

#[test]
fn gif_controls_fit_the_smallest_window_and_new_settings_replace_the_bytes() {
    use asciitect_app::layout::MIN_WINDOW;
    use eframe::egui::vec2;
    let mut app = App::new();
    app.editor = Editor::new(animation());
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    wait_ready(&mut window);
    window.run_steps(2);
    for label in ["Loop", "1:1", "Restart", "Export", "Cancel"] {
        let rect = window.get_by_label(label).rect();
        assert!(
            rect.min.x >= 0.0
                && rect.min.y >= 0.0
                && rect.max.x <= MIN_WINDOW[0]
                && rect.max.y <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
    }
    window.get_by_label("Pause").click();
    window.run_steps(2);
    window.get_by_label("1:1").click();
    window.run_steps(2);
    assert!(window.query_by_label("GIF preview").is_some());
    if let Some(Dialog::Export { scale, gif, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
        gif.looping = false;
    }
    wait_ready(&mut window);
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!()
    };
    let mut playback = GifPlayback::new(Arc::from(gif.prepared_bytes().unwrap())).unwrap();
    playback.advance().unwrap();
    assert_eq!(playback.image().width, 6);
    assert!(!playback.looping());
    window.get_by_label("Restart").click();
    window.run_steps(2);
    window.get_by_label("PNG").click();
    window.run_steps(2);
    assert!(window.query_by_label("PNG preview").is_some());
}
