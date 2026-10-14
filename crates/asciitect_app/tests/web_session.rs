//! The window in a page: its settings live in the browser's memory, and the browser is told
//! when leaving the page would lose work. The browser is a stand-in that keeps what it is told.

mod common;

use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use common::fake_browser::FakeBrowser;
use common::*;
use egui_kittest::kittest::Queryable;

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

#[test]
fn a_memory_that_is_refused_or_unreadable_gives_the_defaults_and_no_message() {
    for case in ["refused", "unreadable"] {
        let browser = FakeBrowser::new();
        if case == "refused" {
            browser.memory_refused.set(true);
        } else {
            *browser.memory.borrow_mut() = Some("\u{0}\u{1} not preferences".to_owned());
        }
        let mut window = window_in_browser(&browser);
        assert_eq!(
            window.state().export_settings,
            asciitect_app::dialogs::ExportSettings::default(),
            "{case}"
        );
        assert!(!window.state().panels.surface.grid, "{case}");
        window.get_by_label("Grid").click();
        window.run();
        wait_for_the_write(&mut window);
        assert!(window.state().dialog.is_none(), "{case}: no window");
        assert!(
            window.query_by_label_contains("fail").is_none(),
            "{case}: no message in the status bar"
        );
        assert!(
            window.state().panels.surface.grid,
            "{case}: the toggle works"
        );
    }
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
