//! The Effects section at the foot of the right column, beside the Layer one: the stack of live effects of
//! the current layer, a row per effect with its eye, its settings and its menu, and Add effect.

use crate::common::*;
use asciitect_app::layout::MIN_WINDOW;
use asciitect_app::shortcuts::Action;
use asciitect_core::effects::{Effect, registry};
use asciitect_core::{LiveEffect, MAX_EFFECTS, Refused};
use asciitect_text::{EffectText, LayerText, Phrase};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Pos2, Rect, vec2};
use egui_kittest::kittest::{By, NodeT, Queryable};

/// The label of the Effects tab while the current layer holds `count` effects.
pub fn tab(count: usize) -> String {
    EffectText::EffectsTab { count }.show().to_string()
}

/// The window at `size`, its section open on the Effects tab.
pub fn effects_tab_at(size: eframe::egui::Vec2) -> Window {
    let mut window = window_at(size);
    window.get_by_label(&tab(0)).click();
    window.run();
    window
}

/// The window, its section open on the Effects tab.
pub fn effects_tab() -> Window {
    let mut window = window();
    window.get_by_label(&tab(0)).click();
    window.run();
    window
}

/// The stack of the current layer.
pub fn stack(window: &Window) -> Vec<LiveEffect> {
    let session = &window.state().editor.session;
    session.doc().layers()[session.layer()]
        .motion
        .effects
        .clone()
}

/// The effects of the stack of the current layer, top first.
fn kinds(window: &Window) -> Vec<Effect> {
    stack(window).iter().map(|live| live.effect).collect()
}

/// Lays `effects` on the current layer through the session.
pub fn lay(window: &mut Window, effects: &[Effect]) {
    for &effect in effects {
        window
            .state_mut()
            .editor
            .session
            .add_effect(effect)
            .unwrap();
    }
    window.run();
}

/// The name of `effect`, as its row shows it.
pub fn name(effect: Effect) -> String {
    effect.decl().name.to_string()
}

fn undo(window: &mut Window) {
    window.state_mut().perform(Action::Undo);
    window.run();
}

fn redo(window: &mut Window) {
    window.state_mut().perform(Action::Redo);
    window.run();
}

/// Clicks the button called `label`, the only one so.
pub fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

/// Opens the menu of the row of `effect`.
pub fn open_menu(window: &mut Window, effect: Effect) {
    let menu = EffectText::EffectMenu { name: name(effect) }
        .show()
        .to_string();
    press(window, &menu);
}

/// The Apply entry of the open menu of a row: the one right under its Remove entry (the strip
/// over the canvas has an Apply of its own).
pub fn menu_apply(window: &Window) -> egui_kittest::Node<'_> {
    let remove = query_menu_entry(window, &EffectText::Remove.show())
        .expect("the menu is open")
        .rect();
    window
        .query_all_by_role_and_label(Role::Button, "Apply")
        .find(|node| {
            let rect = node.rect();
            (rect.left() - remove.left()).abs() < 1.0
                && rect.top() >= remove.bottom() - 0.5
                && rect.top() < remove.bottom() + 12.0
        })
        .expect("the menu's Apply")
}

/// Whether a tooltip with `words` shows once the pointer, moved to `at`, has rested there.
pub fn tooltip_shows(window: &mut Window, at: Pos2, words: &str) -> bool {
    send(
        window,
        [
            Event::PointerMoved(at + vec2(1.0, 0.0)),
            Event::PointerMoved(at),
        ],
    );
    // The tooltip waits for the pointer to rest.
    window.run_steps(60);
    let shown = window.query_all(By::new()).any(|node| {
        let ak = node.accesskit_node();
        ak.role() == Role::Label
            && (ak.value().is_some_and(|v| v.contains(words))
                || ak.label().is_some_and(|l| l.contains(words)))
    });
    send(window, [Event::PointerGone]);
    shown
}

#[test]
fn the_effects_tab_counts_the_stack() {
    let mut window = effects_tab();
    assert!(
        window
            .query_by_label(&EffectText::NoEffects.show())
            .is_some()
    );
    lay(&mut window, &[Effect::Hue, Effect::Levels]);
    assert!(window.query_by_label(&tab(2)).is_some());
    assert!(window.query_by_label(&tab(0)).is_none());
    window.state_mut().editor.session.insert_layer().unwrap();
    window.run();
    assert!(
        window.query_by_label(&tab(0)).is_some(),
        "the count is the current layer's"
    );
}

#[test]
fn add_effect_lists_the_registry_and_adds_one() {
    let mut window = effects_tab();
    press(&mut window, &EffectText::AddEffect.show());
    for decl in registry() {
        assert!(
            query_menu_entry(&window, &decl.name.to_string()).is_some(),
            "{} is listed",
            decl.name
        );
    }
    menu_entry(&mut window, &name(Effect::Levels));
    assert_eq!(kinds(&window), [Effect::Levels]);
    assert!(
        window.query_by_label(&name(Effect::Levels)).is_some(),
        "its row"
    );
    press(&mut window, &EffectText::AddEffect.show());
    menu_entry(&mut window, &name(Effect::Hue));
    assert_eq!(kinds(&window), [Effect::Levels, Effect::Hue], "added last");
    undo(&mut window);
    assert_eq!(kinds(&window), [Effect::Levels], "one step");
}

#[test]
fn the_eye_turns_an_effect_off_and_on() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    let hide = EffectText::HideEffect {
        name: name(Effect::Hue),
    }
    .show()
    .to_string();
    let show = EffectText::ShowEffect {
        name: name(Effect::Hue),
    }
    .show()
    .to_string();
    press(&mut window, &hide);
    assert!(!stack(&window)[0].on);
    press(&mut window, &show);
    assert!(stack(&window)[0].on);
    undo(&mut window);
    assert!(!stack(&window)[0].on, "one step each");
    assert!(
        window
            .query_by_role_and_label(Role::Button, &show)
            .is_some()
    );
}

#[test]
fn up_down_remove_and_apply_from_the_menu() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue, Effect::Levels]);
    let before = kinds(&window);
    // Each entry, then its undo and redo.
    let check = |window: &mut Window, after: &[Effect], was: &[Effect]| {
        assert_eq!(kinds(window), after);
        undo(window);
        assert_eq!(kinds(window), was, "one step");
        redo(window);
        assert_eq!(kinds(window), after);
    };
    open_menu(&mut window, Effect::Levels);
    menu_entry(&mut window, &EffectText::MoveUp.show());
    check(&mut window, &[Effect::Levels, Effect::Hue], &before);
    open_menu(&mut window, Effect::Levels);
    menu_entry(&mut window, &EffectText::MoveDown.show());
    check(&mut window, &before, &[Effect::Levels, Effect::Hue]);
    open_menu(&mut window, Effect::Hue);
    menu_apply(&window).click();
    window.run();
    check(&mut window, &[Effect::Levels], &before);
    open_menu(&mut window, Effect::Levels);
    menu_entry(&mut window, &EffectText::Remove.show());
    check(&mut window, &[], &[Effect::Levels]);
}

#[test]
fn add_effect_is_greyed_at_eight_with_its_reason() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Levels; MAX_EFFECTS]);
    let add_text = EffectText::AddEffect.show().to_string();
    let add = window.get_by_role_and_label(Role::Button, &add_text);
    assert!(add.accesskit_node().is_disabled());
    let at = add.rect().center();
    let reason = Refused::EffectLimit.to_string();
    assert!(tooltip_shows(&mut window, at, &reason), "{reason}");
}

#[test]
fn apply_is_greyed_with_its_reason() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue, Effect::Levels]);
    // Not first.
    open_menu(&mut window, Effect::Levels);
    let apply = menu_apply(&window);
    assert!(apply.accesskit_node().is_disabled());
    let at = apply.rect().center();
    let reason = Refused::ApplyEffectNotFirst.to_string();
    assert!(tooltip_shows(&mut window, at, &reason), "{reason}");
    window.key_press(eframe::egui::Key::Escape);
    window.run();
    // Off.
    window
        .state_mut()
        .editor
        .session
        .set_effect_on(0, false)
        .unwrap();
    window.run();
    open_menu(&mut window, Effect::Hue);
    let apply = menu_apply(&window);
    assert!(apply.accesskit_node().is_disabled());
    let at = apply.rect().center();
    let reason = Refused::ApplyEffectOff.to_string();
    assert!(tooltip_shows(&mut window, at, &reason), "{reason}");
}

#[test]
fn apply_on_a_group_whose_layer_has_an_effect_is_greyed() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Levels]);
    let session = &mut window.state_mut().editor.session;
    session.group_layer().unwrap();
    session.add_effect(Effect::Hue).unwrap();
    window.run();
    assert_eq!(kinds(&window), [Effect::Hue], "the group's own stack");
    open_menu(&mut window, Effect::Hue);
    let apply = menu_apply(&window);
    assert!(apply.accesskit_node().is_disabled());
    let at = apply.rect().center();
    let reason = Refused::ApplyGroupHasEffects.to_string();
    assert!(tooltip_shows(&mut window, at, &reason), "{reason}");
}

#[test]
fn a_locked_layer_greys_the_section_in_place() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    let add = EffectText::AddEffect.show().to_string();
    let hide = EffectText::HideEffect {
        name: name(Effect::Hue),
    }
    .show()
    .to_string();
    let menu = EffectText::EffectMenu {
        name: name(Effect::Hue),
    }
    .show()
    .to_string();
    let places: Vec<Rect> = [&add, &hide, &menu]
        .iter()
        .map(|label| window.get_by_role_and_label(Role::Button, label).rect())
        .collect();
    window.get_by_label("Layer 1 locked").click();
    window.run();
    for (label, was) in [&add, &hide, &menu].iter().zip(places) {
        let node = window.get_by_role_and_label(Role::Button, label);
        assert!(node.accesskit_node().is_disabled(), "{label} greyed");
        assert_eq!(node.rect(), was, "{label} in its place");
    }
    let at = window
        .get_by_role_and_label(Role::Button, &hide)
        .rect()
        .center();
    let reason = Refused::LayerLocked.to_string();
    assert!(tooltip_shows(&mut window, at, &reason), "{reason}");
    press(&mut window, &hide);
    assert!(stack(&window)[0].on, "nothing changes");
}

/// The labels of the controls of the unfolded settings of the first effect, `effect`, each with
/// its place among the controls so called.
fn settings_of_the_first(effect: Effect) -> Vec<(String, usize)> {
    let mut labels = Vec::new();
    for param in effect.decl().params {
        let name = param.key().to_string();
        labels.push((
            EffectText::AnimateParam { name: name.clone() }
                .show()
                .to_string(),
            0,
        ));
        labels.push((name, 0));
    }
    labels
}

#[test]
fn the_whole_section_works_at_880_by_560() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    let mut window = effects_tab_at(size);
    lay(&mut window, &[Effect::Hue; MAX_EFFECTS]);
    let screen = Rect::from_min_size(Pos2::ZERO, size);
    // The first effect unfolded.
    let unfold = EffectText::UnfoldSettings {
        name: name(Effect::Hue),
    }
    .show()
    .to_string();
    window
        .query_all_by_role_and_label(Role::Button, &unfold)
        .next()
        .unwrap()
        .click();
    window.run();
    let section_top = window.get_by_label(&tab(MAX_EFFECTS)).rect().top();
    let effect = || name(Effect::Hue);
    let mut wanted: Vec<(String, usize)> = Vec::new();
    for place in 0..MAX_EFFECTS {
        let fold = if place == 0 {
            EffectText::FoldSettings { name: effect() }
        } else {
            EffectText::UnfoldSettings { name: effect() }
        };
        for text in [
            EffectText::HideEffect { name: effect() },
            EffectText::EffectMenu { name: effect() },
        ] {
            wanted.push((text.show().to_string(), place));
        }
        let nth = if place == 0 { 0 } else { place - 1 };
        wanted.push((fold.show().to_string(), nth));
    }
    wanted.extend(settings_of_the_first(Effect::Hue));
    wanted.push((EffectText::AddEffect.show().to_string(), 0));
    for (label, nth) in wanted {
        let found = |window: &Window| {
            window
                .query_all_by_label(&label)
                .filter(|node| !matches!(node.accesskit_node().role(), Role::Label | Role::Unknown))
                .nth(nth)
                .unwrap_or_else(|| panic!("{label} number {nth}"))
                .rect()
        };
        let _ = found(&window);
        window
            .query_all_by_label(&label)
            .filter(|node| !matches!(node.accesskit_node().role(), Role::Label | Role::Unknown))
            .nth(nth)
            .unwrap()
            .scroll_to_me();
        window.run();
        let rect = found(&window);
        assert!(
            screen.contains_rect(rect),
            "{label} {nth}: {rect:?} leaves the window"
        );
        assert!(
            rect.bottom() <= section_top + 0.5,
            "{label} {nth}: {rect:?} reached the header"
        );
    }
    assert!(
        window
            .query_by_role_and_label(Role::Button, &LayerText::Section.show())
            .is_some()
    );
}

/// Unfolds the settings of the first effect of the stack that is `effect`.
pub fn unfold(window: &mut Window, effect: Effect) {
    let label = EffectText::UnfoldSettings { name: name(effect) }
        .show()
        .to_string();
    window
        .query_all_by_role_and_label(Role::Button, &label)
        .next()
        .expect("a folded row")
        .click();
    window.run();
}

/// The control called `label` that is not a name written beside it.
pub fn control<'a>(window: &'a Window, label: &'a str) -> egui_kittest::Node<'a> {
    let mut found: Vec<_> = window
        .query_all_by_label(label)
        .filter(|node| !matches!(node.accesskit_node().role(), Role::Label | Role::Unknown))
        .collect();
    assert_eq!(found.len(), 1, "{} controls called {label}", found.len());
    found.remove(0)
}

/// The value box beside the slider called `label`.
pub fn value_box<'a>(window: &'a Window, label: &'a str) -> egui_kittest::Node<'a> {
    let slider = control(window, label).rect();
    window
        .query_all(By::new().role(Role::SpinButton))
        .find(|node| {
            let rect = node.rect();
            (rect.center().y - slider.center().y).abs() < 2.0 && rect.left() >= slider.left()
        })
        .expect("the value of the slider")
}

/// The diamond of setting `param`, whichever way it reads.
fn diamond_label(window: &Window, param: &str) -> String {
    let name = param.to_owned();
    [
        EffectText::AnimateParam { name: name.clone() },
        EffectText::FreezeParam { name: name.clone() },
        EffectText::FreezeParamKeyed { name },
    ]
    .into_iter()
    .map(|text| text.show().to_string())
    .find(|label| {
        window
            .query_by_role_and_label(Role::Button, label)
            .is_some()
    })
    .expect("a diamond for the setting")
}

/// Clicks the diamond of setting `param`.
pub fn click_diamond(window: &mut Window, param: &str) {
    let label = diamond_label(window, param);
    press(window, &label);
}

#[test]
fn the_menu_opens_while_the_settings_are_unfolded() {
    for effect in [Effect::Hue, Effect::ReplaceColor, Effect::ReplaceGlyph] {
        let mut window = effects_tab();
        lay(&mut window, &[effect]);
        // Unfolded, the settings make the stack scroll: its bar shows beside the menus.
        unfold(&mut window, effect);
        open_menu(&mut window, effect);
        assert!(
            query_menu_entry(&window, &EffectText::Remove.show()).is_some(),
            "{effect:?}: the menu is open"
        );
        let remove = query_menu_entry(&window, &EffectText::Remove.show())
            .unwrap()
            .rect()
            .center();
        let primary = eframe::egui::PointerButton::Primary;
        send(
            &mut window,
            [
                Event::PointerMoved(remove),
                button(remove, primary, true),
                button(remove, primary, false),
            ],
        );
        assert!(
            stack(&window).is_empty(),
            "{effect:?}: removed from the menu"
        );
    }
}

#[test]
fn unfolded_rows_come_from_the_declaration() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue, Effect::ReplaceGlyph]);
    unfold(&mut window, Effect::Hue);
    for param in ["Hue", "Saturation", "Lightness"] {
        assert_eq!(
            control(&window, param).accesskit_node().role(),
            Role::Slider
        );
        let label = diamond_label(&window, param);
        let node = window.get_by_role_and_label(Role::Button, &label);
        assert!(!node.accesskit_node().is_disabled());
    }
    // The choice, too narrow a row for its options side by side, is a list that opens.
    let writes = asciitect_text::ToolText::Writes.show().to_string();
    assert_eq!(
        control(&window, &writes).accesskit_node().role(),
        Role::ComboBox
    );
    control(&window, &writes).scroll_to_me();
    window.run();
    let list = control(&window, &writes).rect();
    control(&window, &writes).click();
    window.run();
    let background = EffectText::Background.show().to_string();
    window
        .query_all_by_label(&background)
        .find(|node| list.x_range().contains(node.rect().center().x) && node.rect() != list)
        .expect("the option in the open list")
        .click();
    window.run();
    assert_eq!(
        stack(&window)[0].value_at(3, 0),
        asciitect_core::effects::ParamValue::Choice(1)
    );
    unfold(&mut window, Effect::ReplaceGlyph);
    for param in ["From", "To"] {
        assert_eq!(
            control(&window, param).accesskit_node().role(),
            Role::Button
        );
    }
}

#[test]
fn a_number_drag_is_one_undo_step() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    unfold(&mut window, Effect::Hue);
    let center = control(&window, "Saturation").rect().center();
    send(
        &mut window,
        [
            Event::PointerMoved(center),
            button(center, eframe::egui::PointerButton::Primary, true),
            Event::PointerMoved(center + vec2(5.0, 0.0)),
            Event::PointerMoved(center + vec2(15.0, 0.0)),
            Event::PointerMoved(center + vec2(25.0, 0.0)),
            button(
                center + vec2(25.0, 0.0),
                eframe::egui::PointerButton::Primary,
                false,
            ),
        ],
    );
    let saturation = stack(&window)[0].value_at(1, 0);
    assert_ne!(saturation, asciitect_core::effects::ParamValue::Number(0));
    undo(&mut window);
    assert_eq!(stack(&window), [LiveEffect::new(Effect::Hue)], "one step");
}

#[test]
fn typing_a_value_is_one_undo_step() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    unfold(&mut window, Effect::Hue);
    value_box(&window, "Hue").focus();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::A);
    window.run();
    window.event(Event::Text("-45".to_owned()));
    window.run();
    window.key_press(eframe::egui::Key::Enter);
    window.run();
    assert_eq!(
        stack(&window)[0].value_at(0, 0),
        asciitect_core::effects::ParamValue::Number(-45)
    );
    undo(&mut window);
    assert_eq!(stack(&window), [LiveEffect::new(Effect::Hue)], "one step");
}

#[test]
fn the_glyph_button_opens_the_filters_glyph_sheet() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::ReplaceGlyph]);
    unfold(&mut window, Effect::ReplaceGlyph);
    let font = window.state().editor.session.doc().font.clone();
    let wanted = asciitect_app::glyphs::glyph_name(font.get(font.by_char('@').unwrap()).unwrap());
    // The Typographer's sheet may show @ too: the tile of the picker is the one that comes.
    let before: Vec<_> = window
        .query_all_by_label(&wanted)
        .map(|node| node.rect())
        .collect();
    control(&window, "To").click();
    window.run();
    // Under the button, or over it when the window leaves no room below (egui's choice).
    let tile: Vec<_> = window
        .query_all_by_label(&wanted)
        .filter(|node| !before.contains(&node.rect()))
        .collect();
    assert_eq!(tile.len(), 1, "the tile of @ in the picker");
    tile[0].click();
    window.run();
    assert_eq!(
        stack(&window)[0].value_at(1, 0),
        asciitect_core::effects::ParamValue::Glyph(font.by_char('@'))
    );
}

#[test]
fn the_diamond_animates_then_freezes_a_setting() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    unfold(&mut window, Effect::Hue);
    click_diamond(&mut window, "Hue");
    window.run();
    assert!(stack(&window)[0].is_animated(0));
    assert!(stack(&window)[0].key(0, 0).is_some());
    let keyed = EffectText::FreezeParamKeyed {
        name: "Hue".to_owned(),
    }
    .show()
    .to_string();
    assert!(
        window
            .query_by_role_and_label(Role::Button, &keyed)
            .is_some()
    );
    click_diamond(&mut window, "Hue");
    window.run();
    assert!(!stack(&window)[0].is_animated(0));
}

#[test]
fn values_follow_the_current_frame() {
    let mut window = effects_tab();
    lay(&mut window, &[Effect::Hue]);
    {
        let session = &mut window.state_mut().editor.session;
        session.insert_frame(true).unwrap();
        session.insert_frame(true).unwrap();
        session.set_frame(0);
        session.set_effect_param_animated(0, 0, true).unwrap();
        session.set_frame(2);
        session
            .set_effect_param(0, 0, asciitect_core::effects::ParamValue::Number(90))
            .unwrap();
    }
    window.run();
    unfold(&mut window, Effect::Hue);
    let shown = |window: &Window| {
        value_box(window, "Hue")
            .accesskit_node()
            .value()
            .unwrap_or_default()
    };
    for (frame, wanted) in [(0, "0"), (1, "45"), (2, "90")] {
        window.state_mut().editor.session.set_frame(frame);
        window.run();
        assert!(
            shown(&window).starts_with(wanted),
            "{frame}: {}",
            shown(&window)
        );
    }
}

/// The four motion effects, in the order of the list.
pub const MOTION: [Effect; 4] = [
    Effect::Wave,
    Effect::Jitter,
    Effect::Scatter,
    Effect::Trails,
];

/// The title of a group of the Add effect list, and the names of its effects, as the list reads.
fn group_titles() -> (String, String) {
    (
        EffectText::GroupColour.show().to_string(),
        EffectText::GroupMotion.show().to_string(),
    )
}

#[test]
fn add_effect_lists_two_titled_groups() {
    let mut window = effects_tab();
    press(&mut window, &EffectText::AddEffect.show());
    let (colour, motion) = group_titles();
    // Titles are labels, the effects are buttons, in the order the list reads.
    let mut seen: Vec<(Role, String, f32)> = Vec::new();
    let mut wanted: Vec<(Role, String)> = vec![(Role::Label, colour)];
    wanted.extend(
        registry()
            .iter()
            .take(4)
            .map(|d| (Role::Button, d.name.to_string())),
    );
    wanted.push((Role::Label, motion));
    wanted.extend(
        registry()
            .iter()
            .skip(4)
            .map(|d| (Role::Button, d.name.to_string())),
    );
    for node in window.query_all(By::new()) {
        let ak = node.accesskit_node();
        let Some(label) = ak.label().or_else(|| ak.value()) else {
            continue;
        };
        if wanted
            .iter()
            .any(|(role, text)| *role == ak.role() && text == &label)
        {
            seen.push((ak.role(), label.to_string(), node.rect().top()));
        }
    }
    let seen_names: Vec<(Role, String)> = seen.iter().map(|(r, t, _)| (*r, t.clone())).collect();
    assert_eq!(seen_names, wanted, "the groups, in order");
    assert!(
        seen.windows(2).all(|pair| pair[0].2 < pair[1].2),
        "and from top to bottom: {seen:?}"
    );
    let (colour, motion) = group_titles();
    for title in [colour, motion] {
        assert!(
            query_menu_entry(&window, &title).is_none(),
            "{title} is not an entry"
        );
    }
    assert!(MOTION.iter().all(|effect| effect.moves()));
    assert_eq!(registry().len(), 8);
    menu_entry(&mut window, &name(Effect::Trails));
    assert_eq!(kinds(&window), [Effect::Trails], "a motion effect is added");
}

/// Types `value` in the box beside the slider called `label`.
pub fn type_number(window: &mut Window, label: &str, value: i32) {
    value_box(window, label).focus();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, eframe::egui::Key::A);
    window.run();
    window.event(Event::Text(value.to_string()));
    window.run();
    window.key_press(eframe::egui::Key::Enter);
    window.run();
}

/// The rect of the list called `label`, when the choice is one (its options do not fit side by
/// side), and the control to use otherwise: the button of `option`.
fn choice_control(window: &Window, label: &str, option: &str) -> (Option<Rect>, Rect) {
    let combo = window
        .query_all_by_label(label)
        .find(|node| node.accesskit_node().role() == Role::ComboBox)
        .map(|node| node.rect());
    (
        combo,
        control(window, if combo.is_some() { label } else { option }).rect(),
    )
}

/// Scrolls the control of the choice called `label` into view, so that choosing moves nothing.
pub fn show_choice(window: &mut Window, label: &str, option: &str) {
    let (list, _) = choice_control(window, label, option);
    let name = if list.is_some() { label } else { option };
    control(window, name).scroll_to_me();
    window.run();
}

/// Chooses `option` of the choice called `label`, whether its options stand side by side or in a
/// list that opens.
pub fn choose(window: &mut Window, label: &str, option: &str) {
    show_choice(window, label, option);
    let (list, _) = choice_control(window, label, option);
    if let Some(list) = list {
        control(window, label).click();
        window.run();
        window
            .query_all_by_label(option)
            .find(|node| list.x_range().contains(node.rect().center().x) && node.rect() != list)
            .expect("the option in the open list")
            .click();
    } else {
        control(window, option).click();
    }
    window.run();
}

/// A number setting: its place, its name, a value other than its default.
pub type NumberSetting = (usize, String, i32);

/// A choice: its place, its name, an option other than its default, and the option's text.
pub type ChoiceSetting = (usize, String, u8, String);

/// The first number setting and the first choice of `effect`: their places, their names, a value
/// other than the default for the number and an option other than the default for the choice.
pub fn a_number_and_a_choice(effect: Effect) -> (NumberSetting, ChoiceSetting) {
    use asciitect_core::effects::Param;
    let params = effect.decl().params;
    let number = params
        .iter()
        .enumerate()
        .find_map(|(at, param)| match param {
            Param::Number {
                key,
                min,
                max,
                default,
                ..
            } => {
                let other = if default < max {
                    default + 1
                } else {
                    (default - 1).max(*min)
                };
                Some((at, key.to_string(), other))
            }
            _ => None,
        })
        .expect("a number");
    let choice = params
        .iter()
        .enumerate()
        .find_map(|(at, param)| match param {
            Param::Choice {
                key,
                options,
                default,
            } => {
                let other = if *default == 0 { 1 } else { 0 };
                Some((
                    at,
                    key.to_string(),
                    other,
                    options[other as usize].to_string(),
                ))
            }
            _ => None,
        })
        .expect("a choice");
    (number, choice)
}

#[test]
fn each_motion_effect_is_added_set_keyed_switched_off_and_applied_from_the_panel() {
    use asciitect_core::effects::ParamValue;
    for effect in MOTION {
        let mut window = effects_tab();
        let ((n, n_name, n_value), (c, c_name, c_value, c_option)) = a_number_and_a_choice(effect);
        // Added from the list.
        press(&mut window, &EffectText::AddEffect.show());
        menu_entry(&mut window, &name(effect));
        assert_eq!(kinds(&window), [effect], "{effect:?} added");
        assert!(stack(&window)[0].on, "{effect:?} on");
        unfold(&mut window, effect);
        // A number and a choice set from the fields.
        type_number(&mut window, &n_name, n_value);
        assert_eq!(
            stack(&window)[0].value_at(n, 0),
            ParamValue::Number(n_value),
            "{effect:?} {n_name}"
        );
        choose(&mut window, &c_name, &c_option);
        assert_eq!(
            stack(&window)[0].value_at(c, 0),
            ParamValue::Choice(c_value),
            "{effect:?} {c_name}"
        );
        // Keyed on two frames.
        {
            let session = &mut window.state_mut().editor.session;
            session.insert_frame(false).unwrap();
            session.set_frame(0);
        }
        window.run();
        click_diamond(&mut window, &n_name);
        assert!(stack(&window)[0].is_animated(n), "{effect:?} keyed");
        assert!(stack(&window)[0].key(n, 0).is_some(), "{effect:?} key at 0");
        window.state_mut().editor.session.set_frame(1);
        window.run();
        let later = n_value + 1;
        type_number(&mut window, &n_name, later);
        assert!(stack(&window)[0].key(n, 1).is_some(), "{effect:?} key at 1");
        assert_eq!(
            stack(&window)[0].value_at(n, 1),
            ParamValue::Number(later),
            "{effect:?} value at 1"
        );
        assert_eq!(
            stack(&window)[0].value_at(n, 0),
            ParamValue::Number(n_value),
            "{effect:?} value at 0 kept"
        );
        // Switched off and on with the eye.
        let hide = EffectText::HideEffect { name: name(effect) }
            .show()
            .to_string();
        let show = EffectText::ShowEffect { name: name(effect) }
            .show()
            .to_string();
        // The row may have scrolled away under its unfolded settings.
        window
            .get_by_role_and_label(Role::Button, &hide)
            .scroll_to_me();
        window.run();
        press(&mut window, &hide);
        assert!(!stack(&window)[0].on, "{effect:?} off");
        press(&mut window, &show);
        assert!(stack(&window)[0].on, "{effect:?} on again");
        // Applied from its menu: gone from the stack, one undo step brings it back as it was.
        let before = stack(&window);
        open_menu(&mut window, effect);
        menu_apply(&window).click();
        window.run();
        assert!(stack(&window).is_empty(), "{effect:?} applied");
        undo(&mut window);
        assert_eq!(stack(&window), before, "{effect:?} one step");
    }
}

#[test]
fn scatter_unfolded_scrolls_in_its_own_area_at_880_by_560() {
    let size = vec2(MIN_WINDOW[0], MIN_WINDOW[1]);
    for effect in [Effect::Scatter] {
        let mut window = effects_tab_at(size);
        lay(&mut window, &[effect]);
        unfold(&mut window, effect);
        let screen = Rect::from_min_size(Pos2::ZERO, size);
        let section_top = window.get_by_label(&tab(1)).rect().top();
        assert_eq!(effect.decl().params.len(), 4);
        let mut wanted = vec![
            EffectText::HideEffect { name: name(effect) }
                .show()
                .to_string(),
            EffectText::FoldSettings { name: name(effect) }
                .show()
                .to_string(),
            EffectText::EffectMenu { name: name(effect) }
                .show()
                .to_string(),
            EffectText::AddEffect.show().to_string(),
        ];
        for param in effect.decl().params {
            let key = param.key().to_string();
            wanted.push(
                EffectText::AnimateParam { name: key.clone() }
                    .show()
                    .to_string(),
            );
            wanted.push(key);
        }
        for label in wanted {
            let controls = |window: &Window| {
                window
                    .query_all_by_label(&label)
                    .filter(|node| {
                        !matches!(node.accesskit_node().role(), Role::Label | Role::Unknown)
                    })
                    .map(|node| node.rect())
                    .collect::<Vec<_>>()
            };
            assert!(!controls(&window).is_empty(), "{effect:?}: {label}");
            window
                .query_all_by_label(&label)
                .find(|node| !matches!(node.accesskit_node().role(), Role::Label | Role::Unknown))
                .unwrap()
                .scroll_to_me();
            window.run();
            for rect in controls(&window) {
                assert!(
                    screen.contains_rect(rect),
                    "{effect:?} {label}: {rect:?} leaves the window"
                );
                assert!(
                    rect.bottom() <= section_top + 0.5,
                    "{effect:?} {label}: {rect:?} reached the header"
                );
            }
        }
        // The list of Add effect opens whole over the section, too.
        press(&mut window, &EffectText::AddEffect.show());
        for decl in registry() {
            let entry = query_menu_entry(&window, &decl.name.to_string())
                .unwrap_or_else(|| panic!("{} is listed", decl.name))
                .rect();
            assert!(screen.contains_rect(entry), "{}: {entry:?}", decl.name);
        }
    }
}
