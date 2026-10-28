//! The Layer panel, a section of the Animation tab: the pose of the current layer as fields and
//! diamonds, and what each does to the history.

use crate::common::*;
use asciitect_app::shortcuts::Action;
use asciitect_core::{Motion, Property, Value};
use asciitect_text::{LayerProperty, LayerText, Phrase};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton, vec2};
use egui_kittest::kittest::{NodeT, Queryable};

/// A window on the Animation tab with the Layer section open.
pub fn open_panel() -> Window {
    let mut window = window();
    window.get_by_label("Animation").click();
    window.run();
    window.get_by_label(&LayerText::Section.show()).click();
    window.run();
    window
}

pub fn motion(window: &Window) -> Motion {
    (*window.state().editor.session.doc().layers()[0].motion).clone()
}

/// The name a single field of `row` goes by.
fn row_name(row: LayerProperty) -> String {
    LayerText::Property(row).show().to_string()
}

/// The name of the X (or Y) field of a row that has two.
fn axis_name(row: LayerProperty, y: bool) -> String {
    LayerText::AxisField { property: row, y }.show().to_string()
}

/// The spin button called `name`, the only one so.
fn spin<'a>(window: &'a Window, name: &'a str) -> egui_kittest::Node<'a> {
    window.get_by_role_and_label(Role::SpinButton, name)
}

/// Types `text` in the field called `name`, then presses Enter.
fn type_in(window: &mut Window, name: &str, text: &str) {
    spin(window, name).focus();
    window.run();
    window.key_press_modifiers(Modifiers::COMMAND, Key::A);
    window.run();
    window.event(Event::Text(text.to_owned()));
    window.run();
    window.key_press(Key::Enter);
    window.run();
}

/// The diamond of `row`, whichever way it reads.
fn diamond_label(window: &Window, row: LayerProperty) -> String {
    [
        LayerText::Animate(row),
        LayerText::Freeze(row),
        LayerText::FreezeKeyed(row),
    ]
    .into_iter()
    .map(|key| key.show().to_string())
    .find(|label| {
        window
            .query_by_role_and_label(Role::Button, label)
            .is_some()
    })
    .expect("a diamond for the row")
}

fn click_diamond(window: &mut Window, row: LayerProperty) {
    let label = diamond_label(window, row);
    window.get_by_role_and_label(Role::Button, &label).click();
    window.run();
}

fn undo(window: &mut Window) {
    window.state_mut().perform(Action::Undo);
    window.run();
}

#[test]
fn typing_a_value_moves_the_layer() {
    let mut window = open_panel();
    type_in(&mut window, &axis_name(LayerProperty::Position, false), "3");
    type_in(&mut window, &axis_name(LayerProperty::Position, true), "-2");
    assert_eq!(motion(&window).position.value, (3, -2));
    type_in(&mut window, &axis_name(LayerProperty::Anchor, true), "5");
    assert_eq!(motion(&window).anchor.value, (0, 5));
    type_in(&mut window, &row_name(LayerProperty::Rotation), "90");
    assert_eq!(motion(&window).rotation.value, 90);
    type_in(&mut window, &row_name(LayerProperty::Scale), "5000");
    assert_eq!(motion(&window).scale.value, 1600, "bounded");
}

#[test]
fn the_diamond_animates_then_freezes() {
    let mut window = open_panel();
    type_in(&mut window, &row_name(LayerProperty::Rotation), "45");
    click_diamond(&mut window, LayerProperty::Rotation);
    assert!(motion(&window).rotation.animated());
    assert!(motion(&window).key(Property::Rotation, 0).is_some());
    // Animated: the button now offers to stop.
    assert!(
        window
            .query_by_role_and_label(
                Role::Button,
                &LayerText::FreezeKeyed(LayerProperty::Rotation).show()
            )
            .is_some()
    );
    click_diamond(&mut window, LayerProperty::Rotation);
    assert!(!motion(&window).rotation.animated());
    assert_eq!(motion(&window).rotation.value, 45);
}

#[test]
fn a_field_drag_is_one_undo_step() {
    let mut window = open_panel();
    let center = spin(&window, &row_name(LayerProperty::Rotation))
        .rect()
        .center();
    send(
        &mut window,
        [
            Event::PointerMoved(center),
            button(center, PointerButton::Primary, true),
            Event::PointerMoved(center + vec2(10.0, 0.0)),
            Event::PointerMoved(center + vec2(30.0, 0.0)),
            Event::PointerMoved(center + vec2(60.0, 0.0)),
            button(center + vec2(60.0, 0.0), PointerButton::Primary, false),
        ],
    );
    assert_ne!(motion(&window).rotation.value, 0, "the drag turned it");
    undo(&mut window);
    assert!(motion(&window).is_neutral(), "one undo takes it all back");
}

#[test]
fn values_follow_the_current_frame() {
    let mut window = open_panel();
    window
        .state_mut()
        .editor
        .session
        .insert_frame(true)
        .unwrap();
    window
        .state_mut()
        .editor
        .session
        .insert_frame(true)
        .unwrap();
    {
        let session = &mut window.state_mut().editor.session;
        session.set_frame(0);
        session.set_animated(Property::Rotation, true).unwrap();
        session.set_frame(2);
        session
            .set_value(Property::Rotation, Value::Number(90))
            .unwrap();
    }
    window.run();
    let shown = |window: &Window| {
        spin(window, &row_name(LayerProperty::Rotation))
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    window.state_mut().editor.session.set_frame(0);
    window.run();
    assert!(
        shown(&window).contains('0') && !shown(&window).contains("90"),
        "{}",
        shown(&window)
    );
    window.state_mut().editor.session.set_frame(1);
    window.run();
    assert!(shown(&window).contains("45"), "{}", shown(&window));
    window.state_mut().editor.session.set_frame(2);
    window.run();
    assert!(shown(&window).contains("90"), "{}", shown(&window));
}

#[test]
fn locked_layer_greys_the_fields() {
    let mut window = open_panel();
    let greyed = |window: &Window| {
        spin(window, &row_name(LayerProperty::Rotation))
            .accesskit_node()
            .is_disabled()
    };
    assert!(!greyed(&window));
    window.get_by_label("Layer 1 locked").click();
    window.run();
    assert!(greyed(&window));
    let diamond = diamond_label(&window, LayerProperty::Rotation);
    assert!(
        window
            .get_by_role_and_label(Role::Button, &diamond)
            .accesskit_node()
            .is_disabled()
    );
    assert!(motion(&window).is_neutral());
}

#[test]
fn leaving_a_field_without_changing_it_adds_no_undo_step() {
    let mut window = open_panel();
    let name = row_name(LayerProperty::Rotation);
    spin(&window, &name).focus();
    window.run();
    window.key_press(Key::Tab);
    window.run();
    assert!(!window.state().editor.session.can_undo());
    assert!(motion(&window).is_neutral());
}
