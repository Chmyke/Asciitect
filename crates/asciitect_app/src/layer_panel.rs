//! ROLE: The Layer section of the Animation tab: the pose of the current layer as rows of value
//! fields (Position, Anchor, Scale, Rotation), each with the diamond that animates or freezes it.
//! INVARIANTS: Every control is always in its place, greyed on a locked layer, so that nothing
//! moves when the layer, the frame or the animation changes; a whole drag of a field, or its
//! typing, is one undo step; each field shows what its property shows at the current frame and
//! writes through the session (a constant value, or the key at this frame while animated).

use std::ops::RangeInclusive;

use asciitect_core::{CELLS, Motion, Property, ROTATION, SCALE, Session, Value};
use eframe::egui::{
    self, Align, Color32, DragValue, Label, Layout, Response, RichText, Sense, Shape, Stroke, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::theme;
use asciitect_text::{LayerProperty, LayerText, Phrase};

/// How wide the name of a row is, in points.
const NAME_WIDTH: f32 = 62.0;

/// How wide a value field is, in points.
const FIELD_WIDTH: f32 = 60.0;

/// How tall and wide the diamond button is, in points.
const DIAMOND: f32 = 18.0;

/// The rows of the section, top to bottom.
const ROWS: [(LayerProperty, Property); 4] = [
    (LayerProperty::Position, Property::Position),
    (LayerProperty::Anchor, Property::Anchor),
    (LayerProperty::Scale, Property::Scale),
    (LayerProperty::Rotation, Property::Rotation),
];

/// What the section keeps between frames: whether it is open.
#[derive(Default)]
pub struct LayerPanel {
    pub open: bool,
}

impl LayerPanel {
    /// The section, at the foot of the column: the rows first when it is open, then the header
    /// that opens it. The header is last, so that it keeps its place and the rows open upward.
    pub fn show(&mut self, ui: &mut Ui, editor: &mut Editor) {
        // WHY: compact rows, so that the four of them and the header fit in the column of the
        // smallest window, under the preview.
        ui.spacing_mut().interact_size.y = DIAMOND + 2.0;
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.spacing_mut().button_padding = vec2(4.0, 2.0);
        if self.open {
            rows(ui, &mut editor.session);
        }
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.open, LayerText::Section.show())
                .clicked()
            {
                self.open = !self.open;
                // The rows come or go with the next frame.
                ui.ctx().request_repaint();
            }
            let session = &editor.session;
            if let Some(layer) = session.doc().layers().get(session.layer()) {
                let name = layer.name.clone();
                ui.add(
                    Label::new(RichText::new(LayerText::Current { name }.show()).weak()).truncate(),
                );
            }
        });
    }
}

/// A row per property, greyed on a locked layer.
fn rows(ui: &mut Ui, session: &mut Session) {
    let (layer, frame) = (session.layer(), session.frame());
    let Some(current) = session.doc().layers().get(layer) else {
        return;
    };
    let locked = current.locked;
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
                fields(ui, session, &motion, property, frame, label.id);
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
    let text = if animated {
        LayerText::Freeze(row)
    } else {
        LayerText::Animate(row)
    }
    .show()
    .to_string();
    let (rect, response) = ui.allocate_exact_size(vec2(DIAMOND, DIAMOND), Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text.clone()));
    let response = response.on_hover_text(text.clone());
    let color = if !enabled {
        theme::LINE
    } else if animated || response.hovered() {
        theme::BLUE
    } else {
        theme::DIM
    };
    let c = rect.center();
    let r = DIAMOND * 0.38;
    let points = vec![
        pos2(c.x, c.y - r),
        pos2(c.x + r, c.y),
        pos2(c.x, c.y + r),
        pos2(c.x - r, c.y),
    ];
    let fill = if keyed { color } else { Color32::TRANSPARENT };
    ui.painter()
        .add(Shape::convex_polygon(points, fill, Stroke::new(1.5, color)));
    if response.clicked() {
        // A locked layer is greyed, so this is not reached; the session refuses it anyway.
        let _ = session.set_animated(property, !animated);
    }
}

/// The fields of `property`: two for a point, one for a number.
fn fields(
    ui: &mut Ui,
    session: &mut Session,
    motion: &Motion,
    property: Property,
    frame: usize,
    name: egui::Id,
) {
    match motion.shown(property, frame) {
        Value::Point((x, y)) => {
            let (mut nx, mut ny) = (x, y);
            let rx = field(ui, &mut nx, CELLS, Some(LayerText::AxisX), "", name);
            let ry = field(ui, &mut ny, CELLS, Some(LayerText::AxisY), "", name);
            follow(session, &[rx, ry], property, Value::Point((nx, ny)));
        }
        Value::Number(n) => {
            let mut value = n;
            let (range, suffix) = match property {
                Property::Scale => (SCALE, LayerText::PercentSuffix.show().to_string()),
                _ => (ROTATION, LayerText::DegreesSuffix.show().to_string()),
            };
            let response = field(ui, &mut value, range, None, &suffix, name);
            follow(session, &[response], property, Value::Number(value));
        }
    }
}

/// One value field named after its row, with an optional axis as prefix and a suffix.
fn field(
    ui: &mut Ui,
    value: &mut i32,
    range: RangeInclusive<i32>,
    axis: Option<LayerText>,
    suffix: &str,
    name: egui::Id,
) -> Response {
    let mut drag = DragValue::new(value).range(range).suffix(suffix.to_owned());
    if let Some(axis) = axis {
        drag = drag.prefix(format!("{} ", axis.show()));
    }
    // WHY: a fixed width, so that a longer number never pushes the next field.
    ui.add_sized(vec2(FIELD_WIDTH, DIAMOND), drag)
        .labelled_by(name)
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
