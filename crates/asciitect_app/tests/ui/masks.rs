use crate::common::*;
use asciitect_app::App;
use asciitect_app::bars::ERASES_NOTHING;
use asciitect_app::colors::{
    FILL_ALL_FRAMES, FILL_EVERYWHERE, FILL_TOUCHING, WELL_BACKGROUND, WELL_GLYPH,
    WRITES_BACKGROUND, WRITES_COLOR, WRITES_GLYPH,
};
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Channel, Tool};
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::kittest::{NodeT, Queryable};

fn click_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

#[test]
fn the_writes_toggles_change_the_mask_and_keep_one_on() {
    let mut window = window();
    click_label(&mut window, WRITES_GLYPH);
    click_label(&mut window, WRITES_BACKGROUND);
    let mask = window.state().editor.session.mask();
    assert!(mask.has(Channel::Color));
    assert!(!mask.has(Channel::Glyph));
    assert!(!mask.has(Channel::Background));
    click_label(&mut window, WRITES_COLOR);
    let mask = window.state().editor.session.mask();
    assert!(mask.has(Channel::Color), "the last channel stays on");
    assert!(!mask.has(Channel::Glyph) && !mask.has(Channel::Background));
}

#[test]
fn the_fill_block_shows_only_when_fill_is_on_a_button() {
    let mut window = window();
    assert!(window.query_by_label(FILL_EVERYWHERE).is_none());
    window.state_mut().perform(Action::Fill);
    window.run();
    assert!(window.query_by_label(FILL_EVERYWHERE).is_some());
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(window.query_by_label(FILL_EVERYWHERE).is_none());
    assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
    window.run();
    assert!(window.query_by_label(FILL_EVERYWHERE).is_some());
}

#[test]
fn everywhere_and_all_frames_drive_the_session_fill() {
    let mut window = window();
    window.state_mut().perform(Action::Fill);
    window.run();
    assert!(
        window
            .get_by_label(FILL_ALL_FRAMES)
            .accesskit_node()
            .is_disabled(),
        "All frames waits for Everywhere"
    );
    click_label(&mut window, FILL_EVERYWHERE);
    assert!(window.state().editor.session.fill.everywhere);
    assert!(
        !window
            .get_by_label(FILL_ALL_FRAMES)
            .accesskit_node()
            .is_disabled()
    );
    click_label(&mut window, FILL_ALL_FRAMES);
    assert!(window.state().editor.session.fill.all_frames);
    click_label(&mut window, FILL_TOUCHING);
    assert!(!window.state().editor.session.fill.everywhere);
}

#[test]
fn the_writes_and_fill_blocks_stay_inside_the_color_column() {
    let mut window = window();
    window.state_mut().perform(Action::Fill);
    window.run();
    let pencil = window
        .get_by_role_and_label(Role::Button, Action::Pencil.label())
        .rect();
    let canvas = window.get_by_label("Canvas").rect();
    let background = window.get_by_label(WELL_BACKGROUND).rect();
    for label in [
        WRITES_GLYPH,
        WRITES_COLOR,
        WRITES_BACKGROUND,
        FILL_TOUCHING,
        FILL_EVERYWHERE,
        FILL_ALL_FRAMES,
    ] {
        let rect = window.get_by_label(label).rect();
        assert!(rect.left() >= pencil.right(), "{label} right of the tools");
        assert!(rect.right() <= canvas.left(), "{label} left of the canvas");
        assert!(rect.top() >= background.bottom(), "{label} under the wells");
        assert!(
            rect.bottom() <= canvas.bottom(),
            "{label} visible unscrolled"
        );
    }

    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let small = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let well = small.get_by_label(WELL_GLYPH).rect();
    let toggles = [WRITES_GLYPH, WRITES_COLOR, WRITES_BACKGROUND]
        .map(|label| small.get_by_label(label).rect());
    assert!(toggles[0].left() >= well.left() - 0.5);
    assert!(toggles[2].right() <= well.right() + 0.5);
}

#[test]
fn color_alone_on_the_eraser_says_so_in_the_status_bar() {
    let mut window = window();
    click(&mut window, 4, 4);
    click_label(&mut window, WRITES_GLYPH);
    click_label(&mut window, WRITES_BACKGROUND);
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(window.query_by_label(ERASES_NOTHING).is_none(), "not yet");
    click(&mut window, 4, 4);
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
    assert_eq!(char_at(&window, 4, 4), Some('#'), "nothing was erased");
    click_label(&mut window, WRITES_GLYPH);
    assert!(window.query_by_label(ERASES_NOTHING).is_none());
}

#[test]
fn the_erase_notice_does_not_linger_in_an_unrelated_context() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .set_right_tool(Tool::Pencil);
    click_label(&mut window, WRITES_GLYPH);
    click_label(&mut window, WRITES_BACKGROUND);
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(
        window.query_by_label(ERASES_NOTHING).is_none(),
        "the pencil erases nothing, so the notice is out of place"
    );
    window.state_mut().perform(Action::Eraser);
    window.run();
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
}
