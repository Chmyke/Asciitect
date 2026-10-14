use asciitect_app::editor::Editor;
use asciitect_app::glyphs::{self, GlyphSheet};
use asciitect_core::{Document, Font, GlyphId};
use eframe::egui::{Event, Modifiers, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

#[test]
fn a_large_sheet_only_builds_visible_tiles_and_keeps_the_last_glyph_reachable() {
    let mut font = Font::new(1, 1).unwrap();
    for id in (1..=2000).rev() {
        font.insert(GlyphId(id), None, vec![true]).unwrap();
    }
    let editor = Editor::new(Document::new(1, 1, font).unwrap());
    let mut window = Harness::builder()
        .with_size(vec2(280.0, 260.0))
        .with_max_steps(100)
        .build_ui_state(
            |ui, (editor, sheet): &mut (Editor, GlyphSheet)| glyphs::show(ui, editor, sheet),
            (editor, GlyphSheet::default()),
        );
    window.run();
    assert!(
        window.query_all_by_label_contains("Glyph #").count() < 100,
        "off-screen glyphs must not create widgets"
    );
    assert!(window.query_by_label("Glyph #1").is_none());
    let point = window.get_by_label("Glyph #2000").rect().center();
    window.event(Event::PointerMoved(point));
    window.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -100_000.0),
        modifiers: Modifiers::NONE,
        phase: TouchPhase::Move,
    });
    window.run();
    window.get_by_label("Glyph #1").click();
    window.run();
    assert_eq!(window.state().0.session.brush.glyph, Some(GlyphId(1)));
}
