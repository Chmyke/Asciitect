//! The character window by the brush glyph button, and the tabs of the glyph sheet it shares with
//! the Typographer panel.

use crate::common::*;
use asciitect_app::glyphs::Tab;
use asciitect_core::{GlyphCategory, GlyphId};
use asciitect_text::{CommonText, FontsText, Phrase, ToolText};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton, Pos2};
use egui_kittest::Node;
use egui_kittest::kittest::{NodeT, Queryable};

const TAB_NAMES: [&str; 13] = [
    "Recent",
    "Letters",
    "Digits",
    "Punctuation",
    "Math",
    "Arrows",
    "Lines",
    "Blocks",
    "Geometric",
    "Braille",
    "Other",
    "Mine",
    "All",
];

fn open(window: &mut Window) {
    window.get_by_label(&ToolText::BrushGlyph.show()).click();
    window.run();
}

/// The nodes called `label`, the leftmost first: the window is by the button, on the left, and
/// the Typographer panel is at the right edge.
fn by_x<'a>(window: &'a Window, label: &'a str) -> Vec<Node<'a>> {
    let mut nodes: Vec<_> = window.query_all_by_label(label).collect();
    nodes.sort_by(|a, b| a.rect().left().total_cmp(&b.rect().left()));
    nodes
}

/// The one called `label` in the window.
fn in_window<'a>(window: &'a Window, label: &'a str) -> Node<'a> {
    by_x(window, label).into_iter().next().expect(label)
}

fn is_open(window: &Window) -> bool {
    window.state().panels.glyph_window.is_open()
}

/// A press and a release at `at`, one frame each.
fn click_at(window: &mut Window, at: Pos2) {
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
}

fn double_click(window: &mut Window, label: &str) {
    // Time passes first: a click within 0.6 s of the one before last would be a triple click.
    for _ in 0..40 {
        window.step();
    }
    let at = in_window(window, label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
}

fn brush_tab(window: &Window) -> Tab {
    let session = &window.state().editor.session;
    let font = &session.doc().font;
    let glyph = font.get(session.brush.glyph.unwrap()).unwrap();
    Tab::Category(asciitect_core::category(glyph.ch()))
}

#[test]
fn the_button_opens_a_window_beside_it_and_the_window_takes_the_request() {
    let mut window = window();
    assert!(!is_open(&window));
    assert!(
        window
            .query_by_label(&FontsText::GlyphWindowTitle.show())
            .is_none()
    );
    let button = window.get_by_label(&ToolText::BrushGlyph.show()).rect();
    open(&mut window);
    assert!(is_open(&window));
    assert!(!window.state().panels.colors.open_glyph_window);
    let title = window
        .get_by_label(&FontsText::GlyphWindowTitle.show())
        .rect();
    assert!(
        title.left() > button.right(),
        "{title:?} against {button:?}"
    );
    assert!(
        title.top() >= button.top() - 1.0 && title.top() < button.top() + 40.0,
        "{title:?} against {button:?}"
    );
}

#[test]
fn the_window_and_the_panel_offer_the_same_tabs_from_the_font() {
    let mut window = window();
    open(&mut window);
    let font = window.state().editor.session.doc().font.clone();
    let mut expected = vec!["All"];
    for (kind, _) in asciitect_core::categories(&font) {
        expected.push(match kind {
            GlyphCategory::Letters => "Letters",
            GlyphCategory::Digits => "Digits",
            GlyphCategory::Punctuation => "Punctuation",
            GlyphCategory::Math => "Math",
            GlyphCategory::Arrows => "Arrows",
            GlyphCategory::Lines => "Lines",
            GlyphCategory::Blocks => "Blocks",
            GlyphCategory::Geometric => "Geometric",
            GlyphCategory::Braille => "Braille",
            GlyphCategory::Other => "Other",
            GlyphCategory::Mine => "Mine",
        });
    }
    for name in TAB_NAMES {
        let count = by_x(&window, name).len();
        let wanted = if expected.contains(&name) || name == "Recent" {
            2
        } else {
            0
        };
        assert_eq!(count, wanted, "the tab {name}: window and panel");
    }
    assert!(
        by_x(&window, "Recent")
            .iter()
            .all(|tab| tab.accesskit_node().is_disabled()),
        "nothing was used yet: Recent is greyed"
    );
}

#[test]
fn a_click_puts_the_glyph_on_the_brush_and_the_window_stays_open() {
    let mut window = window();
    open(&mut window);
    in_window(&window, "Letters").click();
    window.run();
    in_window(&window, "Glyph A").click();
    window.run();
    assert_eq!(
        window.state().editor.session.brush.glyph,
        Some(GlyphId('A' as u32))
    );
    assert!(is_open(&window));
    assert!(
        by_x(&window, "Recent")
            .iter()
            .all(|tab| !tab.accesskit_node().is_disabled()),
        "the pick is now recent"
    );
}

#[test]
fn the_window_and_the_panel_each_remember_their_own_tab() {
    let mut window = window();
    let home = brush_tab(&window);
    open(&mut window);
    in_window(&window, "Digits").click();
    window.run();
    assert_eq!(
        window.state().panels.glyph_window.tab(),
        Some(Tab::Category(GlyphCategory::Digits))
    );
    assert_eq!(window.state().panels.glyph_tabs.selected(), Some(home));
    assert_ne!(home, Tab::Category(GlyphCategory::Digits));
}

#[test]
fn a_double_click_opens_the_glyph_in_the_editor_and_closes_the_window() {
    let mut window = window();
    window.state_mut().panels.animation.active_tab = true;
    window.run();
    // The Animation tab hides the Typographer panel: the window is by the button all the same.
    open(&mut window);
    in_window(&window, "Letters").click();
    window.run();
    double_click(&mut window, "Glyph B");
    window.run();
    assert_eq!(
        window.state().editor.session.brush.glyph,
        Some(GlyphId('B' as u32))
    );
    assert!(!window.state().panels.animation.active_tab, "Typographer");
    assert!(!is_open(&window));
}

#[test]
fn escape_a_press_outside_and_the_close_button_each_close_the_window() {
    let mut window = window();
    open(&mut window);
    window.key_press(Key::Escape);
    window.run();
    assert!(!is_open(&window), "Escape");

    open(&mut window);
    let outside = window.get_by_label_contains(" uses").rect().center();
    click_at(&mut window, outside);
    window.run();
    assert!(!is_open(&window), "a press outside");

    open(&mut window);
    window.get_by_label(&CommonText::Close.show()).click();
    window.run();
    assert!(!is_open(&window), "the close button");
}

#[test]
fn a_click_inside_keeps_the_window_open_and_a_click_on_the_button_closes_it() {
    let mut window = window();
    open(&mut window);
    let inside = window
        .get_by_label(&FontsText::GlyphWindowTitle.show())
        .rect()
        .center();
    click_at(&mut window, inside);
    window.run();
    assert!(is_open(&window), "inside");
    open(&mut window);
    assert!(!is_open(&window), "the button toggles it closed");
    open(&mut window);
    assert!(is_open(&window), "and open again");
}

#[test]
fn a_dialog_takes_the_window_s_place_and_the_escape_key() {
    let mut window = window();
    open(&mut window);
    window.key_press(Key::F1);
    window.run();
    assert!(window.state().dialog.is_some(), "the help is open");
    assert!(!is_open(&window), "the window gave way to the help");
    window.key_press(Key::Escape);
    window.run();
    assert!(window.state().dialog.is_none(), "Escape closed the help");
}

#[test]
fn the_window_reopens_on_the_last_tab_not_on_the_brush_tab() {
    let mut window = window();
    open(&mut window);
    in_window(&window, "Letters").click();
    window.run();
    window.key_press(Key::Escape);
    window.run();
    open(&mut window);
    assert_eq!(
        window.state().panels.glyph_window.tab(),
        Some(Tab::Category(GlyphCategory::Letters))
    );
    assert!(window.query_by_label("Glyph A").is_some());
}

#[test]
fn the_first_opening_is_on_the_tab_holding_the_brush_glyph() {
    let mut window = window();
    open(&mut window);
    assert_eq!(
        window.state().panels.glyph_window.tab(),
        Some(brush_tab(&window))
    );
}

/// A glyph of the person's own, made and put on the brush, with the window open on the Mine tab.
/// Undoing it takes the glyph, and the tabs it made, out of the font.
fn window_on_a_glyph_the_font_then_loses() -> (Window, GlyphId) {
    let mut window = window();
    let mine = window.state_mut().editor.session.add_glyph(None).unwrap();
    window.state_mut().editor.session.use_glyph(Some(mine));
    window.run();
    open(&mut window);
    in_window(&window, "Mine").click();
    window.run();
    assert_eq!(
        window.state().panels.glyph_window.tab(),
        Some(Tab::Category(GlyphCategory::Mine))
    );
    window.state_mut().editor.session.undo();
    window.run();
    (window, mine)
}

#[test]
fn a_font_without_the_tab_falls_back_to_the_tab_of_the_brush_glyph() {
    let (window, mine) = window_on_a_glyph_the_font_then_loses();
    assert!(is_open(&window));
    let session = &window.state().editor.session;
    assert!(!session.doc().font.contains(mine));
    let shown = window.state().panels.glyph_window.tab().unwrap();
    assert_ne!(shown, Tab::Category(GlyphCategory::Mine));
    assert_ne!(shown, Tab::Recent, "the lost glyph was the only recent one");
    assert!(by_x(&window, "Mine").is_empty());
    assert!(
        by_x(&window, "Recent")
            .iter()
            .all(|tab| tab.accesskit_node().is_disabled())
    );
    assert!(
        window
            .query_by_label(&format!("Glyph #{}", mine.0))
            .is_none()
    );
    let home = session
        .brush
        .glyph
        .and_then(|id| session.doc().font.get(id))
        .map(|glyph| Tab::Category(asciitect_core::category(glyph.ch())));
    assert_eq!(Some(shown), home, "the tab of the glyph on the brush");
}

#[test]
fn while_the_window_is_open_the_button_is_outlined_in_blue() {
    use eframe::egui::{Shape, StrokeKind};
    let outlined = |window: &Window| {
        let button = window.get_by_label(&ToolText::BrushGlyph.show()).rect();
        window.output().shapes.iter().any(|clipped| {
            matches!(&clipped.shape, Shape::Rect(rect)
                if rect.stroke.color == asciitect_app::theme::BLUE
                    && rect.stroke_kind == StrokeKind::Outside
                    && button.contains_rect(rect.rect.shrink(0.5)))
        })
    };
    let mut window = window();
    window.run();
    assert!(!outlined(&window));
    open(&mut window);
    send(&mut window, [Event::PointerGone]);
    assert!(outlined(&window), "the pointer is away: the window does it");
    window.key_press(Key::Escape);
    window.run();
    send(&mut window, [Event::PointerGone]);
    assert!(!outlined(&window));
}

/// A font with a glyph in every category, the last one drawn by hand (it has no character).
fn every_category() -> asciitect_core::Font {
    let mut font = asciitect_core::Font::new(8, 16).unwrap();
    for ch in ['A', '1', '?', '+', '→', '┼', '█', '●', '⠿', '☃'] {
        font.push(Some(ch), vec![true; 128]).unwrap();
    }
    font.push(None, vec![true; 128]).unwrap();
    font
}

#[test]
fn the_tabs_of_a_font_with_every_category_take_one_row() {
    let min = asciitect_app::layout::MIN_WINDOW;
    for size in [USUAL_SIZE, eframe::egui::vec2(min[0], min[1])] {
        let mut app = asciitect_app::App::new();
        app.editor = asciitect_app::editor::Editor::new(
            asciitect_core::Document::new(16, 8, every_category()).unwrap(),
        );
        let window = window_sized(app, size);
        let mut tabs: Vec<_> = window
            .query_all_by_role(Role::Tab)
            .map(|node| node.rect())
            .collect();
        assert_eq!(tabs.len(), TAB_NAMES.len(), "every tab, at {size:?}");
        tabs.sort_by(|a, b| a.left().total_cmp(&b.left()));
        let top = tabs[0].top();
        for pair in tabs.windows(2) {
            assert!((pair[1].top() - top).abs() < 0.5, "one row at {size:?}");
            assert!(pair[0].right() <= pair[1].left(), "apart at {size:?}");
        }
        assert!(tabs.last().unwrap().right() <= size.x, "inside the window");
    }
}

#[test]
fn the_heading_names_the_tab_shown_and_counts_its_glyphs() {
    let mut window = window();
    glyph_tab(&mut window, "Digits");
    let font = window.state().editor.session.doc().font.clone();
    let digits = asciitect_core::categories(&font)
        .into_iter()
        .find(|(kind, _)| *kind == GlyphCategory::Digits)
        .map_or(0, |(_, ids)| ids.len());
    let heading = FontsText::GlyphsHeading {
        tab: "Digits".into(),
        count: digits,
        width: font.cell_w(),
        height: font.cell_h(),
    }
    .show();
    assert!(window.query_by_label(&heading).is_some(), "{heading}");
}
