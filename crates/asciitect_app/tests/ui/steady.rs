//! No widget moves another by accident: hovering a button, toggling it or switching tools
//! leaves every other widget, and the canvas, where it was.

use std::collections::BTreeMap;

use crate::common::fake_browser::FakeBrowser;
use crate::common::*;
use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::dialogs::{Choosing, Dialog, Pending, Purpose};
use asciitect_app::editor::Editor;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_app::work::{FRAME_BUDGET, Pilot};
use asciitect_core::{Anchor, Channel, ColorId, Document, Font, GlyphId, Palette, Rgb, Tool, Well};
use asciitect_render::MAX_SCALE;
use asciitect_text::{
    BarText, CommonText, EffectText, LayerProperty, LayerText, Phrase, ShortcutText, ToolText,
};
use eframe::egui::accesskit::{NodeId, Role};
use eframe::egui::{self, Event, Key, Modifiers, PointerButton, Pos2, Rect, vec2};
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

/// Where every widget of the window sits, with a name to tell which one moved: its role,
/// then its label or value, `""` when it has neither.
fn places(window: &Window) -> BTreeMap<NodeId, (String, Rect)> {
    // The bar by the selection follows the selection, as it is meant to: it lies over the
    // canvas and moves nothing else.
    let bar = window.state().editor.selection_bar;
    window
        .query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| !bar.is_some_and(|bar| bar.expand(1.0).contains_rect(node.rect())))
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

/// The places of the widgets whose name no other widget has, leaving out those that have no
/// label or value: their name only gives their role.
fn by_unique_name(places: &BTreeMap<NodeId, (String, Rect)>) -> BTreeMap<&str, Rect> {
    let mut seen: BTreeMap<&str, Option<Rect>> = BTreeMap::new();
    for (name, rect) in places.values().filter(|(name, _)| !name.ends_with(" \"\"")) {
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
    moves_by(before, after, |_, was, now| apart(was, now))
}

/// `moves`, where `moved` tells whether the widget called `name` moved from `was` to `now`.
fn moves_by(
    before: &BTreeMap<NodeId, (String, Rect)>,
    after: &BTreeMap<NodeId, (String, Rect)>,
    moved: impl Fn(&str, Rect, Rect) -> bool,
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
            moved(name, *rect, now).then(|| format!("{name} went from {rect:?} to {now:?}"))
        })
        .collect()
}

/// Whether a widget moved or changed size from `was` to `now`.
fn apart(was: Rect, now: Rect) -> bool {
    (now.min - was.min).length() > 0.01 || (now.max - was.max).length() > 0.01
}

/// Whether a widget moved or changed size sideways from `was` to `now`.
fn sideways(was: Rect, now: Rect) -> bool {
    (now.min.x - was.min.x).abs() > 0.01 || (now.max.x - was.max.x).abs() > 0.01
}

/// Lists what `change` moved in the window, the pointer away from it before and after.
fn change_moves(window: &mut Window, change: impl FnOnce(&mut Window)) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    send(window, [Event::PointerGone]);
    moves(&before, &places(window))
}

/// Frames looked at, one by one, after a change: enough for a dialog to show a state that
/// lasts one frame, then to be centred again on its new size.
const FRAMES_LOOKED_AT: usize = 4;

/// Lists what `change` moved in any of the frames that follow it, then once `settle` has
/// brought the window to rest, the pointer away before and at the end. `change` queues its
/// input without running the window. egui centres a dialog on the size it had the frame
/// before, so a dialog that changed size shows it a frame late; and some changes pass
/// through states of their own (a GIF prepared again), each of which must leave every widget
/// where it was.
fn change_moves_in_every_frame(
    window: &mut Window,
    change: impl FnOnce(&mut Window),
    settle: impl FnOnce(&mut Window),
) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    let mut found = Vec::new();
    for frame in 1..=FRAMES_LOOKED_AT {
        window.step();
        let now = places(window);
        found.extend(
            moves(&before, &now)
                .into_iter()
                .map(|moved| format!("frame {frame}: {moved}")),
        );
    }
    settle(window);
    send(window, [Event::PointerGone]);
    found.extend(
        moves(&before, &places(window))
            .into_iter()
            .map(|moved| format!("at rest: {moved}")),
    );
    found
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
fn hovering_a_button_of_the_open_timeline_moves_nothing() {
    let mut window = window();
    window.state_mut().perform(Action::ToggleTimeline);
    window.run();
    assert_still(&hover_moves(&mut window));
}

#[test]
fn choosing_another_tool_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        for tool in TOOLS {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(tool);
                window.run();
            });
            assert_still(&found);
        }
    }
}

/// The wand lights the Fill options and greys them again when it goes: nothing moves, in the
/// usual window or the smallest.
#[test]
fn choosing_the_wand_and_the_other_variants_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        for variant in [
            Action::Wand,
            Action::Lasso,
            Action::Wand,
            Action::Select,
            Action::Wand,
            Action::Pencil,
        ] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(variant);
                window.run();
            });
            assert_still(&found);
        }
    }
}

#[test]
fn making_fill_the_right_click_tool_moves_nothing() {
    let mut window = window();
    let found = change_moves(&mut window, |window| {
        assert!(window.state_mut().editor.session.set_right_tool(Tool::Fill));
        window.run();
    });
    // The badge marks the right-click tool: it goes with it, on purpose.
    let found: Vec<_> = found
        .into_iter()
        .filter(|found| !found.contains("\"Right-click tool\""))
        .collect();
    assert_still(&found);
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

#[test]
fn the_filled_and_mirror_toggles_move_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.state_mut().perform(Action::Ellipse);
        window.run();
        for name in ["Filled", "Mirror left-right", "Mirror top-bottom"] {
            // On, then off again.
            for _ in 0..2 {
                let found = change_moves(&mut window, |window| {
                    window.get_by_label(name).click();
                    window.run();
                });
                assert_still(&found);
            }
        }
    }
}

#[test]
fn hovering_filled_and_mirror_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        // Filled greyed with the pencil, then live with Rectangle.
        for tool in [Action::Pencil, Action::Rect] {
            window.state_mut().perform(tool);
            window.run();
            for name in ["Filled", "Mirror left-right", "Mirror top-bottom"] {
                let center = window.get_by_label(name).rect().center();
                let found = change_moves(&mut window, |window| {
                    send(window, [Event::PointerMoved(center)]);
                });
                assert_still(&found);
            }
        }
    }
}

#[test]
fn hovering_and_dragging_an_axis_handle_moves_nothing_else() {
    use asciitect_app::mirror_axis::Axis;
    for size in both_sizes() {
        let mut window = window_at(size);
        // The harness fitted the drawing in its first frame, under egui's look: fit it again
        // under the program's, as the program does, or the handles lie off the canvas.
        window.state_mut().editor.fit_pending = true;
        window.run();
        for name in ["Mirror left-right", "Mirror top-bottom"] {
            window.get_by_label(name).click();
            window.run();
        }
        for axis in [Axis::Vertical, Axis::Horizontal] {
            let center = window.get_by_label(&axis.name().show()).rect().center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
            });
            assert_still(&found);
            // The handle goes with its axis, on purpose; nothing else moves, during the drag
            // or after it.
            let others = |found: Vec<String>| -> Vec<String> {
                found
                    .into_iter()
                    .filter(|found| !found.contains(&*axis.name().show()))
                    .collect()
            };
            let to = center + vec2(25.0, 25.0);
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            send(
                &mut window,
                [
                    Event::PointerMoved(center),
                    button(center, PointerButton::Primary, true),
                    Event::PointerMoved(to),
                ],
            );
            assert!(
                window.state().editor.axis_drag.is_some(),
                "{size:?} {axis:?}"
            );
            assert_still(&others(moves(&before, &places(&window))));
            send(&mut window, [button(to, PointerButton::Primary, false)]);
            send(&mut window, [Event::PointerGone]);
            assert_still(&others(moves(&before, &places(&window))));
        }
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

/// The tool column at the smallest window still holds every tool above the status bar: the
/// gradient made it twelve, which takes the room the eleventh left.
#[test]
fn the_toolbar_still_fits_at_880x560() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    let window = window_at(size);
    let status =
        egui::containers::panel::PanelState::load(&window.ctx, egui::Id::new("status_bar"))
            .expect("the status bar left no state")
            .outer_rect;
    let last = tool_button(&window, Action::MoveLayerTool).rect();
    assert!(
        Rect::from_min_size(Pos2::ZERO, size).contains_rect(last),
        "{last:?}"
    );
    assert!(last.bottom() <= status.top(), "{last:?} above {status:?}");
}

#[test]
fn drawing_moves_nothing() {
    let mut window = window();
    let found = change_moves(&mut window, |window| click(window, 1, 1));
    assert_eq!(painted(&window), 1);
    assert_still(&found);
}

#[test]
fn adding_a_second_frame_moves_nothing() {
    let mut window = window();
    // The timeline open: from a folded band, a second frame opens it, which is meant to move.
    window.state_mut().perform(Action::ToggleTimeline);
    window.run();
    assert!(window.get_by_label("Play").accesskit_node().is_disabled());
    let found = change_moves(&mut window, |window| {
        window
            .get_by_role_and_label(Role::Button, "Add frame")
            .click();
        window.run();
    });
    // Play is the same button, greyed before and ready now, in the same place.
    assert!(!window.get_by_label("Play").accesskit_node().is_disabled());
    assert_still(&found);
}

#[test]
fn putting_a_layer_in_solo_moves_nothing() {
    let mut window = window();
    window
        .get_by_role_and_label(Role::Button, "Add layer")
        .click();
    window.run();
    for label in ["Layer 1 solo", "Layer 2 solo", "Layer 2 solo"] {
        let found = change_moves(&mut window, |window| {
            window.get_by_label(label).click();
            window.run();
        });
        assert_still(&found);
    }
    assert_eq!(window.state().editor.session.solo(), None);
}

#[test]
fn playing_moves_nothing() {
    let mut window = window();
    window.state_mut().perform(Action::ToggleTimeline);
    window.run();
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
        // Given a folder for the person's fonts, as the program gives it: the font panel holds
        // the most.
        let mut window = window_with_font_folder(no_font_folder_yet());
        let behind = places(&window);
        open(&mut window);
        window.run();
        hover_moves_except(&mut window, &behind)
    }
    for action in [Action::New, Action::Export, Action::Shortcuts] {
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
    for button in ["Fonts…", "Cell shape", "Add a column", "Remove a row"] {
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

/// The usual window and the smallest one, where a row of the timeline that wraps would
/// grow the panel and shrink the canvas.
fn both_sizes() -> [eframe::egui::Vec2; 2] {
    [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])]
}

/// A window at `size` with two frames, so a column of the timeline that widens
/// moves the one after it.
fn two_frames(size: eframe::egui::Vec2) -> Window {
    let mut window = window_at(size);
    window
        .state_mut()
        .editor
        .session
        .insert_frame(false)
        .unwrap();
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

/// Opens the name field of the current layer, as a double-click on its name does.
fn open_layer_name(window: &mut Window) {
    let session = &window.state().editor.session;
    let old = session.doc().layers()[session.layer()].name.clone();
    let pos = window
        .get_by_role_and_label(Role::Button, &old)
        .rect()
        .center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

/// Types `name` in the open name field, as a person types it, and keeps it with Enter.
fn type_layer_name(window: &mut Window, name: &str) {
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(name.into())]);
    window.key_press(Key::Enter);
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
            // A new layer takes the top row: the rows of the others go down one, as asked,
            // but no column may widen, and nothing else may move.
            let layer_row = |name: &str| name.contains(" \"Layer ");
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            window.state_mut().editor.session.insert_layer().unwrap();
            window.run();
            let found = moves_by(&before, &places(&window), |name, was, now| {
                if layer_row(name) {
                    sideways(was, now)
                } else {
                    apart(was, now)
                }
            });
            assert!(
                found.is_empty(),
                "layer {count} at {size:?}:\n{}",
                found.join("\n")
            );
        }
        assert!(window.query_by_label("Layer 10, frame 2").is_some());
    }
}

#[test]
fn renaming_a_layer_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let name = window.get_by_role_and_label(Role::Button, "Layer 1").rect();
        let found = change_moves(&mut window, open_layer_name);
        assert_still(&found);
        let field = window
            .get_by(|node| {
                node.role() == Role::TextInput && node.value().as_deref() == Some("Layer 1")
            })
            .rect();
        assert!(
            name.expand(0.5).contains_rect(field),
            "the field {field:?} stays in the place of the name {name:?}"
        );
        let found = change_moves(&mut window, |window| {
            type_layer_name(window, "The far mountains behind the clouds")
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
    let mut window = window_of(app);
    let found = change_moves(&mut window, |window| {
        for _ in 0..12 {
            window.state_mut().editor.session.add_glyph(None).unwrap();
        }
        window.run();
    });
    assert_still(&found);
}

/// A window on a blank document of `cols` × `rows` cells.
fn window_on(cols: u32, rows: u32) -> Window {
    let mut app = App::new();
    app.editor = Editor::blank(cols, rows).unwrap();
    window_of(app)
}

/// Opens the export dialog of `window`; it shows the PNG page first.
fn open_export(window: &mut Window) {
    window.state_mut().perform(Action::Export);
    window.run();
}

fn set_export_scale(window: &mut Window, to: u32) {
    match &mut window.state_mut().dialog {
        Some(Dialog::Export { scale, .. }) => *scale = to,
        _ => panic!("the export dialog should be open"),
    }
}

/// Clicks the page `tab` of the export dialog, then brings it to rest.
fn export_page(window: &mut Window, tab: &str) {
    window.get_by_label(tab).click();
    settle_export(window, tab);
}

/// Runs the window until it is idle.
fn rest(window: &mut Window) {
    window.run();
}

/// Brings the export dialog on `tab` to rest: a GIF page once its GIF is prepared.
fn settle_export(window: &mut Window, tab: &str) {
    if tab == "GIF" {
        wait_for_the_gif(window);
    } else {
        window.run();
    }
}

#[test]
fn a_scale_past_the_limit_moves_nothing_in_the_export_dialog() {
    // 136 × 128 pixels in the built-in font: small enough for the preview to grow with the
    // scale, large enough to pass the limit at the largest scale.
    let mut window = window_on(17, 16);
    open_export(&mut window);
    set_export_scale(&mut window, 1);
    window.run();
    let found = change_moves_in_every_frame(
        &mut window,
        |window| set_export_scale(window, MAX_SCALE),
        rest,
    );
    window.get_by_label("This image is too large. Reduce the scale or canvas size.");
    assert_still(&found);
}

/// An animation of two frames, the second lasting 125 ms, which a GIF cannot hold: its GIF
/// page shows every line it can.
fn animation_window() -> Window {
    let mut doc = Document::new(16, 8, asciitect_io::default_font()).unwrap();
    doc.add_frame(125);
    let mut app = App::new();
    app.editor = Editor::new(doc);
    window_of(app)
}

#[test]
fn switching_the_page_of_the_export_dialog_moves_nothing() {
    let mut window = animation_window();
    open_export(&mut window);
    let mut from = "PNG";
    for to in ["GIF", "TXT", "PNG", "TXT", "GIF", "PNG"] {
        let found = change_moves_in_every_frame(
            &mut window,
            |window| window.get_by_label(to).click(),
            |window| settle_export(window, to),
        );
        assert!(found.is_empty(), "{from} to {to}:\n{}", found.join("\n"));
        if to == "GIF" {
            window.get_by_label_contains("Timing adjusted");
        }
        from = to;
    }
}

#[test]
fn turning_the_loop_off_and_on_moves_nothing_while_the_gif_is_prepared_again() {
    let mut window = window();
    open_export(&mut window);
    export_page(&mut window, "GIF");
    for _ in 0..2 {
        let found = change_moves_in_every_frame(
            &mut window,
            |window| window.get_by_label("Loop").click(),
            wait_for_the_gif,
        );
        assert_still(&found);
    }
}

#[test]
fn showing_the_gif_at_its_own_size_moves_nothing_but_the_gif() {
    // 2048 × 256 pixels at the scale of 4: much wider than tall.
    let mut window = window_on(64, 8);
    open_export(&mut window);
    export_page(&mut window, "GIF");
    for _ in 0..2 {
        let found = change_moves_in_every_frame(
            &mut window,
            |window| window.get_by_label("1:1").click(),
            rest,
        );
        // The preview and its scroll bars change, as asked.
        let found: Vec<String> = found
            .into_iter()
            .filter(|moved| {
                !moved.contains("Image \"GIF preview\"") && !moved.contains("ScrollBar \"\"")
            })
            .collect();
        assert_still(&found);
    }
}

#[test]
fn a_character_that_cannot_be_used_moves_nothing_in_the_new_glyph_window() {
    let mut window = window();
    window.get_by_label("New glyph").click();
    window.run();
    window
        .get_by_role_and_label(Role::TextInput, "Character (optional)")
        .click();
    window.run();
    // The built-in font already has an A.
    let found = change_moves_in_every_frame(
        &mut window,
        |window| window.event(Event::Text("A".into())),
        rest,
    );
    window.get_by_label("Use one unassigned, printable character.");
    assert_still(&found);
}

/// The test font of the import tests, as the importer receives it.
fn abel() -> std::sync::Arc<[u8]> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../asciitect_io/assets/Abel-Regular.ttf");
    std::sync::Arc::from(std::fs::read(path).unwrap())
}

/// The font panel of a window that keeps its fonts in a folder of its own (given back with it),
/// converting Abel at `budget` work units a frame.
fn converting_abel(budget: u64) -> (Window, tempfile::TempDir) {
    let library = tempfile::tempdir().unwrap();
    let mut window = window_with_font_folder(library.path());
    window.get_by_role_and_label(Role::Button, "Fonts…").click();
    window.run();
    let fonts = &mut window.state_mut().panels.fonts;
    fonts.set_pilot(Pilot::InFrame { budget });
    fonts.import("Abel.ttf", abel());
    (window, library)
}

/// The font panel opens over the right column: nothing left of it moves, in the frame of the
/// click or after, the tools, the colors and the canvas among them.
#[test]
fn opening_the_font_panel_moves_neither_the_tools_nor_the_colors_nor_the_canvas() {
    for size in both_sizes() {
        let mut window = window_at(size);
        // The harness fitted the drawing in its first frame, under egui's look: fit it again
        // under the program's, as the program, which has its look from the start, does.
        window.state_mut().editor.fit_pending = true;
        window.run();
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        let fonts = window.get_by_role_and_label(Role::Button, "Fonts…").rect();
        window.get_by_role_and_label(Role::Button, "Fonts…").click();
        let mut found = Vec::new();
        for frame in 1..=FRAMES_LOOKED_AT {
            window.step();
            let left = window
                .state()
                .panels
                .fonts
                .place()
                .expect("the window lays the panel")
                .left();
            assert!(
                left <= fonts.left(),
                "the panel covers the column at {size:?}"
            );
            found.extend(
                moves_by(&before, &places(&window), |_, was, now| {
                    was.max.x <= left && apart(was, now)
                })
                .into_iter()
                .map(|moved| format!("{size:?}, frame {frame}: {moved}")),
            );
        }
        assert!(font_panel_open(&window));
        for name in ["Canvas", "Pencil", &swatch_name(ColorId(1))] {
            assert!(
                before.values().any(|(seen, _)| seen.contains(name)),
                "{name} is looked at"
            );
        }
        assert_still(&found);
    }
}

/// What `change` moved in the font panel in any of the frames that follow it, then once `settle`
/// has brought the window to rest, as `change_moves_in_every_frame` lists it. The drawing beside
/// the panel changes with the font shown, which is the point of it.
fn panel_moves_in_every_frame(
    window: &mut Window,
    change: impl FnOnce(&mut Window),
    settle: impl FnOnce(&mut Window),
) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    let mut found = Vec::new();
    for frame in 1..=FRAMES_LOOKED_AT {
        window.step();
        found.extend(
            panel_moves(window, &before)
                .into_iter()
                .map(|moved| format!("frame {frame}: {moved}")),
        );
    }
    settle(window);
    send(window, [Event::PointerGone]);
    found.extend(
        panel_moves(window, &before)
            .into_iter()
            .map(|moved| format!("at rest: {moved}")),
    );
    found
}

/// What moved in the font panel since `before`.
fn panel_moves(window: &Window, before: &BTreeMap<NodeId, (String, Rect)>) -> Vec<String> {
    let panel_left = window
        .state()
        .editor
        .overlay_left
        .expect("the panel lies over the right column");
    moves_by(before, &places(window), |_, was, now| {
        was.min.x >= panel_left && apart(was, now)
    })
}

/// Rests until changed settings of a font have waited their half a second and are converted.
fn rest_after_settings(window: &mut Window) {
    window.run_steps(40);
    window.run();
}

#[test]
fn a_changed_cell_size_moves_nothing_in_the_font_panel() {
    let (mut window, _library) = converting_abel(u64::MAX);
    window.run();
    assert!(!font_apply_greyed(&window), "converted");
    window.get_by_value("8 px").focus();
    window.run();
    let found = panel_moves_in_every_frame(
        &mut window,
        |window| {
            window.key_press_modifiers(Modifiers::COMMAND, Key::A);
            window.event(Event::Text("9".into()));
            window.key_press(Key::Enter);
        },
        rest_after_settings,
    );
    assert_eq!(
        window.state().editor.session.doc().font.cell_w(),
        9,
        "converted again"
    );
    assert_still(&found);
}

/// The row of the font to come appears at the top of "Yours", then the font lands and its
/// settings appear under the list; converted again, its row turns busy for a while. None of it
/// moves the rest of the panel.
#[test]
fn converting_a_font_moves_nothing_in_the_font_panel() {
    let library = tempfile::tempdir().unwrap();
    let mut window = window_with_font_folder(library.path());
    window.get_by_role_and_label(Role::Button, "Fonts…").click();
    window.run();
    window.state_mut().panels.fonts.set_pilot(Pilot::InFrame {
        budget: FRAME_BUDGET,
    });
    let mut found = panel_moves_in_every_frame(
        &mut window,
        |window| window.state_mut().panels.fonts.import("Abel.ttf", abel()),
        rest,
    );
    window.get_by_label("From Abel.ttf");
    assert!(window.query_by_value("Converting…").is_none());
    assert!(!font_apply_greyed(&window), "converted");
    // A taller cell: converted again after the wait, slowly enough to be seen converting.
    window.get_by_value("16 px").focus();
    window.run();
    window
        .state_mut()
        .panels
        .fonts
        .set_pilot(Pilot::InFrame { budget: 1 });
    send(&mut window, [Event::PointerGone]);
    let before = places(&window);
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    window.event(Event::Text("17".into()));
    window.key_press(Key::Enter);
    window.run_steps(40);
    assert!(window.query_by_value("Converting…").is_some());
    found.extend(
        panel_moves(&window, &before)
            .into_iter()
            .map(|moved| format!("converting again: {moved}")),
    );
    for _ in 0..5000 {
        if window.query_by_value("Converting…").is_none() {
            break;
        }
        window.step();
    }
    window.run();
    send(&mut window, [Event::PointerGone]);
    found.extend(
        panel_moves(&window, &before)
            .into_iter()
            .map(|moved| format!("converted again: {moved}")),
    );
    assert!(window.query_by_value("Converting…").is_none());
    assert!(!font_apply_greyed(&window), "converted again");
    assert_still(&found);
}

/// A font of "Yours" turned into a field to rename it, or asked about before it is deleted: the
/// field takes the height of the row, and the question the place of the message and of the
/// buttons. Nothing else in the panel moves.
#[test]
fn opening_a_rename_or_the_delete_question_moves_nothing_in_the_font_panel() {
    let library = tempfile::tempdir().unwrap();
    std::fs::write(
        library.path().join("Ant.asciifont"),
        asciitect_io::write_font_file(&asciitect_io::default_font()),
    )
    .unwrap();
    let mut window = window_with_font_folder(library.path());
    window.get_by_role_and_label(Role::Button, "Fonts…").click();
    window.run();
    window
        .get_by_role_and_label(Role::Button, "Ant")
        .scroll_to_me();
    window.run();
    window.get_by_role_and_label(Role::Button, "Ant").click();
    window.run();
    let cancel = live_button(&window, "Cancel").rect();
    let mut found =
        panel_moves_in_every_frame(&mut window, |window| window.key_press(Key::F2), rest);
    assert!(
        window
            .query_all(By::new().role(Role::TextInput))
            .any(|node| node.accesskit_node().value().as_deref() == Some("Ant")),
        "renaming"
    );
    window.key_press(Key::Escape);
    window.run();
    found.extend(panel_moves_in_every_frame(
        &mut window,
        |window| {
            font_row_menu(window, "Ant");
            menu_entry(window, "Delete");
        },
        rest,
    ));
    window.get_by_label_contains("Delete the font Ant");
    assert_eq!(
        live_button(&window, "Cancel").rect(),
        cancel,
        "the question's Cancel where the panel's was"
    );
    assert_still(&found);
}

/// A font picked in the list shows on the drawing at once. The drawing changes, which is the point
/// of it, and so do the views of the font that lie on its side of the window (the resize handles);
/// nothing on the side of the panel moves, the cells changing size or not.
#[test]
fn trying_a_font_on_the_drawing_moves_nothing_in_the_font_panel() {
    let mut window = window_with_font_folder(no_font_folder_yet());
    window.get_by_role_and_label(Role::Button, "Fonts…").click();
    window.run();
    let panel_left = window
        .state()
        .editor
        .overlay_left
        .expect("the panel lies over the right column");
    let in_the_panel = |_: &str, was: Rect, now: Rect| was.min.x >= panel_left && apart(was, now);
    let mut found = Vec::new();
    // The cell of the blank drawing is 8 x 8: the first font changes its width, the third keeps
    // the width of the second, and the last gives the drawing its own font back.
    let fonts = [
        ("Spleen 12×24", 12),
        ("VGA 8×16", 8),
        ("Unscii 16", 8),
        ("Document font", 8),
    ];
    for (font, cell) in fonts {
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        window.get_by_role_and_label(Role::Button, font).click();
        for frame in 1..=FRAMES_LOOKED_AT {
            window.step();
            found.extend(
                moves_by(&before, &places(&window), in_the_panel)
                    .into_iter()
                    .map(|moved| format!("{font}, frame {frame}: {moved}")),
            );
        }
        window.run();
        send(&mut window, [Event::PointerGone]);
        found.extend(
            moves_by(&before, &places(&window), in_the_panel)
                .into_iter()
                .map(|moved| format!("{font}, at rest: {moved}")),
        );
        assert_eq!(
            window.state().editor.session.doc().font.cell_w(),
            cell,
            "{font}"
        );
    }
    assert_still(&found);
}

#[test]
fn a_name_that_cannot_be_used_moves_nothing_in_the_save_drawing_window() {
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.key_press_modifiers(Modifiers::COMMAND, Key::S);
    window.run();
    window.get_by_label("Save drawing");
    // The name is selected: typing replaces it.
    let found = change_moves_in_every_frame(
        &mut window,
        |window| window.event(Event::Text("a/b".into())),
        rest,
    );
    window.get_by_label_contains("A name cannot contain");
    assert_still(&found);
}

#[test]
fn a_label_sits_level_with_the_value_it_names() {
    let mut found = Vec::new();
    let mut level = |dialog: &str, window: &Window, label: &str, value: Rect| {
        let label = window.get_by_role_and_label(Role::Label, label).rect();
        let off = label.center().y - value.center().y;
        if off.abs() > 0.5 {
            found.push(format!("{dialog}: {off} points off"));
        }
    };
    let spin =
        |window: &Window, name: &str| window.get_by_role_and_label(Role::SpinButton, name).rect();
    let mut window = window();
    window.state_mut().perform(Action::New);
    window.run();
    level("New document", &window, "Columns", spin(&window, "Columns"));
    let mut window = crate::common::window();
    open_export(&mut window);
    level("Export", &window, "Scale", spin(&window, "Scale"));
    let (mut window, _library) = converting_abel(u64::MAX);
    window.run();
    let cell = window.get_by_value("8 px").rect();
    level("Fonts", &window, "Cell", cell);
    let browser = FakeBrowser::new();
    let mut window = window_in_browser(&browser);
    window.key_press_modifiers(Modifiers::COMMAND, Key::S);
    window.run();
    let field = window.get_by_role_and_label(Role::TextInput, "Name").rect();
    level("Save drawing", &window, "Name", field);
    assert!(found.is_empty(), "{}", found.join("\n"));
}

/// Frames a new dialog takes to show at its place: egui lays a new area out unseen first.
const FRAMES_TO_SHOW: usize = 2;

#[test]
fn a_dialog_holds_still_from_the_first_frame_it_shows() {
    /// What moves in the frames after the dialog that `open` asks for has shown.
    fn still(mut window: Window, open: impl FnOnce(&mut Window)) -> Vec<String> {
        send(&mut window, [Event::PointerGone]);
        open(&mut window);
        for _ in 0..FRAMES_TO_SHOW {
            window.step();
        }
        let shown = places(&window);
        let mut found = Vec::new();
        for frame in 1..=FRAMES_LOOKED_AT {
            window.step();
            found.extend(
                moves(&shown, &places(&window))
                    .into_iter()
                    .map(|moved| format!("frame {frame}: {moved}")),
            );
        }
        found
    }
    let mut found = Vec::new();
    for action in [Action::New, Action::Export, Action::Shortcuts] {
        found.extend(
            still(window(), |window| window.state_mut().perform(action))
                .into_iter()
                .map(|moved| format!("{action:?}: {moved}")),
        );
    }
    for button in ["Fonts…", "New glyph"] {
        found.extend(
            still(window_with_font_folder(no_font_folder_yet()), |window| {
                window.get_by_label(button).click()
            })
            .into_iter()
            .map(|moved| format!("{button}: {moved}")),
        );
    }
    // Without a folder for the fonts the panel holds less too.
    found.extend(
        still(window(), |window| window.get_by_label("Fonts…").click())
            .into_iter()
            .map(|moved| format!("Fonts… without a folder: {moved}")),
    );
    // In a page the font panel holds less: its list has room to spare.
    let browser = FakeBrowser::new();
    found.extend(
        still(window_in_browser(&browser), |window| {
            window.get_by_label("Fonts…").click()
        })
        .into_iter()
        .map(|moved| format!("Fonts… in a page: {moved}")),
    );
    // The dialogs the window opens by itself: the work an earlier run left, an error, the
    // question about unsaved changes, the wait for a file dialog (which no one answers here), and
    // the questions before something is replaced or lost for good.
    let (_unanswered, answer) = std::sync::mpsc::channel();
    let backups = vec![
        std::path::PathBuf::from("session-one.asciitect"),
        std::path::PathBuf::from("session-two.asciitect"),
    ];
    for (name, dialog) in [
        ("Recover", Dialog::Recover(backups.clone())),
        ("Discard backups", Dialog::ConfirmDiscard(backups)),
        (
            "Discard the backup",
            Dialog::ConfirmDiscard(vec![std::path::PathBuf::from("session-one.asciitect")]),
        ),
        (
            "Changed on disk",
            Dialog::ChangedOnDisk {
                name: "castle.asciitect".into(),
                then: Some(Pending::Close),
            },
        ),
        (
            "Changed on disk, a long name",
            Dialog::ChangedOnDisk {
                name: "the-castle-of-the-seven-towers-and-the-moat-around-it.asciitect".into(),
                then: None,
            },
        ),
        (
            "Replace existing",
            Dialog::ReplaceExisting {
                path: std::path::PathBuf::from("drawings").join("castle.asciitect"),
                purpose: Purpose::SaveProject { then: None },
            },
        ),
        (
            "Replace existing, a long name",
            Dialog::ReplaceExisting {
                path: std::path::PathBuf::from("drawings")
                    .join("the-castle-of-the-seven-towers-and-the-moat-around-it.png"),
                purpose: Purpose::ExportPng { scale: 4 },
            },
        ),
        (
            "Error",
            Dialog::Error("castle.asciitect: access is denied".into()),
        ),
        (
            "Unsaved",
            Dialog::Unsaved {
                name: "castle".into(),
                then: Pending::Close,
            },
        ),
        (
            "Choosing",
            Dialog::Choosing(Box::new(Choosing::new(Purpose::OpenProject, answer))),
        ),
    ] {
        found.extend(
            still(window(), |window| window.state_mut().dialog = Some(dialog))
                .into_iter()
                .map(|moved| format!("{name}: {moved}")),
        );
    }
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
    let plus = format!("{:?} {:?}", Role::Button, ToolText::AddColor.to_string());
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

/// In the usual window the color column holds whole: bringing its last field into view
/// scrolls nothing.
#[test]
fn the_color_column_has_nothing_to_scroll_in_the_usual_window() {
    let mut window = window();
    let found = change_moves(&mut window, |window| {
        window.get_by_role(Role::TextInput).scroll_to_me();
        window.run();
    });
    assert_still(&found);
}

#[test]
fn starting_and_ending_a_shared_swatch_edit_moves_nothing() {
    let mut window = window();
    for end in [&ToolText::EditDone.show(), &CommonText::Cancel.show()] {
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::Button, &ToolText::EditSwatch.show())
                .click();
            window.run();
        });
        assert!(window.state().editor.session.palette_edit().is_some());
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            live_button(window, end).click();
            window.run();
        });
        assert!(window.state().editor.session.palette_edit().is_none());
        assert_still(&found);
    }
}

/// Makes `change` with the pointer resting on the cell (5, 5), and lists what it moved. The
/// pointer stays on the canvas, so the coordinates keep their text and are followed like any
/// other widget.
fn change_moves_over_the_canvas(
    window: &mut Window,
    change: impl FnOnce(&mut Window),
) -> Vec<String> {
    let at = cell_center(window, 5, 5);
    send(window, [Event::PointerMoved(at)]);
    window.get_by_label("5, 5");
    let before = places(window);
    change(window);
    send(window, [Event::PointerMoved(at)]);
    window.get_by_label("5, 5");
    moves(&before, &places(window))
}

/// Turns the Glyph channel of the mask on or off.
fn toggle_glyph(window: &mut Window) {
    window
        .state_mut()
        .editor
        .session
        .toggle_channel(Channel::Glyph);
}

#[test]
fn the_coordinates_hold_still_while_reminders_come_and_go() {
    let mut window = window();
    // A reminder comes with the mask, another with a fill that reaches far; they go the same way.
    type Change = fn(&mut Window);
    let changes: [(&str, Change, Option<BarText>); 5] = [
        (
            "Glyph cut",
            toggle_glyph,
            Some(BarText::WritesColorAndBackground),
        ),
        (
            "Fill chosen",
            |window| window.state_mut().perform(Action::Fill),
            None,
        ),
        (
            "Everywhere",
            |window| window.state_mut().editor.session.fill.everywhere = true,
            Some(BarText::FillEverywhereInFrame),
        ),
        (
            "Pencil chosen",
            |window| window.state_mut().perform(Action::Pencil),
            None,
        ),
        ("Glyph back", toggle_glyph, None),
    ];
    for (what, change, shown) in changes {
        let found = change_moves_over_the_canvas(&mut window, |window| {
            change(window);
            window.run();
        });
        if let Some(shown) = shown {
            window.get_by_label(&shown.to_string());
        }
        assert!(
            found.is_empty(),
            "{what}: {}",
            found.join(
                "
"
            )
        );
    }
    assert!(
        window
            .query_by_label(&BarText::WritesColorAndBackground.to_string())
            .is_none()
    );
    assert!(
        window
            .query_by_label(&BarText::FillEverywhereInFrame.to_string())
            .is_none()
    );
}

#[test]
fn moving_the_pointer_from_cell_to_cell_moves_nothing_in_the_status_bar() {
    // First a reminder, then the eraser notice, which sits further along the status bar than any
    // reminder: whatever follows the coordinates must not move when they come or go.
    for (what, shown) in [
        ("a reminder", BarText::WritesColorAndBackground),
        ("the eraser notice", BarText::ErasesNothing),
    ] {
        let mut window = window();
        let session = &mut window.state_mut().editor.session;
        session.toggle_channel(Channel::Glyph);
        if shown == BarText::ErasesNothing {
            session.toggle_channel(Channel::Background);
            window.state_mut().perform(Action::Eraser);
            window.run();
            click(&mut window, 1, 1);
        }
        window.run();
        window.get_by_label(&shown.to_string());
        send(&mut window, [Event::PointerGone]);
        let cells = [(5, 5), (12, 5)].map(|(x, y)| cell_center(&window, x, y));
        for target in [Some(cells[0]), Some(cells[1]), None] {
            let before = places(&window);
            send(
                &mut window,
                [target.map_or(Event::PointerGone, Event::PointerMoved)],
            );
            let found = moves(&before, &places(&window));
            assert!(
                found.is_empty(),
                "{what}, {target:?}: {}",
                found.join(
                    "
"
                )
            );
        }
    }
}

/// A window at `size` with three frames and three layers, the second frame current.
fn three_by_three(size: eframe::egui::Vec2) -> Window {
    let mut window = window_at(size);
    let session = &mut window.state_mut().editor.session;
    session.insert_frame(false).unwrap();
    session.insert_frame(false).unwrap();
    session.insert_layer().unwrap();
    session.insert_layer().unwrap();
    session.set_frame(1);
    window.run();
    window
}

#[test]
fn toggling_loop_and_onion_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        for label in ["Loop playback", "Onion skin", "Onion skin", "Loop playback"] {
            let found = change_moves(&mut window, |window| {
                window.get_by_label(label).click();
                window.run();
            });
            assert!(
                found.is_empty(),
                "{label} at {size:?}:\n{}",
                found.join("\n")
            );
        }
    }
}

#[test]
fn a_bigger_canvas_moves_nothing_in_the_status_bar() {
    let mut window = window();
    window
        .state_mut()
        .editor
        .session
        .toggle_channel(Channel::Glyph);
    window.run();
    let found = change_moves(&mut window, |window| {
        window
            .state_mut()
            .editor
            .resize(1024, 1024, Anchor::CENTER)
            .unwrap();
        window.run();
    });
    assert_eq!(window.state().editor.session.doc().cols(), 1024);
    assert_still(&found);
}

#[test]
fn the_coordinates_start_at_the_left_of_their_place() {
    let mut window = window();
    // A place is as wide as the widest text it can hold, which fills it: a text that starts where
    // that one starts is at the left of its place, whatever its length.
    let mut cells = Vec::new();
    for (x, y) in [(5, 5), (12, 5)] {
        let at = cell_center(&window, x, y);
        send(&mut window, [Event::PointerMoved(at)]);
        cells.push(text_of(&window, &format!("{x}, {y}")).left());
    }
    assert!(cells.iter().all(|left| *left == cells[0]), "{cells:?}");
}

/// How many vertical lines the last frame drew between the messages of the status bar: left of
/// its view group, level with it.
fn message_separators(window: &Window) -> usize {
    let view = window.get_by_label("Grid").rect();
    vertical_lines(window)
        .into_iter()
        .filter(|&(x, top, bottom)| {
            x < view.left() - 4.0 && view.y_range().contains((top + bottom) / 2.0)
        })
        .count()
}

#[test]
fn the_coordinates_come_first_with_no_separator() {
    let mut window = window();
    send(&mut window, [Event::PointerGone]);
    assert_eq!(message_separators(&window), 0);
    let at = cell_center(&window, 5, 5);
    send(&mut window, [Event::PointerMoved(at)]);
    window.get_by_label("5, 5");
    assert_eq!(message_separators(&window), 0);
}

/// The cell under the pointer is shown while both its numbers fit the place the status bar keeps
/// for them; a pointer far in the margin of a large canvas leaves the place empty, and what
/// follows it where it was.
#[test]
fn a_pointer_far_in_the_margin_shows_no_coordinates_and_moves_nothing() {
    // A font of one pixel per cell, shown at a quarter: a cell is a quarter of a screen pixel,
    // so the margin around the drawing holds a thousand cells in a few hundred pixels.
    let font = Font::new(1, 1).unwrap();
    let mut app = App::new();
    app.editor = Editor::new(Document::new(16, 8, font).unwrap());
    let mut window = window_of(app);
    window.state_mut().editor.view.zoom = 0.25;
    window.state_mut().editor.view.pan = vec2(0.0, 0.0);
    let session = &mut window.state_mut().editor.session;
    session.toggle_channel(Channel::Color);
    session.toggle_channel(Channel::Background);
    send(&mut window, [Event::PointerGone]);
    let reminder = window
        .get_by_label(&BarText::WritesGlyphOnly.to_string())
        .rect();
    // The reminder has a separator of its own.
    let alone = message_separators(&window);
    let center = window.get_by_label("Canvas").rect().center();

    send(
        &mut window,
        [Event::PointerMoved(center + vec2(300.0, 0.0))],
    );
    let hovered = |window: &Window| {
        window
            .state()
            .editor
            .hover
            .expect("the pointer is over the canvas")
    };
    let (x, y) = hovered(&window);
    assert!(x > 1024, "the cell is far in the margin: {x}");
    assert!(
        window.query_by_label(&format!("{x}, {y}")).is_none(),
        "no coordinates"
    );
    assert_eq!(message_separators(&window), alone, "no cell to show");
    assert_eq!(
        window
            .get_by_label(&BarText::WritesGlyphOnly.to_string())
            .rect(),
        reminder
    );

    // Beside the drawing and within the limit, the cell is shown.
    send(&mut window, [Event::PointerMoved(center + vec2(60.0, 0.0))]);
    let (x, y) = hovered(&window);
    assert!(x.abs() <= 1024 && y.abs() <= 1024, "({x}, {y})");
    assert!(
        window.query_by_label(&format!("{x}, {y}")).is_some(),
        "coordinates"
    );
    assert_eq!(message_separators(&window), alone);
    assert_eq!(
        window
            .get_by_label(&BarText::WritesGlyphOnly.to_string())
            .rect(),
        reminder
    );
}

/// A paste of text that draws nothing and says nothing adds nothing to the status bar.
#[test]
fn a_clean_paste_adds_no_separator_to_the_status_bar() {
    let mut window = window();
    send(&mut window, [Event::PointerGone]);
    let before = message_separators(&window);
    send(&mut window, [Event::Paste("/".to_owned())]);
    assert!(window.state().editor.session.has_floating_selection());
    assert_eq!(message_separators(&window), before);
}

/// Two quick clicks on the swatch called `label`.
fn double_click_swatch(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

#[test]
fn editing_a_swatch_by_double_click_and_picker_moves_nothing() {
    let mut window = window();
    // Each step is judged against the one before. A widget whose own text changes during the
    // edit (the hex field, whose value follows the color) is a new node for `moves`, which
    // follows a widget by its name, so it is not compared; every other widget, the picker's
    // square and strip and the amber banner of the status bar included, must stay where it was.
    let found = change_moves(&mut window, |window| {
        double_click_swatch(window, &swatch_name(ColorId(2)))
    });
    assert!(window.state().editor.session.palette_edit().is_some());
    assert_still(&found);
    let found = change_moves(&mut window, |window| {
        let square = window
            .get_by_label(&ToolText::SaturationAndValue.show())
            .rect();
        drag_points(
            window,
            &[
                square.center(),
                square.center() + vec2(square.width() * 0.2, 0.0),
            ],
        );
    });
    assert_still(&found);
    let found = change_moves(&mut window, |window| {
        window.get_by_role(Role::TextInput).click();
        window.run();
        window.key_press_modifiers(Modifiers::COMMAND, Key::A);
        send(window, [Event::Text("1256ab".into())]);
    });
    assert_eq!(
        window.state().editor.session.brush_rgb(Well::Glyph),
        Some(Rgb::new(0x12, 0x56, 0xab))
    );
    assert_still(&found);
    let found = change_moves(&mut window, |window| {
        window
            .get_by_role_and_label(Role::Button, &ToolText::EditDone.show())
            .click();
        window.run();
    });
    assert!(window.state().editor.session.palette_edit().is_none());
    assert_still(&found);
}

#[test]
fn opening_the_onion_settings_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        let found = change_moves_in_every_frame(
            &mut window,
            |window| window.get_by_label("Onion skin settings").click(),
            |window| {
                window.run();
            },
        );
        assert!(found.is_empty(), "at {size:?}:\n{}", found.join("\n"));
        assert!(window.query_by_label("Onion frames before").is_some());
    }
}

#[test]
fn picking_frames_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        let found = change_moves(&mut window, |window| {
            window.get_by_label("Frame 1").click();
            window.run();
            window
                .get_by_label("Frame 3")
                .click_modifiers(Modifiers::SHIFT);
            window.run();
        });
        assert!(found.is_empty(), "at {size:?}:\n{}", found.join("\n"));
    }
}

#[test]
fn a_greyed_button_turning_active_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        window.get_by_label("Frame 1").click();
        window.run();
        let found = change_moves(&mut window, |window| {
            window.get_by_label("Frame 2").click();
            window.run();
        });
        assert!(found.is_empty(), "at {size:?}:\n{}", found.join("\n"));
    }
}

#[test]
fn a_drag_in_progress_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        let from = window.get_by_label("Frame 1").rect().center();
        let to = window.get_by_label("Frame 3").rect().center();
        let found = change_moves(&mut window, |window| {
            let mut events = vec![
                Event::PointerMoved(from),
                button(from, PointerButton::Primary, true),
            ];
            for step in 1..=6 {
                events.push(Event::PointerMoved(
                    from + (to - from) * (step as f32 / 6.0),
                ));
            }
            send(window, events);
        });
        assert!(found.is_empty(), "at {size:?}:\n{}", found.join("\n"));
        send(&mut window, [button(to, PointerButton::Primary, false)]);
    }
}

#[test]
fn hovering_the_timeline_moves_nothing() {
    for size in both_sizes() {
        // Three frames: the timeline opens with them.
        let mut window = three_by_three(size);
        assert_still(&hover_moves(&mut window));
    }
}

#[test]
fn hovering_and_dragging_a_block_moves_nothing() {
    for size in both_sizes() {
        let mut window = three_by_three(size);
        let session = &mut window.state_mut().editor.session;
        session.set_layer(0);
        session.set_frame(0);
        window.run();
        click(&mut window, 1, 1);
        let session = &mut window.state_mut().editor.session;
        assert!(session.resize_block(0, 0, asciitect_core::Span { start: 0, len: 2 }));
        window.run();
        let cel = |window: &Window, frame: usize| {
            window
                .get_by_label(&format!("Layer 1, frame {frame}"))
                .rect()
        };
        let (first, second) = (cel(&window, 1), cel(&window, 2));
        let edge = second.right_center() - vec2(2.0, 0.0);
        let found = change_moves(&mut window, |window| {
            send(window, [Event::PointerMoved(first.center())]);
            send(window, [Event::PointerMoved(edge)]);
        });
        assert!(found.is_empty(), "hover at {size:?}:\n{}", found.join("\n"));
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        let to = cel(&window, 3).center();
        send(
            &mut window,
            [
                Event::PointerMoved(edge),
                button(edge, PointerButton::Primary, true),
                Event::PointerMoved(edge + (to - edge) / 2.0),
                Event::PointerMoved(to),
            ],
        );
        assert_eq!(
            window.state().editor.session.block(0, 0),
            Some(asciitect_core::Span { start: 0, len: 3 }),
            "the edge follows the pointer before the release"
        );
        let during = moves(&before, &places(&window));
        assert!(
            during.is_empty(),
            "dragging at {size:?}:\n{}",
            during.join("\n")
        );
        send(&mut window, [button(to, PointerButton::Primary, false)]);
        send(&mut window, [Event::PointerGone]);
        let after = moves(&before, &places(&window));
        assert!(after.is_empty(), "after at {size:?}:\n{}", after.join("\n"));
    }
}

#[test]
fn a_huge_duration_or_another_unit_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let found = change_moves(&mut window, |window| {
            window
                .state_mut()
                .editor
                .session
                .set_frame_duration(4_000_000_000);
            window.run();
        });
        assert_still(&found);
        assert!(window.query_by_value("4000000000 ms").is_some());
        let found = change_moves(&mut window, |window| {
            window.state_mut().panels.animation.duration_unit =
                asciitect_app::animation::DurationUnit::FramesPerSecond;
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn changing_the_active_square_swapping_and_resetting_the_colors_move_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.get_by_label(&ToolText::WellGlyph.show()).click();
        window.run();
        // A background makes the swap real; the right-click is the background.
        let pos = window
            .get_by_label(&swatch_name(ColorId(12)))
            .rect()
            .center();
        send(
            &mut window,
            [
                Event::PointerMoved(pos),
                button(pos, PointerButton::Secondary, true),
                button(pos, PointerButton::Secondary, false),
            ],
        );
        type Change = fn(&mut Window);
        let changes: [(&str, Change); 5] = [
            ("the back square", |window| {
                window
                    .get_by_label(&ToolText::WellBackground.show())
                    .click();
            }),
            ("the front square", |window| {
                window.get_by_label(&ToolText::WellGlyph.show()).click();
            }),
            ("swap", |window| {
                window.get_by_label(&Action::SwapColors.label()).click();
            }),
            ("reset", |window| {
                window.get_by_label(&ToolText::ResetColors.show()).click();
            }),
            ("no background", |window| {
                window.get_by_label(&ToolText::NoBackground.show()).click();
            }),
        ];
        for (name, change) in changes {
            let found = change_moves(&mut window, |window| {
                change(window);
                window.run();
            });
            assert!(found.is_empty(), "{name}: {found:#?}");
        }
    }
}

#[test]
fn opening_the_glyph_window_changing_its_tab_and_hovering_it_move_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let found = change_moves(&mut window, |window| {
            window.get_by_label(&ToolText::BrushGlyph.show()).click();
            window.run();
        });
        assert_still(&found);
        let leftmost = |window: &Window, label: &str| {
            window
                .query_all_by_label(label)
                .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
                .map(|node| node.rect().center())
                .unwrap()
        };
        for tab in ["Digits", "Letters", "All"] {
            let at = leftmost(&window, tab);
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            send(
                &mut window,
                [
                    Event::PointerMoved(at),
                    button(at, PointerButton::Primary, true),
                    button(at, PointerButton::Primary, false),
                ],
            );
            send(&mut window, [Event::PointerGone]);
            // The glyphs of the tab change with it; every other widget stays.
            let found = moves_by(&before, &places(&window), |name, was, now| {
                !name.contains("\"Glyph ") && apart(was, now)
            });
            assert_still(&found);
        }
        let tile = leftmost(&window, "No glyph");
        let found = change_moves(&mut window, |window| {
            send(window, [Event::PointerMoved(tile)]);
            for _ in 0..30 {
                window.step();
            }
        });
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn picking_the_first_glyph_moves_no_tab() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let tabs = |window: &Window| {
            let mut found: Vec<_> = window
                .query_all_by_role(Role::Tab)
                .map(|node| {
                    (
                        node.accesskit_node().label().unwrap_or_default(),
                        node.rect(),
                    )
                })
                .collect();
            found.sort_by(|a, b| a.0.cmp(&b.0));
            found
        };
        let before = tabs(&window);
        assert!(before.iter().any(|(name, _)| name == "Recent"));
        glyph_tab(&mut window, "Letters");
        let before_pick = tabs(&window);
        window.get_by_label("Glyph A").click();
        window.run();
        send(&mut window, [Event::PointerGone]);
        assert!(
            !window.state().editor.session.recent_glyphs().is_empty(),
            "a glyph is recent now"
        );
        assert_eq!(tabs(&window), before_pick, "no tab moved");
        assert_eq!(before.len(), before_pick.len());
    }
}

/// The usual window, the smallest one and a large one.
fn three_sizes() -> [eframe::egui::Vec2; 3] {
    [
        USUAL_SIZE,
        vec2(MIN_WINDOW[0], MIN_WINDOW[1]),
        vec2(1920.0, 1080.0),
    ]
}

#[test]
fn choosing_the_tool_the_brush_group_follows_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        // Pencil, Rectangle (greyed group), Eraser, Picker (greyed), Pencil again, and the right
        // button taking the eraser while the left is a Rectangle.
        for tool in [Action::Rect, Action::Eraser, Action::Picker, Action::Pencil] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(tool);
                window.run();
            });
            assert_still(&found);
        }
        window.state_mut().perform(Action::Rect);
        window.run();
        for right in [Tool::Picker, Tool::Eraser] {
            let found = change_moves(&mut window, |window| {
                assert!(window.state_mut().editor.session.set_right_tool(right));
                window.run();
            });
            // The badge marks the right-click tool: it goes with it, on purpose.
            let found: Vec<_> = found
                .into_iter()
                .filter(|found| !found.contains("\"Right-click tool\""))
                .collect();
            assert_still(&found);
        }
    }
}

/// Opens the Brush menu with its button.
fn open_brush_menu(window: &mut Window) {
    brush_button(window).click();
    window.run();
}

#[test]
fn hovering_the_brush_group_greyed_or_live_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        for greyed in [false, true] {
            if greyed {
                window.state_mut().perform(Action::Fill);
                assert!(
                    window
                        .state_mut()
                        .editor
                        .session
                        .set_right_tool(Tool::Picker)
                );
                window.run();
            }
            let center = brush_button(&window).rect().center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
                window.run_steps(60);
            });
            assert_still(&found);
        }
    }
}

#[test]
fn opening_hovering_and_closing_the_brush_menu_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        let found = change_moves(&mut window, open_brush_menu);
        assert_still(&found);
        // Hover each part of the open menu: the rows and the stepper.
        for part in [
            ToolText::BrushRound,
            ToolText::BrushSquare,
            ToolText::BrushHorizontal,
            ToolText::BrushVertical,
            ToolText::BrushSmaller,
            ToolText::BrushSizeField,
            ToolText::BrushLarger,
        ] {
            let center = window.get_by_label(&part.show()).rect().center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
            });
            assert_still(&found);
        }
        // Escape, then again by a click outside.
        let found = change_moves(&mut window, |window| {
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
        open_brush_menu(&mut window);
        let outside = cell_center(&window, 8, 4);
        let found = change_moves(&mut window, |window| {
            send(
                window,
                [
                    Event::PointerMoved(outside),
                    button(outside, PointerButton::Primary, true),
                    button(outside, PointerButton::Primary, false),
                ],
            );
        });
        assert_still(&found);
    }
}

#[test]
fn choosing_a_shape_typing_a_size_and_stepping_it_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        open_brush_menu(&mut window);
        // Pick each shape in turn, the menu staying open.
        for next in [
            ToolText::BrushSquare,
            ToolText::BrushHorizontal,
            ToolText::BrushVertical,
            ToolText::BrushRound,
        ] {
            let found = change_moves(&mut window, |window| {
                window
                    .get_by_role_and_label(Role::Button, &next.show())
                    .click();
                window.run();
            });
            assert_still(&found);
        }
        let field = ToolText::BrushSizeField.show();
        window
            .get_by_role_and_label(Role::SpinButton, &field)
            .focus();
        window.run();
        let found = change_moves(&mut window, |window| {
            window.event(Event::Text("20".into()));
            window.run();
            window.key_press(Key::Enter);
            window.run();
        });
        assert_still(&found);
        assert_eq!(
            window
                .state()
                .editor
                .session
                .tip(Tool::Pencil)
                .unwrap()
                .size,
            20,
            "the number was taken"
        );
        // Hold the smaller button down to 1 and the larger back to 20.
        for (part, end) in [(ToolText::BrushSmaller, 1), (ToolText::BrushLarger, 20)] {
            let found = change_moves(&mut window, |window| {
                let at = window.get_by_label(&part.show()).rect().center();
                window.event(Event::PointerMoved(at));
                window.event(button(at, PointerButton::Primary, true));
                for _ in 0..240 {
                    window.step();
                }
                window.event(button(at, PointerButton::Primary, false));
                window.run();
            });
            assert_still(&found);
            assert_eq!(
                window
                    .state()
                    .editor
                    .session
                    .tip(Tool::Pencil)
                    .unwrap()
                    .size,
                end
            );
        }
    }
}

#[test]
fn the_wheel_over_the_brush_button_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        let at = brush_button(&window).rect().center();
        send(&mut window, [Event::PointerMoved(at)]);
        let found = change_moves_at(&mut window, at, |window| {
            for lines in [1.0, 1.0, 1.0, -1.0, 30.0, -40.0] {
                send(
                    window,
                    [Event::MouseWheel {
                        unit: eframe::egui::MouseWheelUnit::Line,
                        delta: vec2(0.0, lines),
                        phase: eframe::egui::TouchPhase::Move,
                        modifiers: Default::default(),
                    }],
                );
            }
        });
        assert_still(&found);
    }
}

/// Like `change_moves`, with the pointer resting at `at` before and after instead of away.
fn change_moves_at(
    window: &mut Window,
    at: eframe::egui::Pos2,
    change: impl FnOnce(&mut Window),
) -> Vec<String> {
    send(window, [Event::PointerMoved(at)]);
    let before = places(window);
    change(window);
    send(window, [Event::PointerMoved(at)]);
    moves(&before, &places(window))
}

/// Clicks the Select button of the tool column, whatever variant it shows.
fn click_select_button(window: &mut Window) {
    tool_button(window, Action::Select).click();
    window.run();
}

#[test]
fn opening_choosing_and_closing_the_select_menu_moves_nothing() {
    for size in [vec2(MIN_WINDOW[0], MIN_WINDOW[1]), vec2(1280.0, 800.0)] {
        let mut window = window_at(size);
        window.state_mut().perform(Action::Select);
        window.run();
        let found = change_moves(&mut window, click_select_button);
        assert_still(&found);
        // Hover each row of the open menu.
        let column = tool_button(&window, Action::Select).rect();
        for variant in SELECT_VARIANTS {
            let center = window
                .query_all(By::new().role(Role::Button))
                .filter(|node| {
                    node.accesskit_node()
                        .label()
                        .is_some_and(|label| label == variant.label())
                })
                .map(|node| node.rect())
                .find(|rect| rect.left() >= column.right())
                .unwrap_or_else(|| panic!("no row for {variant:?}"))
                .center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
            });
            assert_still(&found);
        }
        // A choice in the menu, then Escape, then a click outside.
        let lasso = window
            .query_all(By::new().role(Role::Button))
            .filter(|node| {
                node.accesskit_node()
                    .label()
                    .is_some_and(|label| label == "Lasso")
            })
            .map(|node| node.rect().center())
            .next()
            .expect("the Lasso row");
        let found = change_moves(&mut window, |window| {
            send(
                window,
                [
                    Event::PointerMoved(lasso),
                    button(lasso, PointerButton::Primary, true),
                    button(lasso, PointerButton::Primary, false),
                ],
            );
        });
        // The row that went had the name the button takes: followed by its name, it seems to
        // land on the button. The button itself is followed below.
        let found: Vec<_> = found
            .into_iter()
            .filter(|found| !found.starts_with("Button \"Lasso\""))
            .collect();
        assert_still(&found);
        assert_eq!(tool_button(&window, Action::Select).rect(), column);
        assert_eq!(
            window.state().editor.session.select_shape(),
            asciitect_core::SelectShape::Lasso
        );
        click_select_button(&mut window);
        let found = change_moves(&mut window, |window| {
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
        click_select_button(&mut window);
        let outside = cell_center(&window, 8, 4);
        let found = change_moves(&mut window, |window| {
            send(
                window,
                [
                    Event::PointerMoved(outside),
                    button(outside, PointerButton::Primary, true),
                    button(outside, PointerButton::Primary, false),
                ],
            );
        });
        assert_still(&found);
        // The keys change the variant, and so the icon and the name of the button.
        for key in [Key::W, Key::M, Key::Q] {
            let found = change_moves(&mut window, |window| {
                window.key_press(key);
                window.run();
            });
            assert_still(&found);
            // Renamed, the button is not followed by `moves`: it is looked at here.
            assert_eq!(
                tool_button(&window, Action::Select).rect(),
                column,
                "{key:?}"
            );
        }
    }
}

#[test]
fn hovering_a_field_or_a_diamond_of_the_layer_panel_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.get_by_label("Layer").click();
        window.run();
        assert_still(&hover_moves(&mut window));
    }
}

#[test]
fn opening_the_layer_section_leaves_the_glyph_sheet_where_it_was() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let fonts = window.get_by_label(&Action::Fonts.label()).rect();
        glyph_tab(&mut window, "Letters");
        let glyph = window.get_by_label("Glyph A").rect();
        let editor = window.get_by_label("Glyph pixels").rect();
        window.get_by_label("Layer").click();
        window.run();
        assert_eq!(window.get_by_label(&Action::Fonts.label()).rect(), fonts);
        assert_eq!(window.get_by_label("Glyph A").rect(), glyph, "{size:?}");
        // The glyph editor keeps its place too: an open section only shortens its room.
        assert_eq!(
            window.get_by_label("Glyph pixels").rect(),
            editor,
            "{size:?}"
        );
    }
}

#[test]
fn the_layer_section_reads_at_the_smallest_window() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    let mut window = window_at(size);
    window.get_by_label("Layer").click();
    window.run();
    let screen = Rect::from_min_size(Pos2::ZERO, size);
    let rows = [
        LayerProperty::Position,
        LayerProperty::Anchor,
        LayerProperty::Scale,
        LayerProperty::Rotation,
        LayerProperty::Opacity,
    ];
    let mut names: Vec<String> = Vec::new();
    let mut diamonds: Vec<String> = Vec::new();
    for row in rows {
        diamonds.push(LayerText::Animate(row).show().to_string());
        if matches!(row, LayerProperty::Position | LayerProperty::Anchor) {
            for y in [false, true] {
                names.push(LayerText::AxisField { property: row, y }.show().to_string());
            }
        } else {
            names.push(LayerText::Property(row).show().to_string());
        }
    }
    // Five diamonds, seven fields.
    assert_eq!((diamonds.len(), names.len()), (5, 7));
    for (role, list) in [(Role::Button, &diamonds), (Role::SpinButton, &names)] {
        for name in list {
            let rect = window.get_by_role_and_label(role, name).rect();
            assert!(
                screen.contains_rect(rect),
                "{name}: {rect:?} leaves the window"
            );
        }
    }
    // The open rows lie under the glyph sheet, never over it.
    let first_row = window
        .get_by_role_and_label(Role::SpinButton, &names[0])
        .rect();
    glyph_tab(&mut window, "Letters");
    let sheet = window.get_by_label("Glyph A").rect();
    assert!(sheet.bottom() <= first_row.top(), "{sheet:?} {first_row:?}");
}

#[test]
fn unfolding_the_tracks_of_a_layer_moves_neither_the_frame_numbers_nor_the_rows_above() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        for _ in 0..2 {
            window.state_mut().editor.session.insert_layer().unwrap();
        }
        window.run();
        // The rows of the layer below go down, as asked; nothing else may move.
        let below = |name: &str| name.contains("Layer 1");
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        window.get_by_label("Layer 2 tracks").click();
        window.run();
        send(&mut window, [Event::PointerGone]);
        let found = moves_by(&before, &places(&window), |name, was, now| {
            if below(name) {
                sideways(was, now)
            } else {
                apart(was, now)
            }
        });
        assert_still(&found);
        assert!(window.query_by_label("Layer 2, Position").is_some());
    }
}

#[test]
fn hovering_a_diamond_or_a_track_moves_nothing() {
    for size in both_sizes() {
        let mut window = two_frames(size);
        let session = &mut window.state_mut().editor.session;
        session
            .set_animated(asciitect_core::Property::Position, true)
            .unwrap();
        window.run();
        window.get_by_label("Layer 1 tracks").click();
        window.run();
        assert!(
            window
                .query_by_label("Layer 1, Position key, frame 1")
                .is_some()
        );
        assert_still(&hover_moves(&mut window));
    }
}

#[test]
fn opening_the_rectangle_menu_and_choosing_a_box_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.state_mut().perform(Action::Rect);
        window.run();
        let column = tool_button(&window, Action::Rect).rect();
        let found = change_moves(&mut window, |window| {
            tool_button(window, Action::Rect).click();
            window.run();
        });
        assert_still(&found);
        // Hover each row of the open menu, a greyed one or not.
        for name in ["Rectangle", "Single", "Double", "Heavy", "Rounded", "ASCII"] {
            let center = window
                .query_all(By::new().role(Role::Button))
                .filter(|node| node.accesskit_node().label().is_some_and(|l| l == name))
                .map(|node| node.rect())
                .find(|rect| rect.left() >= column.right())
                .unwrap_or_else(|| panic!("no row for {name}"))
                .center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
            });
            assert_still(&found);
        }
        let double = window
            .get_by_role_and_label(Role::Button, "Double")
            .rect()
            .center();
        let brush = brush_button(&window).rect();
        let found = change_moves(&mut window, |window| {
            send(
                window,
                [
                    Event::PointerMoved(double),
                    button(double, PointerButton::Primary, true),
                    button(double, PointerButton::Primary, false),
                ],
            );
        });
        // The row named as the button was goes with the menu; the button is looked at below.
        let found: Vec<_> = found
            .into_iter()
            .filter(|found| !found.starts_with("Button \"Rectangle\""))
            .collect();
        assert_still(&found);
        assert_eq!(tool_button(&window, Action::Rect).rect(), column);
        assert_eq!(
            brush_button(&window).rect(),
            brush,
            "the greyed group keeps its place"
        );
        assert!(window.state().editor.session.boxing(Tool::Rect));
    }
}

#[test]
fn switching_plain_and_box_and_tip_and_thickness_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let brush = brush_button(&window).rect();
        let column = tool_button(&window, Action::Rect).rect();
        for action in [
            Action::Ellipse,
            Action::BoxTool,
            Action::Rect,
            Action::Pencil,
            Action::BoxTool,
            Action::Ellipse,
            Action::Eraser,
        ] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(action);
                window.run();
            });
            assert_still(&found);
            // Renamed, these two are not followed by `moves`: they are looked at here.
            assert_eq!(brush_button(&window).rect(), brush, "{action:?}");
            assert_eq!(
                tool_button(&window, Action::Rect).rect(),
                column,
                "{action:?}"
            );
        }
    }
}

#[test]
fn turning_the_brush_group_to_the_gradient_and_back_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let place = brush_button(&window).rect();
        for action in [
            Action::Gradient,
            Action::Pencil,
            Action::Gradient,
            Action::Rect,
        ] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(action);
                window.run();
            });
            assert_still(&found);
            // Renamed, the button is not followed by `moves`: it is looked at here.
            assert_eq!(brush_button(&window).rect(), place, "{action:?}");
        }
        window.state_mut().perform(Action::Gradient);
        window.run();
        let center = gradient_button(&window).rect().center();
        let found = change_moves(&mut window, |window| {
            send(window, [Event::PointerMoved(center)]);
            window.run_steps(60);
        });
        assert_still(&found);
    }
}

#[test]
fn opening_the_gradient_menu_and_changing_its_settings_moves_nothing() {
    for size in three_sizes() {
        let mut window = window_at(size);
        window.state_mut().perform(Action::Gradient);
        window.run();
        let button = gradient_button(&window).rect();
        let found = change_moves(&mut window, |window| {
            gradient_button(window).click();
            window.run();
        });
        assert_still(&found);
        // Hover each part of the open menu.
        for part in [
            ToolText::GradientLinear,
            ToolText::GradientRadial,
            ToolText::DitherLess,
            ToolText::GradientDither,
            ToolText::GradientDitherField,
            ToolText::DitherMore,
            ToolText::GradientRamp,
            ToolText::GradientRampField,
            ToolText::GradientReset,
        ] {
            let center = window.get_by_label(&part.show()).rect().center();
            let found = change_moves(&mut window, |window| {
                send(window, [Event::PointerMoved(center)]);
            });
            assert_still(&found);
        }
        // Radial, then a longer ramp and a character the font lacks, then Reset: the menu grows
        // or shrinks below the ramp field alone, and the button, renamed, keeps its place.
        for change in [
            |window: &mut Window| {
                window
                    .get_by_label(&ToolText::GradientRadial.show())
                    .click();
                window.run();
            },
            |window: &mut Window| {
                window
                    .state_mut()
                    .editor
                    .session
                    .set_gradient_chars(" .:-=+*#%@abcdefghijklmnopqrstuvwxyz漢");
                window.run();
            },
            |window: &mut Window| {
                window.get_by_label(&ToolText::GradientReset.show()).click();
                window.run();
            },
        ] {
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            change(&mut window);
            send(&mut window, [Event::PointerGone]);
            // The menu itself may change height, its top and sides kept.
            let found = moves_by(&before, &places(&window), |_, was, now| {
                (now.min - was.min).length() > 0.01 || (now.max.x - was.max.x).abs() > 0.01
            });
            assert_still(&found);
            assert_eq!(gradient_button(&window).rect(), button);
        }
        let found = change_moves(&mut window, |window| {
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
        assert_eq!(gradient_button(&window).rect(), button);
    }
}

#[test]
fn choosing_text_big_letters_and_big_pixels_moves_nothing() {
    for size in both_sizes() {
        let mut window = window_at(size);
        let column = tool_button(&window, Action::Text).rect();
        for action in [
            Action::Text,
            Action::BigLetters,
            Action::BigPixels,
            Action::Pencil,
            Action::BigLetters,
            Action::Text,
        ] {
            let found = change_moves(&mut window, |window| {
                window.state_mut().perform(action);
                window.run();
            });
            assert_still(&found);
            // Renamed, the button is not followed by `moves`: it is looked at here.
            assert_eq!(
                tool_button(&window, Action::Text).rect(),
                column,
                "{action:?}"
            );
        }
    }
}

/// Where the panel of big letters was last drawn, frame included.
fn big_text_panel(window: &Window) -> Rect {
    window
        .ctx
        .memory(|memory| memory.area_rect(egui::Id::new("big-text")))
        .expect("the panel of big letters is drawn")
}

/// The panel of big letters opens over the right column: nothing left of it moves, in the frame
/// of the click or after, and the letters typed or a font chosen move nothing in the panel.
#[test]
fn the_big_letters_panel_moves_nothing_beside_it_or_in_it_as_letters_are_typed() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.state_mut().perform(Action::BigLetters);
        window.run();
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        click(&mut window, 1, 1);
        let left = big_text_panel(&window).left();
        let beside = moves_by(&before, &places(&window), |_, was, now| {
            was.max.x <= left && apart(was, now)
        });
        assert_still(&beside);
        for change in ["H", "i", "\n", "Slant", "Mini"] {
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            match change {
                "\n" => window.key_press(Key::Enter),
                "Slant" | "Mini" => {
                    window
                        .get_by_role_and_label(Role::Button, change)
                        .scroll_to_me();
                    window.run();
                    send(&mut window, [Event::PointerGone]);
                    let before = places(&window);
                    window.get_by_role_and_label(Role::Button, change).click();
                    window.run();
                    send(&mut window, [Event::PointerGone]);
                    let found = moves(&before, &places(&window));
                    assert_still(&found);
                    window
                        .get_by_role_and_label(Role::MultilineTextInput, "Text to write big")
                        .focus();
                    window.run();
                    continue;
                }
                text => window.event(Event::Text(text.into())),
            }
            window.run();
            send(&mut window, [Event::PointerGone]);
            let found = moves(&before, &places(&window));
            assert_still(&found);
        }
    }
}

/// The panel of big pixels keeps the place of every widget as the pixel character changes.
#[test]
fn the_big_pixels_panel_moves_nothing_as_the_pixel_character_changes() {
    for size in both_sizes() {
        let mut window = window_at(size);
        window.state_mut().perform(Action::BigPixels);
        window.run();
        click(&mut window, 1, 1);
        send(&mut window, [Event::Text("I".into())]);
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::TextInput, "Pixel character")
                .focus();
            window.run();
            window.key_press_modifiers(Modifiers::COMMAND, Key::A);
            window.event(Event::Text("@".into()));
            window.run();
        });
        assert_still(&found);
    }
}

/// Opens the list of the Filters button, then the filter called `name`.
fn open_filter(window: &mut Window, name: &str) {
    window
        .get_by_role_and_label(Role::Button, &asciitect_text::EffectText::Filters.show())
        .click();
    window.run();
    window.get_by_role_and_label(Role::Button, name).click();
    window.run();
}

/// The left edge of the panel of the open filter.
fn filter_panel_left(window: &Window) -> f32 {
    window
        .ctx
        .memory(|memory| memory.area_rect(egui::Id::new("filters")))
        .expect("the filter panel is drawn")
        .left()
}

/// The panel of a filter opens over the right column: nothing left of it moves, in the frame of
/// the click or after, the tools, the colors and the canvas among them.
#[test]
fn opening_a_filter_moves_neither_the_tools_nor_the_colors_nor_the_canvas() {
    for size in both_sizes() {
        let mut window = window_at(size);
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        let column = window.get_by_role_and_label(Role::Button, "Fonts…").rect();
        window
            .get_by_role_and_label(Role::Button, &asciitect_text::EffectText::Filters.show())
            .click();
        window.run();
        window.get_by_role_and_label(Role::Button, "Levels").click();
        let mut found = Vec::new();
        for frame in 1..=FRAMES_LOOKED_AT {
            window.step();
            found.extend(
                moves_by(&before, &places(&window), |_, was, now| {
                    was.max.x <= column.left() && apart(was, now)
                })
                .into_iter()
                .map(|moved| format!("{size:?}, frame {frame}: {moved}")),
            );
        }
        assert!(window.state().editor.session.filter().is_some());
        assert!(filter_panel_left(&window) <= column.left(), "at {size:?}");
        for name in ["Canvas", "Pencil", &swatch_name(ColorId(1))] {
            assert!(
                before.values().any(|(seen, _)| seen.contains(name)),
                "{name} is looked at"
            );
        }
        assert_still(&found);
    }
}

/// What `change` moved in the panel of the open filter, the pointer away before and after.
fn filter_panel_moves(window: &mut Window, change: impl FnOnce(&mut Window)) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    send(window, [Event::PointerGone]);
    let left = filter_panel_left(window);
    moves_by(&before, &places(window), |_, was, now| {
        was.min.x >= left && apart(was, now)
    })
}

/// The widget called `label` in the panel of the open filter, not the name written above a field.
fn in_filter_panel<'a>(window: &'a Window, label: &'a str) -> egui_kittest::Node<'a> {
    let left = filter_panel_left(window);
    window
        .query_all_by_label(label)
        .find(|node| node.rect().left() >= left && node.accesskit_node().role() != Role::Label)
        .unwrap_or_else(|| panic!("no {label} in the filter panel"))
}

#[test]
fn changing_the_settings_of_a_filter_moves_nothing_in_its_panel() {
    let all_frames = ToolText::FillAllFrames.show();
    for size in both_sizes() {
        let mut window = window_at(size);
        open_filter(&mut window, "Hue / Saturation");
        let mut found = filter_panel_moves(&mut window, |window| {
            in_filter_panel(window, &asciitect_text::EffectText::Background.show()).click();
            window.run();
        });
        found.extend(filter_panel_moves(&mut window, |window| {
            in_filter_panel(window, &all_frames).click();
            window.run();
        }));
        found.extend(filter_panel_moves(&mut window, |window| {
            in_filter_panel(window, &ToolText::Hue.show()).focus();
            window.run();
            for _ in 0..3 {
                window.key_press(Key::ArrowLeft);
            }
            window.run();
        }));
        window.key_press(Key::Escape);
        window.run();
        let mut window = window_at(size);
        open_filter(&mut window, "Replace glyph");
        let font = window.state().editor.session.doc().font.clone();
        let hash = asciitect_app::glyphs::glyph_name(font.get(font.by_char('#').unwrap()).unwrap());
        found.extend(filter_panel_moves(&mut window, |window| {
            in_filter_panel(window, "From").click();
            window.run();
            window.get_by_label(&hash).click();
            window.run();
        }));
        assert_still(
            &found
                .into_iter()
                .map(|moved| format!("{size:?}: {moved}"))
                .collect::<Vec<_>>(),
        );
    }
}

/// The window at `size` on the Animation tab, its section open on the Effects tab, the current
/// layer holding `effects`.
fn effects_at(size: egui::Vec2, effects: &[asciitect_core::effects::Effect]) -> Window {
    let mut window = crate::effects_panel::effects_tab_at(size);
    crate::effects_panel::lay(&mut window, effects);
    window
}

#[test]
fn switching_section_tabs_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        let mut window = effects_at(size, &[Effect::Hue, Effect::Levels]);
        let found = change_moves(&mut window, |window| {
            window.get_by_label(&LayerText::Section.show()).click();
            window.run();
        });
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            window.get_by_label(&crate::effects_panel::tab(2)).click();
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn unfolding_an_effect_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        let mut window = effects_at(size, &[Effect::Hue, Effect::Levels]);
        let unfold = EffectText::UnfoldSettings {
            name: crate::effects_panel::name(Effect::Hue),
        }
        .show()
        .to_string();
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        window.get_by_role_and_label(Role::Button, &unfold).click();
        window.run();
        send(&mut window, [Event::PointerGone]);
        // The rows under the unfolded one go down in the list, as asked; nothing else may move.
        let levels = crate::effects_panel::name(Effect::Levels);
        let found = moves_by(&before, &places(&window), |name, was, now| {
            !name.contains(&levels) && apart(was, now)
        });
        assert_still(&found);
    }
}

#[test]
fn changing_layer_or_frame_with_effects_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        let mut window = effects_at(size, &[Effect::Hue, Effect::Levels]);
        let session = &mut window.state_mut().editor.session;
        session.insert_frame(false).unwrap();
        session.insert_layer().unwrap();
        session.add_effect(Effect::Hue).unwrap();
        session.set_frame(0);
        window.run();
        let found = change_moves(&mut window, |window| {
            window.state_mut().editor.session.set_layer(0);
            window.run();
        });
        assert_still(&found);
        let found = change_moves(&mut window, |window| {
            window.state_mut().editor.session.set_frame(1);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn hovering_an_effect_row_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        let mut window = effects_at(size, &[Effect::Hue, Effect::ReplaceGlyph]);
        let unfold = EffectText::UnfoldSettings {
            name: crate::effects_panel::name(Effect::Hue),
        }
        .show()
        .to_string();
        window.get_by_role_and_label(Role::Button, &unfold).click();
        window.run();
        assert_still(&hover_moves(&mut window));
    }
}

#[test]
fn opening_the_add_effect_list_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        let mut window = effects_at(size, &[Effect::Hue, Effect::Wave]);
        let found = change_moves(&mut window, |window| {
            crate::effects_panel::press(window, &EffectText::AddEffect.show());
        });
        assert_still(&found);
        assert_still(&hover_moves(&mut window));
    }
}

#[test]
fn unfolding_a_motion_effect_or_changing_its_choice_moves_nothing() {
    use asciitect_core::effects::Effect;
    for size in both_sizes() {
        for effect in crate::effects_panel::MOTION {
            let mut window = effects_at(size, &[effect, Effect::Hue]);
            let unfold = EffectText::UnfoldSettings {
                name: crate::effects_panel::name(effect),
            }
            .show()
            .to_string();
            send(&mut window, [Event::PointerGone]);
            let before = places(&window);
            window.get_by_role_and_label(Role::Button, &unfold).click();
            window.run();
            send(&mut window, [Event::PointerGone]);
            // The rows under the unfolded one go down in the list, as asked; nothing else may move.
            let hue = crate::effects_panel::name(Effect::Hue);
            let found = moves_by(&before, &places(&window), |name, was, now| {
                !name.contains(&hue) && apart(was, now)
            });
            assert_still(
                &found
                    .iter()
                    .map(|m| format!("{effect:?} {m}"))
                    .collect::<Vec<_>>(),
            );
            // A choice changed: the value is another, the places are the same.
            let (_, (_, choice, _, option)) = crate::effects_panel::a_number_and_a_choice(effect);
            // The control is brought into view first: scrolling the stack is not a move.
            crate::effects_panel::show_choice(&mut window, &choice, &option);
            let found = change_moves(&mut window, |window| {
                crate::effects_panel::choose(window, &choice, &option);
            });
            assert_still(
                &found
                    .iter()
                    .map(|m| format!("{effect:?} {m}"))
                    .collect::<Vec<_>>(),
            );
        }
    }
}

#[test]
fn hovering_an_unfolded_scatter_moves_nothing() {
    use asciitect_core::effects::Effect;
    let mut window = effects_at(vec2(MIN_WINDOW[0], MIN_WINDOW[1]), &[Effect::Scatter]);
    crate::effects_panel::unfold(&mut window, Effect::Scatter);
    assert_still(&hover_moves(&mut window));
}

#[test]
fn the_bubble_moves_nothing() {
    for size in [vec2(MIN_WINDOW[0], MIN_WINDOW[1]), vec2(1280.0, 800.0)] {
        let mut window = window_at(size);
        let found = change_moves(&mut window, |window| {
            window.key_press(Key::C);
            window.run();
            assert!(window.state().panels.glyph_bubble.is_open());
            // A character with no glyph shows its message in the line kept for it.
            send(window, [Event::Text("漢".into())]);
            send(
                window,
                [Event::Key {
                    key: Key::ArrowDown,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn the_mouse_page_of_the_shortcut_sheet_moves_nothing() {
    for size in [vec2(MIN_WINDOW[0], MIN_WINDOW[1]), vec2(1280.0, 800.0)] {
        let mut window = window_at(size);
        let behind = places(&window);
        window.state_mut().perform(Action::Shortcuts);
        window.run();
        window
            .get_by_role_and_label(Role::Button, &ShortcutText::SheetMouse.show())
            .click();
        window.run();
        assert_still(&hover_moves_except(&mut window, &behind));
    }
}

/// The shortcut editor, opened on a window at `size`, its places and what lies behind it.
fn shortcut_editor(size: eframe::egui::Vec2) -> (Window, BTreeMap<NodeId, (String, Rect)>) {
    let mut window = window_at(size);
    let behind = places(&window);
    window.state_mut().perform(Action::CustomizeShortcuts);
    window.run();
    (window, behind)
}

#[test]
fn hovering_a_button_of_the_shortcut_editor_moves_nothing() {
    for size in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        let (mut window, behind) = shortcut_editor(size);
        // A few rows are enough (the search keeps the sweep short): the field, the chips and
        // the footer are all in reach.
        window.event(Event::Text("undo".into()));
        window.run();
        assert_still(&hover_moves_except(&mut window, &behind));
    }
}

#[test]
fn capturing_a_key_moves_nothing_in_the_shortcut_editor() {
    for size in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        let (mut window, _) = shortcut_editor(size);
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::Button, "Pencil: Other key")
                .click();
            window.run();
            // A refused key says why in the place kept for it, then a key is given.
            window.key_press(Key::Tab);
            window.run();
            window.key_press(Key::F9);
            window.run();
            window
                .get_by_role_and_label(Role::Button, "Pencil: Other key")
                .click();
            window.run();
            window.key_press(Key::Escape);
            window.run();
            window
                .get_by_role_and_label(Role::Button, "Pencil: Other key")
                .click();
            window.run();
            window.key_press(Key::Backspace);
            window.run();
        });
        // The reset button of the row was greyed, then not: its name stays, its place too.
        assert_still(&found);
    }
}

#[test]
fn the_question_of_reset_all_moves_nothing() {
    for size in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])] {
        let (mut window, _) = shortcut_editor(size);
        let found = change_moves(&mut window, |window| {
            window
                .get_by_role_and_label(Role::Button, "Reset all")
                .click();
            window.run();
            window.key_press(Key::Escape);
            window.run();
        });
        assert_still(&found);
    }
}

#[test]
fn the_offer_of_a_taken_key_moves_nothing_above_it_nor_outside_the_list() {
    // G is the key of Fill; Shift+Right is the Shift variant of the key of Cursor right; F9 and
    // Shift+F9 are held by two actions at once (the longest line).
    for (size, press) in [USUAL_SIZE, vec2(MIN_WINDOW[0], MIN_WINDOW[1])]
        .into_iter()
        .flat_map(|size| [Modifiers::NONE, Modifiers::SHIFT, Modifiers::ALT].map(|m| (size, m)))
    {
        asciitect_app::shortcuts::reset_bindings();
        let (mut window, _) = shortcut_editor(size);
        if press == Modifiers::ALT {
            let f9 = asciitect_app::shortcuts::Binding::Key {
                key: Key::F9,
                command: false,
                shift: false,
            };
            asciitect_app::shortcuts::take(Action::Eraser, 0, f9);
            asciitect_app::shortcuts::take(Action::Fill, 0, f9.shifted().unwrap());
            window.run();
        }
        send(&mut window, [Event::PointerGone]);
        let before = places(&window);
        let row = window
            .get_by_role_and_label(Role::Button, "Pencil: Other key")
            .rect();
        let footer = ["Reset all", "Done"].map(|name| {
            window
                .get_by_role_and_label(Role::Button, name)
                .accesskit_node()
                .locate()
                .0
        });
        window
            .get_by_role_and_label(Role::Button, "Pencil: Other key")
            .click();
        window.run();
        match press {
            Modifiers::NONE => window.key_press(Key::G),
            Modifiers::SHIFT => window.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight),
            _ => window.key_press(Key::F9),
        }
        window.run();
        assert!(
            window
                .query_by_role_and_label(Role::Button, "Use it here")
                .is_some(),
            "no offer for {press:?} at {size:?}"
        );
        send(&mut window, [Event::PointerGone]);
        let after = places(&window);
        // The rows under the line go down by its height (the list scrolls to hold them); the
        // search, the chips, the titles, the rows above and the footer stay where they were.
        let found = moves_by(&before, &after, |name, was, now| {
            let below = was.min.y >= row.max.y;
            apart(was, now) && !below && !name.starts_with("ScrollBar")
        });
        assert_still(&found);
        for id in footer {
            assert!(
                !apart(before[&id].1, after[&id].1),
                "{} moved",
                before[&id].0
            );
        }
        // And the line goes away as it came.
        window.get_by_role_and_label(Role::Button, "Cancel").click();
        window.run();
        send(&mut window, [Event::PointerGone]);
        assert_still(&moves(&before, &places(&window)));
    }
}
