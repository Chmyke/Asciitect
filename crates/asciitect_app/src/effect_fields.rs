//! ROLE: The field of one setting of an effect, built from its declaration alone: a slider for a
//! number (dragged, or typed in its value), the palette for a colour, the glyphs of the font for a
//! glyph, the options side by side for a choice, a box for a toggle. The panel of a filter and the
//! Effects tab both lay their settings out with it.
//! INVARIANTS: No code is written for one effect: a declaration gets its fields as it is. A field
//! only says what the person did (`FieldChange`); the caller writes it. The picker of a colour or
//! a glyph opens under its button, one at a time, and closes once a tile is chosen.

use asciitect_core::effects::{Param, ParamValue, Unit};
use asciitect_core::{ColorId, Font, GlyphId, Palette};
use asciitect_text::{EffectText, Phrase};
use eframe::egui::{
    self, CursorIcon, Id, Popup, PopupCloseBehavior, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, Ui, Vec2, WidgetInfo, WidgetType, vec2,
};

use crate::colors::swatch_name;
use crate::glyphs::{self, GlyphSheet, glyph_name};
use crate::{theme, widgets};

/// The size of the button of a colour or a glyph setting, in points.
const PICK_BUTTON: Vec2 = vec2(44.0, 28.0);

/// The side of a swatch or a glyph tile in a picker, in points.
const TILE: f32 = 24.0;

/// Between two tiles of a picker, in points.
const GAP: f32 = 2.0;

/// Tiles in a row of a picker.
const COLUMNS: usize = 8;

/// The most rows a picker shows at once; it scrolls beyond.
const ROWS: usize = 8;

/// The room the value of a number setting keeps right of its slider, in points.
const VALUE_ROOM: f32 = 80.0;

/// What the person did with a field in this frame: began a drag or a typing (`started`), gave
/// the setting a value, ended the drag or the typing (`finished`). A run from `started` to
/// `finished` is one change for the history; a value given outside a run is one by itself.
pub(crate) struct FieldChange {
    pub started: bool,
    pub value: Option<ParamValue>,
    pub finished: bool,
    /// The field, for its tooltip.
    pub response: Response,
}

/// What the fields keep between frames: the pictures of the glyphs, and which picker is open.
#[derive(Default)]
pub(crate) struct Fields {
    atlas: GlyphSheet,
    picking: Option<Id>,
}

impl Fields {
    /// Closes the picker that is open, if any.
    pub(crate) fn close(&mut self) {
        self.picking = None;
    }

    /// The field of setting `param`, called `name`, showing `value`, its picker known by `id`;
    /// greyed unless `enabled`. A value of another kind than its setting shows nothing.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn param_field(
        &mut self,
        ui: &mut Ui,
        id: Id,
        name: &str,
        param: &Param,
        value: ParamValue,
        palette: &Palette,
        font: &Font,
        enabled: bool,
    ) -> FieldChange {
        ui.add_enabled_ui(enabled, |ui| match (param, value) {
            (
                Param::Number {
                    min,
                    max,
                    step,
                    unit,
                    ..
                },
                ParamValue::Number(n),
            ) => number(ui, name, n, (*min, *max, *step), *unit),
            (Param::Color { .. }, ParamValue::Color(color)) => {
                self.color(ui, id, name, color, palette)
            }
            (Param::Glyph { .. }, ParamValue::Glyph(glyph)) => {
                self.glyph(ui, id, name, glyph, font)
            }
            (Param::Choice { options, .. }, ParamValue::Choice(at)) => {
                let texts: Vec<String> = options.iter().map(ToString::to_string).collect();
                if !fit_side_by_side(ui, &texts) {
                    return list(ui, id, name, &texts, at);
                }
                let mut chosen = None;
                let mut response: Option<Response> = None;
                for (place, option) in options.iter().enumerate() {
                    let place = place as u8;
                    let label = ui.selectable_label(place == at, option.to_string());
                    if label.clicked() && place != at {
                        chosen = Some(ParamValue::Choice(place));
                    }
                    response = Some(match response {
                        Some(all) => all.union(label),
                        None => label,
                    });
                }
                let response = response.unwrap_or_else(|| ui.label(""));
                single(chosen, response)
            }
            (Param::Toggle { .. }, ParamValue::Toggle(on)) => {
                let mut now = on;
                let response = ui.checkbox(&mut now, name);
                single((now != on).then_some(ParamValue::Toggle(now)), response)
            }
            // A value of another kind than its setting: the session never holds one.
            _ => single(None, ui.label("")),
        })
        .inner
    }

    /// The button of a colour setting, filled with the colour `id`, and the palette under it
    /// while it is open.
    fn color(
        &mut self,
        ui: &mut Ui,
        picker: Id,
        name: &str,
        id: ColorId,
        palette: &Palette,
    ) -> FieldChange {
        let response = pick_button(ui, name, &swatch_name(id), &EffectText::ChooseColor.show());
        if ui.is_rect_visible(response.rect) {
            let swatch = response.rect.shrink(4.0);
            if let Some(rgb) = palette.get(id) {
                ui.painter()
                    .rect_filled(swatch, 2.0, egui::Color32::from_rgb(rgb.r, rgb.g, rgb.b));
            }
            ui.painter().rect_stroke(
                swatch,
                2.0,
                Stroke::new(1.0, theme::LINE),
                StrokeKind::Inside,
            );
        }
        let mut chosen = None;
        let colors = palette.colors();
        self.picker(&response, picker, colors.len(), |ui, at| {
            let swatch = ColorId(at as u32);
            let (rect, tile) = tile(ui, &swatch_name(swatch), at as u32 == id.0);
            let rgb = colors[at];
            ui.painter().rect_filled(
                rect.shrink(2.0),
                2.0,
                egui::Color32::from_rgb(rgb.r, rgb.g, rgb.b),
            );
            if tile.clicked() {
                chosen = Some(ParamValue::Color(swatch));
            }
        });
        if chosen.is_some() {
            self.picking = None;
        }
        single(chosen, response)
    }

    /// The button of a glyph setting, showing the glyph `glyph`, and the glyphs of `font` under
    /// it while it is open.
    fn glyph(
        &mut self,
        ui: &mut Ui,
        picker: Id,
        name: &str,
        glyph: Option<GlyphId>,
        font: &Font,
    ) -> FieldChange {
        let shown = glyph.and_then(|id| font.get(id));
        let value = shown.map(glyph_name).unwrap_or_default();
        let response = pick_button(ui, name, &value, &EffectText::ChooseGlyph.show());
        if let Some(id) = glyph
            && ui.is_rect_visible(response.rect)
        {
            glyphs::paint_glyph(
                ui,
                &mut self.atlas,
                font,
                id,
                response.rect.shrink(4.0),
                theme::TEXT,
            );
        }
        let mut chosen = None;
        let all = font.glyphs();
        let mut atlas = std::mem::take(&mut self.atlas);
        self.picker(&response, picker, all.len(), |ui, at| {
            let item = &all[at];
            let (rect, tile) = tile(ui, &glyph_name(item), Some(item.id()) == glyph);
            glyphs::paint_glyph(
                ui,
                &mut atlas,
                font,
                item.id(),
                rect.shrink(3.0),
                theme::TEXT,
            );
            if tile.clicked() {
                chosen = Some(ParamValue::Glyph(Some(item.id())));
            }
        });
        self.atlas = atlas;
        if chosen.is_some() {
            self.picking = None;
        }
        single(chosen, response)
    }

    /// The tiles of a picker under `anchor`, `count` of them drawn by `tile`, while the picker
    /// `id` is open; a click on `anchor` opens it or closes it.
    fn picker(
        &mut self,
        anchor: &Response,
        id: Id,
        count: usize,
        mut tile: impl FnMut(&mut Ui, usize),
    ) {
        if anchor.clicked() {
            self.picking = (self.picking != Some(id)).then_some(id);
        }
        let mut open = self.picking == Some(id);
        Popup::from_response(anchor)
            .open_bool(&mut open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                let rows = count.div_ceil(COLUMNS);
                egui::ScrollArea::vertical()
                    .max_height(ROWS as f32 * (TILE + GAP))
                    .show_rows(ui, TILE, rows, |ui, shown| {
                        for row in shown {
                            ui.horizontal(|ui| {
                                for at in row * COLUMNS..((row + 1) * COLUMNS).min(count) {
                                    tile(ui, at);
                                }
                            });
                        }
                    });
            });
        if !open && self.picking == Some(id) {
            self.picking = None;
        }
    }
}

/// Whether the options `texts` fit side by side in the room left in the row.
fn fit_side_by_side(ui: &Ui, texts: &[String]) -> bool {
    let spacing = ui.spacing();
    let width: f32 = texts
        .iter()
        .map(|text| {
            widgets::widest(ui, &[text], TextStyle::Button).x + 2.0 * spacing.button_padding.x
        })
        .sum::<f32>()
        + spacing.item_spacing.x * texts.len().saturating_sub(1) as f32;
    width <= ui.available_width()
}

/// A choice among `texts`, the one at `at` shown, as a list that opens: for a row too narrow
/// for the options side by side.
fn list(ui: &mut Ui, id: Id, name: &str, texts: &[String], at: u8) -> FieldChange {
    let mut now = at;
    let shown = texts.get(usize::from(at)).cloned().unwrap_or_default();
    let inner = egui::ComboBox::from_id_salt(id)
        .selected_text(shown)
        .width(ui.available_width())
        .show_ui(ui, |ui| {
            for (place, text) in texts.iter().enumerate() {
                ui.selectable_value(&mut now, place as u8, text);
            }
        });
    let response = inner.response;
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(name);
    });
    single((now != at).then_some(ParamValue::Choice(now)), response)
}

/// A change made in one go: `value`, if any, outside a run.
fn single(value: Option<ParamValue>, response: Response) -> FieldChange {
    FieldChange {
        started: false,
        value,
        finished: false,
        response,
    }
}

/// A number setting: a slider from `min` to `max` by `step`, its value beside it read in `unit`,
/// to drag or to type.
fn number(
    ui: &mut Ui,
    name: &str,
    value: i32,
    (min, max, step): (i32, i32, i32),
    unit: Unit,
) -> FieldChange {
    let mut now = value;
    let slider = egui::Slider::new(&mut now, min..=max).step_by(f64::from(step));
    let slider = match unit {
        Unit::Plain => slider,
        Unit::Degrees => slider.suffix("°"),
        Unit::Percent => slider.suffix("%"),
        Unit::Hundredths => slider
            .custom_formatter(|n, _| format!("{:.2}", n / 100.0))
            .custom_parser(|text| text.trim().parse::<f64>().ok().map(|n| (n * 100.0).round())),
    };
    ui.spacing_mut().slider_width = (ui.available_width() - VALUE_ROOM).max(TILE);
    let response = ui.add(slider);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_label(name);
    });
    FieldChange {
        started: response.drag_started() || response.gained_focus(),
        value: (now != value).then_some(ParamValue::Number(now)),
        finished: response.drag_stopped() || response.lost_focus(),
        response,
    }
}

/// The button of a colour or a glyph setting, called `name`, `value` naming what it holds.
fn pick_button(ui: &mut Ui, name: &str, value: &str, tip: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(PICK_BUTTON, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_value(value);
    });
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        ui.painter().rect_filled(rect, 3.0, fill);
        ui.painter()
            .rect_stroke(rect, 3.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    }
    response
        .on_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand)
}

/// One tile of a picker, called `name`, outlined when it is the one `chosen`.
fn tile(ui: &mut Ui, name: &str, chosen: bool) -> (Rect, Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(TILE, TILE), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, chosen, name));
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        ui.painter().rect_filled(rect, 3.0, fill);
        if chosen {
            ui.painter()
                .rect_stroke(rect, 3.0, Stroke::new(1.5, theme::BLUE), StrokeKind::Inside);
        }
    }
    let response = response
        .on_hover_text(name)
        .on_hover_cursor(CursorIcon::PointingHand);
    (rect, response)
}
