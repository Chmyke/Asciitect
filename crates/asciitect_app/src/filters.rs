//! ROLE: The filters in the window: the Filters button of the right column and the list it
//! opens, the panel of the open filter over the right column, built from the filter's
//! declaration alone (one field per kind of setting, `effect_fields`) with its scope, Apply and
//! Cancel, and what the preferences keep of the settings of each filter (`Kept`, the `filter-*`
//! lines).
//! INVARIANTS: The panel darkens nothing and covers only the right column: the drawing, which
//! shows the filter at once (`canvas_overlay::filter`), stays in sight where it was. Every part of
//! the panel has a height of its own, so nothing in it moves as a setting changes. No code is
//! written for one filter: a declaration gets its panel as it is. Nothing is written into the
//! drawing before Apply; Cancel and Escape close the panel and leave it as it was.

use asciitect_core::effects::{Effect, Param, ParamValue, Settings, registry};
use asciitect_core::{ColorId, Font, Session};
use asciitect_text::{CommonText, EffectText, Phrase, ToolText};
use eframe::egui::{
    self, Align2, Color32, LayerId, Popup, PopupCloseBehavior, Rect, Stroke, TextStyle, Ui, Vec2,
    vec2,
};

use crate::editor::Editor;
use crate::effect_fields::Fields;
use crate::fonts::{PANEL_BORDER, PANEL_MARGIN};
use crate::icons::{self, Icon};
use crate::shortcuts::{self, Action, Keyboard};
use crate::widgets;

/// The prefix of the preference lines of the filters, before the filter's identifier.
const KEY_PREFIX: &str = "filter-"; // text-ok: a key of the preference file

/// A setting as the preferences keep it: a glyph by its character, which every font may have,
/// rather than by its place in one font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeptValue {
    Number(i32),
    Color(u32),
    Glyph(Option<char>),
    Choice(u8),
    Toggle(bool),
}

impl KeptValue {
    /// What `value` is kept as, its glyph read in `font`.
    fn of(value: ParamValue, font: &Font) -> Self {
        match value {
            ParamValue::Number(n) => Self::Number(n),
            ParamValue::Color(id) => Self::Color(id.0),
            ParamValue::Glyph(glyph) => Self::Glyph(
                glyph
                    .and_then(|id| font.get(id))
                    .and_then(|glyph| glyph.ch()),
            ),
            ParamValue::Choice(at) => Self::Choice(at),
            ParamValue::Toggle(on) => Self::Toggle(on),
        }
    }

    /// The setting this is in `font`: a character the font lacks is no glyph.
    fn value(self, font: &Font) -> ParamValue {
        match self {
            Self::Number(n) => ParamValue::Number(n),
            Self::Color(id) => ParamValue::Color(ColorId(id)),
            Self::Glyph(ch) => ParamValue::Glyph(ch.and_then(|ch| font.by_char(ch))),
            Self::Choice(at) => ParamValue::Choice(at),
            Self::Toggle(on) => ParamValue::Toggle(on),
        }
    }

    /// The value a token of the preference file holds for `param`, brought within it; `None`
    /// when the token cannot be read as one.
    fn read(param: &Param, token: &str) -> Option<Self> {
        let fitted = |value: ParamValue| match param.fit(&value) {
            ParamValue::Number(n) => Self::Number(n),
            ParamValue::Choice(at) => Self::Choice(at),
            _ => unreachable!("a number or a choice stays one"),
        };
        Some(match param {
            Param::Number { .. } => fitted(ParamValue::Number(token.parse().ok()?)),
            Param::Choice { .. } => fitted(ParamValue::Choice(token.parse().ok()?)),
            Param::Color { .. } => Self::Color(token.parse().ok()?),
            Param::Glyph { .. } if token == "-" => Self::Glyph(None),
            Param::Glyph { .. } => {
                Self::Glyph(Some(char::from_u32(u32::from_str_radix(token, 16).ok()?)?))
            }
            Param::Toggle { .. } => Self::Toggle(match token {
                "1" => true,
                "0" => false,
                _ => return None,
            }),
        })
    }

    /// The token of the preference file that holds this value.
    fn token(self) -> String {
        match self {
            Self::Number(n) => n.to_string(),
            Self::Color(id) => id.to_string(),
            Self::Glyph(None) => "-".to_owned(),
            Self::Glyph(Some(ch)) => format!("{:x}", u32::from(ch)),
            Self::Choice(at) => at.to_string(),
            Self::Toggle(on) => u8::from(on).to_string(),
        }
    }
}

/// The settings each filter was last left with, kept from one launch to the next: one
/// `filter-<id>` line of the preferences per filter used, its values in the order of the
/// declaration.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Kept {
    filters: Vec<(Effect, Vec<KeptValue>)>,
}

impl Kept {
    /// The values kept for `effect`, if it was used.
    pub fn get(&self, effect: Effect) -> Option<&[KeptValue]> {
        self.filters
            .iter()
            .find(|(kept, _)| *kept == effect)
            .map(|(_, values)| values.as_slice())
    }

    fn set(&mut self, effect: Effect, values: Vec<KeptValue>) {
        match self.filters.iter_mut().find(|(kept, _)| *kept == effect) {
            Some((_, kept)) => *kept = values,
            None => self.filters.push((effect, values)),
        }
    }

    /// Writes the line of each filter used, in the order of the registry.
    pub fn write(&self, out: &mut String) {
        for decl in registry() {
            if let Some(values) = self.get(decl.effect) {
                let tokens: Vec<String> = values.iter().map(|value| value.token()).collect();
                out.push_str(&format!("{KEY_PREFIX}{} {}\n", decl.id, tokens.join(" ")));
            }
        }
    }

    /// Reads the line of key `key` and value `value`: the values of the filter the key names,
    /// each brought within its setting, a value that cannot be read at its setting's default.
    /// A key of no filter is left alone.
    pub fn read(&mut self, key: &str, value: &str) {
        let Some(effect) = key.strip_prefix(KEY_PREFIX).and_then(Effect::from_id) else {
            return;
        };
        let mut tokens = value.split_whitespace();
        let values = effect
            .decl()
            .params
            .iter()
            .map(|param| {
                tokens
                    .next()
                    .and_then(|token| KeptValue::read(param, token))
                    .unwrap_or_else(|| default_kept(param))
            })
            .collect();
        self.set(effect, values);
    }
}

/// The default of `param`, as kept.
fn default_kept(param: &Param) -> KeptValue {
    match param.default_value() {
        ParamValue::Number(n) => KeptValue::Number(n),
        ParamValue::Color(id) => KeptValue::Color(id.0),
        ParamValue::Glyph(_) => KeptValue::Glyph(None),
        ParamValue::Choice(at) => KeptValue::Choice(at),
        ParamValue::Toggle(on) => KeptValue::Toggle(on),
    }
}

/// The settings `kept` make for `effect` in `font`, each brought within its declaration.
fn settings_of(effect: Effect, kept: &[KeptValue], font: &Font) -> Settings {
    let values: Vec<ParamValue> = kept.iter().map(|value| value.value(font)).collect();
    effect.decl().fitted(&values)
}

/// Where the open filter writes, as the panel says it.
fn scope(session: &Session) -> EffectText {
    match (session.selection().is_some(), session.filter_all_frames()) {
        (true, false) => EffectText::OnSelection,
        (false, false) => EffectText::OnFrame,
        (true, true) => EffectText::OnSelectionEveryFrame,
        (false, true) => EffectText::OnLayer,
    }
}

/// The Filters button, its list, and the panel of the open filter.
#[derive(Default)]
pub struct FilterPanel {
    /// The list under the Filters button is open.
    list_open: bool,
    /// Where the Filters button was drawn in this frame, for the list under it.
    anchor: Option<(Rect, LayerId)>,
    /// Where the panel lies, frame included: the right column of the window, from under the top
    /// bar to over the status bar. Whoever lays out the window sets it in every frame; until then
    /// the panel is not drawn.
    place: Option<Rect>,
    /// The settings each filter was last left with.
    kept: Kept,
    /// The fields of the settings, and the picker open among them.
    fields: Fields,
}

impl FilterPanel {
    /// Lays the panel at `place`, frame included, from this frame on.
    pub fn set_place(&mut self, place: Rect) {
        self.place = Some(place);
    }

    /// The settings each filter was last left with.
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// Starts from the settings `kept` from an earlier launch.
    pub fn remember(&mut self, kept: Kept) {
        self.kept = kept;
    }

    /// The Filters button, at the end of the row of the tabs of the right column and as tall as
    /// they are: a click opens the list of the filters, or closes it.
    pub fn button(&mut self, ui: &mut Ui) {
        let side = button_height(ui);
        let response = icons::button_sized(
            ui,
            Icon::Filters,
            side,
            &EffectText::Filters.show(),
            &Keyboard::of(ui.ctx()).tip(Action::Filters),
            self.list_open,
            true,
        );
        if response.clicked() {
            self.list_open = !self.list_open;
        }
        self.anchor = Some((response.rect, response.layer_id));
    }

    /// Opens the list of the filters, or closes it: what a click on the button does.
    pub fn toggle_list(&mut self) {
        self.list_open = !self.list_open;
    }

    /// Opens `effect` on the drawing at the settings it was last left with.
    fn open(&mut self, editor: &mut Editor, effect: Effect) {
        let session = &mut editor.session;
        session.finish_glyph_stroke();
        session.open_filter(effect);
        if let Some(kept) = self.kept.get(effect) {
            let settings = settings_of(effect, kept, &session.doc().font);
            session.set_filter_settings(settings);
        }
        self.fields.close();
    }

    /// The list under the Filters button, while it is open: a click on a filter opens it.
    fn list(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        let Some((rect, layer)) = self.anchor.take() else {
            return;
        };
        let mut chosen = None;
        Popup::new(egui::Id::new("filter_list"), ctx.clone(), rect, layer)
            .open_bool(&mut self.list_open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                // The motion effects are not filters: they have no per-cell action to write.
                for decl in registry().iter().filter(|decl| !decl.effect.moves()) {
                    if ui.button(decl.name.to_string()).clicked() {
                        chosen = Some(decl.effect);
                    }
                }
            });
        if let Some(effect) = chosen {
            self.list_open = false;
            self.open(editor, effect);
        }
    }

    /// The list under the Filters button, then the panel of the open filter over the right
    /// column: its settings show on the drawing at once, Apply writes them, Cancel or Escape
    /// close it.
    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        self.list(ctx, editor);
        let Some(effect) = editor.session.filter() else {
            self.fields.close();
            return;
        };
        // Not laid yet, or in a place too small for its own frame: there is nothing to draw in.
        let frame_size = Vec2::splat(2.0 * (PANEL_MARGIN + PANEL_BORDER));
        let Some(place) = self
            .place
            .filter(|place| place.size().min_elem() > frame_size.min_elem())
        else {
            return;
        };
        let decl = effect.decl();
        let id = egui::Id::new("filters");
        let inner = place.size() - frame_size;
        let style = ctx.global_style();
        let visuals = &style.visuals;
        let frame = egui::Frame::new()
            .fill(visuals.window_fill())
            .stroke(Stroke::new(PANEL_BORDER, visuals.window_stroke().color))
            .shadow(visuals.popup_shadow)
            .inner_margin(PANEL_MARGIN);
        // At its place, over the right column, without darkening the drawing left of it.
        let modal = egui::Modal::new(id)
            .area(
                egui::Modal::default_area(id)
                    .anchor(Align2::LEFT_TOP, place.min - ctx.content_rect().min),
            )
            .backdrop_color(Color32::TRANSPARENT)
            .frame(frame);
        let mut asked = Vec::new();
        let mut all_frames = None;
        let (mut apply, mut cancel) = (false, false);
        let session = &editor.session;
        let response = modal.show(ctx, |ui| {
            ui.set_width(inner.x);
            ui.set_min_height(inner.y);
            let bottom = ui.cursor().top() + inner.y;
            ui.heading(decl.name.to_string());
            for (index, param) in decl.params.iter().enumerate() {
                if let Some(value) = self.field(ui, session, index, param) {
                    asked.push((index, value));
                }
            }
            ui.separator();
            let line = vec2(ui.available_width(), ui.text_style_height(&TextStyle::Body));
            widgets::fixed_region(ui, line, |ui| ui.label(scope(session).show()));
            let mut on = session.filter_all_frames();
            if ui
                .checkbox(&mut on, ToolText::FillAllFrames.show())
                .on_hover_text(EffectText::AllFramesTip.show())
                .changed()
            {
                all_frames = Some(on);
            }
            let buttons = button_height(ui);
            let rest = (bottom - ui.cursor().top() - buttons - ui.spacing().item_spacing.y)
                .floor()
                .max(0.0);
            ui.add_space(rest);
            let row = vec2(ui.available_width(), buttons);
            widgets::fixed_row(ui, row, |ui| {
                let room = ui.available_width() - 2.0 * icons::BUTTON - ui.spacing().item_spacing.x;
                ui.add_space(room.max(0.0));
                let refusal = session.filter_refusal();
                let what = refusal.map_or_else(
                    || EffectText::WhatApplyFilter.to_string(),
                    |refusal| refusal.to_string(),
                );
                let name = CommonText::Apply.to_string();
                let enter = shortcuts::key_name(egui::Key::Enter);
                let tip = shortcuts::tip(&name, &what, Some(&enter));
                // Enter applies too, unless a field of the settings takes it.
                let entered = refusal.is_none() && crate::widgets::enter_answers(ui);
                apply = icons::button(ui, Icon::Apply, &name, &tip, false, refusal.is_none())
                    .clicked()
                    || entered;
                let name = CommonText::Cancel.to_string();
                let esc = shortcuts::key_name(egui::Key::Escape);
                let tip = shortcuts::tip(&name, &EffectText::WhatCancelFilter.show(), Some(&esc));
                cancel = icons::button(ui, Icon::Cancel, &name, &tip, false, true).clicked();
            });
        });
        let escape = response.is_top_modal
            && !response.any_popup_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let session = &mut editor.session;
        for (index, value) in asked {
            session.set_filter_param(index, value);
        }
        if let Some(on) = all_frames {
            session.set_filter_all_frames(on);
        }
        if let Some(settings) = session.filter_settings() {
            let font = &session.doc().font;
            let values = settings
                .values()
                .iter()
                .map(|value| KeptValue::of(*value, font))
                .collect();
            self.kept.set(effect, values);
        }
        if escape || cancel {
            session.cancel_filter();
        } else if apply {
            // Refused, the filter stays open, its Apply greyed with the reason.
            let _ = session.apply_filter();
        }
        if session.filter().is_none() {
            self.fields.close();
        }
    }

    /// The field of setting `index`, `param`, of the open filter, its name above it. Returns the
    /// value the person gave it.
    fn field(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        index: usize,
        param: &Param,
    ) -> Option<ParamValue> {
        let value = session.filter_settings()?.get(index)?;
        let name = param.key().to_string();
        ui.label(&name);
        let doc = session.doc();
        let id = egui::Id::new(("filter-field", index)); // text-ok: the id of a picker
        widgets::row(ui, |ui| {
            self.fields
                .param_field(ui, id, &name, param, value, &doc.palette, &doc.font, true)
                .value
        })
        .inner
    }
}

/// The height of a button, rounded up to a whole point.
fn button_height(ui: &Ui) -> f32 {
    (ui.text_style_height(&TextStyle::Button) + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_io::default_font;

    #[test]
    fn the_kept_settings_go_through_their_line_and_back() {
        let font = default_font();
        let mut kept = Kept::default();
        kept.set(
            Effect::ReplaceGlyph,
            vec![KeptValue::Glyph(None), KeptValue::Glyph(Some('@'))],
        );
        kept.set(
            Effect::Hue,
            vec![
                KeptValue::Number(-30),
                KeptValue::Number(5),
                KeptValue::Number(0),
                KeptValue::Choice(1),
            ],
        );
        let mut text = String::new();
        kept.write(&mut text);
        // In the order of the registry, whatever the order of use.
        assert_eq!(text, "filter-hue -30 5 0 1\nfilter-replace-glyph - 40\n");
        let mut read = Kept::default();
        for line in text.lines() {
            let (key, value) = line.split_once(' ').unwrap();
            read.read(key, value);
        }
        assert_eq!(read.get(Effect::Hue), kept.get(Effect::Hue));
        assert_eq!(
            read.get(Effect::ReplaceGlyph),
            kept.get(Effect::ReplaceGlyph)
        );
        let settings = settings_of(
            Effect::ReplaceGlyph,
            read.get(Effect::ReplaceGlyph).unwrap(),
            &font,
        );
        assert_eq!(
            settings.values(),
            [
                ParamValue::Glyph(None),
                ParamValue::Glyph(font.by_char('@'))
            ]
        );
    }

    #[test]
    fn a_kept_value_out_of_its_bounds_or_unreadable_is_brought_back() {
        let mut kept = Kept::default();
        kept.read("filter-levels", "-5 999 much 9 extra"); // text-ok: a line of the file
        assert_eq!(
            kept.get(Effect::Levels).unwrap(),
            [
                KeptValue::Number(0),
                KeptValue::Number(255),
                KeptValue::Number(100),
                KeptValue::Choice(2)
            ]
        );
        kept.read("filter-unknown", "1 2"); // text-ok: a line of the file
        kept.read("filter-replace-glyph", "zz"); // text-ok: a line of the file
        assert_eq!(
            kept.get(Effect::ReplaceGlyph).unwrap(),
            [KeptValue::Glyph(None), KeptValue::Glyph(None)]
        );
    }
}
