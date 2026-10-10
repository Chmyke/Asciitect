//! The settings come back at the next launch and are written when they change.

mod common;

use asciitect_app::App;
use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, ViewportEvent, ViewportId, vec2};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn remembered() -> Preferences {
    Preferences {
        grid: true,
        transparency: true,
        onion: true,
        looping: false,
        animation_tab: true,
        timeline_height: 300.0,
        export_format: ExportFormat::Gif,
        export_scale: 2,
        export_loop: false,
        ..Preferences::default()
    }
}

/// Enough frames for the settings to settle and be written: a second and a half at 60 Hz.
fn wait_for_the_write(window: &mut Window) {
    for _ in 0..90 {
        window.step();
    }
}

#[test]
fn the_window_starts_with_the_remembered_settings() {
    let mut app = App::new().with_preferences(remembered(), None);
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    let panels = &window.state().panels;
    assert!(panels.surface.grid);
    assert!(panels.surface.transparency);
    assert!(panels.animation.onion);
    assert!(!panels.animation.looping);
    assert!(panels.animation.active_tab);
    assert!(
        (panels.timeline_height.0 - 300.0).abs() <= 1.0,
        "timeline height {}",
        panels.timeline_height.0
    );
    press(&mut window, "Export…");
    match &window.state().dialog {
        Some(Dialog::Export {
            format, scale, gif, ..
        }) => {
            assert_eq!(*format, ExportFormat::Gif);
            assert_eq!(*scale, 2);
            assert!(!gif.looping);
        }
        _ => panic!("the export dialog should be open"),
    }
}

#[test]
fn a_changed_setting_is_written_once_it_settles() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("deeper").join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert!(
        stored.grid,
        "{}",
        std::fs::read_to_string(&file).unwrap_or_default()
    );
    assert_eq!(
        stored.timeline_height,
        window.state().panels.timeline_height.0
    );
}

#[test]
fn the_export_choices_are_remembered_after_the_dialog_closes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    press(&mut window, "Export…");
    if let Some(Dialog::Export { format, scale, .. }) = &mut window.state_mut().dialog {
        *format = ExportFormat::Text;
        *scale = 3;
    } else {
        panic!("the export dialog should be open");
    }
    // The modal sizes itself from its previous frame: a few frames before its buttons rest.
    window.run_steps(3);
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert_eq!(stored.export_format, ExportFormat::Text);
    assert_eq!(stored.export_scale, 3);
}

#[test]
fn nothing_is_written_without_a_file() {
    let mut app = App::new().with_preferences(Preferences::default(), None);
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    assert!(
        window.state().panels.surface.grid,
        "the toggle itself still works"
    );
}

#[test]
fn a_second_change_postpones_the_write() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    window.run_steps(30);
    window.get_by_label("Transparency").click();
    window.run();
    // About 1.2 s after the first change, 0.7 s after the second: still waiting for a quiet second.
    window.run_steps(40);
    assert!(!file.exists(), "written while a change was still recent");
    window.run_steps(30);
    let stored = preferences::load(&file);
    assert!(stored.grid && stored.transparency, "{stored:?}");
}

#[test]
fn the_settings_are_written_at_once_when_the_window_closes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    assert!(
        !file.exists(),
        "nothing is written before the settings settle"
    );
    window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    assert!(preferences::load(&file).grid);
}

#[test]
fn a_choice_made_as_the_dialog_closes_is_remembered() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    press(&mut window, "Export…");
    if let Some(Dialog::Export { format, scale, .. }) = &mut window.state_mut().dialog {
        *format = ExportFormat::Text;
        *scale = 3;
    } else {
        panic!("the export dialog should be open");
    }
    // Escape closes the dialog in the very frame that shows the new choices.
    window.key_press(Key::Escape);
    window.step();
    assert!(window.state().dialog.is_none());
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert_eq!(stored.export_format, ExportFormat::Text);
    assert_eq!(stored.export_scale, 3);
}

#[test]
fn a_minimized_window_keeps_the_remembered_timeline_height() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let prefs = Preferences {
        timeline_height: 300.0,
        ..Preferences::default()
    };
    let mut app = App::new().with_preferences(prefs, Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    assert_eq!(preferences::load(&file).timeline_height, 300.0);
    // A collapsed screen squeezes the panel to its minimum height.
    window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .minimized = Some(true);
    window.set_size(vec2(1240.0, 300.0));
    wait_for_the_write(&mut window);
    assert!(
        window.state().panels.timeline_height.0 < 300.0,
        "the screen should squeeze the panel for this test to mean anything"
    );
    assert_eq!(preferences::load(&file).timeline_height, 300.0);
}
