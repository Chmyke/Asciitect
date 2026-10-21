use crate::common::*;
use asciitect_app::{App, layout::MIN_WINDOW};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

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
    let w = window_sized(App::new(), vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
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
fn the_first_row_of_the_timeline_stands_on_one_center_line() {
    let w = window();
    let middle = |role: Role, text: &str| {
        w.get_by(|node| {
            node.role() == role
                && (node.label().as_deref() == Some(text) || node.value().as_deref() == Some(text))
        })
        .rect()
        .center()
        .y
    };
    let play = middle(Role::Button, "Play");
    for (role, text) in [
        (Role::Label, "Timeline"),
        (Role::Button, "Next frame"),
        (Role::CheckBox, "Onion skin"),
        (Role::Label, "Duration"),
        (Role::SpinButton, "100 ms"),
    ] {
        let y = middle(role, text);
        assert!(
            (y - play).abs() < 0.5,
            "{text} centered at {y}, Play at {play}"
        );
    }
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

/// The frame the timeline edits.
fn frame(w: &Window) -> usize {
    w.state().editor.session.frame()
}

fn press(w: &mut Window, label: &str) {
    w.get_by_label(label).click();
    w.run();
}

#[test]
fn play_is_greyed_with_one_frame_and_the_canvas_stays_editable() {
    let mut w = window();
    assert_eq!(w.state().editor.session.doc().frames().len(), 1);
    assert!(w.get_by_label("Play").accesskit_node().is_disabled());
    // A click on the greyed button starts nothing: the canvas keeps taking the pencil.
    w.get_by_label("Play").click();
    w.run();
    assert!(!w.state().panels.animation.playback.is_playing());
    click(&mut w, 1, 1);
    assert_eq!(painted(&w), 1);
    // A second frame gives the button back.
    press(&mut w, "Add frame");
    assert!(!w.get_by_label("Play").accesskit_node().is_disabled());
}

#[test]
fn play_shows_the_frames_in_turn_and_pause_holds_the_one_on_screen() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Frame 1\n100 ms");
    assert_eq!(frame(&w), 0);
    press(&mut w, "Play");
    assert!(
        w.query_by_label("Pause").is_some(),
        "the button turns to Pause"
    );
    // 150 ms at 60 frames a second: past the first frame's 100 ms.
    w.run_steps(9);
    assert_eq!(frame(&w), 1);
    press(&mut w, "Pause");
    let paused = frame(&w);
    // A whole round of both frames: playing, the frame would have changed.
    for _ in 0..12 {
        w.step();
        assert_eq!(frame(&w), paused, "paused on the frame it showed");
    }
    assert!(w.query_by_label("Play").is_some());
}

#[test]
fn without_loop_playback_stops_on_the_last_frame() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Frame 1\n100 ms");
    press(&mut w, "Loop playback");
    press(&mut w, "Play");
    // Over half a second, past both frames' 200 ms.
    w.run_steps(36);
    assert_eq!(frame(&w), 1);
    assert!(
        w.query_by_label("Play").is_some(),
        "playback ended by itself"
    );
}

#[test]
fn previous_and_next_frame_go_round_the_animation() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Add frame");
    assert_eq!(frame(&w), 2);
    press(&mut w, "Next frame");
    assert_eq!(frame(&w), 0, "after the last comes the first");
    press(&mut w, "Previous frame");
    assert_eq!(frame(&w), 2, "before the first comes the last");
    press(&mut w, "Previous frame");
    assert_eq!(frame(&w), 1);
}

#[test]
fn frames_can_be_moved_left_and_right_and_deleted() {
    let mut w = window();
    click(&mut w, 1, 1);
    press(&mut w, "Add frame");
    press(&mut w, "Move frame left");
    let drawn = |w: &Window, f: usize| {
        let doc = w.state().editor.session.doc();
        !doc.cel(0, f).unwrap().get(1, 1).unwrap().is_empty()
    };
    assert_eq!(frame(&w), 0, "the moved frame stays the edited one");
    assert!(!drawn(&w, 0) && drawn(&w, 1));
    press(&mut w, "Move frame right");
    assert_eq!(frame(&w), 1);
    assert!(drawn(&w, 0) && !drawn(&w, 1));
    press(&mut w, "Delete frame");
    assert_eq!(w.state().editor.session.doc().frames().len(), 1);
    assert!(drawn(&w, 0), "the blank frame went");
}

#[test]
fn layers_move_up_and_down_and_are_chosen_by_name_or_by_cel() {
    let mut w = window();
    press(&mut w, "Add layer");
    let names = |w: &Window| -> Vec<String> {
        let doc = w.state().editor.session.doc();
        doc.layers()
            .iter()
            .map(|layer| layer.name.clone())
            .collect()
    };
    let layer = |w: &Window| w.state().editor.session.layer();
    assert_eq!(names(&w), ["Layer 1", "Layer 2"]);
    press(&mut w, "Layer down");
    assert_eq!(names(&w), ["Layer 2", "Layer 1"]);
    assert_eq!(layer(&w), 0, "the moved layer stays the edited one");
    press(&mut w, "Layer up");
    assert_eq!(names(&w), ["Layer 1", "Layer 2"]);
    assert_eq!(layer(&w), 1);
    press(&mut w, "Layer 1");
    assert_eq!(layer(&w), 0);
    press(&mut w, "Add frame");
    press(&mut w, "L2 · F1");
    assert_eq!((layer(&w), frame(&w)), (1, 0));
}

#[test]
fn a_layer_takes_the_name_typed_for_it() {
    let mut w = window();
    press(&mut w, "Rename layer");
    w.get_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some("Layer 1"))
        .click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("Sky".into())]);
    press(&mut w, "Apply name");
    assert_eq!(w.state().editor.session.doc().layers()[0].name, "Sky");
    assert!(w.query_by_label("Apply name").is_none(), "the field closes");
}

#[test]
fn drawing_while_a_layer_is_renamed_closes_the_name_field() {
    let mut w = window();
    press(&mut w, "Rename layer");
    assert!(w.query_by_label("Apply name").is_some());
    click(&mut w, 2, 2);
    assert!(w.query_by_label("Apply name").is_none());
    assert_eq!(w.state().editor.session.doc().layers()[0].name, "Layer 1");
}

#[test]
fn a_typed_duration_applies_to_the_frame_and_one_undo_takes_it_back() {
    let mut w = window();
    w.get_by_value("100 ms").click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("250".into())]);
    w.key_press(Key::Enter);
    w.run();
    assert_eq!(w.state().editor.session.doc().frames()[0].duration_ms, 250);
    assert!(w.query_by_label("Frame 1\n250 ms").is_some());
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(w.state().editor.session.doc().frames()[0].duration_ms, 100);
}

#[test]
fn a_frame_wider_than_the_largest_texture_is_previewed_reduced_and_says_so() {
    // 600 cells of 8 pixels: 4800 pixels wide, more than this screen's textures hold.
    let mut app = App::new();
    app.editor = asciitect_app::editor::Editor::blank(600, 10).unwrap();
    let mut w = window_of(app);
    w.input_mut().max_texture_side = Some(4096);
    press(&mut w, "Animation");
    assert!(w.query_by_label("Animation preview").is_some());
    assert!(w.query_by_label("1:2 pixels · scroll to inspect").is_some());
    let notes = w
        .query_all_by_label(asciitect_app::canvas::CANNOT_DISPLAY)
        .count();
    assert_eq!(notes, 0);
}

#[test]
fn adding_a_frame_past_the_budget_says_so_in_the_status_bar() {
    let mut w = window();
    let (layers, frames, cols, rows) = {
        let doc = w.state().editor.session.doc();
        (
            doc.layers().len(),
            doc.frames().len(),
            doc.cols(),
            doc.rows(),
        )
    };
    let cells = asciitect_core::cell_count(layers, frames, cols, rows);
    let over = asciitect_core::cell_count(layers, frames + 1, cols, rows);
    w.state_mut().editor.session.set_cell_budget(cells);
    let refusal = format!(
        "Too many cells: {over} is over the limit of {cells} (layers × frames × width × height)"
    );
    assert!(
        w.query_by_label_contains("Too many cells").is_none(),
        "nothing was refused yet"
    );
    press(&mut w, "Add frame");
    assert_eq!(w.state().editor.session.doc().frames().len(), frames);
    assert!(
        w.query_by_label(&refusal).is_some(),
        "the status bar says why the frame was not added"
    );
    click(&mut w, 1, 1);
    assert!(
        w.query_by_label_contains("Too many cells").is_none(),
        "a stroke ends the notice"
    );
}
