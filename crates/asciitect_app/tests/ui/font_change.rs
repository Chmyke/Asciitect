//! A glyph the applied font has no character for stays a glyph like the others.

use crate::common::*;
use asciitect_core::Tool;
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

#[test]
fn a_glyph_the_applied_font_lacks_takes_the_fill() {
    let mut window = window();
    let corner = window
        .state()
        .editor
        .session
        .doc()
        .font
        .by_char('╭')
        .unwrap();
    window.state_mut().editor.session.brush.glyph = Some(corner);
    click(&mut window, 1, 1);
    assert_eq!(char_at(&window, 1, 1), Some('╭'));
    press(&mut window, "Fonts…");
    press(&mut window, "VGA 8×16");
    press(&mut window, "Apply font");
    window.run();
    let hash = window
        .state()
        .editor
        .session
        .doc()
        .font
        .by_char('#')
        .unwrap();
    let session = &mut window.state_mut().editor.session;
    session.tool = Tool::Fill;
    session.brush.glyph = Some(hash);
    click(&mut window, 1, 1);
    assert_eq!(char_at(&window, 1, 1), Some('#'));
}
