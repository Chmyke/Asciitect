//! The window in a page: its settings live in the browser's memory, and the browser is told
//! when leaving the page would lose work. The browser is a stand-in that keeps what it is told.

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::App;
use asciitect_app::browser::{Arrival, Browser, FileKind, MAX_FILE_BYTES};
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use eframe::egui::{self, accesskit::Role};
use egui_kittest::kittest::{NodeT, Queryable};

/// Enough frames for the settings to settle and be written: a second and a half at 60 Hz.
fn wait_for_the_write(window: &mut Window) {
    for _ in 0..90 {
        window.step();
    }
}

const STORED: &str = "asciitect-preferences 1\n\
    window-size 1000 700\n\
    window-position 10 20\n\
    window-maximized 0\n\
    grid 1\n\
    transparency 1\n\
    timeline-height 260\n\
    last-dir C:/My drawings\n\
    export-format txt\n\
    export-scale 3\n";

#[test]
fn the_settings_kept_in_the_browser_are_applied_at_the_start() {
    let browser = FakeBrowser::new();
    *browser.memory.borrow_mut() = Some(STORED.to_owned());
    let window = window_in_browser(&browser);
    let state = window.state();
    assert!(state.panels.surface.grid);
    assert!(state.panels.surface.transparency);
    assert!(
        !state.panels.animation.onion,
        "a missing key keeps its default"
    );
    assert_eq!(state.export_settings.scale, 3);
    assert_eq!(
        state.export_settings.format,
        asciitect_app::dialogs::ExportFormat::Text
    );
}

#[test]
fn a_change_is_written_a_second_after_the_last_one_as_the_text_of_the_desktop_file() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.get_by_label("Grid").click();
    window.run();
    // The same change on the desktop, written to a file.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut desktop = window_of(app);
    desktop.get_by_label("Grid").click();
    desktop.run();
    window.run_steps(30);
    assert!(
        browser.writes.borrow().is_empty(),
        "written after half a second"
    );
    wait_for_the_write(&mut window);
    wait_for_the_write(&mut desktop);
    let writes = browser.writes.borrow();
    assert_eq!(writes.len(), 1, "written once");
    assert_eq!(writes[0], std::fs::read_to_string(&file).unwrap());
    assert!(preferences::Preferences::from_text(&writes[0]).grid);
}

#[test]
fn what_the_browser_does_not_keep_is_never_written() {
    let browser = FakeBrowser::new();
    *browser.memory.borrow_mut() = Some(STORED.to_owned());
    let mut window = window_in_browser(&browser);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    let writes = browser.writes.borrow();
    assert_eq!(writes.len(), 1);
    for key in ["window-", "last-dir"] {
        assert!(!writes[0].contains(key), "{key} in {}", writes[0]);
    }
    let kept = Preferences::from_text(&writes[0]);
    assert!(
        !kept.grid && kept.transparency && kept.export_scale == 3,
        "{kept:?}"
    );
}

/// The texts the window shows as plain labels, in order: what a person could read.
fn shown_texts(window: &Window) -> Vec<String> {
    window
        .query_all_by_role(Role::Label)
        .filter_map(|node| node.accesskit_node().label())
        .collect()
}

#[test]
fn a_memory_that_is_refused_or_unreadable_gives_the_defaults_and_no_message() {
    for case in ["refused", "unreadable", "future version"] {
        let browser = FakeBrowser::new();
        match case {
            "refused" => browser.memory_refused.set(true),
            "unreadable" => {
                *browser.memory.borrow_mut() = Some("\u{0}\u{1} not preferences".to_owned());
            }
            _ => {
                *browser.memory.borrow_mut() = Some("asciitect-preferences 2\ngrid 1\n".to_owned());
            }
        }
        let mut window = window_in_browser(&browser);
        assert_eq!(
            window.state().export_settings,
            asciitect_app::dialogs::ExportSettings::default(),
            "{case}"
        );
        assert!(!window.state().panels.surface.grid, "{case}: the defaults");
        let before = shown_texts(&window);
        window.get_by_label("Grid").click();
        window.run();
        wait_for_the_write(&mut window);
        assert!(window.state().dialog.is_none(), "{case}: no window");
        assert_eq!(shown_texts(&window), before, "{case}: nothing new is said");
        assert!(
            window.state().panels.surface.grid,
            "{case}: the toggle works"
        );
        if case == "future version" {
            // A newer Asciitect wrote it: an older one leaves it as it is.
            assert!(
                browser.writes.borrow().is_empty(),
                "{case}: nothing written"
            );
            assert_eq!(
                browser.memory.borrow().as_deref(),
                Some("asciitect-preferences 2\ngrid 1\n"),
                "{case}"
            );
            continue;
        }
        assert!(
            !browser.writes.borrow().is_empty(),
            "{case}: the memory was asked to keep the change"
        );
        if case == "refused" {
            assert_eq!(*browser.memory.borrow(), None, "{case}: nothing was kept");
        } else {
            // What the memory held is replaced by the settings as the page writes them.
            let kept = browser.memory.borrow().clone().unwrap();
            assert!(
                kept.starts_with("asciitect-preferences 1\n"),
                "{case}: {kept:?}"
            );
            assert!(Preferences::from_text(&kept).grid, "{case}: {kept:?}");
        }
    }
}

/// A window the system reports at a real place, and a folder the file chooser remembers: what
/// a desktop would store and a page must not.
#[test]
fn a_page_never_stores_a_window_or_a_folder() {
    let browser = FakeBrowser::new();
    let mut app = App::new().with_browser(browser.clone());
    app.editor = Editor::blank(16, 8).unwrap();
    app.picker
        .remember_directory(std::path::Path::new("C:/My drawings"));
    let mut window = window_of(app);
    let viewport = window
        .input_mut()
        .viewports
        .get_mut(&egui::ViewportId::ROOT)
        .unwrap();
    viewport.inner_rect = Some(egui::Rect::from_min_size(
        egui::pos2(40.0, 60.0),
        egui::vec2(1111.0, 777.0),
    ));
    viewport.outer_rect = Some(egui::Rect::from_min_size(
        egui::pos2(30.0, 30.0),
        egui::vec2(1131.0, 817.0),
    ));
    window.run_steps(5);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    let writes = browser.writes.borrow();
    assert_eq!(writes.len(), 1, "the change was written once: {writes:?}");
    for key in ["window-", "last-dir"] {
        assert!(!writes[0].contains(key), "{key} in {}", writes[0]);
    }
    assert!(Preferences::from_text(&writes[0]).grid);
}

#[test]
fn the_browser_is_told_to_warn_while_the_drawing_is_modified_and_not_after() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.run_steps(5);
    assert!(browser.leaving.borrow().is_empty(), "nothing to say yet");
    click(&mut window, 2, 2);
    window.run_steps(5);
    assert_eq!(
        *browser.leaving.borrow(),
        [true],
        "told once, not every frame"
    );
    window.state_mut().editor.session.undo();
    window.run_steps(5);
    assert_eq!(*browser.leaving.borrow(), [true, false]);
}

#[test]
fn a_floating_selection_makes_the_browser_warn_even_on_a_saved_drawing() {
    let browser = FakeBrowser::new();
    let mut drawn = Editor::blank(6, 4).unwrap();
    drawn.session.pointer_down(0, 0);
    drawn.session.pointer_up(0, 0);
    let mut app = App::new().with_browser(browser.clone());
    // A drawing as it is on disk, with one cell copied and pasted but not yet put down.
    app.editor = Editor::new(drawn.session.doc().clone());
    let session = &mut app.editor.session;
    session.tool = asciitect_core::Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.copy();
    session.paste(2, 1);
    assert!(session.has_floating_selection());
    assert!(!app.editor.is_modified(), "the test needs a saved drawing");
    let mut window = window_of(app);
    window.run_steps(5);
    assert_eq!(*browser.leaving.borrow(), [true]);
    window.state_mut().editor.session.cancel_selection_gesture();
    window.run_steps(5);
    assert_eq!(*browser.leaving.borrow(), [true, false]);
}

/// The interface promises that a new request drops what an earlier one left behind; the
/// stand-in keeps that promise, so the tests of opening can rely on it.
#[test]
fn a_new_request_drops_an_arrival_nobody_took() {
    let browser = FakeBrowser::new();
    browser.request_file(FileKind::Project, MAX_FILE_BYTES);
    browser.deliver_file("slow.asciitect", "old");
    browser.request_file(FileKind::Project, MAX_FILE_BYTES);
    assert_eq!(browser.take_arrival(), None, "the slow answer is gone");
    browser.deliver_file("fresh.asciitect", "new");
    match browser.take_arrival() {
        Some(Arrival::File(file)) => assert_eq!(file.name, "fresh.asciitect"),
        other => panic!("{other:?}"),
    }
    assert_eq!(browser.take_arrival(), None);
}

#[test]
fn the_settings_store_of_a_page_reads_what_the_page_keeps_and_nothing_when_refused() {
    use asciitect_app::browser::BrowserStore;
    use asciitect_app::preferences::PreferencesStore;
    let browser = FakeBrowser::new();
    let store = BrowserStore(browser.clone());
    assert_eq!(store.read(), None, "nothing kept yet");
    assert!(store.write(STORED));
    assert_eq!(store.read().as_deref(), Some(STORED));
    browser.memory_refused.set(true);
    assert_eq!(store.read(), None);
}
