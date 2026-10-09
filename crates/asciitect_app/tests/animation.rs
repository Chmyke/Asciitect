mod common;
use asciitect_app::{App, layout::MIN_WINDOW};
use common::*;
use eframe::egui::vec2;
use egui_kittest::kittest::Queryable;

#[test]
fn timeline_builds_independent_poses_and_layers_with_undo() {
    let mut w = window();
    click(&mut w, 1, 1);
    w.get_by_label("Duplicate frame").click();
    w.run();
    assert_eq!(w.state().editor.session.frame(), 1);
    click(&mut w, 2, 1);
    let doc = w.state().editor.session.doc();
    assert!(doc.cel(0, 0).unwrap().get(2, 1).unwrap().is_empty());
    assert!(!doc.cel(0, 1).unwrap().get(2, 1).unwrap().is_empty());
    w.get_by_label("Add layer").click();
    w.run();
    assert_eq!(w.state().editor.session.layer(), 1);
    w.get_by_label("Delete layer").click();
    w.run();
    assert_eq!(w.state().editor.session.doc().layers().len(), 1);
    w.state_mut().editor.session.undo();
    w.run();
    assert_eq!(w.state().editor.session.doc().layers().len(), 2);
}

#[test]
fn animation_and_typographer_share_the_right_panel() {
    let mut w = window();
    assert!(w.query_by_label("Glyph pixels").is_some());
    w.get_by_label("Animation").click();
    w.run();
    assert!(w.query_by_label("Glyph pixels").is_none());
    assert!(w.query_by_label("Animation preview").is_some());
    w.get_by_label("Typographer").click();
    w.run();
    assert!(w.query_by_label("Glyph pixels").is_some());
}

#[test]
fn changing_visibility_during_rename_never_renames_a_different_layer() {
    let mut w = window();
    w.get_by_label("Add layer").click();
    w.run();
    w.get_by_label("Rename layer").click();
    w.run();
    // Top layer is first; toggle visibility of the bottom layer.
    let boxes: Vec<_> = w.query_all_by_label("Visible").collect();
    boxes[1].click();
    w.run();
    if let Some(apply) = w.query_by_label("Apply name") {
        apply.click();
        w.run();
    }
    assert_eq!(w.state().editor.session.doc().layers()[0].name, "Layer 1");
}

#[test]
fn timeline_is_usable_at_the_minimum_window_size() {
    let mut w = window_sized(App::new(), vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    asciitect_app::theme::apply(&w.ctx);
    w.run();
    let canvas = w.get_by_label("Canvas").rect();
    assert!(canvas.height() >= 100.0, "{canvas:?}");
    for label in ["Add frame", "Duplicate frame", "Add layer", "Play"] {
        let rect = w.get_by_label(label).rect();
        assert!(
            rect.right() <= MIN_WINDOW[0] && rect.bottom() <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
    }
    let pixels = w.get_by_label("Glyph pixels").rect();
    assert!(pixels.bottom() <= MIN_WINDOW[1], "glyph editor: {pixels:?}");
}

#[test]
fn timeline_animation_round_trips_project_and_exact_gif() {
    let mut w = window();
    click(&mut w, 1, 1);
    w.get_by_label("Duplicate frame").click();
    w.run();
    click(&mut w, 2, 1);
    w.state_mut().editor.session.set_frame_duration(230);
    let doc = w.state().editor.session.doc();
    let saved = asciitect_io::write_project(doc);
    assert_eq!(asciitect_io::read_project(&saved).unwrap(), *doc);
    let encoded = asciitect_io::export_gif(
        doc,
        asciitect_io::GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap();
    let mut gif = asciitect_io::GifPlayback::new(std::sync::Arc::from(encoded.bytes)).unwrap();
    for f in 0..2 {
        gif.advance().unwrap();
        assert_eq!(
            gif.image(),
            &asciitect_render::render_frame(doc, f, 1).unwrap()
        );
    }
}
