//! The bottom band folded to the layers while the drawing is one frame, opened into the timeline
//! by its Animate button, by its key or by a second frame; the right column always the
//! Typographer, with the section of the layer at its foot.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_text::{DialogText, LayerText, Phrase, TimelineText};
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn is_open(window: &Window) -> bool {
    window.state().panels.animation.timeline_open()
}

/// Whether the button that adds a frame, on the playback bar of the open timeline, is in sight.
fn shows_the_playback_bar(window: &Window) -> bool {
    window
        .query_by_label(&TimelineText::AddFrame.show())
        .is_some()
}

fn animate(window: &mut Window) {
    window.get_by_label(&TimelineText::Animate.show()).click();
    window.run();
}

fn canvas_height(window: &Window) -> f32 {
    window.state().editor.canvas_area.unwrap().height()
}

/// Where the drawing's center is on screen.
fn drawing_center(window: &Window) -> eframe::egui::Pos2 {
    let editor = &window.state().editor;
    editor.canvas_area.unwrap().center() + editor.view.pan
}

#[test]
fn a_drawing_of_one_frame_shows_its_layers_and_the_typographer_without_the_timeline() {
    let window = window();
    assert!(!is_open(&window));
    assert!(!shows_the_playback_bar(&window));
    assert!(
        window
            .query_by_label(&TimelineText::AddLayer.show())
            .is_some()
    );
    assert!(window.query_by_label(&Action::Fonts.label()).is_some());
    assert!(window.query_by_label(&LayerText::Section.show()).is_some());
}

#[test]
fn the_animate_button_opens_the_timeline_and_folds_it_again() {
    let mut window = window();
    let folded = canvas_height(&window);
    animate(&mut window);
    assert!(is_open(&window));
    assert!(shows_the_playback_bar(&window));
    let open = canvas_height(&window);
    assert!(open < folded - 50.0, "open {open}, folded {folded}");
    animate(&mut window);
    assert!(!is_open(&window));
    assert!(!shows_the_playback_bar(&window));
    assert_eq!(canvas_height(&window), folded);
}

#[test]
fn its_key_opens_and_folds_the_timeline() {
    let mut window = window();
    assert_eq!(
        Action::ToggleTimeline.default_keys(),
        [
            Some(asciitect_app::shortcuts::Binding::Key {
                key: Key::A,
                command: false,
                shift: false,
            }),
            None
        ]
    );
    window.key_press(Key::A);
    window.run();
    assert!(is_open(&window));
    window.key_press(Key::A);
    window.run();
    assert!(!is_open(&window));
    // Ctrl+A still selects all, and leaves the band as it is.
    window.event(Event::Key {
        key: Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    });
    window.run();
    assert!(!is_open(&window));
}

#[test]
fn a_second_frame_opens_the_timeline_and_going_back_to_one_folds_nothing() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .insert_frame(false)
        .unwrap();
    window.run();
    assert!(is_open(&window));
    window.state_mut().perform(Action::Undo);
    window.run();
    assert_eq!(window.state().editor.session.doc().frames().len(), 1);
    assert!(is_open(&window), "one frame again folds nothing");
}

#[test]
fn folding_the_timeline_keeps_it_folded_while_the_frames_stay_as_many() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .insert_frame(false)
        .unwrap();
    window.run();
    animate(&mut window);
    assert!(!is_open(&window));
    // A change that adds no frame leaves the band folded.
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(!is_open(&window));
}

#[test]
fn a_drawing_of_several_frames_opens_with_the_timeline() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    app.editor.session.insert_frame(false).unwrap();
    let window = window_of(app);
    assert!(is_open(&window));
    assert!(shows_the_playback_bar(&window));
}

#[test]
fn the_drawing_keeps_its_place_when_the_band_opens_or_folds() {
    let mut window = window();
    let before = drawing_center(&window);
    animate(&mut window);
    assert!((drawing_center(&window) - before).length() < 0.01);
    window.key_press(Key::A);
    window.run();
    assert!((drawing_center(&window) - before).length() < 0.01);
}

#[test]
fn folding_the_timeline_stops_the_playback_and_hides_the_onion_skin() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .insert_frame(false)
        .unwrap();
    window.run();
    window.state_mut().panels.animation.onion = true;
    window.get_by_label(&DialogText::Play.show()).click();
    window.step();
    assert!(window.state().panels.animation.playback.is_playing());
    window.state_mut().panels.animation.set_timeline_open(false);
    window.run();
    assert!(!window.state().panels.animation.playback.is_playing());
    assert!(window.state().panels.surface.onion.is_none());
}
