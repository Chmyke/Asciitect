//! ROLE: The Effects tab of the section at the foot of the Animation tab: Add effect, then the
//! stack of live effects of the current layer (or group), top first, in the order they apply. A
//! row per effect: its eye, the button that unfolds its settings, its name and its menu (move up,
//! move down, remove, Apply); unfolded, a row per setting of its declaration, with its diamond and
//! its field (`effect_fields`), showing the value at the current frame.
//! INVARIANTS: Add effect keeps its place at the top and the stack scrolls in the room left under
//! it, so that nothing moves when the layer, the frame or the stack changes; on a locked layer
//! every control is greyed in its place, the reason on hover. Every change goes through the
//! session, one undo step each; the panel only remembers what is unfolded.

use std::collections::BTreeSet;

use asciitect_core::effects::{Effect, ParamValue, registry};
use asciitect_core::{LiveEffect, Session};
use asciitect_text::{CommonText, EffectText, LayerText, Phrase};
use eframe::egui::{
    self, Align, Label, Layout, Popup, PopupCloseBehavior, Rect, RichText, Sense, Ui, Vec2,
    WidgetInfo, WidgetType, vec2,
};

use crate::effect_fields::Fields;
use crate::icons::{self, Icon};
use crate::layer_panel::{DIAMOND, NAME_WIDTH, diamond_button, paint_fold};
use crate::shortcuts;
use crate::{theme, widgets};

/// The side of the buttons of a row, in points: the height of a row of the Layer tab.
const ROW: f32 = DIAMOND + 1.0;

/// How wide the button that unfolds the settings of an effect is, in points.
const FOLD: f32 = DIAMOND * 0.6;

/// How far the rows of the settings of an effect stand right of its row, in points.
const INDENT: f32 = 4.0;

/// What the person asked of the stack in this frame, done once it is drawn.
enum Asked {
    Add(Effect),
    TurnOn(usize, bool),
    Move(usize, usize),
    Remove(usize),
    Apply(usize),
    Fold(usize),
    /// Animates setting `.1` of effect `.0`, or freezes it.
    Animate(usize, usize, bool),
    /// A drag or a typing of a field begins: the changes until it ends are one undo step.
    Begin,
    /// Gives setting `.1` of effect `.0` a value.
    Set(usize, usize, ParamValue),
    /// The drag or the typing of a field ends.
    Finish,
}

/// What the Effects tab keeps between frames.
#[derive(Default)]
pub struct EffectsPanel {
    /// The effects whose settings are unfolded, by layer and place in the stack: a way of
    /// looking, not saved.
    unfolded: BTreeSet<(usize, usize)>,
    /// The list of Add effect is open.
    adding: bool,
    /// The row an undo went back to, brought into view once.
    reveal: Option<usize>,
    /// The fields of the settings, and the picker open among them.
    fields: Fields,
}

impl EffectsPanel {
    /// The tab in a region of `size`: Add effect on its own row, then the stack, which scrolls
    /// in the rest.
    pub fn show(&mut self, ui: &mut Ui, session: &mut Session, size: Vec2) {
        if let Some((layer, effect)) = session.take_effect_to_show()
            && layer == session.layer()
        {
            self.reveal = Some(effect);
        }
        let mut asked = Vec::new();
        widgets::fixed_region(ui, size, |ui| {
            self.add_button(ui, session, &mut asked);
            let rest = (size.y - ROW - ui.spacing().item_spacing.y).max(0.0);
            let area = egui::ScrollArea::vertical()
                .id_salt("effects-stack") // text-ok: the id of a scroll area
                .max_height(rest)
                .min_scrolled_height(rest)
                .auto_shrink([false, false]);
            // WHY: a floating bar lies over the right of the rows, where the menu of each row is,
            // and takes its clicks once unfolded settings make the stack scroll.
            theme::scroll_in_lane(ui, area, |ui| self.stack(ui, session, &mut asked));
        });
        self.reveal = None;
        for asked in asked {
            self.answer(session, asked);
        }
    }

    /// Add effect, and the list of the effects of the registry under it while it is open:
    /// greyed, with the reason, on a locked layer or a full stack.
    fn add_button(&mut self, ui: &mut Ui, session: &Session, asked: &mut Vec<Asked>) {
        let text = EffectText::AddEffect.show().to_string();
        let refusal = session.add_effect_refusal();
        let what = match refusal {
            Some(refusal) => refusal.to_string(),
            None => EffectText::WhatAddEffect.to_string(),
        };
        let tip = shortcuts::tip(&text, &what, None);
        // As high as a button of words: the section keeps the height the preview counts on.
        let height = widgets::button_size(ui, &[&text])
            .y
            .max(ui.spacing().interact_size.y);
        let button = ui
            .allocate_ui_with_layout(
                vec2(ui.available_width(), ROW),
                Layout::left_to_right(Align::Center),
                |ui| icons::labeled_sized(ui, Icon::Plus, &text, &tip, refusal.is_none(), height),
            )
            .inner;
        if button.clicked() {
            self.adding = !self.adding;
        }
        if refusal.is_some() {
            self.adding = false;
        }
        Popup::from_response(&button)
            .open_bool(&mut self.adding)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                // Two groups, each under a small grey title that is not an entry.
                for (title, moving) in [
                    (EffectText::GroupColour, false),
                    (EffectText::GroupMotion, true),
                ] {
                    ui.label(RichText::new(title.show()).small().weak());
                    for decl in registry().iter().filter(|d| d.effect.moves() == moving) {
                        if ui.button(decl.name.to_string()).clicked() {
                            asked.push(Asked::Add(decl.effect));
                        }
                    }
                }
            });
        if asked.iter().any(|asked| matches!(asked, Asked::Add(_))) {
            self.adding = false;
        }
    }

    /// The rows of the stack of the current layer, or a word when it has none.
    fn stack(&mut self, ui: &mut Ui, session: &Session, asked: &mut Vec<Asked>) {
        let layer = session.layer();
        let Some(current) = session.doc().layers().get(layer) else {
            return;
        };
        let effects = &current.motion.effects;
        if effects.is_empty() {
            ui.label(RichText::new(EffectText::NoEffects.show()).weak());
            return;
        }
        let locked = session.doc().locked_in(layer);
        // On a locked layer, every control says why it is greyed.
        let reason = locked.then(|| asciitect_core::Refused::LayerLocked.to_string());
        for (index, live) in effects.iter().enumerate() {
            let name = live.effect.decl().name.to_string();
            let unfolded = self.unfolded.contains(&(layer, index));
            let row = ui.horizontal(|ui| {
                ui.set_min_height(ROW);
                let (eye, eye_name) = if live.on {
                    (Icon::Eye, EffectText::HideEffect { name: name.clone() })
                } else {
                    (
                        Icon::EyeClosed,
                        EffectText::ShowEffect { name: name.clone() },
                    )
                };
                let eye_name = eye_name.show().to_string();
                let tip = reason.clone().unwrap_or_else(|| eye_name.clone());
                if icons::button_sized(ui, eye, ROW, &eye_name, &tip, false, !locked).clicked() {
                    asked.push(Asked::TurnOn(index, !live.on));
                }
                let fold_name = if unfolded {
                    EffectText::FoldSettings { name: name.clone() }
                } else {
                    EffectText::UnfoldSettings { name: name.clone() }
                }
                .show()
                .to_string();
                if fold_button(ui, unfolded, &fold_name) {
                    asked.push(Asked::Fold(index));
                }
                let room = (ui.available_width() - ROW - ui.spacing().item_spacing.x).max(0.0);
                ui.allocate_ui_with_layout(
                    vec2(room, ROW),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_min_width(room);
                        let text = RichText::new(&name);
                        let text = if live.on { text } else { text.weak() };
                        ui.add(Label::new(text).truncate());
                    },
                );
                let menu_name = EffectText::EffectMenu { name: name.clone() }
                    .show()
                    .to_string();
                let tip = reason.clone().unwrap_or_else(|| menu_name.clone());
                let menu =
                    icons::button_sized(ui, Icon::More, ROW, &menu_name, &tip, false, !locked);
                if !locked {
                    self.menu(&menu, session, index, effects.len(), asked);
                }
            });
            if self.reveal == Some(index) {
                ui.scroll_to_rect(row.response.rect, None);
            }
            if unfolded {
                self.settings(ui, session, index, live, reason.as_deref(), asked);
            }
        }
    }

    /// The settings of effect `index`, `live`, of the current layer, unfolded under its row: a
    /// row per setting of its declaration, with its name, its diamond and its field, which shows
    /// the value at the current frame. Greyed with `reason`, if any.
    fn settings(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        index: usize,
        live: &LiveEffect,
        reason: Option<&str>,
        asked: &mut Vec<Asked>,
    ) {
        let (layer, frame, doc) = (session.layer(), session.frame(), session.doc());
        let enabled = reason.is_none();
        for (param, decl) in live.effect.decl().params.iter().enumerate() {
            let name = decl.key().to_string();
            ui.horizontal(|ui| {
                ui.set_min_height(ROW);
                // Under the name of the effect, past its eye.
                ui.add_space(INDENT);
                ui.allocate_ui_with_layout(
                    vec2(NAME_WIDTH, ROW),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.set_min_width(NAME_WIDTH);
                        ui.add(Label::new(&name).truncate());
                    },
                );
                let animated = live.is_animated(param);
                let keyed = live.key(param, frame).is_some();
                let text = match (animated, keyed) {
                    (false, _) => EffectText::AnimateParam { name: name.clone() },
                    (true, false) => EffectText::FreezeParam { name: name.clone() },
                    (true, true) => EffectText::FreezeParamKeyed { name: name.clone() },
                }
                .show()
                .to_string();
                let what = if animated {
                    LayerText::WhatFreeze
                } else {
                    LayerText::WhatAnimate
                }
                .show();
                let diamond = ui
                    .add_enabled_ui(enabled, |ui| {
                        diamond_button(ui, animated, keyed, &text, &what)
                    })
                    .inner;
                let diamond = match reason {
                    Some(reason) => diamond.on_disabled_hover_text(reason),
                    None => diamond,
                };
                if diamond.clicked() {
                    asked.push(Asked::Animate(index, param, !animated));
                }
                // text-ok: the id of a picker
                let id = egui::Id::new(("effect-field", layer, index, param));
                let value = live.value_at(param, frame);
                let change = self.fields.param_field(
                    ui,
                    id,
                    &name,
                    decl,
                    value,
                    &doc.palette,
                    &doc.font,
                    enabled,
                );
                if let Some(reason) = reason {
                    change.response.on_disabled_hover_text(reason);
                }
                if change.started {
                    asked.push(Asked::Begin);
                }
                if let Some(value) = change.value {
                    asked.push(Asked::Set(index, param, value));
                }
                if change.finished {
                    asked.push(Asked::Finish);
                }
            });
        }
    }

    /// The menu of the row of effect `index`, of a stack of `count`: move up, move down, remove,
    /// and Apply, greyed with the reason the session gives.
    fn menu(
        &mut self,
        button: &egui::Response,
        session: &Session,
        index: usize,
        count: usize,
        asked: &mut Vec<Asked>,
    ) {
        Popup::menu(button).show(|ui| {
            if ui
                .add_enabled(index > 0, egui::Button::new(EffectText::MoveUp.show()))
                .clicked()
            {
                asked.push(Asked::Move(index, index - 1));
            }
            if ui
                .add_enabled(
                    index + 1 < count,
                    egui::Button::new(EffectText::MoveDown.show()),
                )
                .clicked()
            {
                asked.push(Asked::Move(index, index + 1));
            }
            if ui.button(EffectText::Remove.show()).clicked() {
                asked.push(Asked::Remove(index));
            }
            let refusal = session.apply_effect_refusal(index);
            let apply = ui.add_enabled(
                refusal.is_none(),
                egui::Button::new(CommonText::Apply.show()),
            );
            let apply = match refusal {
                Some(refusal) => apply.on_disabled_hover_text(refusal.to_string()),
                None => apply.on_hover_text(EffectText::ApplyEffectTip.show()),
            };
            if apply.clicked() {
                asked.push(Asked::Apply(index));
            }
        });
    }

    /// Does what was asked, through the session; what is unfolded follows the effects that move
    /// or go.
    fn answer(&mut self, session: &mut Session, asked: Asked) {
        let layer = session.layer();
        // Refused edits are greyed, so these are not reached; the session refuses them anyway.
        match asked {
            Asked::Add(effect) => {
                let _ = session.add_effect(effect);
            }
            Asked::TurnOn(index, on) => {
                let _ = session.set_effect_on(index, on);
            }
            Asked::Move(index, to) => {
                if session.move_effect(index, to).is_ok() {
                    let (a, b) = (
                        self.unfolded.remove(&(layer, index)),
                        self.unfolded.remove(&(layer, to)),
                    );
                    if a {
                        self.unfolded.insert((layer, to));
                    }
                    if b {
                        self.unfolded.insert((layer, index));
                    }
                }
            }
            Asked::Remove(index) => {
                if session.remove_effect(index).is_ok() {
                    self.forget(layer, index);
                }
            }
            Asked::Apply(index) => {
                if session.apply_effect(index).is_ok() {
                    self.forget(layer, index);
                }
            }
            Asked::Fold(index) => {
                if !self.unfolded.remove(&(layer, index)) {
                    self.unfolded.insert((layer, index));
                }
            }
            Asked::Animate(index, param, animated) => {
                let _ = session.set_effect_param_animated(index, param, animated);
            }
            Asked::Begin => session.begin_motion_edit(),
            Asked::Set(index, param, value) => {
                let _ = session.set_effect_param(index, param, value);
            }
            Asked::Finish => session.finish_motion_edit(),
        }
    }

    /// Forgets that effect `index` of `layer` was unfolded, as it left the stack: those under
    /// it go up a place.
    fn forget(&mut self, layer: usize, index: usize) {
        self.unfolded = self
            .unfolded
            .iter()
            .filter(|&&(l, i)| l != layer || i != index)
            .map(|&(l, i)| {
                if l == layer && i > index {
                    (l, i - 1)
                } else {
                    (l, i)
                }
            })
            .collect();
    }
}

/// The button that unfolds the settings of an effect, called `name`: a triangle pointing right
/// while they are folded, down while they show. Returns whether it was clicked. It folds on a
/// locked layer too: looking changes nothing.
fn fold_button(ui: &mut Ui, unfolded: bool, name: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(FOLD, ROW), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    let color = if response.hovered() {
        theme::BLUE
    } else {
        theme::DIM
    };
    paint_fold(
        ui.painter(),
        Rect::from_center_size(rect.center(), rect.size()),
        unfolded,
        color,
    );
    response.on_hover_text(name).clicked()
}
