use asciitect_app::editor::Editor;
use asciitect_app::glyphs::{self, GlyphSheet, GlyphTabs};
use asciitect_core::{Document, Font, GlyphId};
use asciitect_text::FontsText;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Modifiers, MouseWheelUnit, Shape, TouchPhase, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

type Sheet = Harness<'static, (Editor, GlyphSheet, GlyphTabs)>;

/// The sheet alone at `size`, on a font of `count` glyphs whose ids run down from `count`.
fn sheet(count: u32, size: Vec2) -> Sheet {
    let mut font = Font::new(1, 1).unwrap();
    for id in (1..=count).rev() {
        font.insert(GlyphId(id), None, vec![true]).unwrap();
    }
    let editor = Editor::new(Document::new(1, 1, font).unwrap());
    let mut window = Harness::builder()
        .with_size(size)
        .with_max_steps(100)
        .build_ui_state(
            |ui, (editor, sheet, tabs): &mut (Editor, GlyphSheet, GlyphTabs)| {
                glyphs::show(ui, editor, sheet, tabs, |_| {});
            },
            (editor, GlyphSheet::default(), GlyphTabs::default()),
        );
    window.run();
    window
}

#[test]
fn a_large_sheet_only_builds_visible_tiles_and_keeps_the_last_glyph_reachable() {
    let mut window = sheet(2000, vec2(280.0, 260.0));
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

#[test]
fn the_sheet_has_no_glyph_size_setting() {
    let window = sheet(10, vec2(280.0, 260.0));
    assert!(window.query_by_role(Role::Slider).is_none());
    assert!(window.query_by_label_contains("Glyph size").is_none());
}

#[test]
fn a_sheet_too_long_to_fit_shows_its_scroll_bar_without_being_hovered() {
    // Inside the harness margins, 254 points hold exactly eight 30-point tiles: a bar laid over
    // the content would cover the last column.
    let window = sheet(2000, vec2(270.0, 260.0));
    let bar = window.get_by_role(Role::ScrollBar).rect();
    let painted = window.output().shapes.iter().any(|clipped| {
        matches!(&clipped.shape, Shape::Rect(rect)
            if rect.fill.a() > 0 && bar.expand(0.5).contains_rect(rect.rect))
    });
    assert!(painted, "the bar is drawn before the pointer comes near it");
    for tile in window.query_all_by_label_contains("Glyph #") {
        assert!(
            tile.rect().right() <= bar.left(),
            "no glyph lies under the bar: {:?} against {bar:?}",
            tile.rect()
        );
    }
}

#[test]
fn the_scroll_bar_costs_the_glyph_panel_no_column() {
    let window = crate::common::window();
    let first = window.get_by_label(&FontsText::NoGlyph.to_string()).rect();
    let row = window
        .query_all_by_label_contains("Glyph ")
        .filter(|tile| (tile.rect().top() - first.top()).abs() < 0.5)
        .count();
    // "No glyph" and the seven glyphs after it: as many as before the bar was drawn.
    assert_eq!(row + 1, 8);
}
