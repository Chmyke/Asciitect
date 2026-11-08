//! The Shapes button and its variants, the rectangle, the ellipse and the five styles of box: a
//! click on the button already chosen opens its menu, each style row shows a small frame drawn
//! with the drawing's font and is greyed when that font lacks some of its characters, and the
//! keys U and K choose the plain rectangle and the box. The Brush group follows the tool: the
//! tip of the pencil or the eraser, the thickness of Rectangle and Ellipse, greyed for the
//! box.

use crate::common::*;
use asciitect_app::editor::Editor;
use asciitect_app::shortcuts::Action;
use asciitect_app::tools::frame_cells;
use asciitect_core::{BoxStyle, Document, RectShape, Tool};
use asciitect_text::{Phrase, ToolText};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{
    Event, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, Shape, TextureId, TouchPhase,
    vec2,
};
use egui_kittest::Node;
use egui_kittest::kittest::{By, NodeT, Queryable};

/// The names of the rows of the menu of the Shapes button, in its order: the two shapes, then
/// the styles of box.
const ROWS: [&str; 7] = [
    "Rectangle",
    "Ellipse",
    "Single",
    "Double",
    "Heavy",
    "Rounded",
    "ASCII",
];

fn session(window: &Window) -> &asciitect_core::Session {
    &window.state().editor.session
}

fn click_rect(window: &mut Window) {
    tool_button(window, Action::Rect).click();
    window.run();
}

/// The row called `name` in the open menu: the button of that name right of the column.
fn row<'a>(window: &'a Window, name: &str) -> Option<Node<'a>> {
    let column = tool_button(window, Action::Rect).rect();
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label == name)
        })
        .find(|node| node.rect().left() >= column.right())
}

/// How many rows of the Shapes menu show.
fn menu_rows(window: &Window) -> usize {
    ROWS.iter()
        .filter(|name| row(window, name).is_some())
        .count()
}

/// The name the Shapes button reads.
fn rect_name(window: &Window) -> String {
    tool_button(window, Action::Rect)
        .accesskit_node()
        .label()
        .unwrap()
        .to_string()
}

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

fn press(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

/// The window on a blank 16 x 8 drawing in `font`.
fn window_in(font: asciitect_core::Font) -> Window {
    let mut app = asciitect_app::App::new();
    app.editor = Editor::new(Document::new(16, 8, font).unwrap());
    window_of(app)
}

/// Opens the menu of the Shapes button, choosing the rectangle first.
fn open_menu(window: &mut Window) {
    // The key of a group already in use steps to its next variant: choose Rect only once.
    if session(window).tool != Tool::Rect {
        window.state_mut().perform(Action::Rect);
        window.run();
    }
    click_rect(window);
    assert_eq!(menu_rows(window), 7, "the menu opens");
}

/// Whether a tooltip with `words` shows once the pointer, moved to `at`, has rested there. It
/// moves even when it was at `at` already: a tooltip waits for a move since the last click.
fn tooltip_shows(window: &mut Window, at: Pos2, words: &str) -> bool {
    send(
        window,
        [
            Event::PointerMoved(at + vec2(1.0, 0.0)),
            Event::PointerMoved(at),
        ],
    );
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    window.query_all(By::new()).any(|node| {
        node.accesskit_node().role() == Role::Label
            && node
                .accesskit_node()
                .value()
                .is_some_and(|value| value.contains(words))
    })
}

#[test]
fn a_second_click_opens_seven_rows_and_a_style_makes_the_button_a_box() {
    let mut window = window();
    assert_eq!(rect_name(&window), "Rectangle");
    click_rect(&mut window);
    assert_eq!(session(&window).tool, Tool::Rect);
    assert_eq!(menu_rows(&window), 0, "the first click opens no menu");
    click_rect(&mut window);
    assert_eq!(menu_rows(&window), 7, "the second click opens the menu");
    let column = tool_button(&window, Action::Rect).rect();
    let rows: Vec<Rect> = ROWS
        .iter()
        .map(|name| row(&window, name).unwrap().rect())
        .collect();
    for pair in rows.windows(2) {
        assert!(
            pair[0].bottom() <= pair[1].top(),
            "in the order of the menu"
        );
    }
    assert!(rows.iter().all(|rect| rect.left() >= column.right()));
    let lit = |window: &Window, name| {
        row(window, name).unwrap().accesskit_node().toggled() == Some(Toggled::True)
    };
    assert!(lit(&window, "Rectangle"));
    assert!(!lit(&window, "Double"));
    let at = row(&window, "Double").unwrap().rect().center();
    click_at(&mut window, at);
    assert_eq!(menu_rows(&window), 0, "a choice closes the menu");
    assert_eq!(session(&window).tool, Tool::Rect);
    assert_eq!(session(&window).rect_shape(), RectShape::Box);
    assert_eq!(session(&window).box_style(), BoxStyle::Double);
    assert_eq!(rect_name(&window), "Box", "the button shows the box");
    click_rect(&mut window);
    assert!(lit(&window, "Double"));
    assert!(!lit(&window, "Rectangle"));
    let at = row(&window, "Rectangle").unwrap().rect().center();
    click_at(&mut window, at);
    assert_eq!(session(&window).rect_shape(), RectShape::Plain);
    assert_eq!(session(&window).box_style(), BoxStyle::Double, "kept for K");
    assert_eq!(rect_name(&window), "Rectangle");
}

#[test]
fn escape_or_a_click_outside_closes_the_menu_and_changes_nothing() {
    let mut window = window();
    open_menu(&mut window);
    press(&mut window, Key::Escape);
    assert_eq!(menu_rows(&window), 0, "Escape closes the menu");
    open_menu(&mut window);
    let outside = cell_center(&window, 8, 4);
    click_at(&mut window, outside);
    assert_eq!(menu_rows(&window), 0, "a click outside closes the menu");
    assert_eq!(session(&window).rect_shape(), RectShape::Plain);
    assert_eq!(session(&window).tool, Tool::Rect);
}

#[test]
fn k_takes_the_box_in_its_last_style_and_u_the_plain_rectangle() {
    let mut window = window();
    press(&mut window, Key::K);
    assert_eq!(session(&window).tool, Tool::Rect);
    assert_eq!(session(&window).rect_shape(), RectShape::Box);
    assert_eq!(session(&window).box_style(), BoxStyle::Single);
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_box_style(BoxStyle::Heavy)
    );
    press(&mut window, Key::U);
    assert_eq!(session(&window).tool, Tool::Rect);
    assert_eq!(session(&window).rect_shape(), RectShape::Plain);
    assert_eq!(rect_name(&window), "Rectangle");
    press(&mut window, Key::B);
    press(&mut window, Key::K);
    assert_eq!(session(&window).rect_shape(), RectShape::Box);
    assert_eq!(
        session(&window).box_style(),
        BoxStyle::Heavy,
        "its last style"
    );
    assert_eq!(rect_name(&window), "Box");
    // A box drawn with K writes its frame.
    drag(&mut window, &[(1, 1), (4, 3)]);
    assert_eq!(char_at(&window, 1, 1), Some('┏'));
    assert_eq!(char_at(&window, 2, 1), Some('━'));
    assert_eq!(char_at(&window, 4, 3), Some('┛'));
}

#[test]
fn a_font_without_heavy_or_rounded_lines_greys_their_rows_and_says_what_it_lacks() {
    let mut window = window_in(tall_font());
    open_menu(&mut window);
    for (name, greyed) in [
        ("Single", false),
        ("Double", false),
        ("Heavy", true),
        ("Rounded", true),
        ("ASCII", false),
    ] {
        let node = row(&window, name).unwrap();
        assert_eq!(node.accesskit_node().is_disabled(), greyed, "{name}");
    }
    // A click on a greyed row does nothing.
    let at = row(&window, "Heavy").unwrap().rect().center();
    click_at(&mut window, at);
    assert_eq!(session(&window).rect_shape(), RectShape::Plain);
    assert_eq!(session(&window).box_style(), BoxStyle::Single);
    open_menu_again(&mut window);
    let at = row(&window, "Heavy").unwrap().rect().center();
    assert!(tooltip_shows(&mut window, at, "This font has no ━ ┃ ┏ ┓"));
    let missing = ToolText::FontLacks {
        chars: session(&window).box_offered(BoxStyle::Rounded).unwrap_err(),
    }
    .show()
    .into_owned();
    assert!(missing.contains('╭'), "{missing}");
    let at = row(&window, "Rounded").unwrap().rect().center();
    assert!(tooltip_shows(&mut window, at, &missing));
}

/// Opens the menu when a click left it closed.
fn open_menu_again(window: &mut Window) {
    if menu_rows(window) == 0 {
        click_rect(window);
    }
    assert_eq!(menu_rows(window), 7);
}

/// The glyph images the last frame drew inside `area`.
fn glyphs_in(window: &Window, area: Rect) -> Vec<Rect> {
    fn collect(shape: &Shape, found: &mut Vec<Rect>) {
        match shape {
            Shape::Mesh(mesh) if mesh.texture_id != TextureId::default() => {
                found.push(mesh.calc_bounds());
            }
            Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut found);
    }
    found.retain(|rect| area.expand(0.5).contains_rect(*rect));
    found
}

#[test]
fn each_style_row_paints_its_frame_with_the_glyphs_of_the_drawings_font() {
    for (font, painted) in [
        (asciitect_io::default_font(), [6, 6, 6, 6, 6]),
        // The PC font has neither heavy lines nor arcs, but the rounded frame's straight lines.
        (tall_font(), [6, 6, 0, 2, 6]),
    ] {
        let mut window = window_in(font.clone());
        open_menu(&mut window);
        send(&mut window, [Event::PointerGone]);
        for (name, painted) in ROWS[2..].iter().zip(painted) {
            let rect = row(&window, name).unwrap().rect();
            let square = Rect::from_min_size(rect.min, vec2(rect.height(), rect.height()));
            let glyphs = glyphs_in(&window, square);
            assert_eq!(glyphs.len(), painted, "{name}: {glyphs:?}");
            // Each glyph sits in its cell of the frame, in the proportions of the font.
            let cells = frame_cells(&font, square);
            for glyph in glyphs {
                assert!(
                    cells
                        .iter()
                        .any(|cell| cell.expand(0.5).contains_rect(glyph)),
                    "{name}: {glyph:?} in {cells:?}"
                );
            }
        }
    }
}

fn text(key: ToolText) -> String {
    key.show().into_owned()
}

/// A wheel event of `lines` notches (up is positive).
fn wheel(lines: f32) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, lines),
        phase: TouchPhase::Move,
        modifiers: Default::default(),
    }
}

fn thickness(window: &Window) -> u8 {
    session(window).thickness()
}

/// A press of a bracket key as a keyboard sends it, with its text.
fn bracket(window: &mut Window, key: Key, typed: &str) {
    window.input_mut().events.extend([
        Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        },
        Event::Text(typed.to_owned()),
    ]);
    window.run();
}

#[test]
fn the_brush_group_shows_the_tip_for_the_pencil_and_the_thickness_for_the_shapes() {
    let mut window = window();
    assert!(brush_button(&window).accesskit_node().label().is_some());
    for action in [Action::Rect, Action::Ellipse] {
        window.state_mut().perform(action);
        window.run();
        let button = thickness_button(&window);
        assert_eq!(
            button.accesskit_node().label().unwrap(),
            text(ToolText::Thickness { size: 1 }),
            "{action:?}"
        );
        assert!(!button.accesskit_node().is_disabled(), "{action:?}");
    }
    // Its menu has the stepper and no shape.
    thickness_button(&window).click();
    window.run();
    assert!(
        window
            .query_by_role_and_label(Role::SpinButton, &text(ToolText::ThicknessField))
            .is_some()
    );
    assert!(
        window
            .query_by_role_and_label(Role::Button, &text(ToolText::BrushVertical))
            .is_none(),
        "no shapes for a thickness"
    );
    window
        .get_by_role_and_label(Role::Button, &text(ToolText::ThicknessThicker))
        .click();
    window.run();
    assert_eq!(thickness(&window), 2);
    press(&mut window, Key::Escape);
    // The pencil on the left leads with its tip again; the thickness stays.
    window.state_mut().perform(Action::Pencil);
    window.run();
    assert!(
        window
            .query_by_label(&text(ToolText::Thickness { size: 2 }))
            .is_none()
    );
    assert_eq!(
        brush_button(&window).accesskit_node().label().unwrap(),
        text(ToolText::BrushShape {
            name: text(ToolText::BrushRound),
            size: 1,
        })
    );
}

#[test]
fn a_shape_on_the_left_leads_the_group_over_a_pencil_on_the_right_and_the_right_shape_follows() {
    let mut window = window();
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Pencil)
    );
    window.state_mut().perform(Action::Rect);
    window.run();
    bracket(&mut window, Key::CloseBracket, "]");
    assert_eq!(thickness(&window), 2, "the left shape leads");
    assert_eq!(session(&window).tip(Tool::Pencil).unwrap().size, 1);
    // A left tool with neither tip nor thickness: the right one decides.
    assert!(
        window
            .state_mut()
            .editor
            .session
            .set_right_tool(Tool::Ellipse)
    );
    window.state_mut().perform(Action::Picker);
    window.run();
    assert!(thickness_button(&window).accesskit_node().label().is_some());
    bracket(&mut window, Key::CloseBracket, "]");
    assert_eq!(thickness(&window), 3);
    bracket(&mut window, Key::OpenBracket, "[");
    assert_eq!(thickness(&window), 2);
}

#[test]
fn the_keys_and_the_wheel_change_the_thickness_within_its_range() {
    let mut window = window();
    window.state_mut().perform(Action::Rect);
    window.run();
    for _ in 0..3 {
        bracket(&mut window, Key::OpenBracket, "[");
    }
    assert_eq!(thickness(&window), 1, "kept at the thinnest");
    window.state_mut().editor.session.set_thickness(20);
    window.run();
    bracket(&mut window, Key::CloseBracket, "]");
    assert_eq!(thickness(&window), 20, "kept at the thickest");
    let at = thickness_button(&window).rect().center();
    send(&mut window, [Event::PointerMoved(at), wheel(-1.0)]);
    assert_eq!(thickness(&window), 19);
    send(&mut window, [wheel(1.0)]);
    assert_eq!(thickness(&window), 20);
    // A rectangle of thickness 2 writes a ring two cells deep.
    window.state_mut().editor.session.set_thickness(2);
    window.run();
    drag(&mut window, &[(0, 0), (5, 5)]);
    assert_eq!(painted(&window), 36 - 4);
}

#[test]
fn the_box_greys_the_group_says_why_and_takes_neither_keys_nor_wheel() {
    let mut window = window();
    window.state_mut().editor.session.set_thickness(5);
    press(&mut window, Key::K);
    let button = thickness_button(&window);
    assert!(button.accesskit_node().is_disabled());
    assert_eq!(
        button.accesskit_node().label().unwrap(),
        text(ToolText::Thickness { size: 1 }),
        "a box line is one cell thick"
    );
    let at = button.rect().center();
    bracket(&mut window, Key::CloseBracket, "]");
    send(&mut window, [Event::PointerMoved(at), wheel(1.0)]);
    assert_eq!(thickness(&window), 5, "nothing changes");
    assert!(tooltip_shows(
        &mut window,
        at,
        &text(ToolText::TipBoxThickness)
    ));
    // The plain rectangle takes its thickness back.
    press(&mut window, Key::U);
    assert_eq!(
        thickness_button(&window).accesskit_node().label().unwrap(),
        text(ToolText::Thickness { size: 5 })
    );
}

#[test]
fn the_box_preview_shows_the_joined_characters_the_release_writes() {
    let mut window = window();
    press(&mut window, Key::K);
    drag(&mut window, &[(1, 1), (5, 4)]);
    // A second box crossing the first: its preview, the button still held, joins it.
    let (from, to) = (cell_center(&window, 3, 0), cell_center(&window, 7, 2));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    let preview = window.state().editor.session.preview_cells();
    let font = &window.state().editor.session.doc().font;
    let at = |x, y| {
        preview
            .iter()
            .find(|(cell, _, _)| *cell == (x, y))
            .and_then(|(_, _, glyph)| *glyph)
            .and_then(|glyph| font.get(glyph)?.ch())
    };
    assert_eq!(at(3, 1), Some('┼'), "the crossing on the top edge");
    assert_eq!(at(5, 2), Some('┼'), "the crossing on the right edge");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(char_at(&window, 3, 1), Some('┼'));
    assert_eq!(char_at(&window, 5, 2), Some('┼'));
}
