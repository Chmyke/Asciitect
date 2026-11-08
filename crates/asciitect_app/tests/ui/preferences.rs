//! The settings come back at the next launch and are written when they change.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::editor::Editor;
use asciitect_app::files::Picker;
use asciitect_app::preferences::{self, Preferences, WindowPlacement};
use asciitect_app::shortcuts::Action;
use asciitect_core::{BoxStyle, BrushTip, Channel, RectShape, TextShape, TipShape, Tool};
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Rect, ViewportEvent, ViewportId, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

fn press(window: &mut Window, label: &str) {
    live_button(window, label).click();
    window.run();
}

/// What the system reports about the window, as the running window would.
fn report_window(window: &mut Window, inner: Rect, outer: Rect, maximized: bool) {
    let viewport = window
        .input_mut()
        .viewports
        .entry(ViewportId::ROOT)
        .or_default();
    viewport.inner_rect = Some(inner);
    viewport.outer_rect = Some(outer);
    viewport.maximized = Some(maximized);
}

/// A picker that only remembers its folder; the test keeps a handle on that folder.
#[derive(Clone, Default)]
struct Folder(Rc<RefCell<Option<PathBuf>>>);

impl Picker for Folder {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }

    fn directory(&self) -> Option<PathBuf> {
        self.0.borrow().clone()
    }

    fn remember_directory(&self, dir: &Path) {
        *self.0.borrow_mut() = Some(dir.to_path_buf());
    }
}

fn remembered() -> Preferences {
    Preferences {
        grid: true,
        transparency: true,
        onion: true,
        looping: false,
        timeline_height: 300.0,
        layers_height: 90.0,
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

/// The size the window was asked to take this frame, if any.
fn resized_to(window: &Window) -> Option<eframe::egui::Vec2> {
    window.output().viewport_output[&ViewportId::ROOT]
        .commands
        .iter()
        .find_map(|command| match command {
            eframe::egui::ViewportCommand::InnerSize(size) => Some(*size),
            _ => None,
        })
}

/// What the system reports about the window and its screen: a 30-point title bar above.
fn report_on_screen(window: &mut Window, inner: eframe::egui::Vec2, monitor: eframe::egui::Vec2) {
    let top_left = pos2(555.0, 25.0);
    let inner_rect = Rect::from_min_size(top_left + vec2(0.0, 30.0), inner);
    let outer_rect = Rect::from_min_size(top_left, inner + vec2(0.0, 30.0));
    report_window(window, inner_rect, outer_rect, false);
    window
        .input_mut()
        .viewports
        .get_mut(&ViewportId::ROOT)
        .unwrap()
        .monitor_size = Some(monitor);
}

/// Seen on 2026-10-23: the window had grown to 32,728 points high on a 1080-point screen, and
/// every dialog, centred on it, opened far below the screen with no way to reach it.
#[test]
fn a_window_taller_than_its_screen_is_brought_back_within_it() {
    let mut window = window_of(App::new());
    report_on_screen(&mut window, vec2(864.0, 32728.0), vec2(1920.0, 1080.0));
    window.step();
    let size = resized_to(&window).expect("the window is resized");
    assert!(size.y + 30.0 <= 1080.0, "{size:?}");
    assert_eq!(size.x, 864.0);
    // Asked once: a system that keeps the size is not asked again at every frame.
    window.step();
    assert_eq!(resized_to(&window), None);
}

#[test]
fn a_window_that_fits_its_screen_keeps_its_size() {
    let mut window = window_of(App::new());
    report_on_screen(&mut window, vec2(1240.0, 820.0), vec2(1920.0, 1080.0));
    window.run();
    assert_eq!(resized_to(&window), None);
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
    // A drawing of one frame shows the band folded to its layers, at its own height; the
    // height of the open timeline waits for it.
    assert!(!panels.animation.timeline_open());
    assert!(
        (panels.layers_height.0 - 90.0).abs() <= 1.0,
        "layers height {}",
        panels.layers_height.0
    );
    assert_eq!(panels.timeline_height.0, 300.0);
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
    assert_eq!(stored.layers_height, window.state().panels.layers_height.0);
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
    // The timeline open, as the height kept is its own.
    window.state_mut().panels.animation.set_timeline_open(true);
    window.run();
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

#[test]
fn a_new_document_keeps_the_remembered_animation_settings() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    preferences::store(&file, &remembered()).unwrap();
    let mut app = App::new().with_preferences(remembered(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    press(&mut window, "New");
    press(&mut window, "Create");
    let animation = &window.state().panels.animation;
    assert!(animation.onion, "onion skin stays on");
    assert!(!animation.looping, "looping stays off");
    assert!(
        !animation.timeline_open(),
        "a drawing of one frame opens folded"
    );
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert!(
        stored.onion && !stored.looping && stored.timeline_height == 300.0,
        "{stored:?}"
    );
}

#[test]
fn the_window_placement_comes_from_the_inner_and_outer_rects() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    // The frame around the window makes the outer rect larger and start up and to the left.
    report_window(
        &mut window,
        Rect::from_min_size(pos2(120.0, 80.0), vec2(1000.0, 700.0)),
        Rect::from_min_size(pos2(110.0, 50.0), vec2(1016.0, 739.0)),
        false,
    );
    wait_for_the_write(&mut window);
    let normal = WindowPlacement {
        size: [1000.0, 700.0],
        position: Some([110.0, 50.0]),
        maximized: false,
    };
    assert_eq!(preferences::load(&file).window, Some(normal));
    // Maximized, the rects are the screen's: only the flag changes.
    report_window(
        &mut window,
        Rect::from_min_size(pos2(0.0, 0.0), vec2(1920.0, 1040.0)),
        Rect::from_min_size(pos2(-8.0, -8.0), vec2(1936.0, 1056.0)),
        true,
    );
    wait_for_the_write(&mut window);
    let maximized = WindowPlacement {
        maximized: true,
        ..normal
    };
    assert_eq!(preferences::load(&file).window, Some(maximized));
}

#[test]
fn the_window_placement_is_stored_without_the_interface_zoom() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    // Ctrl + zooms the interface; the system then reports the rects in zoomed points.
    window.ctx.set_zoom_factor(2.0);
    window.step();
    report_window(
        &mut window,
        Rect::from_min_size(pos2(60.0, 40.0), vec2(500.0, 350.0)),
        Rect::from_min_size(pos2(55.0, 25.0), vec2(508.0, 369.5)),
        false,
    );
    wait_for_the_write(&mut window);
    assert_eq!(
        preferences::load(&file).window,
        Some(WindowPlacement {
            size: [1000.0, 700.0],
            position: Some([110.0, 50.0]),
            maximized: false,
        })
    );
}

#[test]
fn the_dialog_folder_goes_to_the_picker_and_back_to_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let remembered_dir = dir.path().join("sketches");
    let chosen_dir = dir.path().join("exports");
    let folder = Folder::default();
    let mut app = App::new();
    app.picker = Box::new(folder.clone());
    let prefs = Preferences {
        last_dir: Some(remembered_dir.clone()),
        ..Preferences::default()
    };
    let mut app = app.with_preferences(prefs, Some(file.clone()));
    assert_eq!(
        folder.directory(),
        Some(remembered_dir),
        "the picker opens where the last run ended"
    );
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    // A file chosen somewhere else moves the folder the dialogs open in.
    folder.remember_directory(&chosen_dir);
    wait_for_the_write(&mut window);
    assert_eq!(preferences::load(&file).last_dir, Some(chosen_dir));
}

#[test]
fn a_damaged_byte_keeps_the_other_settings() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    std::fs::write(
        &file,
        b"asciitect-preferences 1\ngrid 1\nlast-dir /drawings/\xff\nonion 1\n",
    )
    .unwrap();
    let stored = preferences::load(&file);
    assert!(stored.grid && stored.onion, "{stored:?}");
}

#[test]
fn the_right_click_tool_is_remembered_from_one_launch_to_the_next() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    // The editor comes first: replacing it after the preferences would wipe the setting.
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    window
        .get_by_role_and_label(Role::Button, "Fill")
        .click_secondary();
    window.run();
    assert_eq!(window.state().editor.session.right_tool(), Tool::Fill);
    wait_for_the_write(&mut window);
    assert_eq!(preferences::load(&file).right_tool, Tool::Fill);
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let window = window_of(app);
    assert_eq!(window.state().editor.session.right_tool(), Tool::Fill);
}

#[test]
fn the_ellipse_as_right_click_tool_survives_a_relaunch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    // The Shapes button reads Ellipse once the ellipse is chosen.
    window.state_mut().perform(Action::Ellipse);
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Ellipse")
        .click_secondary();
    window.run();
    assert_eq!(window.state().editor.session.right_tool(), Tool::Ellipse);
    wait_for_the_write(&mut window);
    assert!(std::fs::read_to_string(&file).unwrap().contains("ellipse"));
    assert_eq!(preferences::load(&file).right_tool, Tool::Ellipse);
}

#[test]
fn a_new_document_keeps_the_tool_settings() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    {
        let session = &mut window.state_mut().editor.session;
        assert!(session.set_right_tool(Tool::Fill));
        assert!(session.toggle_channel(Channel::Glyph));
        assert!(session.toggle_channel(Channel::Background));
        session.fill.everywhere = true;
    }
    window.run();
    let before = window.state().editor.session.tool_settings();
    press(&mut window, "New");
    press(&mut window, "Create");
    assert_eq!(window.state().editor.session.tool_settings(), before);
    assert!(window.state().editor.session.fill.everywhere);
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("right-tool fill\n"), "{text}");
}

#[test]
fn the_pencil_and_eraser_tips_are_written_and_come_back_at_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    let pencil = BrushTip::new(TipShape::Vertical, 7);
    let eraser = BrushTip::new(TipShape::Square, 12);
    {
        let session = &mut window.state_mut().editor.session;
        assert!(session.set_tip(Tool::Pencil, pencil));
        assert!(session.set_tip(Tool::Eraser, eraser));
    }
    window.run();
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("pencil-brush vertical 7\n"), "{text}");
    assert!(text.contains("eraser-brush square 12\n"), "{text}");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let window = window_of(app);
    let session = &window.state().editor.session;
    assert_eq!(session.tip(Tool::Pencil), Some(pencil));
    assert_eq!(session.tip(Tool::Eraser), Some(eraser));
}

#[test]
fn the_box_its_style_and_the_thickness_are_written_and_come_back_at_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    {
        let session = &mut window.state_mut().editor.session;
        session.set_thickness(6);
        assert!(session.set_box_style(BoxStyle::Rounded));
        session.set_rect_shape(RectShape::Box);
    }
    window.run();
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    for line in [
        "rect-shape box\n",
        "box-style rounded\n",
        "shape-thickness 6\n",
    ] {
        assert!(text.contains(line), "{text}");
    }
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let mut window = window_of(app);
    let session = &window.state().editor.session;
    assert_eq!(session.thickness(), 6);
    assert_eq!(session.box_style(), BoxStyle::Rounded);
    assert_eq!(session.rect_shape(), RectShape::Box);
    // A new drawing keeps them, as it keeps the other tool settings.
    press(&mut window, "New");
    press(&mut window, "Create");
    let session = &window.state().editor.session;
    assert_eq!(session.thickness(), 6);
    assert_eq!(session.box_style(), BoxStyle::Rounded);
    assert_eq!(session.rect_shape(), RectShape::Box);
}

#[test]
fn a_thickness_out_of_range_and_an_unknown_style_are_brought_back_at_launch() {
    for (lines, thickness) in [("shape-thickness 0\n", 1), ("shape-thickness 99\n", 20)] {
        let prefs = Preferences::from_text(&format!(
            "asciitect-preferences 1\n{lines}box-style dashed\nrect-shape box\n"
        ));
        let mut app = App::new();
        app.editor = Editor::blank(16, 8).unwrap();
        let window = window_of(app.with_preferences(prefs, None));
        let session = &window.state().editor.session;
        assert_eq!(session.thickness(), thickness, "{lines}");
        assert_eq!(session.box_style(), BoxStyle::Single, "{lines}");
        assert_eq!(session.rect_shape(), RectShape::Box, "{lines}");
    }
}

#[test]
fn the_gradient_settings_are_written_and_come_back_at_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    // A list that starts and ends with a space keeps both.
    let chars = " .:#漢 ";
    {
        let session = &mut window.state_mut().editor.session;
        session.set_gradient_shape(asciitect_core::GradientShape::Radial);
        session.set_gradient_dither(37);
        session.set_gradient_chars(chars);
    }
    window.run();
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    for line in ["gradient-shape radial\n", "gradient-dither 37\n"] {
        assert!(text.contains(line), "{text}");
    }
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let mut window = window_of(app);
    let session = &window.state().editor.session;
    assert_eq!(
        session.gradient_shape(),
        asciitect_core::GradientShape::Radial
    );
    assert_eq!(session.gradient_dither(), 37);
    assert_eq!(session.gradient_chars(), chars);
    // A new drawing keeps them, as it keeps the other tool settings.
    press(&mut window, "New");
    press(&mut window, "Create");
    let session = &window.state().editor.session;
    assert_eq!(session.gradient_dither(), 37);
    assert_eq!(session.gradient_chars(), chars);
}

#[test]
fn a_dither_out_of_range_and_an_unknown_shape_are_brought_back_at_launch() {
    let prefs = Preferences::from_text(
        "asciitect-preferences 1\ngradient-shape spiral\ngradient-dither 250\n",
    );
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let window = window_of(app.with_preferences(prefs, None));
    let session = &window.state().editor.session;
    assert_eq!(
        session.gradient_shape(),
        asciitect_core::GradientShape::Linear
    );
    assert_eq!(session.gradient_dither(), 100);
}

#[test]
fn the_text_variant_the_figlet_font_and_the_pixel_character_come_back_at_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::BigLetters);
    window.run();
    click(&mut window, 1, 1);
    window
        .get_by_role_and_label(Role::Button, "Slant")
        .scroll_to_me();
    window.run();
    window.get_by_role_and_label(Role::Button, "Slant").click();
    window.run();
    window.key_press(Key::Escape);
    window.run();
    window.state_mut().editor.session.set_pixel_ink(Some('@'));
    window.run();
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    for line in ["text-shape big\n", "big-font slant\n", "pixel-ink 40\n"] {
        assert!(text.contains(line), "{text}");
    }
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let mut window = window_of(app);
    let session = &window.state().editor.session;
    assert_eq!(session.text_shape(), TextShape::Big);
    assert_eq!(session.chosen_pixel_ink(), Some('@'));
    // The tool is not kept, only its variant: Text is chosen again before the click.
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::BigLetters);
    window.run();
    click(&mut window, 1, 1);
    assert_eq!(
        window
            .get_by_role_and_label(Role::Button, "Slant")
            .accesskit_node()
            .toggled(),
        Some(eframe::egui::accesskit::Toggled::True)
    );
    // A new drawing keeps them, as it keeps the other tool settings.
    window.key_press(Key::Escape);
    window.run();
    press(&mut window, "New");
    press(&mut window, "Create");
    let session = &window.state().editor.session;
    assert_eq!(session.text_shape(), TextShape::Big);
    assert_eq!(session.chosen_pixel_ink(), Some('@'));
}

#[test]
fn an_unknown_figlet_font_comes_back_as_standard() {
    let prefs = Preferences::from_text("asciitect-preferences 1\nbig-font doom\ntext-shape big\n");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app.with_preferences(prefs, None));
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::BigLetters);
    window.run();
    click(&mut window, 1, 1);
    assert_eq!(
        window
            .get_by_role_and_label(Role::Button, "Standard")
            .accesskit_node()
            .toggled(),
        Some(eframe::egui::accesskit::Toggled::True)
    );
}

/// Opens the filter called `name` from the Filters button of the top bar.
fn open_filter(window: &mut Window, name: &str) {
    use asciitect_text::Phrase;
    window
        .get_by_role_and_label(Role::Button, &asciitect_text::EffectText::Filters.show())
        .click();
    window.run();
    window.get_by_role_and_label(Role::Button, name).click();
    window.run();
}

/// The settings of the open filter.
fn filter_values(window: &Window) -> Vec<asciitect_core::effects::ParamValue> {
    window
        .state()
        .editor
        .session
        .filter_settings()
        .expect("a filter is open")
        .values()
        .to_vec()
}

#[test]
fn the_settings_of_each_filter_are_written_and_come_back_at_the_next_launch() {
    use asciitect_core::effects::ParamValue;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(Preferences::default(), Some(file.clone()));
    let mut window = window_of(app);
    open_filter(&mut window, "Hue / Saturation");
    {
        let session = &mut window.state_mut().editor.session;
        assert!(session.set_filter_param(0, ParamValue::Number(-30)));
        assert!(session.set_filter_param(3, ParamValue::Choice(1)));
    }
    window.run();
    window.key_press(Key::Escape);
    window.run();
    open_filter(&mut window, "Replace glyph");
    let font = window.state().editor.session.doc().font.clone();
    {
        let session = &mut window.state_mut().editor.session;
        assert!(session.set_filter_param(1, ParamValue::Glyph(font.by_char('@'))));
    }
    window.run();
    window.key_press(Key::Escape);
    window.run();
    wait_for_the_write(&mut window);
    let text = std::fs::read_to_string(&file).unwrap();
    for line in ["filter-hue -30 0 0 1\n", "filter-replace-glyph - 40\n"] {
        assert!(text.contains(line), "{text}");
    }
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let app = app.with_preferences(preferences::load(&file), Some(file));
    let mut window = window_of(app);
    open_filter(&mut window, "Hue / Saturation");
    assert_eq!(
        filter_values(&window),
        [
            ParamValue::Number(-30),
            ParamValue::Number(0),
            ParamValue::Number(0),
            ParamValue::Choice(1)
        ]
    );
    window.key_press(Key::Escape);
    window.run();
    open_filter(&mut window, "Replace glyph");
    assert_eq!(
        filter_values(&window),
        [
            ParamValue::Glyph(None),
            ParamValue::Glyph(font.by_char('@'))
        ]
    );
    // A filter never used starts at its defaults.
    window.key_press(Key::Escape);
    window.run();
    open_filter(&mut window, "Levels");
    assert_eq!(
        filter_values(&window),
        asciitect_core::effects::Effect::Levels
            .decl()
            .defaults()
            .values()
    );
}

#[test]
fn a_filter_setting_out_of_range_or_unreadable_is_brought_back_at_launch() {
    use asciitect_core::effects::ParamValue;
    let prefs = Preferences::from_text(
        "asciitect-preferences 1\nfilter-hue 500 -900 much 7\nfilter-replace-color 3 900000\n",
    );
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app.with_preferences(prefs, None));
    open_filter(&mut window, "Hue / Saturation");
    assert_eq!(
        filter_values(&window),
        [
            ParamValue::Number(180),
            ParamValue::Number(-100),
            ParamValue::Number(0),
            ParamValue::Choice(2)
        ]
    );
    window.key_press(Key::Escape);
    window.run();
    open_filter(&mut window, "Replace color");
    // A colour the palette lacks becomes its first one; the missing setting takes its default.
    assert_eq!(
        filter_values(&window),
        [
            ParamValue::Color(asciitect_core::ColorId(3)),
            ParamValue::Color(asciitect_core::ColorId(0)),
            ParamValue::Choice(2)
        ]
    );
}
