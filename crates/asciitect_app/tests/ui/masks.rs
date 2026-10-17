use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::{
    EDIT_DONE, FILL_ALL_FRAMES, FILL_EVERYWHERE, FILL_TOUCHING, WELL_BACKGROUND, WELL_GLYPH,
    WRITES_BACKGROUND, WRITES_COLOR, WRITES_GLYPH, swatch_name,
};
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_app::{
    ERASES_NOTHING, FILL_EVERYWHERE_IN_EVERY_FRAME, FILL_EVERYWHERE_IN_FRAME, WRITES_COLOR_ONLY,
    WRITES_GLYPH_AND_BACKGROUND, WRITES_GLYPH_ONLY,
};
use asciitect_core::{Channel, ColorId, Tool};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, PointerButton, vec2};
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
fn the_toggles_tell_whether_their_channel_is_on() {
    let mut window = window();
    let state =
        |window: &Window, label: &str| window.get_by_label(label).accesskit_node().toggled();
    for label in [WRITES_GLYPH, WRITES_COLOR, WRITES_BACKGROUND] {
        assert_eq!(state(&window, label), Some(Toggled::True), "{label}");
    }
    click_label(&mut window, WRITES_GLYPH);
    assert_eq!(state(&window, WRITES_GLYPH), Some(Toggled::False));
    assert_eq!(state(&window, WRITES_COLOR), Some(Toggled::True));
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
    click(&mut window, 4, 4);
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
    assert!(
        window.query_by_label(ERASES_NOTHING).is_none(),
        "coming back to the eraser does not revive it"
    );
    click(&mut window, 4, 4);
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
    // An undo, a layer switch and a tool switch each end it; coming back does not revive it.
    window.state_mut().editor.session.undo();
    window.run();
    assert!(window.query_by_label(ERASES_NOTHING).is_none(), "undo");

    let mut window = crate::common::window();
    window
        .state_mut()
        .editor
        .session
        .set_right_tool(Tool::Pencil);
    window.state_mut().editor.session.insert_layer().unwrap();
    window.state_mut().editor.session.set_layer(0);
    click_label(&mut window, WRITES_GLYPH);
    click_label(&mut window, WRITES_BACKGROUND);
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
    window.state_mut().editor.session.set_layer(1);
    window.run();
    assert!(window.query_by_label(ERASES_NOTHING).is_none(), "layer");
    window.state_mut().editor.session.set_layer(0);
    window.run();
    assert!(window.query_by_label(ERASES_NOTHING).is_none(), "and back");
}

#[test]
fn the_erase_notice_fits_the_status_line_of_the_smallest_window() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    // The toggles lie below the visible foot of the column at this size: set the mask directly.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Glyph);
    session.toggle_channel(Channel::Background);
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    let notice = window.get_by_label(ERASES_NOTHING).rect();
    assert!(notice.right() <= MIN_WINDOW[0], "{}", notice.right());
    assert!(notice.bottom() <= MIN_WINDOW[1], "{}", notice.bottom());
}

/// The status bar reminders, as the labels the window shows.
const REMINDERS: [&str; 8] = [
    "Writes: Glyph only",
    "Writes: Color only",
    "Writes: Background only",
    "Writes: Glyph and Color",
    "Writes: Glyph and Background",
    "Writes: Color and Background",
    FILL_EVERYWHERE_IN_FRAME,
    FILL_EVERYWHERE_IN_EVERY_FRAME,
];

#[test]
fn the_default_settings_show_no_reminder_in_the_status_bar() {
    let mut window = window();
    window.state_mut().perform(Action::Fill);
    window.run();
    for text in REMINDERS {
        assert!(window.query_by_label(text).is_none(), "{text}");
    }
}

#[test]
fn an_unusual_setting_is_reminded_in_the_status_bar_and_forgotten_with_it() {
    let mut window = window();
    click_label(&mut window, WRITES_COLOR);
    click_label(&mut window, WRITES_BACKGROUND);
    assert!(window.query_by_label(WRITES_GLYPH_ONLY).is_some());
    click_label(&mut window, WRITES_COLOR);
    click_label(&mut window, WRITES_BACKGROUND);
    assert!(window.query_by_label(WRITES_GLYPH_ONLY).is_none());
    window.state_mut().perform(Action::Fill);
    window.run();
    click_label(&mut window, FILL_EVERYWHERE);
    assert!(window.query_by_label(FILL_EVERYWHERE_IN_FRAME).is_some());
    click_label(&mut window, FILL_ALL_FRAMES);
    assert!(
        window
            .query_by_label(FILL_EVERYWHERE_IN_EVERY_FRAME)
            .is_some()
    );
    assert!(window.query_by_label(FILL_EVERYWHERE_IN_FRAME).is_none());
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(
        window
            .query_by_label(FILL_EVERYWHERE_IN_EVERY_FRAME)
            .is_none(),
        "Fill is on no button"
    );
}

#[test]
fn the_reminders_fit_the_status_line_of_the_smallest_window() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    // The toggles lie below the visible foot of the column at this size: set the settings
    // directly, which is what the reminder is for.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Color);
    session.fill.everywhere = true;
    session.fill.all_frames = true;
    window.state_mut().perform(Action::Fill);
    window.run();
    window.event(Event::PointerMoved(cell_center(&window, 4, 4)));
    window.run();
    for text in [WRITES_GLYPH_AND_BACKGROUND, FILL_EVERYWHERE_IN_EVERY_FRAME] {
        let rect = window.get_by_label(text).rect();
        assert!(rect.right() <= MIN_WINDOW[0], "{text}: {}", rect.right());
        assert!(rect.bottom() <= MIN_WINDOW[1], "{text}: {}", rect.bottom());
    }
    // With the eraser notice too, the fill reminder still fits and Color only gives way.
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Color);
    session.toggle_channel(Channel::Glyph);
    session.toggle_channel(Channel::Background);
    assert!(session.set_right_tool(Tool::Fill));
    window.state_mut().perform(Action::Eraser);
    window.run();
    click(&mut window, 4, 4);
    assert!(window.query_by_label(ERASES_NOTHING).is_some());
    assert!(window.query_by_label(WRITES_COLOR_ONLY).is_none());
    for text in [ERASES_NOTHING, FILL_EVERYWHERE_IN_EVERY_FRAME] {
        let rect = window.get_by_label(text).rect();
        assert!(rect.right() <= MIN_WINDOW[0], "{text}: {}", rect.right());
    }
}

#[test]
fn a_swatch_edit_shows_its_area_and_the_hex_field_without_scrolling() {
    for fill in [false, true] {
        for by_double_click in [false, true] {
            let mut window = window();
            if fill {
                window.state_mut().perform(Action::Fill);
                window.run();
            }
            if by_double_click {
                let name = swatch_name(ColorId(0));
                let pos = window.get_by_label(&name).rect().center();
                send(
                    &mut window,
                    [
                        Event::PointerMoved(pos),
                        button(pos, PointerButton::Primary, true),
                        button(pos, PointerButton::Primary, false),
                        button(pos, PointerButton::Primary, true),
                        button(pos, PointerButton::Primary, false),
                    ],
                );
            } else {
                window
                    .get_by_role_and_label(Role::Button, "Edit shared swatch")
                    .click();
                window.run();
            }
            assert!(window.state().editor.session.palette_edit().is_some());
            let canvas = window.get_by_label("Canvas").rect();
            let hex = window.get_by_role(Role::TextInput).rect();
            let done = window.get_by_role_and_label(Role::Button, EDIT_DONE).rect();
            let case = format!("fill {fill}, double-click {by_double_click}");
            for (name, rect) in [("hex field", hex), ("Done", done)] {
                assert!(
                    rect.top() >= canvas.top(),
                    "{name} above the column: {case}"
                );
                assert!(
                    rect.bottom() <= canvas.bottom(),
                    "{name} below the column: {case}"
                );
            }
        }
    }
}
