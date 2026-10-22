//! The size bar moves nothing: typing, greying, holding a button and a readout that gains a
//! digit leave every widget of the window, the top bar's included, where it was.

use std::collections::BTreeMap;

use crate::common::*;
use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_core::{Document, Font};
use eframe::egui::accesskit::{NodeId, Role};
use eframe::egui::{Event, Key, PointerButton, Rect, Vec2, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

/// Where the top bar ends in the window, in points.
const TOP_BAR_BOTTOM: f32 = 52.0;

/// The usual window and the smallest one.
fn both_sizes() -> [Vec2; 2] {
    let min = asciitect_app::layout::MIN_WINDOW;
    [USUAL_SIZE, vec2(min[0], min[1])]
}

/// The place of every widget of the top bar, by id. (The drawing and its handles follow the
/// size of the canvas: they are meant to move.)
fn places(window: &Window) -> BTreeMap<NodeId, (String, Rect)> {
    window
        .query_all(By::new())
        .filter(|node| node.accesskit_node().bounding_box().is_some())
        .filter(|node| node.rect().bottom() <= TOP_BAR_BOTTOM)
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

/// What `change` moved: widgets present before and after, of the same name, that are not where
/// they were. A widget that came or went (a tooltip) is not one that moved.
fn moves(window: &mut Window, change: impl FnOnce(&mut Window)) -> Vec<String> {
    send(window, [Event::PointerGone]);
    let before = places(window);
    change(window);
    send(window, [Event::PointerGone]);
    let after = places(window);
    before
        .iter()
        .filter_map(|(id, (name, was))| {
            let (now_name, now) = after.get(id)?;
            let moved = (now.min - was.min).length() > 0.01 || (now.max - was.max).length() > 0.01;
            (now_name == name && moved).then(|| format!("{name} went from {was:?} to {now:?}"))
        })
        .collect()
}

fn assert_still(found: &[String]) {
    assert!(
        found.is_empty(),
        "{} moves:\n{}",
        found.len(),
        found.join("\n")
    );
}

/// A window at `size` on a drawing of `cols` by `rows` cells of glyphs `side` pixels square.
fn bar_window(size: Vec2, cols: u32, rows: u32, side: u32) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(Document::new(cols, rows, Font::new(side, side).unwrap()).unwrap());
    window_sized(app, size)
}

fn button_rect(window: &Window, name: &str) -> Rect {
    window.get_by_role_and_label(Role::Button, name).rect()
}

fn is_greyed(window: &Window, name: &str) -> bool {
    window
        .get_by_role_and_label(Role::Button, name)
        .accesskit_node()
        .is_disabled()
}

/// The size in pixels the bar reads.
fn readout(window: &Window) -> String {
    window
        .query_all(By::new())
        .filter_map(|node| node.accesskit_node().value())
        .find(|value| value.starts_with('·') && value.ends_with(" px"))
        .expect("the size in pixels")
        .to_string()
}

#[test]
fn typing_four_digits_in_a_size_field_moves_nothing() {
    for size in both_sizes() {
        for name in ["Canvas columns", "Canvas rows"] {
            let mut window = bar_window(size, 16, 8, 8);
            window.get_by_role_and_label(Role::SpinButton, name).focus();
            window.run();
            let found = moves(&mut window, |window| {
                window.event(Event::Text("1024".into()));
                window.run();
            });
            assert_still(&found);
            window.key_press(Key::Enter);
            window.run();
        }
    }
}

#[test]
fn a_button_greying_at_one_or_at_the_budget_moves_nothing() {
    for size in both_sizes() {
        let mut window = bar_window(size, 2, 2, 8);
        let found = moves(&mut window, |window| {
            live_button(window, "Remove a column").click();
            window.run();
        });
        assert_still(&found);
        assert!(is_greyed(&window, "Remove a column"), "at one column");

        let mut window = bar_window(size, 4, 4, 8);
        window.state_mut().editor.session.set_cell_budget(17);
        window.run();
        let found = moves(&mut window, |window| {
            live_button(window, "Add a column").click();
            window.run();
        });
        assert_still(&found);
        assert!(is_greyed(&window, "Add a column"), "at the budget");
    }
}

#[test]
fn holding_a_step_button_moves_nothing() {
    for size in both_sizes() {
        let mut window = bar_window(size, 16, 8, 8);
        let at = button_rect(&window, "Add a row").center();
        let found = moves(&mut window, |window| {
            send(
                window,
                [
                    Event::PointerMoved(at),
                    button(at, PointerButton::Primary, true),
                ],
            );
            for _ in 0..90 {
                window.step();
            }
        });
        assert_still(&found);
    }
}

#[test]
fn the_readout_going_from_9999_to_10000_pixels_moves_nothing() {
    for size in both_sizes() {
        // 624 cells of 16 pixels are 9984 pixels wide, 625 are 10000.
        let mut window = bar_window(size, 624, 2, 16);
        assert_eq!(readout(&window), "· 9984 × 32 px");
        let found = moves(&mut window, |window| {
            live_button(window, "Add a column").click();
            window.run();
        });
        assert_still(&found);
        assert_eq!(readout(&window), "· 10000 × 32 px");
    }
}
