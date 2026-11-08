//! ROLE: The section at the foot of the Animation tab, in two tabs: Layer, the pose of the
//! current layer as rows of value fields (Position, Anchor, Scale, Rotation, Opacity), each with
//! the diamond that animates or freezes it; and Effects, its stack of live effects
//! (`effects_panel`).
//! INVARIANTS: Every control is always in its place, greyed on a locked layer, so that nothing
//! moves when the layer, the frame, the tab or the animation changes: both tabs are as tall. A
//! whole drag of a field, or its typing, is one undo step; each field shows what its property
//! shows at the current frame and writes through the session (a constant value, or the key at
//! this frame while animated).

use std::ops::RangeInclusive;

use asciitect_core::{
    CELLS, MAX_EFFECTS, Motion, OPACITY, Property, ROTATION, SCALE, Session, Value,
};
use eframe::egui::{
    self, Align, Color32, DragValue, Label, Layout, Painter, Response, RichText, Sense, Shape,
    Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::effects_panel::EffectsPanel;
use crate::{shortcuts, theme, widgets};
use asciitect_text::{EffectText, LayerProperty, LayerText, Phrase};

/// How wide the name of a row is, in points.
pub(crate) const NAME_WIDTH: f32 = 62.0;

/// How wide a value field is, in points.
const FIELD_WIDTH: f32 = 60.0;

/// How tall and wide the diamond button is, in points.
pub(crate) const DIAMOND: f32 = 18.0;

/// The rows of the section, top to bottom.
const ROWS: [(LayerProperty, Property); 5] = [
    (LayerProperty::Position, Property::Position),
    (LayerProperty::Anchor, Property::Anchor),
    (LayerProperty::Scale, Property::Scale),
    (LayerProperty::Rotation, Property::Rotation),
    (LayerProperty::Opacity, Property::Opacity),
];

/// The tabs of the section.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SectionTab {
    /// The pose of the current layer.
    #[default]
    Layer,
    /// The stack of live effects of the current layer.
    Effects,
}

/// What the section keeps between frames: whether it is open, on which tab, and what the
/// Effects tab keeps.
#[derive(Default)]
pub struct LayerPanel {
    pub open: bool,
    pub tab: SectionTab,
    pub effects: EffectsPanel,
    /// How tall the open tab was when last shown, in points: nothing while the section is closed.
    open_height: f32,
}

impl LayerPanel {
    /// How tall the open tab was when last shown, above the header: the column lets what is
    /// over the section keep its size as if the section were closed.
    pub fn open_height(&self) -> f32 {
        self.open_height
    }

    /// Shows `tab`, opening the section; the tab already shown closes it.
    fn choose(&mut self, tab: SectionTab) {
        if self.open && self.tab == tab {
            self.open = false;
        } else {
            self.open = true;
            self.tab = tab;
        }
    }

    /// The section, at the foot of the column: the open tab first, then the header that holds
    /// the tabs, the name of the layer and `trailing` at its end. The header is last, so that it keeps its place and the tabs open upward; both
    /// tabs are as tall as the five rows of Layer, so switching moves nothing.
    pub fn show(&mut self, ui: &mut Ui, editor: &mut Editor, trailing: impl FnOnce(&mut Ui)) {
        // WHY: compact rows, so that the five of them and the header fit in the column of the
        // smallest window, under the preview.
        ui.spacing_mut().interact_size.y = DIAMOND + 1.0;
        ui.spacing_mut().item_spacing.y = 1.0;
        ui.spacing_mut().button_padding = vec2(4.0, 2.0);
        self.open_height = 0.0;
        if self.open {
            let size = vec2(ui.available_width(), section_height(ui));
            self.open_height = size.y + ui.spacing().item_spacing.y;
            match self.tab {
                SectionTab::Layer => {
                    widgets::fixed_region(ui, size, |ui| rows(ui, &mut editor.session));
                }
                SectionTab::Effects => self.effects.show(ui, &mut editor.session, size),
            }
        }
        ui.horizontal(|ui| {
            let (chevron, chevron_response) =
                ui.allocate_exact_size(vec2(DIAMOND * 0.6, DIAMOND), Sense::click());
            let layer = ui
                .selectable_label(
                    self.open && self.tab == SectionTab::Layer,
                    LayerText::Section.show(),
                )
                .on_hover_text(shortcuts::tip(
                    &LayerText::Section.show(),
                    &LayerText::WhatSection.show(),
                    None,
                ));
            let session = &editor.session;
            let count = session
                .doc()
                .layers()
                .get(session.layer())
                .map_or(0, |layer| layer.motion.effects.len());
            // WHY: as wide as the widest count, so that a count that changes moves nothing.
            let counts: Vec<String> = (0..=MAX_EFFECTS)
                .map(|count| EffectText::EffectsTab { count }.show().to_string())
                .collect();
            let effects = ui
                .add_sized(
                    widgets::button_size(ui, &counts),
                    egui::Button::selectable(
                        self.open && self.tab == SectionTab::Effects,
                        EffectText::EffectsTab { count }.show(),
                    ),
                )
                .on_hover_text(shortcuts::tip(
                    &EffectText::EffectsTab { count }.show(),
                    &EffectText::WhatEffectsTab.show(),
                    None,
                ));
            paint_chevron(
                ui,
                chevron,
                self.open,
                layer.hovered() || effects.hovered() || chevron_response.hovered(),
            );
            if chevron_response.clicked() {
                self.open = !self.open;
            }
            if layer.clicked() {
                self.choose(SectionTab::Layer);
            }
            if effects.clicked() {
                self.choose(SectionTab::Effects);
            }
            if chevron_response.clicked() || layer.clicked() || effects.clicked() {
                // The rows come or go with the next frame.
                ui.ctx().request_repaint();
            }
            // `trailing` at the end of the header, the name of the layer in what is left.
            let name = session
                .doc()
                .layers()
                .get(session.layer())
                .map(|layer| layer.name.clone());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                trailing(ui);
                if let Some(name) = name {
                    let spoken = LayerText::CurrentNamed { name: name.clone() }.show();
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        ui.add(
                            Label::new(RichText::new(LayerText::Current { name }.show()).weak())
                                .truncate(),
                        )
                        .widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &spoken));
                    });
                }
            });
        });
    }
}

/// The height of an open tab: that of the five rows of Layer, one under the other.
fn section_height(ui: &Ui) -> f32 {
    let rows = ROWS.len() as f32;
    rows * ui.spacing().interact_size.y + (rows - 1.0) * ui.spacing().item_spacing.y
}

/// A small triangle: pointing right when the section is closed, down when it is open.
fn paint_chevron(ui: &Ui, rect: egui::Rect, open: bool, lit: bool) {
    let color = if lit { theme::BLUE } else { theme::DIM };
    paint_fold(ui.painter(), rect, open, color);
}

/// The triangle that folds or unfolds something, centred in `rect`: pointing right when it is
/// folded, down when it is open. The timeline draws the one of a layer's tracks with it.
pub(crate) fn paint_fold(painter: &Painter, rect: egui::Rect, open: bool, color: Color32) {
    let c = rect.center();
    let r = 3.5;
    let points = if open {
        vec![
            pos2(c.x - r, c.y - r / 2.0),
            pos2(c.x + r, c.y - r / 2.0),
            pos2(c.x, c.y + r / 2.0 + 1.0),
        ]
    } else {
        vec![
            pos2(c.x - r / 2.0, c.y - r),
            pos2(c.x - r / 2.0, c.y + r),
            pos2(c.x + r / 2.0 + 1.0, c.y),
        ]
    };
    painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
}

/// A row per property, greyed on a locked layer.
fn rows(ui: &mut Ui, session: &mut Session) {
    let (layer, frame) = (session.layer(), session.frame());
    let Some(current) = session.doc().layers().get(layer) else {
        return;
    };
    let locked = session.doc().locked_in(layer);
    let motion: Motion = (*current.motion).clone();
    ui.add_enabled_ui(!locked, |ui| {
        for (row, property) in ROWS {
            ui.horizontal(|ui| {
                let label = ui
                    .allocate_ui_with_layout(
                        vec2(NAME_WIDTH, DIAMOND),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.set_min_width(NAME_WIDTH);
                            ui.label(LayerText::Property(row).show())
                        },
                    )
                    .inner;
                diamond(ui, session, &motion, row, property, frame);
                fields(ui, session, &motion, row, property, frame, label.id);
            });
        }
    });
}

/// The diamond of `property`: hollow when it is a constant, lit when it is animated, filled when
/// it has a key at this frame. A click animates it, or freezes it at what it shows.
fn diamond(
    ui: &mut Ui,
    session: &mut Session,
    motion: &Motion,
    row: LayerProperty,
    property: Property,
    frame: usize,
) {
    let animated = motion.is_animated(property);
    let keyed = motion.key(property, frame).is_some();
    let text = match (animated, keyed) {
        (false, _) => LayerText::Animate(row),
        (true, false) => LayerText::Freeze(row),
        (true, true) => LayerText::FreezeKeyed(row),
    }
    .show()
    .to_string();
    let what = if animated {
        LayerText::WhatFreeze
    } else {
        LayerText::WhatAnimate
    };
    if diamond_button(ui, animated, keyed, &text, &what.show()).clicked() {
        // A locked layer is greyed, so this is not reached; the session refuses it anyway.
        let _ = session.set_animated(property, !animated);
    }
}

/// The diamond button of a row, called `text`: hollow when its value is a constant, lit when it
/// is animated, filled when it has a key at this frame. The Effects tab draws those of the
/// settings with it.
pub(crate) fn diamond_button(
    ui: &mut Ui,
    animated: bool,
    keyed: bool,
    text: &str,
    what: &str,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(DIAMOND, DIAMOND), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    let response = response.on_hover_text(shortcuts::tip(text, what, None));
    let color = if !enabled {
        theme::LINE
    } else if animated || response.hovered() {
        theme::BLUE
    } else {
        theme::DIM
    };
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            2.0,
            ui.visuals().selection.stroke,
            egui::StrokeKind::Outside,
        );
    }
    paint_diamond(ui.painter(), rect, keyed, color);
    response
}

/// A key's diamond in `rect`, a square `DIAMOND` wide: outlined in `color`, and filled with it
/// when `filled`. The timeline draws its keys with it.
pub(crate) fn paint_diamond(painter: &Painter, rect: egui::Rect, filled: bool, color: Color32) {
    let c = rect.center();
    let r = DIAMOND * 0.38;
    let points = vec![
        pos2(c.x, c.y - r),
        pos2(c.x + r, c.y),
        pos2(c.x, c.y + r),
        pos2(c.x - r, c.y),
    ];
    let fill = if filled { color } else { Color32::TRANSPARENT };
    painter.add(Shape::convex_polygon(points, fill, Stroke::new(1.5, color)));
}

/// The fields of `property`: two for a point, one for a number.
fn fields(
    ui: &mut Ui,
    session: &mut Session,
    motion: &Motion,
    row: LayerProperty,
    property: Property,
    frame: usize,
    name: egui::Id,
) {
    match motion.shown(property, frame) {
        Value::Point((x, y)) => {
            let (mut nx, mut ny) = (x, y);
            let rx = field(
                ui,
                &mut nx,
                CELLS,
                Some(LayerText::AxisX),
                "",
                Some(LayerText::AxisField {
                    property: row,
                    y: false,
                }),
                name,
            );
            let ry = field(
                ui,
                &mut ny,
                CELLS,
                Some(LayerText::AxisY),
                "",
                Some(LayerText::AxisField {
                    property: row,
                    y: true,
                }),
                name,
            );
            follow(session, &[rx, ry], property, Value::Point((nx, ny)));
        }
        Value::Number(n) => {
            let mut value = n;
            let (range, suffix) = match property {
                Property::Scale => (SCALE, LayerText::PercentSuffix.show().to_string()),
                Property::Opacity => (OPACITY, LayerText::PercentSuffix.show().to_string()),
                _ => (ROTATION, LayerText::DegreesSuffix.show().to_string()),
            };
            let response = field(ui, &mut value, range, None, &suffix, None, name);
            follow(session, &[response], property, Value::Number(value));
        }
    }
}

/// One value field with an optional axis as prefix and a suffix, named `own_name` or else after its row.
fn field(
    ui: &mut Ui,
    value: &mut i32,
    range: RangeInclusive<i32>,
    axis: Option<LayerText>,
    suffix: &str,
    own_name: Option<LayerText>,
    name: egui::Id,
) -> Response {
    let mut drag = DragValue::new(value).range(range).suffix(suffix.to_owned());
    if let Some(axis) = axis {
        drag = drag.prefix(format!("{} ", axis.show()));
    }
    // WHY: a fixed width, so that a longer number never pushes the next field; as tall as the row,
    // the field's own least height, so that the row keeps the height `section_height` counts.
    let response = ui.add_sized(vec2(FIELD_WIDTH, ui.spacing().interact_size.y), drag);
    match own_name {
        // A row with two fields names each of them, axis included; one field takes its row's name.
        Some(own) => {
            let label = own.show().to_string();
            ui.ctx().accesskit_node_builder(response.id, |node| {
                node.set_label(label);
            });
            response
        }
        None => response.labelled_by(name),
    }
}

/// Writes the value the `fields` show to the session: a drag or a typed number opens one undo
/// step and closes it when it ends.
fn follow(session: &mut Session, fields: &[Response], property: Property, value: Value) {
    if fields
        .iter()
        .any(|response| response.drag_started() || response.gained_focus())
    {
        session.begin_motion_edit();
    }
    if fields.iter().any(Response::changed) {
        // A locked layer is greyed, so this is not reached; the session refuses it anyway.
        let _ = session.set_value(property, value);
    }
    if fields
        .iter()
        .any(|response| response.drag_stopped() || response.lost_focus())
    {
        session.finish_motion_edit();
    }
}
