//! The new keyboard actions, each driven by its default key: colours, writes, frames, layers,
//! the grid, the glyph window, the shortcuts and the variants of a tool.

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_core::{
    Channel, ColorId, Document, Palette, RectShape, SelectShape, TextShape, Tool, Well,
};
use eframe::egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn shifted(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::SHIFT, key);
    window.run();
}

/// A press of a key of the top row, by its position, with the sign it types.
fn digit(window: &mut Window, key: Key, shift: bool, text: &str) {
    let modifiers = if shift {
        Modifiers::SHIFT
    } else {
        Modifiers::NONE
    };
    play_events(window, typed_key(key, Some(key), modifiers, Some(text)));
}

/// A press of a sign key, `shift` held when the sign needs it.
fn sign(window: &mut Window, key: Key, shift: bool, text: &str) {
    digit(window, key, shift, text);
}

fn glyph_well(window: &Window) -> Option<ColorId> {
    window.state().editor.session.brush_entry(Well::Glyph)
}

fn background_well(window: &Window) -> Option<ColorId> {
    window.state().editor.session.brush_entry(Well::Background)
}

/// A window on a drawing of `frames` frames, `layers` layers and `colors` palette colors.
fn drawing(frames: usize, layers: usize, colors: usize) -> Window {
    let font = Editor::blank(16, 8).unwrap().session.doc().font.clone();
    let mut doc = Document::new(16, 8, font).unwrap();
    doc.palette = Palette::from_colors(
        (0..colors)
            .map(|n| asciitect_core::Rgb::new(n as u8 * 20, 40, 90))
            .collect(),
    );
    let mut app = App::new();
    app.editor = Editor::new(doc);
    for _ in 1..frames {
        app.editor.session.insert_frame(false).unwrap();
    }
    for _ in 1..layers {
        app.editor.session.insert_layer().unwrap();
    }
    app.editor.session.set_frame(0);
    app.editor.session.set_layer(0);
    window_of(app)
}

#[test]
fn digit_2_sets_glyph_color_2() {
    let mut window = window();
    digit(&mut window, Key::Num2, false, "2");
    assert_eq!(glyph_well(&window), Some(ColorId(1)));
}

#[test]
fn shift_2_sets_background_2() {
    let mut window = window();
    digit(&mut window, Key::Num2, true, "@");
    assert_eq!(background_well(&window), Some(ColorId(1)));
}

#[test]
fn shift_0_clears_background() {
    let mut window = window();
    digit(&mut window, Key::Num3, true, "#");
    assert_eq!(background_well(&window), Some(ColorId(2)));
    digit(&mut window, Key::Num0, true, ")");
    assert_eq!(background_well(&window), None);
}

#[test]
fn digit_9_with_a_four_color_palette_changes_nothing() {
    let mut window = drawing(1, 1, 4);
    digit(&mut window, Key::Num2, false, "2");
    digit(&mut window, Key::Num9, false, "9");
    assert_eq!(glyph_well(&window), Some(ColorId(1)));
    digit(&mut window, Key::Num9, true, "(");
    assert_eq!(background_well(&window), None);
}

#[test]
fn angle_brackets_step_the_color_without_wrapping() {
    let mut window = drawing(1, 1, 4);
    window
        .state_mut()
        .editor
        .session
        .set_brush_color(Well::Glyph, ColorId(0));
    sign(&mut window, Key::Comma, true, "<");
    assert_eq!(glyph_well(&window), Some(ColorId(0)), "no wrap below");
    for _ in 0..5 {
        sign(&mut window, Key::Period, true, ">");
    }
    assert_eq!(glyph_well(&window), Some(ColorId(3)), "no wrap above");
    sign(&mut window, Key::Comma, true, "<");
    assert_eq!(glyph_well(&window), Some(ColorId(2)));
}

#[test]
fn f2_f3_f4_toggle_the_writes_but_never_the_last() {
    let mut window = window();
    let has = |window: &Window, channel| window.state().editor.session.mask().has(channel);
    key(&mut window, Key::F2);
    assert!(!has(&window, Channel::Glyph));
    key(&mut window, Key::F3);
    assert!(!has(&window, Channel::Color));
    key(&mut window, Key::F4);
    assert!(has(&window, Channel::Background), "the last one stays on");
    key(&mut window, Key::F2);
    assert!(has(&window, Channel::Glyph));
    key(&mut window, Key::F4);
    assert!(!has(&window, Channel::Background));
}

#[test]
fn comma_and_period_step_frames_and_stop_at_the_ends() {
    let mut window = drawing(3, 1, 4);
    let frame = |window: &Window| window.state().editor.session.frame();
    sign(&mut window, Key::Comma, false, ",");
    assert_eq!(frame(&window), 0, "no wrap below");
    sign(&mut window, Key::Period, false, ".");
    sign(&mut window, Key::Period, false, ".");
    assert_eq!(frame(&window), 2);
    sign(&mut window, Key::Period, false, ".");
    assert_eq!(frame(&window), 2, "no wrap above");
    sign(&mut window, Key::Comma, false, ",");
    assert_eq!(frame(&window), 1);
}

#[test]
fn home_end_first_last_frame() {
    let mut window = drawing(3, 1, 4);
    key(&mut window, Key::End);
    assert_eq!(window.state().editor.session.frame(), 2);
    key(&mut window, Key::Home);
    assert_eq!(window.state().editor.session.frame(), 0);
}

#[test]
fn shift_space_plays_then_pauses() {
    let mut window = drawing(3, 1, 4);
    let playing = |window: &Window| window.state().panels.animation.playback.is_playing();
    shifted(&mut window, Key::Space);
    assert!(playing(&window));
    shifted(&mut window, Key::Space);
    assert!(!playing(&window));
}

#[test]
fn n_adds_a_frame() {
    let mut window = window();
    key(&mut window, Key::N);
    assert_eq!(window.state().editor.session.doc().frames().len(), 2);
}

#[test]
fn shift_n_adds_a_layer_above() {
    let mut window = window();
    shifted(&mut window, Key::N);
    let session = &window.state().editor.session;
    assert_eq!(session.doc().layers().len(), 2);
    assert_eq!(
        session.layer(),
        1,
        "the new layer is the current one, on top"
    );
}

#[test]
fn shift_o_toggles_onion() {
    let mut window = window();
    let before = window.state().panels.animation.onion;
    shifted(&mut window, Key::O);
    assert_eq!(window.state().panels.animation.onion, !before);
    shifted(&mut window, Key::O);
    assert_eq!(window.state().panels.animation.onion, before);
}

#[test]
fn page_up_down_change_the_current_layer() {
    let mut window = drawing(1, 3, 4);
    let layer = |window: &Window| window.state().editor.session.layer();
    key(&mut window, Key::PageUp);
    assert_eq!(layer(&window), 1);
    key(&mut window, Key::PageUp);
    key(&mut window, Key::PageUp);
    assert_eq!(layer(&window), 2, "stops at the top");
    key(&mut window, Key::PageDown);
    assert_eq!(layer(&window), 1);
    key(&mut window, Key::PageDown);
    key(&mut window, Key::PageDown);
    assert_eq!(layer(&window), 0, "stops at the bottom");
}

#[test]
fn shift_g_toggles_the_grid() {
    let mut window = window();
    let before = window.state().panels.surface.grid;
    window.key_press_modifiers(Modifiers::SHIFT, Key::G);
    window.run();
    assert_eq!(window.state().panels.surface.grid, !before);
}

#[test]
fn shift_k_opens_the_glyph_window() {
    let mut window = window();
    assert!(!window.state().panels.colors.glyph_window_open);
    shifted(&mut window, Key::K);
    assert!(window.state().panels.colors.glyph_window_open);
    // It opens, never closes.
    shifted(&mut window, Key::K);
    assert!(window.state().panels.colors.glyph_window_open);
}

#[test]
fn ctrl_shift_z_redoes() {
    let mut window = window();
    click(&mut window, 2, 2);
    assert_eq!(painted(&window), 1);
    window.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    window.run();
    assert_eq!(painted(&window), 0);
    let both = Modifiers {
        shift: true,
        ..Modifiers::COMMAND
    };
    window.key_press_modifiers(both, Key::Z);
    window.run();
    assert_eq!(painted(&window), 1);
}

#[test]
fn question_mark_opens_the_shortcuts() {
    let mut window = window();
    sign(&mut window, Key::Slash, true, "?");
    assert!(window.query_by_label("Search shortcuts").is_some());
}

#[test]
fn m_cycles_select_lasso_wand() {
    let mut window = window();
    let shape = |window: &Window| window.state().editor.session.select_shape();
    key(&mut window, Key::M);
    assert_eq!(window.state().editor.session.tool, Tool::Select);
    assert_eq!(shape(&window), SelectShape::Rect);
    key(&mut window, Key::M);
    assert_eq!(shape(&window), SelectShape::Lasso);
    key(&mut window, Key::M);
    assert_eq!(shape(&window), SelectShape::Wand);
    key(&mut window, Key::M);
    assert_eq!(shape(&window), SelectShape::Rect);
}

#[test]
fn u_cycles_the_rectangle_the_ellipse_and_the_box() {
    let mut window = window();
    let tool = |window: &Window| window.state().editor.session.tool;
    let shape = |window: &Window| window.state().editor.session.rect_shape();
    key(&mut window, Key::U);
    assert_eq!(tool(&window), Tool::Rect);
    assert_eq!(shape(&window), RectShape::Plain);
    key(&mut window, Key::U);
    assert_eq!(tool(&window), Tool::Ellipse);
    key(&mut window, Key::U);
    assert_eq!(tool(&window), Tool::Rect);
    assert_eq!(shape(&window), RectShape::Box);
    key(&mut window, Key::U);
    assert_eq!(tool(&window), Tool::Rect);
    assert_eq!(shape(&window), RectShape::Plain);
    // O and K choose their own directly.
    key(&mut window, Key::K);
    assert_eq!(shape(&window), RectShape::Box);
    key(&mut window, Key::O);
    assert_eq!(tool(&window), Tool::Ellipse);
}

#[test]
fn q_keeps_lasso() {
    let mut window = window();
    key(&mut window, Key::M);
    key(&mut window, Key::Q);
    key(&mut window, Key::Q);
    assert_eq!(
        window.state().editor.session.select_shape(),
        SelectShape::Lasso
    );
}

#[test]
fn t_cycles_text_big_letters_big_pixels() {
    let mut window = window();
    let shape = |window: &Window| window.state().editor.session.text_shape();
    key(&mut window, Key::T);
    assert_eq!(window.state().editor.session.tool, Tool::Text);
    assert_eq!(shape(&window), TextShape::Cells);
    key(&mut window, Key::T);
    assert_eq!(shape(&window), TextShape::Big);
    key(&mut window, Key::T);
    assert_eq!(shape(&window), TextShape::Pixels);
    key(&mut window, Key::T);
    assert_eq!(shape(&window), TextShape::Cells);
}

#[test]
fn no_background_is_a_setting_that_leaves_the_playback_running() {
    let mut window = drawing(3, 1, 4);
    let playing = |window: &Window| window.state().panels.animation.playback.is_playing();
    shifted(&mut window, Key::Space);
    assert!(playing(&window));
    window
        .state_mut()
        .perform(asciitect_app::shortcuts::Action::NoBackground);
    window.run();
    assert!(playing(&window), "like Shift+1 to 9, it does not stop it");
}
