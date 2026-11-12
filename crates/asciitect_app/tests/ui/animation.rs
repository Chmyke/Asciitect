use crate::common::*;
use asciitect_app::animation::DurationUnit;
use asciitect_app::shortcuts::Action;
use asciitect_app::{App, layout::MIN_WINDOW};
use asciitect_core::{Ease, Key as MotionKey, Property, Span, Value};
use asciitect_text::{DialogText, Phrase};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{
    CursorIcon, DragAndDrop, Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2,
    TouchDeviceId, TouchId, TouchPhase, pos2, vec2,
};
use egui_kittest::kittest::{By, NodeT, Queryable};

// The tests of this file work the timeline: their windows open it, as the Animate button does.
// A drawing of one frame shows it folded to the layers (`drawing_mode`).

/// The window at its usual size on a blank 16 x 8 document, its timeline open.
fn window() -> Window {
    opened(crate::common::window())
}

/// The window showing `app`, its timeline open.
fn window_of(app: App) -> Window {
    opened(crate::common::window_of(app))
}

/// The window at `size` showing `app`, its timeline open.
fn window_sized(app: App, size: eframe::egui::Vec2) -> Window {
    opened(crate::common::window_sized(app, size))
}

fn opened(mut w: Window) -> Window {
    w.state_mut().panels.animation.set_timeline_open(true);
    w.run();
    w
}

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
fn the_name_field_never_renames_another_layer() {
    let mut w = window();
    press(&mut w, "Add layer");
    press(&mut w, "Move layer down");
    double_click(&mut w, "Layer 2");
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("X".into())]);
    assert!(name_field_shows(&w, "X"));
    // The move undone: the place of the field now holds the other layer.
    w.state_mut().editor.session.undo();
    w.run();
    w.key_press(Key::Enter);
    w.run();
    let doc = w.state().editor.session.doc();
    assert!(doc.layers().iter().all(|layer| layer.name != "X"));
}

#[test]
fn a_click_elsewhere_keeps_the_typed_name() {
    for elsewhere in ["a cel", "the canvas", "Add frame"] {
        let mut w = window();
        double_click(&mut w, "Layer 1");
        w.key_press_modifiers(Modifiers::COMMAND, Key::A);
        send(&mut w, [Event::Text("Sky".into())]);
        match elsewhere {
            "a cel" => press(&mut w, "Layer 1, frame 1"),
            "the canvas" => click(&mut w, 2, 2),
            label => press(&mut w, label),
        }
        let name = &w.state().editor.session.doc().layers()[0].name;
        assert_eq!(name, "Sky", "after a click on {elsewhere}");
    }
}

#[test]
fn picked_frames_hold_through_other_edits() {
    let mut w = window();
    for _ in 1..6 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    pick(&mut w, 2, 5);
    press(&mut w, "Layer 1 visible");
    assert_eq!(picked(&w), [1, 2, 3, 4], "hiding a layer");
    press(&mut w, "Layer 1 visible");
    click(&mut w, 2, 2);
    assert_eq!(picked(&w), [1, 2, 3, 4], "drawing on the canvas");
    w.state_mut().editor.session.undo();
    w.run();
    assert_eq!(picked(&w), [frame(&w)], "an undo");
}

#[test]
fn a_click_in_the_empty_corner_reaches_nothing_under_it() {
    let mut w = window();
    for _ in 1..100 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    press(&mut w, "Last frame");
    let icon = w.get_by_label("Move layer down").rect();
    let empty = pos2(icon.right() + 20.0, icon.center().y);
    send(
        &mut w,
        [
            Event::PointerMoved(empty),
            button(empty, PointerButton::Primary, true),
            button(empty, PointerButton::Primary, false),
        ],
    );
    assert_eq!(frame(&w), 99);
}

#[test]
fn an_undo_during_a_drag_drops_nothing() {
    let mut w = window();
    press(&mut w, "Add layer");
    let from = w.get_by_label("Layer 2").rect().center();
    let to = w.get_by_label("Layer 1").rect().center() + vec2(0.0, 10.0);
    let mut events = vec![
        Event::PointerMoved(from),
        button(from, PointerButton::Primary, true),
    ];
    for step in 1..=6 {
        events.push(Event::PointerMoved(
            from + (to - from) * (step as f32 / 6.0),
        ));
    }
    send(&mut w, events);
    w.state_mut().editor.session.undo();
    w.run();
    let before = w.state().editor.session.doc().clone();
    send(&mut w, [button(to, PointerButton::Primary, false)]);
    assert_eq!(w.state().editor.session.doc(), &before);
}

/// Two clicks in a row on the widget named `label`, one frame each: a double-click. Time
/// passes first: egui counts a click within 0.6 s of the one before last as a triple click, so
/// a button pressed just before would turn the double-click into one.
fn double_click(w: &mut Window, label: &str) {
    for _ in 0..40 {
        w.step();
    }
    let pos = w.get_by_label(label).rect().center();
    send(
        w,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

/// The widget named `label` is drawn as holding something: a cel with a drawing.
fn mark(w: &Window, label: &str) -> String {
    w.get_by_label(label)
        .accesskit_node()
        .value()
        .unwrap_or_default()
}

#[test]
fn the_grid_marks_drawn_cels_and_names_each_one() {
    let mut w = window();
    click(&mut w, 1, 1);
    assert_eq!(mark(&w, "Layer 1, frame 1"), "drawn");
    assert_eq!(
        w.get_by_label("Layer 1, frame 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::True),
        "the current cel"
    );
    press(&mut w, "Add frame");
    assert_eq!(mark(&w, "Layer 1, frame 2"), "empty");
    assert_eq!(
        w.get_by_label("Layer 1, frame 1")
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn a_double_click_renames_a_layer_in_place() {
    let mut w = window();
    let name = |w: &Window| w.state().editor.session.doc().layers()[0].name.clone();
    double_click(&mut w, "Layer 1");
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("Sky".into())]);
    w.key_press(Key::Enter);
    w.run();
    assert_eq!(name(&w), "Sky");
    assert!(
        w.query_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some("Sky"))
            .is_none(),
        "the field closes"
    );
    double_click(&mut w, "Sky");
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("Sea".into())]);
    w.key_press(Key::Escape);
    w.run();
    assert_eq!(name(&w), "Sky", "Esc cancels");
    double_click(&mut w, "Sky");
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    w.key_press(Key::Backspace);
    w.key_press(Key::Enter);
    w.run();
    assert_eq!(name(&w), "Sky", "an empty name is refused");
}

#[test]
fn the_eye_and_the_lock_leave_the_current_layer_alone() {
    let mut w = window();
    press(&mut w, "Add layer");
    press(&mut w, "Layer 1 visible");
    let session = &w.state().editor.session;
    assert!(!session.doc().layers()[0].visible);
    assert_eq!(session.layer(), 1);
    press(&mut w, "Layer 1 locked");
    assert!(w.state().editor.session.doc().layers()[0].locked);
    assert_eq!(w.state().editor.session.layer(), 1);
    assert!(
        !w.get_by_label("Delete layer")
            .accesskit_node()
            .is_disabled()
    );
    press(&mut w, "Layer 2 locked");
    assert!(
        w.get_by_label("Delete layer")
            .accesskit_node()
            .is_disabled(),
        "a locked current layer cannot be deleted"
    );
}

#[test]
fn shift_click_selects_frames_in_a_row() {
    let mut w = window();
    for _ in 1..10 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    press(&mut w, "Frame 3");
    let shift_click = |w: &mut Window, label: &str| {
        w.get_by_label(label).click_modifiers(Modifiers::SHIFT);
        w.run();
    };
    shift_click(&mut w, "Frame 8");
    let selected = |w: &Window| {
        let session = &w.state().editor.session;
        w.state().panels.animation.selection.frames(
            session.frame(),
            session.frames_revision(),
            session.doc().frames().len(),
        )
    };
    assert_eq!(selected(&w), [2, 3, 4, 5, 6, 7]);
    assert_eq!(frame(&w), 7);
    shift_click(&mut w, "Frame 6");
    assert_eq!(selected(&w), [2, 3, 4, 5], "the start stays where it was");
    press(&mut w, "Frame 9");
    assert_eq!(selected(&w), [8]);
}

#[test]
fn undo_after_a_group_action_leaves_a_single_valid_frame() {
    let mut w = window();
    for _ in 1..6 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    press(&mut w, "Frame 3");
    w.get_by_label("Frame 5").click_modifiers(Modifiers::SHIFT);
    w.run();
    w.state_mut()
        .editor
        .session
        .duplicate_frames(2..=4)
        .unwrap();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    let session = &w.state().editor.session;
    assert_eq!(session.doc().frames().len(), 6);
    let current = session.frame();
    assert!(current < 6);
    assert_eq!(
        w.state().panels.animation.selection.frames(
            current,
            session.frames_revision(),
            session.doc().frames().len()
        ),
        [current]
    );
}

#[test]
fn a_thousand_frames_build_only_the_visible_columns() {
    let mut doc = asciitect_app::editor::Editor::blank(24, 14)
        .unwrap()
        .session
        .into_document();
    for _ in 1..1000 {
        doc.add_frame(100);
    }
    for l in 1..10 {
        doc.add_layer(&format!("Layer {}", l + 1));
    }
    let mut app = App::new();
    app.editor = asciitect_app::editor::Editor::new(doc);
    let mut w = window_of(app);
    let headers = |w: &Window| {
        w.query_all(By::new())
            .filter(|node| {
                node.accesskit_node().label().is_some_and(|label| {
                    label
                        .strip_prefix("Frame ")
                        .is_some_and(|n| n.parse::<usize>().is_ok())
                })
            })
            .count()
    };
    assert!(headers(&w) < 60, "{} headers built", headers(&w));
    press(&mut w, "Last frame");
    assert!(
        w.query_by_label("Frame 1000").is_some(),
        "the last frame is brought into view"
    );
    assert!(w.query_by_label("Frame 1").is_none());
    assert!(headers(&w) < 60);
}

#[test]
fn a_thousand_frame_block_on_every_layer_builds_only_the_visible_columns() {
    let mut doc = asciitect_app::editor::Editor::blank(24, 14)
        .unwrap()
        .session
        .into_document();
    for _ in 1..1000 {
        doc.add_frame(100);
    }
    for l in 1..10 {
        doc.add_layer(&format!("Layer {}", l + 1));
    }
    let mut app = App::new();
    app.editor = asciitect_app::editor::Editor::new(doc);
    for layer in 0..10 {
        let span = asciitect_core::Span {
            start: 0,
            len: 1000,
        };
        assert!(app.editor.session.resize_block(layer, 0, span));
        assert_eq!(app.editor.session.block(layer, 999), Some(span));
    }
    let mut w = window_of(app);
    let headers = |w: &Window| {
        w.query_all(By::new())
            .filter(|node| {
                node.accesskit_node().label().is_some_and(|label| {
                    label
                        .strip_prefix("Frame ")
                        .is_some_and(|n| n.parse::<usize>().is_ok())
                })
            })
            .count()
    };
    assert!(headers(&w) < 60, "{} headers built", headers(&w));
    press(&mut w, "Last frame");
    assert!(
        w.query_by_label("Frame 1000").is_some(),
        "the last frame is brought into view"
    );
    assert!(w.query_by_label("Frame 1").is_none());
    assert!(headers(&w) < 60);
}

#[test]
fn timeline_is_usable_at_the_minimum_window_size() {
    let w = window_sized(App::new(), vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let canvas = w.get_by_label("Canvas").rect();
    assert!(canvas.height() >= 95.0, "{canvas:?}");
    let middle = w.get_by_label("Play").rect().center().y;
    for label in BAR {
        let rect = w.get_by_label(label).rect();
        assert!(
            rect.right() <= MIN_WINDOW[0] && rect.bottom() <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
        assert_eq!(rect.center().y, middle, "{label} on the row of Play");
    }
    let rect = w.get_by_label("Add layer").rect();
    assert!(rect.right() <= MIN_WINDOW[0] && rect.bottom() <= MIN_WINDOW[1]);
    let pixels = w.get_by_label("Glyph pixels").rect();
    assert!(pixels.bottom() <= MIN_WINDOW[1], "glyph editor: {pixels:?}");
}

/// The buttons of the bar of the timeline, from left to right.
const BAR: [&str; 13] = [
    "First frame",
    "Previous frame",
    "Play",
    "Next frame",
    "Last frame",
    "Loop playback",
    "Onion skin",
    "Onion skin settings",
    "Add frame",
    "Duplicate frame",
    "Delete frame",
    "Move frame left",
    "Move frame right",
];

#[test]
fn the_bar_of_the_timeline_stands_on_one_center_line() {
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
        (Role::Button, "Next frame"),
        (Role::Button, "Onion skin"),
        (Role::SpinButton, "100 ms"),
        (Role::Button, "Move frame right"),
    ] {
        let y = middle(role, text);
        assert!(
            (y - play).abs() < 0.5,
            "{text} centered at {y}, Play at {play}"
        );
    }
}

#[test]
fn play_and_pause_share_one_button() {
    let mut w = window();
    press(&mut w, "Add frame");
    let play = w.get_by_label("Play").rect();
    press(&mut w, "Play");
    assert_eq!(w.get_by_label("Pause").rect(), play);
}

#[test]
fn first_and_last_frame_go_to_the_ends() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Add frame");
    press(&mut w, "Frame 2");
    press(&mut w, "Last frame");
    assert_eq!(frame(&w), 2);
    press(&mut w, "First frame");
    assert_eq!(frame(&w), 0);
}

/// Picks frames `from` to `to`, numbered from 1, as a click then a Shift + click do.
fn pick(w: &mut Window, from: usize, to: usize) {
    press(w, &format!("Frame {from}"));
    w.get_by_label(&format!("Frame {to}"))
        .click_modifiers(Modifiers::SHIFT);
    w.run();
}

/// Adds frame `number`, numbered from 1, to the frames picked, or takes it out, as Ctrl + click
/// does.
fn ctrl_pick(w: &mut Window, number: usize) {
    w.get_by_label(&format!("Frame {number}"))
        .click_modifiers(Modifiers::COMMAND);
    w.run();
}

fn picked(w: &Window) -> Vec<usize> {
    let session = &w.state().editor.session;
    w.state().panels.animation.selection.frames(
        session.frame(),
        session.frames_revision(),
        session.doc().frames().len(),
    )
}

#[test]
fn a_new_duration_applies_to_every_selected_frame() {
    let mut w = window();
    for _ in 1..4 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    pick(&mut w, 2, 3);
    w.get_by_value("100 ms").click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("250".into())]);
    w.key_press(Key::Enter);
    w.run();
    let durations = |w: &Window| -> Vec<u32> {
        let doc = w.state().editor.session.doc();
        doc.frames().iter().map(|f| f.duration_ms).collect()
    };
    assert_eq!(durations(&w), [100, 250, 250, 100]);
    assert!(w.query_by_value("250 ms").is_some());
    assert!(
        w.query_by_label("4 fps").is_none(),
        "one unit: no rate beside the milliseconds"
    );
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(durations(&w), [100; 4], "one undo for the group");
}

#[test]
fn group_actions_follow_the_selection() {
    let mut w = window();
    for _ in 1..6 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    let count = |w: &Window| w.state().editor.session.doc().frames().len();
    pick(&mut w, 2, 3);
    press(&mut w, "Duplicate frame");
    assert_eq!(count(&w), 8);
    assert_eq!(picked(&w), [3, 4]);
    assert_eq!(frame(&w), 3);
    press(&mut w, "Move frame left");
    assert_eq!(
        picked(&w),
        [2, 3],
        "the group moved together and stays picked"
    );
    press(&mut w, "Delete frame");
    assert_eq!(count(&w), 6);
    assert_eq!(picked(&w), [frame(&w)]);
}

#[test]
fn one_frame_greys_what_cannot_be_done() {
    let mut w = window();
    for label in ["Delete frame", "Move frame left", "Move frame right"] {
        assert!(
            w.get_by_label(label).accesskit_node().is_disabled(),
            "{label}"
        );
    }
    for label in ["First frame", "Last frame", "Previous frame", "Next frame"] {
        press(&mut w, label);
        assert_eq!(frame(&w), 0, "{label}");
    }
    pick(&mut w, 1, 1);
    assert!(
        w.get_by_label("Delete frame")
            .accesskit_node()
            .is_disabled()
    );
}

#[test]
fn the_onion_settings_change_the_canvas_at_once() {
    let mut w = window();
    press(&mut w, "Onion skin settings");
    let before = w.get_by_label("Onion frames before");
    before.click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("2".into())]);
    w.key_press(Key::Enter);
    w.run();
    let span = w.state().panels.animation.onion_span;
    assert_eq!((span.before, span.after), (2, 1));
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
    press(&mut w, "Frame 1");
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
    press(&mut w, "Frame 1");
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
fn previous_and_next_frame_stop_at_the_ends_of_the_animation() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Add frame");
    assert_eq!(frame(&w), 2);
    w.state_mut().perform(Action::NextFrame);
    w.run();
    assert_eq!(frame(&w), 2, "after the last comes nothing");
    press(&mut w, "Previous frame");
    press(&mut w, "Previous frame");
    assert_eq!(frame(&w), 0);
    w.state_mut().perform(Action::PreviousFrame);
    w.run();
    assert_eq!(frame(&w), 0, "before the first comes nothing");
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
    press(&mut w, "Move layer down");
    assert_eq!(names(&w), ["Layer 2", "Layer 1"]);
    assert_eq!(layer(&w), 0, "the moved layer stays the edited one");
    press(&mut w, "Move layer up");
    assert_eq!(names(&w), ["Layer 1", "Layer 2"]);
    assert_eq!(layer(&w), 1);
    press(&mut w, "Layer 1");
    assert_eq!(layer(&w), 0);
    press(&mut w, "Add frame");
    press(&mut w, "Layer 2, frame 1");
    assert_eq!((layer(&w), frame(&w)), (1, 0));
}

#[test]
fn drawing_while_a_layer_is_renamed_closes_the_name_field() {
    let mut w = window();
    let field = |w: &Window| {
        w.query_by(|node| {
            node.role() == Role::TextInput && node.value().as_deref() == Some("Layer 1")
        })
        .is_some()
    };
    double_click(&mut w, "Layer 1");
    assert!(field(&w));
    click(&mut w, 2, 2);
    assert!(!field(&w));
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
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(w.state().editor.session.doc().frames()[0].duration_ms, 100);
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

/// The menu entry named `label`: the menu's own button, wider than the icon of the same name.
fn menu_entry(w: &mut Window, label: &str) {
    let entry = w
        .query_all_by_label(label)
        .find(|node| node.rect().width() > 40.0)
        .unwrap_or_else(|| panic!("no menu entry {label}"));
    entry.click();
    w.run();
}

#[test]
fn a_right_click_on_a_frame_offers_its_actions() {
    let mut w = window();
    press(&mut w, "Add frame");
    press(&mut w, "Frame 1");
    w.get_by_label("Frame 2").click_secondary();
    w.run();
    assert_eq!(frame(&w), 1, "the frame clicked becomes current");
    menu_entry(&mut w, "Duplicate frame");
    assert_eq!(w.state().editor.session.doc().frames().len(), 3);
    assert_eq!(frame(&w), 2);
}

#[test]
fn a_right_click_on_a_layer_offers_rename() {
    let mut w = window();
    press(&mut w, "Add layer");
    w.get_by_label("Layer 1").click_secondary();
    w.run();
    assert_eq!(w.state().editor.session.layer(), 0);
    menu_entry(&mut w, "Rename layer");
    assert!(
        w.query_by(
            |node| node.role() == Role::TextInput && node.value().as_deref() == Some("Layer 1")
        )
        .is_some()
    );
}

/// A window with one frame per duration, in order: the durations tell the frames apart.
fn frames_lasting(durations: &[u32]) -> Window {
    let mut w = window();
    for _ in 1..durations.len() {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    for (f, ms) in durations.iter().enumerate() {
        w.state_mut().editor.session.set_frame(f);
        w.state_mut().editor.session.set_frame_duration(*ms);
    }
    w.state_mut().editor.session.set_frame(0);
    w.run();
    w
}

fn durations(w: &Window) -> Vec<u32> {
    let doc = w.state().editor.session.doc();
    doc.frames().iter().map(|f| f.duration_ms).collect()
}

/// Presses on `from`, moves in small steps to `to`, then releases, one event a frame.
fn drag_to(w: &mut Window, from: Pos2, to: Pos2) {
    let mut events = vec![
        Event::PointerMoved(from),
        button(from, PointerButton::Primary, true),
    ];
    for step in 1..=8 {
        events.push(Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        ));
    }
    events.push(button(to, PointerButton::Primary, false));
    send(w, events);
}

/// A point in the right half of the widget named `label`.
fn right_half(w: &Window, label: &str) -> Pos2 {
    let rect = w.get_by_label(label).rect();
    pos2(rect.right() - rect.width() / 4.0, rect.center().y)
}

#[test]
fn dragging_a_frame_moves_it() {
    let mut w = frames_lasting(&[100, 200, 300, 400]);
    let from = w.get_by_label("Frame 1").rect().center();
    let to = right_half(&w, "Frame 3");
    drag_to(&mut w, from, to);
    assert_eq!(durations(&w), [200, 300, 100, 400]);
    assert_eq!(frame(&w), 2, "the frame dragged stays current");
    w.state_mut().editor.session.undo();
    assert_eq!(durations(&w), [100, 200, 300, 400]);
}

#[test]
fn dragging_a_picked_frame_moves_the_group() {
    let mut w = frames_lasting(&[100, 200, 300, 400, 500, 600]);
    pick(&mut w, 2, 3);
    let from = w.get_by_label("Frame 2").rect().center();
    let to = right_half(&w, "Frame 5");
    drag_to(&mut w, from, to);
    assert_eq!(durations(&w), [100, 400, 500, 200, 300, 600]);
}

#[test]
fn dragging_a_layer_moves_it() {
    let mut w = window();
    press(&mut w, "Add layer");
    press(&mut w, "Add layer");
    let from = w.get_by_label("Layer 3").rect().center();
    let bottom = w.get_by_label("Layer 1").rect();
    let to = pos2(bottom.center().x, bottom.bottom() - bottom.height() / 4.0);
    drag_to(&mut w, from, to);
    let names: Vec<String> = w
        .state()
        .editor
        .session
        .doc()
        .layers()
        .iter()
        .map(|layer| layer.name.clone())
        .collect();
    assert_eq!(names, ["Layer 3", "Layer 1", "Layer 2"]);
}

#[test]
fn esc_cancels_a_drag() {
    let mut w = frames_lasting(&[100, 200, 300]);
    let from = w.get_by_label("Frame 1").rect().center();
    let to = right_half(&w, "Frame 3");
    let mut events = vec![
        Event::PointerMoved(from),
        button(from, PointerButton::Primary, true),
    ];
    for step in 1..=8 {
        events.push(Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        ));
    }
    send(&mut w, events);
    w.key_press(Key::Escape);
    send(&mut w, [button(to, PointerButton::Primary, false)]);
    assert_eq!(durations(&w), [100, 200, 300]);
}

/// Presses `pressed` on `from` and moves in small steps to `to`, without releasing.
fn hold_and_move(w: &mut Window, pressed: PointerButton, from: Pos2, to: Pos2) {
    let mut events = vec![Event::PointerMoved(from), button(from, pressed, true)];
    for step in 1..=8 {
        events.push(Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        ));
    }
    send(w, events);
}

#[test]
fn a_drag_of_frames_says_how_many_move_until_released() {
    let mut w = frames_lasting(&[100, 200, 300, 400, 500, 600]);
    pick(&mut w, 2, 3);
    let from = w.get_by_label("Frame 2").rect().center();
    let to = right_half(&w, "Frame 5");
    hold_and_move(&mut w, PointerButton::Primary, from, to);
    w.run();
    assert!(w.query_by_label("Moving 2 frames").is_some());
    send(&mut w, [button(to, PointerButton::Primary, false)]);
    w.run();
    assert!(w.query_by_label("Moving 2 frames").is_none());
    assert_eq!(durations(&w), [100, 400, 500, 200, 300, 600]);
}

#[test]
fn only_the_left_button_drags_a_frame_or_a_layer() {
    for (from, to) in [("Frame 1", "Frame 3"), ("Layer 2", "Layer 1")] {
        for pressed in [PointerButton::Secondary, PointerButton::Middle] {
            let mut w = frames_lasting(&[100, 200, 300]);
            press(&mut w, "Add layer");
            press(&mut w, "Frame 2");
            let before = w.state().editor.session.doc().clone();
            let (start, end) = (w.get_by_label(from).rect().center(), right_half(&w, to));
            hold_and_move(&mut w, pressed, start, end);
            assert!(
                !DragAndDrop::has_any_payload(&w.ctx),
                "{pressed:?} on {from} drags nothing"
            );
            assert_eq!(frame(&w), 1, "{pressed:?} on {from} leaves the frame");
            send(&mut w, [button(end, pressed, false)]);
            assert_eq!(w.state().editor.session.doc(), &before);
        }
        let mut w = frames_lasting(&[100, 200, 300]);
        press(&mut w, "Add layer");
        let (start, end) = (w.get_by_label(from).rect().center(), right_half(&w, to));
        hold_and_move(&mut w, PointerButton::Primary, start, end);
        assert!(
            DragAndDrop::has_any_payload(&w.ctx),
            "the left button drags {from}"
        );
    }
}

#[test]
fn a_name_field_scrolled_out_of_view_keeps_the_typed_name_and_closes() {
    let mut w = window();
    for _ in 1..10 {
        press(&mut w, "Add layer");
    }
    double_click(&mut w, "Layer 10");
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("Sky".into())]);
    assert!(name_field_shows(&w, "Sky"));
    let over = w.get_by_label("Layer 10, frame 1").rect().center();
    let wheel = |lines: f32| Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, lines),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    assert!(
        w.query_by_label("Layer 1").is_none(),
        "the bottom starts hidden"
    );
    send(&mut w, [Event::PointerMoved(over), wheel(-40.0)]);
    assert!(
        w.query_by_label("Layer 1").is_some(),
        "scrolled to the bottom"
    );
    assert!(w.query_by_label("Layer 10, frame 1").is_none());
    assert_eq!(w.state().editor.session.doc().layers()[9].name, "Sky");
    send(&mut w, [wheel(40.0)]);
    assert!(
        w.query_by_label("Sky").is_some(),
        "scrolled back to the top"
    );
    assert!(
        !name_field_shows(&w, "Sky"),
        "no field is left open without the keyboard"
    );
}

/// A layer's name field is open and holds `name`.
fn name_field_shows(w: &Window, name: &str) -> bool {
    w.query_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some(name))
        .is_some()
}

#[test]
fn a_drop_outside_the_grid_changes_nothing() {
    let mut w = frames_lasting(&[100, 200, 300]);
    let before = w.state().editor.session.doc().clone();
    let from = w.get_by_label("Frame 1").rect().center();
    let to = cell_center(&w, 2, 2);
    drag_to(&mut w, from, to);
    assert_eq!(w.state().editor.session.doc(), &before);
}

#[test]
fn the_help_lists_the_timeline_gestures() {
    let mut w = window();
    w.state_mut()
        .perform(asciitect_app::shortcuts::Action::Shortcuts);
    w.run();
    // The gestures are on the page behind the Mouse button.
    w.get_by_role_and_label(Role::Button, "Mouse").click();
    w.run();
    for (what, how) in asciitect_app::animation::GESTURES {
        let (what, how) = (what.to_string(), how.to_string());
        assert!(w.query_by_label(&what).is_some(), "{what}");
        assert!(w.query_by_label(&how).is_some(), "{how}");
    }
    assert!(w.query_by_label("Double-click its name").is_some());
}

/// A window whose first layer holds a drawing in its first frame, followed by `empty` empty
/// frames; the first frame is current.
fn a_drawing_then(empty: usize) -> Window {
    let mut w = window();
    click(&mut w, 1, 1);
    for _ in 0..empty {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.state_mut().editor.session.set_frame(0);
    w.run();
    w
}

/// The frames of the block that holds the first layer's drawing in `frame`.
fn block(w: &Window, frame: usize) -> Option<Span> {
    w.state().editor.session.block(0, frame)
}

fn center(w: &Window, label: &str) -> Pos2 {
    w.get_by_label(label).rect().center()
}

/// Gives the drawing of the first layer's first frame the frames `0..len`.
fn hold_first_drawing(w: &mut Window, len: usize) {
    assert!(
        w.state_mut()
            .editor
            .session
            .resize_block(0, 0, Span { start: 0, len })
    );
    w.run();
}

#[test]
fn dragging_the_edge_of_a_drawing_holds_it_over_frames() {
    let mut w = a_drawing_then(3);
    let first = w.get_by_label("Layer 1, frame 1").rect();
    let edge = pos2(first.right() - 2.0, first.center().y);
    send(&mut w, [Event::PointerMoved(edge)]);
    assert_eq!(
        w.output().platform_output.cursor_icon,
        CursorIcon::ResizeHorizontal,
        "the edge of a drawing can be pulled"
    );
    let points = [
        edge,
        center(&w, "Layer 1, frame 2"),
        center(&w, "Layer 1, frame 3"),
    ];
    drag_points(&mut w, &points);
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 3 }));
    assert_eq!(block(&w, 3), Some(Span { start: 3, len: 1 }));
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(
        block(&w, 0),
        Some(Span { start: 0, len: 1 }),
        "the whole pull is one undo step"
    );
}

/// A point 2 pt inside the `side` edge of the cel of the first layer in `frame`, counted from 1.
fn edge_of(w: &Window, frame: usize, right: bool) -> Pos2 {
    let rect = w.get_by_label(&format!("Layer 1, frame {frame}")).rect();
    let x = if right {
        rect.right() - 2.0
    } else {
        rect.left() + 2.0
    };
    pos2(x, rect.center().y)
}

#[test]
fn pulling_the_left_edge_holds_the_drawing_from_earlier() {
    let mut w = a_drawing_then(3);
    assert!(w.state_mut().editor.session.move_block(0, 0, 2, false));
    w.run();
    let (from, to) = (edge_of(&w, 3, false), center(&w, "Layer 1, frame 1"));
    drag_to(&mut w, from, to);
    assert_eq!(block(&w, 2), Some(Span { start: 0, len: 3 }));
    assert_eq!(block(&w, 3), Some(Span { start: 3, len: 1 }));
}

#[test]
fn pulling_an_edge_inward_shortens_the_block() {
    let mut w = a_drawing_then(2);
    hold_first_drawing(&mut w, 3);
    let (from, to) = (edge_of(&w, 3, true), center(&w, "Layer 1, frame 1"));
    drag_to(&mut w, from, to);
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 1 }));
    let doc = w.state().editor.session.doc();
    assert!(
        doc.cel(0, 1).unwrap().is_blank(),
        "the frames left are empty"
    );
    assert!(doc.cel(0, 2).unwrap().is_blank());
}

#[test]
fn a_pull_stops_before_another_drawing() {
    let mut w = a_drawing_then(3);
    assert!(w.state_mut().editor.session.move_block(0, 0, 3, true));
    w.run();
    let (from, to) = (edge_of(&w, 1, true), center(&w, "Layer 1, frame 4"));
    drag_to(&mut w, from, to);
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 3 }));
    assert_eq!(
        block(&w, 3),
        Some(Span { start: 3, len: 1 }),
        "the drawing in the way stays its own"
    );
}

#[test]
fn the_cel_menu_makes_a_frame_unique_and_extends_a_block() {
    let mut w = a_drawing_then(2);
    hold_first_drawing(&mut w, 3);
    w.get_by_label("Layer 1, frame 2").click_secondary();
    w.run();
    menu_entry(&mut w, "Make unique");
    for frame in 0..3 {
        assert_eq!(
            block(&w, frame),
            Some(Span {
                start: frame,
                len: 1
            })
        );
    }
    assert!(!w.state().editor.session.doc().cel(0, 1).unwrap().is_blank());
    w.get_by_label("Layer 1, frame 3").click_secondary();
    w.run();
    menu_entry(&mut w, "Extend");
    assert_eq!(
        w.state().editor.session.doc().frames().len(),
        4,
        "past the last frame, a frame is added"
    );
    assert_eq!(block(&w, 2), Some(Span { start: 2, len: 2 }));
}

#[test]
fn dragging_over_empty_cels_scrolls_the_grid() {
    let mut w = window();
    for _ in 1..60 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.state_mut().editor.session.set_frame(0);
    w.run();
    let from = center(&w, "Layer 1, frame 5");
    // A finger, as egui lets it drag the content of a scrolled area: the touch and the pointer
    // it moves, as a touch screen sends them.
    let touch = |phase: TouchPhase, pos: Pos2| Event::Touch {
        device_id: TouchDeviceId(0),
        id: TouchId(0),
        phase,
        pos,
        force: None,
    };
    let to = from - vec2(150.0, 0.0);
    let mut events = vec![
        touch(TouchPhase::Start, from),
        Event::PointerMoved(from),
        button(from, PointerButton::Primary, true),
    ];
    for step in 1..=8 {
        let at = from + (to - from) * (step as f32 / 8.0);
        events.push(touch(TouchPhase::Move, at));
        events.push(Event::PointerMoved(at));
    }
    events.push(touch(TouchPhase::End, to));
    events.push(button(to, PointerButton::Primary, false));
    send(&mut w, events);
    let now = w
        .query_by_label("Layer 1, frame 5")
        .map(|node| node.rect().center());
    assert!(
        now.is_none_or(|now| now.x < from.x - 100.0),
        "the grid followed the pointer: {now:?}"
    );
}

#[test]
fn the_cel_menu_splits_and_deletes_a_block() {
    let mut w = a_drawing_then(2);
    hold_first_drawing(&mut w, 3);
    w.get_by_label("Layer 1, frame 2").click_secondary();
    w.run();
    menu_entry(&mut w, "Split here");
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 1 }));
    assert_eq!(block(&w, 1), Some(Span { start: 1, len: 2 }));
    w.get_by_label("Layer 1, frame 2").click_secondary();
    w.run();
    menu_entry(&mut w, "Delete block");
    let doc = w.state().editor.session.doc();
    assert!(!doc.cel(0, 0).unwrap().is_blank(), "the first part stays");
    assert!(doc.cel(0, 1).unwrap().is_blank());
    assert!(doc.cel(0, 2).unwrap().is_blank());
    assert_eq!(block(&w, 1), Some(Span { start: 1, len: 1 }));
    w.get_by_label("Layer 1, frame 2").click_secondary();
    w.run();
    let greyed = |w: &Window, label: &str| {
        w.query_all_by_label(label)
            .find(|node| node.rect().width() > 40.0)
            .unwrap_or_else(|| panic!("no menu entry {label}"))
            .accesskit_node()
            .is_disabled()
    };
    for label in ["Split here", "Make unique", "Delete block"] {
        assert!(
            greyed(&w, label),
            "{label} has nothing to do on an empty frame"
        );
    }
    assert!(!greyed(&w, "Extend"));
}

#[test]
fn the_layer_menu_merges_identical_frames() {
    let mut w = a_drawing_then(0);
    w.state_mut().editor.session.insert_frame(true).unwrap();
    w.run();
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 1 }));
    w.get_by_label("Layer 1").click_secondary();
    w.run();
    menu_entry(&mut w, "Merge identical frames");
    assert_eq!(block(&w, 1), Some(Span { start: 0, len: 2 }));
    w.get_by_label("Layer 1").click_secondary();
    w.run();
    assert!(
        w.query_all_by_label("Merge identical frames")
            .find(|node| node.rect().width() > 40.0)
            .unwrap()
            .accesskit_node()
            .is_disabled(),
        "nothing is left to merge"
    );
}

#[test]
fn a_held_cel_tells_its_frames() {
    let mut w = a_drawing_then(2);
    hold_first_drawing(&mut w, 3);
    assert_eq!(mark(&w, "Layer 1, frame 2"), "held from frame 1 to 3");
    assert_eq!(mark(&w, "Layer 1, frame 1"), "held from frame 1 to 3");
}

#[test]
fn dragging_a_block_moves_it() {
    let mut w = a_drawing_then(4);
    hold_first_drawing(&mut w, 2);
    let (from, to) = (
        center(&w, "Layer 1, frame 1"),
        center(&w, "Layer 1, frame 3"),
    );
    drag_to(&mut w, from, to);
    assert_eq!(block(&w, 2), Some(Span { start: 2, len: 2 }));
    let doc = w.state().editor.session.doc();
    assert!(doc.cel(0, 0).unwrap().is_blank(), "the drawing left");
    assert!(!doc.cel(0, 2).unwrap().is_blank());
    w.state_mut().editor.session.undo();
    w.run();
    assert_eq!(block(&w, 0), Some(Span { start: 0, len: 2 }));
}

#[test]
fn alt_dragging_a_block_copies_it() {
    let mut w = a_drawing_then(4);
    hold_first_drawing(&mut w, 2);
    let (from, to) = (
        center(&w, "Layer 1, frame 1"),
        center(&w, "Layer 1, frame 4"),
    );
    let mut events = vec![
        Event::PointerMoved(from),
        button(from, PointerButton::Primary, true),
    ];
    for step in 1..=8 {
        events.push(Event::PointerMoved(
            from + (to - from) * (step as f32 / 8.0),
        ));
    }
    events.push(Event::ModifiersChanged(Modifiers::ALT));
    events.push(Event::PointerButton {
        pos: to,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::ALT,
    });
    events.push(Event::ModifiersChanged(Modifiers::NONE));
    send(&mut w, events);
    assert_eq!(
        block(&w, 0),
        Some(Span { start: 0, len: 2 }),
        "the block stays"
    );
    assert_eq!(
        block(&w, 3),
        Some(Span { start: 3, len: 2 }),
        "a copy lands"
    );
    let doc = w.state().editor.session.doc();
    assert_eq!(doc.cel(0, 3), doc.cel(0, 0));
}

/// A window of `frames` frames whose first layer's position has a key at each of `keys`, the
/// key at frame `f` holding `(f + 1, 0)`; the first frame is current.
fn keyed(frames: usize, keys: &[usize]) -> Window {
    let mut w = window();
    let session = &mut w.state_mut().editor.session;
    for _ in 1..frames {
        session.insert_frame(false).unwrap();
    }
    for &f in keys {
        session.set_frame(f);
        session.set_animated(Property::Position, true).unwrap();
        let value = Value::Point((f as i32 + 1, 0));
        session.set_value(Property::Position, value).unwrap();
    }
    session.set_frame(0);
    w.run();
    w
}

/// The frames where the position of `layer` has a key.
fn key_frames(w: &Window, layer: usize) -> Vec<usize> {
    let doc = w.state().editor.session.doc();
    let motion = &doc.layers()[layer].motion;
    (0..doc.frames().len())
        .filter(|&f| motion.key(Property::Position, f).is_some())
        .collect()
}

#[test]
fn the_triangle_unfolds_four_tracks() {
    // A timeline tall enough for two layers and four tracks.
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    press(&mut w, "Add layer");
    assert!(w.query_by_label("Layer 1, Position").is_none());
    press(&mut w, "Layer 1 tracks");
    let name = w.get_by_role_and_label(Role::Button, "Layer 1").rect();
    let mut above = name;
    for track in ["Position", "Anchor", "Scale", "Rotation"] {
        let rect = w.get_by_label(&format!("Layer 1, {track}")).rect();
        assert!(
            rect.top() >= above.bottom() - 0.5 && rect.top() < above.bottom() + 40.0,
            "{track} {rect:?} right under {above:?}"
        );
        assert!(
            rect.left() >= name.left() - 0.5,
            "{track} is indented as far as the name"
        );
        above = rect;
    }
    let top = w.get_by_role_and_label(Role::Button, "Layer 2").rect();
    assert!(
        top.bottom() <= name.top() + 0.5,
        "the row above stays above"
    );
    press(&mut w, "Layer 1 tracks");
    assert!(
        w.query_by_label("Layer 1, Position").is_none(),
        "folded again"
    );
}

#[test]
fn a_key_shows_as_a_diamond_on_its_frame() {
    let mut w = keyed(3, &[1]);
    press(&mut w, "Layer 1 tracks");
    assert!(w.query_by_label("Layer 1, Position key, frame 1").is_none());
    assert!(w.query_by_label("Layer 1, Position, frame 1").is_some());
    assert!(w.query_by_label("Layer 1, Anchor, frame 2").is_some());
    let column = w.get_by_label("Frame 2").rect();
    let diamond = w.get_by_label("Layer 1, Position key, frame 2");
    assert!(column.x_range().contains(diamond.rect().center().x));
    assert_eq!(
        diamond.accesskit_node().toggled(),
        Some(Toggled::False),
        "hollow away from the current frame"
    );
    assert_eq!(diamond.accesskit_node().value().as_deref(), Some("Linear"));
    diamond.click();
    w.run();
    assert_eq!(frame(&w), 1, "a click makes its frame current");
    let diamond = w.get_by_label("Layer 1, Position key, frame 2");
    assert_eq!(
        diamond.accesskit_node().toggled(),
        Some(Toggled::True),
        "filled on the current frame"
    );
}

#[test]
fn dragging_a_diamond_moves_the_key_and_stops_at_the_next() {
    let mut w = keyed(6, &[0, 3]);
    press(&mut w, "Layer 1 tracks");
    let from = center(&w, "Layer 1, Position key, frame 1");
    let to = pos2(center(&w, "Frame 6").x, from.y);
    drag_to(&mut w, from, to);
    assert_eq!(
        key_frames(&w, 0),
        [2, 3],
        "it stops next to the key it reaches"
    );
    let motion = &w.state().editor.session.doc().layers()[0].motion;
    assert_eq!(
        motion.key(Property::Position, 2).map(|key| key.value),
        Some(Value::Point((1, 0))),
        "the key keeps its value"
    );
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(key_frames(&w, 0), [0, 3], "the whole drag is one undo step");
}

#[test]
fn the_curve_menu_sets_the_ease() {
    let mut w = keyed(2, &[0]);
    press(&mut w, "Layer 1 tracks");
    w.get_by_label("Layer 1, Position key, frame 1")
        .click_secondary();
    w.run();
    for curve in ["Linear", "Ease in", "Ease out", "Ease in-out", "Hold"] {
        assert!(query_menu_entry(&w, curve).is_some(), "{curve}");
    }
    menu_entry(&mut w, "Ease out");
    let motion = &w.state().editor.session.doc().layers()[0].motion;
    let ease = motion.key(Property::Position, 0).map(|key| key.ease);
    assert_eq!(ease, Some(Ease::EASE_OUT));
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    let motion = &w.state().editor.session.doc().layers()[0].motion;
    let ease = motion.key(Property::Position, 0).map(|key| key.ease);
    assert_eq!(ease, Some(Ease::LINEAR), "one undo step");
}

/// Copies the position key of the first layer at frame 1, its tracks unfolded then folded.
fn copy_first_key(w: &mut Window) {
    press(w, "Layer 1 tracks");
    w.get_by_label("Layer 1, Position key, frame 1")
        .click_secondary();
    w.run();
    menu_entry(w, "Copy key");
    press(w, "Layer 1 tracks");
}

#[test]
fn copy_then_paste_key_on_another_layer() {
    let mut w = keyed(3, &[0]);
    let session = &mut w.state_mut().editor.session;
    session
        .set_ease(0, Property::Position, 0, Ease::EASE_IN)
        .unwrap();
    session.insert_layer().unwrap();
    w.run();
    copy_first_key(&mut w);
    press(&mut w, "Layer 2 tracks");
    w.get_by_label("Layer 2, Scale, frame 3").click_secondary();
    w.run();
    let session = &w.state().editor.session;
    assert_eq!((session.layer(), session.frame()), (1, 2));
    menu_entry(&mut w, "Paste key");
    let motion = &w.state().editor.session.doc().layers()[1].motion;
    assert_eq!(
        motion.key(Property::Position, 2),
        Some(MotionKey {
            frame: 2,
            value: Value::Point((1, 0)),
            ease: Ease::EASE_IN
        }),
        "the same property, at the frame clicked"
    );
    assert!(w.query_by_label("Layer 2, Position key, frame 3").is_some());
}

#[test]
fn pasting_on_a_locked_layer_is_refused() {
    let mut w = keyed(2, &[0]);
    w.state_mut().editor.session.insert_layer().unwrap();
    w.run();
    copy_first_key(&mut w);
    press(&mut w, "Layer 2 locked");
    assert!(w.state().editor.session.doc().layers()[1].locked);
    press(&mut w, "Layer 2 tracks");
    w.get_by_label("Layer 2, Position, frame 2")
        .click_secondary();
    w.run();
    let paste = query_menu_entry(&w, "Paste key").expect("the entry is there");
    assert!(paste.accesskit_node().is_disabled(), "greyed");
    paste.click();
    w.run();
    let session = &mut w.state_mut().editor.session;
    assert!(session.doc().layers()[1].motion.is_neutral());
    session.undo();
    assert!(
        !session.doc().layers()[1].locked,
        "the lock is the last step: nothing was recorded after it"
    );
}

#[test]
fn a_thousand_frames_with_tracks_unfolded_on_every_layer_build_only_the_visible_columns() {
    let mut doc = asciitect_app::editor::Editor::blank(24, 14)
        .unwrap()
        .session
        .into_document();
    for _ in 1..1000 {
        doc.add_frame(100);
    }
    for l in 1..10 {
        doc.add_layer(&format!("Layer {}", l + 1));
    }
    let mut app = App::new();
    app.editor = asciitect_app::editor::Editor::new(doc);
    let session = &mut app.editor.session;
    for layer in 0..10 {
        session.set_layer(layer);
        for f in (0..1000).step_by(9).chain([999]) {
            session.set_frame(f);
            session.set_animated(Property::Position, true).unwrap();
            let value = Value::Point((f as i32 % 7, 0));
            session.set_value(Property::Position, value).unwrap();
        }
        app.panels.animation.unfold(layer);
    }
    app.editor.session.set_frame(0);
    let mut w = window_of(app);
    let built = |w: &Window| {
        w.query_all(By::new())
            .filter(|node| {
                node.accesskit_node()
                    .label()
                    .is_some_and(|label| label.starts_with("Layer ") && label.contains(", frame "))
            })
            .count()
    };
    assert!(
        w.query_by_label("Layer 10, Position key, frame 1")
            .is_some(),
        "the tracks are unfolded"
    );
    assert!(built(&w) < 400, "{} cels built", built(&w));
    press(&mut w, "Last frame");
    assert!(
        w.query_by_label("Layer 10, Position key, frame 1000")
            .is_some(),
        "the last frame is brought into view"
    );
    assert!(
        w.query_by_label("Layer 10, Position key, frame 1")
            .is_none()
    );
    assert!(built(&w) < 400, "{} cels built", built(&w));
}

#[test]
fn undoing_a_key_edit_unfolds_its_track() {
    let mut w = keyed(2, &[0]);
    assert!(w.query_by_label("Layer 1, Position key, frame 1").is_none());
    let session = &mut w.state_mut().editor.session;
    session
        .set_ease(0, Property::Position, 0, Ease::Hold)
        .unwrap();
    session.undo();
    w.run();
    assert!(
        w.query_by_label("Layer 1, Position key, frame 1").is_some(),
        "the track the undo went back to is unfolded"
    );
}

#[test]
fn the_tracks_of_a_layer_stay_open_when_it_moves_or_a_neighbour_goes() {
    // The rows are named by their place, bottom first: "Layer 1" is the bottom row.
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    press(&mut w, "Add layer");
    press(&mut w, "Layer 1 tracks");
    let open = |w: &Window, row: usize| {
        w.query_by_label(&format!("Layer {row}, Position"))
            .is_some()
    };
    assert!(open(&w, 1) && !open(&w, 2));
    w.state_mut().editor.session.set_layer(0);
    press(&mut w, "Move layer up");
    assert_eq!(w.state().editor.session.layer(), 1);
    assert!(open(&w, 2), "the moved layer keeps its tracks open");
    assert!(!open(&w, 1), "the neighbour stays folded");
    w.state_mut().editor.session.set_layer(0);
    press(&mut w, "Delete layer");
    assert_eq!(w.state().editor.session.doc().layers().len(), 1);
    assert!(open(&w, 1), "still open once the layer under it is gone");
    press(&mut w, "Add layer");
    assert!(
        open(&w, 1) && !open(&w, 2),
        "a layer added above stays folded"
    );
}

#[test]
fn a_dragged_key_ignores_the_pointer_over_the_layer_names() {
    let mut w = keyed(6, &[3]);
    press(&mut w, "Layer 1 tracks");
    let from = center(&w, "Layer 1, Position key, frame 4");
    send(
        &mut w,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
        ],
    );
    let nudged = from + vec2(0.0, 8.0);
    send(&mut w, [Event::PointerMoved(nudged)]);
    send(&mut w, [Event::PointerMoved(nudged)]);
    assert_eq!(key_frames(&w, 0), [3], "the key has not left its column");
    let names = pos2(
        w.get_by_role_and_label(Role::Button, "Layer 1")
            .rect()
            .center()
            .x,
        from.y,
    );
    send(&mut w, [Event::PointerMoved(names)]);
    send(&mut w, [button(names, PointerButton::Primary, false)]);
    assert_eq!(key_frames(&w, 0), [3], "the names column is not frame 1");
}

#[test]
fn a_layer_is_grouped_folded_and_ungrouped_from_its_menu() {
    let mut w = window();
    press(&mut w, "Add layer");
    w.get_by_label("Layer 1").click_secondary();
    w.run();
    menu_entry(&mut w, "Group layer");
    let doc = w.state().editor.session.doc();
    assert_eq!(doc.layers().len(), 3);
    assert_eq!(doc.content(1), 0..1, "the new group holds Layer 1");
    assert_eq!(
        w.state().editor.session.layer(),
        1,
        "the group becomes current"
    );
    // Its triangle hides the row of what it holds, and shows it again.
    w.get_by_label("Layer 2 content").click();
    w.run();
    assert!(w.query_by_label("Layer 1").is_none());
    assert!(
        w.state().editor.session.doc().layers()[1]
            .group
            .is_some_and(|g| !g.open)
    );
    w.get_by_label("Layer 2 content").click();
    w.run();
    assert!(w.query_by_label("Layer 1").is_some());
    // The group in solo shows what it holds: that row is not dimmed, but the top one is.
    w.get_by_label("Layer 2 solo").click();
    w.run();
    assert_eq!(w.state().editor.session.solo(), Some(1));
    w.get_by_label("Layer 2 solo").click();
    w.run();
    // Taken apart from its menu, in one undo step.
    w.get_by_label("Group 3").click_secondary();
    w.run();
    menu_entry(&mut w, "Ungroup");
    let doc = w.state().editor.session.doc();
    assert_eq!(doc.layers().len(), 2);
    assert!(
        doc.layers()
            .iter()
            .all(|l| l.group.is_none() && l.depth == 0)
    );
    w.state_mut().editor.session.undo();
    w.run();
    assert_eq!(w.state().editor.session.doc().content(1), 0..1);
}

#[test]
fn a_layer_dragged_under_a_group_row_enters_the_group() {
    let mut w = window();
    press(&mut w, "Add layer");
    w.state_mut().editor.session.group_layer().unwrap();
    w.run();
    // Layer 1 at the bottom, Layer 2 in Group 3 above it.
    let from = w.get_by_label("Layer 1").rect().center();
    let inner = w.get_by_label("Layer 2").rect();
    drag_to(
        &mut w,
        from,
        Pos2::new(inner.left() + 4.0, inner.top() - 4.0),
    );
    let doc = w.state().editor.session.doc();
    let names: Vec<&str> = doc.layers().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Layer 2", "Layer 1", "Group 3"]);
    assert_eq!(doc.content(2), 0..2, "both layers in the group");
    // Dragged back out, far left, under the group: the top level again.
    let from = w.get_by_label("Layer 1").rect().center();
    let below = w.get_by_label("Layer 2").rect();
    let left = w.get_by_label("Group 3").rect().left() - 40.0;
    drag_to(&mut w, from, Pos2::new(left, below.bottom() + 6.0));
    let doc = w.state().editor.session.doc();
    assert_eq!(doc.layers()[0].name, "Layer 1");
    assert_eq!(doc.layers()[0].depth, 0);
}

/// The name of the track of setting `param` of Hue / Saturation on the first layer, with `rest`
/// after it (" key, frame 2", ", frame 3").
fn hue_track(param: &str, rest: &str) -> String {
    format!("Layer 1, Hue / Saturation: {param}{rest}")
}

/// A window of `frames` frames, a timeline tall enough for every track, whose first layer holds
/// Hue / Saturation with its hue animated, a key at each of `keys` holding `10 * (f + 1)`; its
/// tracks are unfolded and the first frame is current.
fn hue_keyed(frames: usize, keys: &[usize]) -> Window {
    use asciitect_core::effects::{Effect, ParamValue};
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    let session = &mut w.state_mut().editor.session;
    for _ in 1..frames {
        session.insert_frame(false).unwrap();
    }
    session.add_effect(Effect::Hue).unwrap();
    for &f in keys {
        session.set_frame(f);
        session.set_effect_param_animated(0, 0, true).unwrap();
        let value = ParamValue::Number(10 * (f as i32 + 1));
        session.set_effect_param(0, 0, value).unwrap();
    }
    session.set_frame(0);
    w.run();
    press(&mut w, "Layer 1 tracks");
    w
}

/// The frames where setting `param` of the first effect of the first layer has a key.
fn effect_key_frames(w: &Window, param: usize) -> Vec<usize> {
    let doc = w.state().editor.session.doc();
    let live = &doc.layers()[0].motion.effects[0];
    (0..doc.frames().len())
        .filter(|&f| live.key(param, f).is_some())
        .collect()
}

#[test]
fn dragging_an_effect_key_moves_it_one_step() {
    let mut w = hue_keyed(6, &[0, 3]);
    assert!(
        w.query_by_label(&hue_track("Hue", "")).is_some(),
        "its track"
    );
    assert!(
        w.query_by_label(&hue_track("Saturation", "")).is_none(),
        "a setting without keys has no track"
    );
    let from = center(&w, &hue_track("Hue", " key, frame 1"));
    let to = pos2(center(&w, "Frame 6").x, from.y);
    drag_to(&mut w, from, to);
    assert_eq!(effect_key_frames(&w, 0), [2, 3], "it stops next to the key");
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(
        effect_key_frames(&w, 0),
        [0, 3],
        "the whole drag is one undo step"
    );
}

#[test]
fn copy_and_paste_an_effect_key() {
    use asciitect_core::effects::ParamValue;
    let mut w = hue_keyed(4, &[0]);
    let session = &mut w.state_mut().editor.session;
    session.set_effect_param_animated(0, 1, true).unwrap();
    session.set_effect_ease(0, 0, 0, 0, Ease::EASE_IN).unwrap();
    w.run();
    w.get_by_label(&hue_track("Hue", " key, frame 1"))
        .click_secondary();
    w.run();
    menu_entry(&mut w, "Copy key");
    w.get_by_label(&hue_track("Saturation", ", frame 3"))
        .click_secondary();
    w.run();
    menu_entry(&mut w, "Paste key");
    let live = &w.state().editor.session.doc().layers()[0].motion.effects[0];
    assert_eq!(
        live.key(1, 2),
        Some(MotionKey {
            frame: 2,
            value: ParamValue::Number(10),
            ease: Ease::EASE_IN
        }),
        "on the setting clicked, at the frame clicked"
    );
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    let live = &w.state().editor.session.doc().layers()[0].motion.effects[0];
    assert_eq!(live.key(1, 2), None, "one step");
}

#[test]
fn a_pose_key_does_not_paste_on_an_effect_track() {
    let mut w = hue_keyed(3, &[0]);
    let session = &mut w.state_mut().editor.session;
    session.set_animated(Property::Position, true).unwrap();
    w.run();
    w.get_by_label("Layer 1, Position key, frame 1")
        .click_secondary();
    w.run();
    menu_entry(&mut w, "Copy key");
    w.get_by_label(&hue_track("Hue", ", frame 2"))
        .click_secondary();
    w.run();
    let paste = query_menu_entry(&w, "Paste key").expect("the entry is there");
    assert!(paste.accesskit_node().is_disabled(), "greyed");
    w.key_press(Key::Escape);
    w.run();
    // Nor the other way round.
    w.get_by_label(&hue_track("Hue", " key, frame 1"))
        .click_secondary();
    w.run();
    menu_entry(&mut w, "Copy key");
    w.get_by_label("Layer 1, Scale, frame 2").click_secondary();
    w.run();
    let paste = query_menu_entry(&w, "Paste key").expect("the entry is there");
    assert!(paste.accesskit_node().is_disabled(), "greyed");
}

#[test]
fn a_non_number_track_has_no_curve_menu() {
    use asciitect_core::effects::{Effect, ParamValue};
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    let session = &mut w.state_mut().editor.session;
    session.insert_frame(false).unwrap();
    session.set_frame(0);
    session.add_effect(Effect::ReplaceColor).unwrap();
    session.set_effect_param_animated(0, 0, true).unwrap();
    session
        .set_effect_param(0, 0, ParamValue::Color(asciitect_core::ColorId(1)))
        .unwrap();
    w.run();
    press(&mut w, "Layer 1 tracks");
    let key = "Layer 1, Replace color: From key, frame 1";
    assert_eq!(
        w.get_by_label(key).accesskit_node().value(),
        None,
        "no curve to read"
    );
    w.get_by_label(key).click_secondary();
    w.run();
    assert!(query_menu_entry(&w, "Delete key").is_some());
    for curve in ["Linear", "Ease in", "Hold"] {
        assert!(query_menu_entry(&w, curve).is_none(), "{curve}");
    }
}

#[test]
fn a_held_number_has_no_curve_menu() {
    use asciitect_core::effects::{Effect, ParamValue};
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    let session = &mut w.state_mut().editor.session;
    session.insert_frame(false).unwrap();
    session.set_frame(0);
    session.add_effect(Effect::Jitter).unwrap();
    // Seed (3) is a held number, Amount (1) a number that blends.
    for param in [3, 1] {
        session.set_effect_param_animated(0, param, true).unwrap();
        session
            .set_effect_param(0, param, ParamValue::Number(5))
            .unwrap();
    }
    w.run();
    press(&mut w, "Layer 1 tracks");
    let held = "Layer 1, Jitter: Seed key, frame 1";
    w.get_by_label(held).click_secondary();
    w.run();
    assert!(query_menu_entry(&w, "Delete key").is_some());
    for curve in ["Linear", "Ease in", "Hold"] {
        assert!(query_menu_entry(&w, curve).is_none(), "Seed: {curve}");
    }
    w.key_press(Key::Escape);
    w.run();
    w.get_by_label("Layer 1, Jitter: Amount key, frame 1")
        .click_secondary();
    w.run();
    assert!(
        query_menu_entry(&w, "Linear").is_some(),
        "a number that blends keeps its curve menu"
    );
}

#[test]
fn undo_unfolds_the_effect_track() {
    let mut app = App::new();
    app.panels.timeline_height = asciitect_app::layout::TimelineHeight(420.0);
    let mut w = window_of(app);
    let session = &mut w.state_mut().editor.session;
    session.insert_frame(false).unwrap();
    session.set_frame(0);
    session
        .add_effect(asciitect_core::effects::Effect::Hue)
        .unwrap();
    session.set_effect_param_animated(0, 0, true).unwrap();
    w.run();
    let key = hue_track("Hue", " key, frame 1");
    assert!(w.query_by_label(&key).is_none(), "folded");
    let session = &mut w.state_mut().editor.session;
    session.set_effect_ease(0, 0, 0, 0, Ease::Hold).unwrap();
    session.undo();
    w.run();
    assert!(
        w.query_by_label(&key).is_some(),
        "the track the undo went back to is unfolded"
    );
}

#[test]
fn hiding_locking_or_soloing_a_layer_lets_the_animation_play_on() {
    let mut w = window();
    press(&mut w, "Add layer");
    for _ in 1..4 {
        w.state_mut().editor.session.insert_frame(false).unwrap();
    }
    w.run();
    w.get_by_label("Play").click();
    w.run_steps(3);
    for label in [
        "Layer 2 visible",
        "Layer 2 visible",
        "Layer 1 locked",
        "Layer 1 locked",
        "Layer 2 solo",
        "Layer 2 solo",
    ] {
        w.get_by_label(label).click();
        let before = frame(&w);
        w.run_steps(12);
        assert!(
            w.state().panels.animation.playback.is_playing(),
            "{label}: the playback goes on"
        );
        assert_ne!(frame(&w), before, "{label}: the frames move on");
    }
    assert!(w.state().editor.session.doc().layers()[1].visible);
    // A real edit still stops it: what plays must be what is drawn.
    press(&mut w, "Add layer");
    assert!(!w.state().panels.animation.playback.is_playing());
}

#[test]
fn ctrl_click_picks_frames_apart_and_takes_them_out() {
    let mut w = frames_lasting(&[100, 200, 300, 400, 500, 600]);
    press(&mut w, "Frame 2");
    ctrl_pick(&mut w, 4);
    ctrl_pick(&mut w, 6);
    assert_eq!(picked(&w), [1, 3, 5]);
    assert_eq!(frame(&w), 5, "the frame added last is current");
    ctrl_pick(&mut w, 4);
    assert_eq!(picked(&w), [1, 5], "a second Ctrl + click takes it out");
    ctrl_pick(&mut w, 6);
    assert_eq!(
        picked(&w),
        [1],
        "the current frame out: the nearest left takes its place"
    );
    assert_eq!(frame(&w), 1);
    ctrl_pick(&mut w, 2);
    assert_eq!(picked(&w), [1], "the last frame stays picked");
    ctrl_pick(&mut w, 5);
    w.get_by_label("Frame 6").click_modifiers(Modifiers::SHIFT);
    w.run();
    assert_eq!(
        picked(&w),
        [4, 5],
        "Shift extends from the frame added last"
    );
    press(&mut w, "Frame 1");
    assert_eq!(picked(&w), [0], "a plain click picks one frame again");
}

#[test]
fn actions_on_frames_apart_act_on_each_of_them() {
    let mut w = frames_lasting(&[100, 200, 300, 400, 500, 600]);
    press(&mut w, "Frame 2");
    ctrl_pick(&mut w, 5);
    press(&mut w, "Move frame right");
    assert_eq!(
        durations(&w),
        [100, 300, 200, 400, 600, 500],
        "the gap stays"
    );
    assert_eq!(picked(&w), [2, 5]);
    press(&mut w, "Duplicate frame");
    assert_eq!(
        durations(&w),
        [100, 300, 200, 200, 400, 600, 500, 500],
        "each copy right after its frame"
    );
    assert_eq!(picked(&w), [3, 7], "the copies are picked");
    press(&mut w, "Delete frame");
    assert_eq!(durations(&w), [100, 300, 200, 400, 600, 500]);
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(
        durations(&w).len(),
        8,
        "one undo gives back every frame deleted"
    );
}

#[test]
fn a_new_duration_applies_to_frames_apart() {
    let mut w = frames_lasting(&[100, 100, 100, 100]);
    press(&mut w, "Frame 1");
    ctrl_pick(&mut w, 3);
    w.get_by_value("100 ms").click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("250".into())]);
    w.key_press(Key::Enter);
    w.run();
    assert_eq!(durations(&w), [250, 100, 250, 100]);
}

#[test]
fn dragging_frames_apart_brings_them_side_by_side() {
    let mut w = frames_lasting(&[100, 200, 300, 400, 500, 600]);
    press(&mut w, "Frame 2");
    ctrl_pick(&mut w, 5);
    let from = w.get_by_label("Frame 5").rect().center();
    let to = right_half(&w, "Frame 6");
    hold_and_move(&mut w, PointerButton::Primary, from, to);
    w.run();
    assert!(w.query_by_label("Moving 2 frames").is_some());
    send(&mut w, [button(to, PointerButton::Primary, false)]);
    w.run();
    assert_eq!(durations(&w), [100, 300, 400, 600, 200, 500]);
    assert_eq!(picked(&w), [4, 5], "they stay picked, side by side");
    assert_eq!(frame(&w), 5, "the frame dragged stays current");
    w.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    w.run();
    assert_eq!(
        durations(&w),
        [100, 200, 300, 400, 500, 600],
        "one undo step"
    );
}

#[test]
fn the_settings_choose_the_unit_durations_are_shown_and_typed_in() {
    let mut w = window();
    // A second frame opens the timeline and its duration field.
    w.state_mut().editor.session.insert_frame(false).unwrap();
    w.run();
    w.state_mut().perform(Action::Settings);
    w.run();
    w.get_by_label(&DialogText::UnitFps.show()).click();
    w.run();
    assert_eq!(
        w.state().panels.animation.duration_unit,
        DurationUnit::FramesPerSecond
    );
    assert!(
        w.query_by_label(&DialogText::UnitMilliseconds.show())
            .is_some(),
        "the Settings panel stays open"
    );
    w.key_press(Key::Escape);
    w.run();
    assert!(w.query_by_value("100 ms").is_none());
    w.get_by_value("10 fps").click();
    w.run();
    w.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(&mut w, [Event::Text("12".into())]);
    w.key_press(Key::Enter);
    w.run();
    let session = &w.state().editor.session;
    let ms = session.doc().frames()[session.frame()].duration_ms;
    assert_eq!(ms, 83, "12 frames a second");
    assert!(w.query_by_value("12 fps").is_some());
}
