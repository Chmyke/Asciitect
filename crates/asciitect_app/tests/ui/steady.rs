//! No widget moves another by accident: hovering a button, toggling it or switching tools
//! leaves every other widget, and the canvas, where it was.

use std::collections::BTreeMap;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Document, Font, GlyphId, Tool};
use eframe::egui::accesskit::{NodeId, Role};
use eframe::egui::{Event, Key, Modifiers, Pos2, Rect, vec2};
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

/// Where every widget of the window sits, with a name to tell which one moved.
fn places(window: &Window) -> BTreeMap<NodeId, (String, Rect)> {
    window
        .query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .map(|node| {
            let ak = node.accesskit_node();
            let name = ak.label().or_else(|| ak.value()).unwrap_or_default();
            (
                ak.locate().0,
                (format!("{:?} {name:?}", ak.role()), node.rect()),
            )
        })
        .collect()
}

/// What moved or changed size between two pictures of the window. A widget whose text
/// changed may change size, as may one that appeared or left (a tooltip, the row of a
/// floating selection): every other widget must stay where it was.
fn moves(
    before: &BTreeMap<NodeId, (String, Rect)>,
    after: &BTreeMap<NodeId, (String, Rect)>,
) -> Vec<String> {
    before
        .iter()
        .filter_map(|(id, (name, rect))| {
            let (now_name, now) = after.get(id)?;
            let moved =
                (now.min - rect.min).length() > 0.01 || (now.max - rect.max).length() > 0.01;
            (now_name == name && moved).then(|| format!("{name} went from {rect:?} to {now:?}"))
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
    let mut window = styled_window();
    assert_still(&hover_moves(&mut window));
}

#[test]
fn hovering_a_button_of_the_animation_tab_moves_nothing() {
    let mut window = styled_window();
    window.get_by_label("Animation").click();
    window.run();
    assert_still(&hover_moves(&mut window));
}

#[test]
fn choosing_another_tool_moves_nothing() {
    let mut window = styled_window();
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
    let mut window = styled_window();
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
    let mut window = styled_window();
    let found = change_moves(&mut window, float_a_paste);
    assert!(window.state().editor.session.has_floating_selection());
    assert_still(&found);
}

#[test]
fn a_floating_selection_leaves_the_canvas_where_it_was_in_the_smallest_window() {
    let mut window = styled_window_sized(vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let found = change_moves(&mut window, float_a_paste);
    assert!(window.state().editor.session.has_floating_selection());
    assert_still(&found);
}

#[test]
fn drawing_moves_nothing() {
    let mut window = styled_window();
    let found = change_moves(&mut window, |window| click(window, 1, 1));
    assert_eq!(painted(&window), 1);
    assert_still(&found);
}

#[test]
fn playing_moves_nothing() {
    let mut window = styled_window();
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
        let mut window = styled_window();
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
    let mut window = styled_window();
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

/// The usual window and the smallest one, where a row of the timeline that wraps would
/// grow the panel and shrink the canvas.
fn both_sizes() -> [eframe::egui::Vec2; 2] {
    [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])]
}

/// A styled window at `size` with two frames, so a column of the timeline that widens
/// moves the one after it.
fn two_frames(size: eframe::egui::Vec2) -> Window {
    let mut window = styled_window_sized(size);
    window.state_mut().editor.session.insert_frame(false);
    window.state_mut().editor.session.set_frame(0);
    window.run();
    window
}

/// Where the duration field is, shown or typed in: its text follows the value, so `moves`
/// leaves it out.
fn duration_field(window: &Window) -> Rect {
    let session = &window.state().editor.session;
    let ms = session.doc().frames()[session.frame()].duration_ms;
    let texts = [format!("{ms} ms"), ms.to_string()];
    window
        .get_by(|node| {
            matches!(node.role(), Role::SpinButton | Role::TextInput)
                && node.value().is_some_and(|value| texts.contains(&value))
        })
        .rect()
}

/// Renames the current layer through the timeline, as a person types it.
fn rename_layer(window: &mut Window, name: &str) {
    let old = window.state().editor.session.doc().layers()[window.state().editor.session.layer()]
        .name
        .clone();
    window
        .get_by(|node| node.role() == Role::TextInput && node.value().as_deref() == Some(&old))
        .click();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(name.into())]);
    window
        .get_by_role_and_label(Role::Button, "Apply name")
        .click();
    window.run();
}

#[test]
fn a_longer_duration_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let field = duration_field(&window);
        for ms in [1_000, 99_999] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().editor.session.set_frame_duration(ms);
                window.run();
            });
            assert_still(&found);
            assert_eq!(duration_field(&window), field, "{ms} ms at {size:?}");
        }
    }
}

#[test]
fn editing_the_duration_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        window.state_mut().editor.session.set_frame_duration(99_999);
        window.run();
        let field = duration_field(&window);
        let found = change_moves(&mut window, |window| {
            window.get_by_value("99999 ms").click();
            window.run();
        });
        assert_still(&found);
        assert_eq!(duration_field(&window), field, "at {size:?}");
    }
}

#[test]
fn a_long_layer_name_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let found = change_moves(&mut window, |window| {
            let session = &mut window.state_mut().editor.session;
            let mut layer = session.doc().layers()[0].clone();
            layer.name = "The far mountains behind the clouds".into();
            session.update_layer(layer);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn a_cut_layer_name_shows_whole_on_hover() {
    let name = "The far mountains behind the clouds";
    let mut window = two_frames(USUAL_SIZE);
    let session = &mut window.state_mut().editor.session;
    let mut layer = session.doc().layers()[0].clone();
    layer.name = name.into();
    session.update_layer(layer);
    window.run();
    window.get_by_role_and_label(Role::Button, name).hover();
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    assert!(
        window
            .query_all(By::new())
            .any(|node| node.accesskit_node().role() == Role::Label
                && node.accesskit_node().value().as_deref() == Some(name)),
        "no tooltip names the layer whole"
    );
}

#[test]
fn ten_layers_move_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        for count in 2..=10 {
            let found = change_moves(&mut window, |window| {
                window.state_mut().editor.session.insert_layer();
                window.run();
            });
            assert!(
                found.is_empty(),
                "layer {count} at {size:?}:\n{}",
                found.join("\n")
            );
        }
        assert!(window.query_by_label("L10 · F2").is_some());
    }
}

#[test]
fn renaming_a_layer_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::Button, "Rename layer")
                .click();
            window.run();
        });
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            rename_layer(window, "The far mountains behind the clouds")
        });
        assert_still(&found);
        assert_eq!(
            window.state().editor.session.doc().layers()[0].name,
            "The far mountains behind the clouds"
        );
    }
}

#[test]
fn a_new_glyph_moves_nothing_while_every_glyph_fits_the_sheet() {
    let mut font = Font::new(1, 1).unwrap();
    for id in 1..=10 {
        font.insert(GlyphId(id), None, vec![true]).unwrap();
    }
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, font).unwrap());
    let mut window = styled(window_of(app));
    let found = change_moves(&mut window, |window| {
        for _ in 0..12 {
            window.state_mut().editor.session.add_glyph(None).unwrap();
        }
        window.run();
    });
    assert_still(&found);
}
