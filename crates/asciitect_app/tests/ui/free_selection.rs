//! The Select button and its three variants, Rectangle selection, Lasso and Magic wand: a
//! click on the button already chosen opens its menu, a row of the menu picks a variant, and
//! the keys M, Q and W pick one directly.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_core::{SelectShape, Tool};
use eframe::egui::accesskit::{Role, Toggled};
use eframe::egui::{Event, Key, Modifiers, PointerButton, Rect, pos2};
use egui_kittest::Node;
use egui_kittest::kittest::{By, NodeT, Queryable};

fn shape(window: &Window) -> SelectShape {
    window.state().editor.session.select_shape()
}

fn tool(window: &Window) -> Tool {
    window.state().editor.session.tool
}

/// The buttons named after a variant: the Select button, and the rows of its open menu.
fn variant_buttons(window: &Window) -> Vec<Rect> {
    let names: Vec<String> = SELECT_VARIANTS.iter().map(|a| a.label()).collect();
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| names.contains(&label))
        })
        .map(|node| node.rect())
        .collect()
}

/// How many rows the menu of the Select button shows: none while it is closed.
fn menu_rows(window: &Window) -> usize {
    variant_buttons(window).len() - 1
}

/// The name the Select button reads.
fn select_name(window: &Window) -> String {
    tool_button(window, Action::Select)
        .accesskit_node()
        .label()
        .unwrap()
        .to_string()
}

fn click_select(window: &mut Window) {
    tool_button(window, Action::Select).click();
    window.run();
}

/// The row of `variant` in the open menu: the button of that name right of the column.
fn menu_row(window: &Window, variant: Action) -> Node<'_> {
    let column = tool_button(window, Action::Select).rect();
    window
        .query_all(By::new().role(Role::Button))
        .filter(|node| {
            node.accesskit_node()
                .label()
                .is_some_and(|label| label == variant.label())
        })
        .find(|node| node.rect().left() >= column.right())
        .unwrap_or_else(|| panic!("no row for {variant:?}"))
}

/// Whether the row of `variant` is lit as the current one.
fn lit(window: &Window, variant: Action) -> bool {
    menu_row(window, variant).accesskit_node().toggled() == Some(Toggled::True)
}

fn press(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn click_at(window: &mut Window, at: eframe::egui::Pos2) {
    send(
        window,
        [
            Event::PointerMoved(at),
            button(at, PointerButton::Primary, true),
            button(at, PointerButton::Primary, false),
        ],
    );
}

#[test]
fn a_click_chooses_select_and_a_second_click_opens_its_menu() {
    let mut window = window();
    assert_eq!(tool(&window), Tool::Pencil);
    assert_eq!(select_name(&window), "Rectangle selection");
    click_select(&mut window);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(menu_rows(&window), 0, "the first click opens no menu");
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3, "the second click opens the menu");
    // The current variant is lit, the others are not.
    assert!(lit(&window, Action::Select));
    assert!(!lit(&window, Action::Lasso));
    assert!(!lit(&window, Action::Wand));
    let row = menu_row(&window, Action::Lasso).rect();
    click_at(&mut window, row.center());
    assert_eq!(shape(&window), SelectShape::Lasso);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(menu_rows(&window), 0, "a choice closes the menu");
    assert_eq!(select_name(&window), "Lasso");
    // The button toggles the menu.
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3);
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 0, "the button closes its menu");
}

#[test]
fn the_menu_opens_right_of_the_button_inside_the_smallest_window() {
    let size = eframe::egui::vec2(880.0, 560.0);
    let mut window = window_at(size);
    click_select(&mut window);
    click_select(&mut window);
    let button = tool_button(&window, Action::Select).rect();
    let screen = Rect::from_min_size(pos2(0.0, 0.0), size);
    for variant in SELECT_VARIANTS {
        let row = menu_row(&window, variant).rect();
        assert!(screen.contains_rect(row), "{variant:?}: {row:?}");
        assert!(
            row.left() >= button.right(),
            "{variant:?} beside the button"
        );
    }
}

#[test]
fn escape_or_a_click_outside_closes_the_menu_and_changes_nothing() {
    let mut window = window();
    click_select(&mut window);
    drag(&mut window, &[(1, 1), (3, 3)]);
    assert!(window.state().editor.session.selection().is_some());
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3);
    press(&mut window, Key::Escape);
    assert_eq!(menu_rows(&window), 0, "Escape closes the menu");
    assert!(
        window.state().editor.session.selection().is_some(),
        "and keeps the selection"
    );
    assert_eq!(shape(&window), SelectShape::Rect);
    press(&mut window, Key::Escape);
    assert!(
        window.state().editor.session.selection().is_none(),
        "a second Escape deselects, as ever"
    );
    click_select(&mut window);
    assert_eq!(menu_rows(&window), 3);
    let outside = cell_center(&window, 8, 4);
    click_at(&mut window, outside);
    assert_eq!(menu_rows(&window), 0, "a click outside closes the menu");
    assert_eq!(shape(&window), SelectShape::Rect);
    assert_eq!(tool(&window), Tool::Select);
}

#[test]
fn m_q_and_w_choose_select_and_its_variant() {
    let mut window = window();
    for (key, variant) in [
        (Key::Q, SelectShape::Lasso),
        (Key::W, SelectShape::Wand),
        (Key::M, SelectShape::Rect),
    ] {
        window.state_mut().perform(Action::Pencil);
        window.run();
        press(&mut window, key);
        assert_eq!(tool(&window), Tool::Select, "{key:?}");
        assert_eq!(shape(&window), variant, "{key:?}");
    }
    // From one variant to another, the tool staying Select.
    press(&mut window, Key::Q);
    assert_eq!(shape(&window), SelectShape::Lasso);
    assert_eq!(select_name(&window), "Lasso");
    press(&mut window, Key::W);
    assert_eq!(select_name(&window), "Magic wand");
    // A click on the button of another tool keeps the variant for the next click on Select.
    window.state_mut().perform(Action::Pencil);
    window.run();
    click_select(&mut window);
    assert_eq!(tool(&window), Tool::Select);
    assert_eq!(shape(&window), SelectShape::Wand);
}

#[test]
fn while_typing_a_text_q_and_w_are_letters() {
    let mut window = window();
    press(&mut window, Key::T);
    click(&mut window, 1, 1);
    for (key, letter) in [(Key::Q, "q"), (Key::W, "w")] {
        window.key_press_modifiers(Modifiers::NONE, key);
        window.event(Event::Text(letter.to_owned()));
        window.run();
    }
    assert_eq!(char_at(&window, 1, 1), Some('q'));
    assert_eq!(char_at(&window, 2, 1), Some('w'));
    assert_eq!(tool(&window), Tool::Text);
    assert_eq!(shape(&window), SelectShape::Rect);
}

/// The tooltip of the Select button, once the pointer has rested on it.
fn select_tooltip(window: &mut Window) -> String {
    let name = select_name(window);
    let center = tool_button(window, Action::Select).rect().center();
    send(window, [Event::PointerMoved(center)]);
    window.run_steps(60);
    window
        .query_all_by_label_contains(&name)
        .map(|node| node.accesskit_node())
        .find(|node| node.role() == Role::Label)
        .and_then(|node| node.value())
        .unwrap_or_else(|| panic!("no tooltip for {name}"))
}

#[test]
fn the_tooltip_names_the_variant_then_the_two_others() {
    let never = "Select, Text and Reference cannot be the right-click tool";
    let mut window = window();
    assert_eq!(
        select_tooltip(&mut window),
        format!("Rectangle selection · M\nClick again: Lasso · Q, Magic wand · W\n{never}")
    );
    send(&mut window, [Event::PointerGone]);
    press(&mut window, Key::Q);
    assert_eq!(
        select_tooltip(&mut window),
        format!("Lasso · Q\nClick again: Rectangle selection · M, Magic wand · W\n{never}")
    );
    send(&mut window, [Event::PointerGone]);
    press(&mut window, Key::W);
    assert_eq!(
        select_tooltip(&mut window),
        format!("Magic wand · W\nClick again: Rectangle selection · M, Lasso · Q\n{never}")
    );
}

#[test]
fn the_shortcuts_window_lists_the_three_variants_and_finds_them() {
    let mut window = window();
    window.state_mut().perform(Action::Help);
    window.run();
    for (name, key) in [
        ("Rectangle selection", "M"),
        ("Lasso", "Q"),
        ("Magic wand", "W"),
    ] {
        window.get_by_role_and_label(Role::Label, name);
        window.get_by_role_and_label(Role::Label, key);
    }
    window.event(Event::Text("wand".to_owned()));
    window.run();
    window.get_by_role_and_label(Role::Label, "Magic wand");
    assert!(
        window
            .query_by_role_and_label(Role::Label, "Lasso")
            .is_none()
    );
}
