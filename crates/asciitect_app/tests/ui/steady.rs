//! No widget moves another by accident: hovering a button, toggling it or switching tools
//! leaves every other widget, and the canvas, where it was.

use std::collections::BTreeMap;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::{ADD_COLOR, EDIT_CANCEL, EDIT_DONE, EDIT_SWATCH};
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Document, Font, GlyphId, Palette, Rgb, Tool};
use eframe::egui::accesskit::{NodeId, Role};
use eframe::egui::{Event, Pos2, Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

/// Roles of the widgets a pointer can hover to some effect.
const POINTED: [Role; 8] = [
    Role::Button,
    Role::CheckBox,
    Role::ComboBox,
    Role::RadioButton,
    Role::Slider,
    Role::SpinButton,
    Role::Tab,
    Role::TextInput,
];

/// Where every widget of the window sits, with a name to tell which one moved. A widget
/// without a label or a value has an empty name.
fn places(window: &Window) -> BTreeMap<NodeId, (String, Rect)> {
    window
        .query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .map(|node| {
            let ak = node.accesskit_node();
            let name = ak
                .label()
                .or_else(|| ak.value())
                .filter(|name| !name.is_empty())
                .map(|name| format!("{:?} {name:?}", ak.role()))
                .unwrap_or_default();
            (ak.locate().0, (name, node.rect()))
        })
        .collect()
}

/// The places of the widgets whose name no other widget has.
fn by_unique_name(places: &BTreeMap<NodeId, (String, Rect)>) -> BTreeMap<&str, Rect> {
    let mut seen: BTreeMap<&str, Option<Rect>> = BTreeMap::new();
    for (name, rect) in places.values().filter(|(name, _)| !name.is_empty()) {
        seen.entry(name)
            .and_modify(|twice| *twice = None)
            .or_insert(Some(*rect));
    }
    seen.into_iter()
        .filter_map(|(name, rect)| Some((name, rect?)))
        .collect()
}

/// What moved or changed size between two pictures of the window. A widget whose text
/// changed may change size, as may one that appeared or left (a tooltip, the row of a
/// floating selection): every other widget must stay where it was.
///
/// A widget is followed by its id, and else by its name when no other widget has it: egui
/// numbers a widget without an id of its own after the widgets before it, so one that comes
/// or goes above it changes its id.
fn moves(
    before: &BTreeMap<NodeId, (String, Rect)>,
    after: &BTreeMap<NodeId, (String, Rect)>,
) -> Vec<String> {
    let (unique_before, unique_after) = (by_unique_name(before), by_unique_name(after));
    before
        .iter()
        .filter_map(|(id, (name, rect))| {
            let now = match after.get(id) {
                Some((now_name, now)) if now_name == name => *now,
                _ if unique_before.contains_key(name.as_str()) => {
                    *unique_after.get(name.as_str())?
                }
                _ => return None,
            };
            let moved =
                (now.min - rect.min).length() > 0.01 || (now.max - rect.max).length() > 0.01;
            moved.then(|| format!("{name} went from {rect:?} to {now:?}"))
        })
        .collect()
}

/// Lists what `change` moved in the window, the pointer away from it before and after.
fn change_moves(window: &mut Window, change: impl FnOnce(&mut Window)) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    send(window, [Event::PointerGone]);
    moves(&before, &places(window))
}

/// Hovers each widget the pointer can act on, one at a time, and lists what that moved.
fn hover_moves(window: &mut Window) -> Vec<String> {
    hover_moves_except(window, &BTreeMap::new())
}

/// The same, leaving out the widgets of `behind`: those under a dialog, which ignore the
/// pointer while it is open.
fn hover_moves_except(
    window: &mut Window,
    behind: &BTreeMap<NodeId, (String, Rect)>,
) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let still = places(window);
    let targets: Vec<(String, Pos2)> = window
        .query_all(By::new())
        .filter(|node| POINTED.contains(&node.accesskit_node().role()))
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| !behind.contains_key(&node.accesskit_node().locate().0))
        .map(|node| {
            let id = node.accesskit_node().locate().0;
            (places_name(&still, id), node.rect().center())
        })
        .collect();
    let mut found = Vec::new();
    for (name, center) in targets {
        send(window, [Event::PointerMoved(center)]);
        found.extend(
            moves(&still, &places(window))
                .into_iter()
                .map(|moved| format!("hovering {name}: {moved}")),
        );
        send(window, [Event::PointerGone]);
    }
    found
}

fn places_name(places: &BTreeMap<NodeId, (String, Rect)>, id: NodeId) -> String {
    places
        .get(&id)
        .map(|(name, _)| name.clone())
        .unwrap_or_default()
}

fn assert_still(found: &[String]) {
    assert!(
        found.is_empty(),
        "{} moves:\n{}",
        found.len(),
        found.join("\n")
    );
}

#[test]
fn hovering_a_button_of_the_window_moves_nothing() {
    let mut window = window();
    assert_still(&hover_moves(&mut window));
}

#[test]
fn hovering_a_button_of_the_animation_tab_moves_nothing() {
    let mut window = window();
    window.get_by_label("Animation").click();
    window.run();
    assert_still(&hover_moves(&mut window));
}

#[test]
fn choosing_another_tool_moves_nothing() {
    let mut window = window();
    for tool in TOOLS {
        let found = change_moves(&mut window, |window| {
            window.state_mut().perform(tool);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn turning_the_grid_and_the_transparency_on_moves_nothing() {
    let mut window = window();
    for toggle in ["Grid", "Transparency"] {
        let found = change_moves(&mut window, |window| {
            window.get_by_role_and_label(Role::Button, toggle).click();
            window.run();
        });
        assert_still(&found);
    }
}

/// Draws a cell, selects it, copies it and pastes it: the paste floats until applied.
fn float_a_paste(window: &mut Window) {
    let session = &mut window.state_mut().editor.session;
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.tool = Tool::Select;
    session.pointer_down(0, 0);
    session.pointer_up(0, 0);
    session.copy();
    session.paste(2, 1);
    window.run();
}

#[test]
fn a_floating_selection_leaves_the_canvas_where_it_was() {
    let mut window = window();
    let found = change_moves(&mut window, float_a_paste);
    assert!(window.state().editor.session.has_floating_selection());
    assert_still(&found);
}

#[test]
fn a_floating_selection_leaves_the_canvas_where_it_was_in_the_smallest_window() {
    let mut window = window_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let found = change_moves(&mut window, float_a_paste);
    assert!(window.state().editor.session.has_floating_selection());
    assert_still(&found);
}

#[test]
fn drawing_moves_nothing() {
    let mut window = window();
    let found = change_moves(&mut window, |window| click(window, 1, 1));
    assert_eq!(painted(&window), 1);
    assert_still(&found);
}

#[test]
fn playing_moves_nothing() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::Button, "Add frame")
        .click();
    window.run();
    let found = change_moves(&mut window, |window| {
        window.get_by_role_and_label(Role::Button, "Play").click();
        window.run();
    });
    assert!(window.query_by_label("Pause").is_some());
    assert_still(&found);
}

#[test]
fn hovering_a_button_of_a_dialog_moves_nothing() {
    fn sweep(open: impl FnOnce(&mut Window)) -> Vec<String> {
        let mut window = window();
        let behind = places(&window);
        open(&mut window);
        window.run();
        hover_moves_except(&mut window, &behind)
    }
    for action in [Action::New, Action::Export, Action::Help] {
        let found = sweep(|window| window.state_mut().perform(action));
        assert!(
            found.is_empty(),
            "{action:?}: {}",
            found.join(
                "
"
            )
        );
    }
    for button in ["Fonts…", "16 × 8"] {
        let found = sweep(|window| window.get_by_role_and_label(Role::Button, button).click());
        assert!(
            found.is_empty(),
            "{button}: {}",
            found.join(
                "
"
            )
        );
    }
}

#[test]
fn zooming_moves_no_button() {
    let mut window = window();
    let buttons = |window: &Window| {
        let mut places = places(window);
        places.retain(|_, (name, _)| name.starts_with("Button "));
        places
    };
    send(&mut window, [Event::PointerGone]);
    let before = buttons(&window);
    let mut found = Vec::new();
    for action in [Action::ZoomOut; 3].into_iter().chain([Action::ZoomIn; 40]) {
        window.state_mut().perform(action);
        window.run();
        found.extend(moves(&before, &buttons(&window)));
    }
    assert_still(&found);
}

#[test]
fn a_new_glyph_moves_nothing_while_every_glyph_fits_the_sheet() {
    let mut font = Font::new(1, 1).unwrap();
    for id in 1..=10 {
        font.insert(GlyphId(id), None, vec![true]).unwrap();
    }
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, font).unwrap());
    let mut window = window_of(app);
    let found = change_moves(&mut window, |window| {
        for _ in 0..12 {
            window.state_mut().editor.session.add_glyph(None).unwrap();
        }
        window.run();
    });
    assert_still(&found);
}

/// Adds `count` colors the palette lacks, as the "+" block or a first stroke with a picked color
/// would.
fn add_colors(window: &mut Window, count: u8) {
    for value in 0..count {
        let session = &mut window.state_mut().editor.session;
        session.add_color(Rgb::new(1, 2, value));
    }
    window.run();
}

/// What moved, leaving out the "+" block, which follows the last color of the palette.
fn moves_but_the_plus_block(found: Vec<String>) -> Vec<String> {
    let plus = format!("{:?} {ADD_COLOR:?}", Role::Button);
    found
        .into_iter()
        .filter(|moved| !moved.starts_with(&plus))
        .collect()
}

#[test]
fn colors_beyond_the_default_palette_move_nothing() {
    let mut window = window();
    // The default palette fills nine rows with its "+" block: eight more colors start a tenth.
    for count in [8, 30] {
        let found = change_moves(&mut window, |window| add_colors(window, count));
        assert_still(&moves_but_the_plus_block(found));
    }
}

#[test]
fn a_short_palette_keeps_the_height_of_the_default_one() {
    let font = Editor::blank(16, 8).unwrap().session.doc().font.clone();
    let mut doc = Document::new(16, 8, font).unwrap();
    doc.palette = Palette::vga_16();
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_of(app);
    let found = change_moves(&mut window, |window| add_colors(window, 70));
    assert_still(&moves_but_the_plus_block(found));
}

#[test]
fn starting_and_ending_a_shared_swatch_edit_moves_nothing() {
    let mut window = window();
    for end in [EDIT_DONE, EDIT_CANCEL] {
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::Button, EDIT_SWATCH)
                .click();
            window.run();
        });
        assert!(window.state().editor.session.palette_edit().is_some());
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            window.get_by_role_and_label(Role::Button, end).click();
            window.run();
        });
        assert!(window.state().editor.session.palette_edit().is_none());
        assert_still(&found);
    }
}
