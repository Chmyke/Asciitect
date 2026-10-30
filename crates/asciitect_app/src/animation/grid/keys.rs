//! ROLE: the tracks of the grid: a row per property of a layer's pose under the layer's own,
//! a diamond per key, dragged along its row to move the key, and the menu of a key: its curve,
//! delete, copy and paste.
//! WHY: apart from the grid's layout, which it only reads; every change goes through the
//! session, which refuses a locked layer and records a whole drag as one undo step.

use eframe::egui::{
    self, Align2, DragAndDrop, Id, PointerButton, Pos2, Rect, Sense, Stroke, TextStyle, Ui,
    WidgetInfo, WidgetType, vec2,
};

use super::blocks::column_under;
use super::{
    AnimationPanel, DIMMED_ALPHA, FrameSelection, LINE_FAINT, NAME_LEFT, NAMES_WIDTH, Placement,
    alone_shown, commit_rename, cover, dimmed, hover_outline, scroll_at_edge,
};
use crate::editor::Editor;
use crate::layer_panel::{DIAMOND, paint_diamond};
use crate::theme;
use asciitect_core::{Ease, Key, Property, Value};
use asciitect_text::{KeyCurve, LayerProperty, LayerText, Phrase, TimelineText};

/// How much deeper than the layer's name the name of one of its tracks stands.
const TRACK_INDENT: f32 = 12.0;

/// A key being dragged along its track: the frame it is on now, and the drawing's revision
/// after its last move. A drag outlived by another change to the drawing (an undo) stops.
struct KeyDrag {
    layer: usize,
    property: Property,
    frame: usize,
    revision: u64,
}

/// The key copied with Copy key, for Paste key: its property, its value and its curve.
pub(super) type CopiedKey = (Property, Key<Value>);

/// The name the texts give `property`.
fn named(property: Property) -> LayerProperty {
    match property {
        Property::Position => LayerProperty::Position,
        Property::Anchor => LayerProperty::Anchor,
        Property::Scale => LayerProperty::Scale,
        Property::Rotation => LayerProperty::Rotation,
        Property::Opacity => LayerProperty::Opacity,
    }
}

/// The name of `ease`, one of the curves a key offers.
fn curve(ease: Ease) -> Option<KeyCurve> {
    Ease::PRESETS
        .into_iter()
        .zip(KeyCurve::ALL)
        .find_map(|(preset, curve)| (preset == ease).then_some(curve))
}

/// The name of the track of `property` of `layer`, in the column of the names, as deep as the
/// layer's name and a step further.
pub(super) fn track_name(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    layer: usize,
    property: Property,
) {
    cover(
        ui,
        rect,
        Id::new(("timeline-track-cover", layer, property as usize)),
    );
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::BG);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, LINE_FAINT),
    );
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, theme::LINE),
    );
    let text = Rect::from_x_y_ranges(
        rect.left() + NAME_LEFT + TRACK_INDENT..=rect.right() - 6.0,
        rect.y_range(),
    );
    let name = TimelineText::Track {
        layer: layer + 1,
        property: named(property),
    }
    .to_string();
    let response = ui.interact(
        text,
        Id::new(("timeline-track", layer, property as usize)),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &name));
    ui.painter().with_clip_rect(text).text(
        egui::pos2(text.left(), text.center().y),
        Align2::LEFT_CENTER,
        LayerText::Property(named(property)).show(),
        TextStyle::Body.resolve(ui.style()),
        theme::DIM,
    );
    if response.clicked() {
        panel.playback.stop();
        commit_rename(editor, panel);
        editor.session.set_layer(layer);
    }
    if dimmed(alone_shown(&editor.session), layer) {
        ui.painter()
            .rect_filled(rect, 0.0, theme::BG.gamma_multiply(DIMMED_ALPHA));
    }
}

/// The cels of the track of `property` of `layer` on `row`, among `columns`: a diamond on each
/// frame that holds a key.
pub(super) fn track(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    place: &Placement,
    row: usize,
    (layer, property): (usize, Property),
    columns: std::ops::Range<usize>,
) {
    for frame in columns {
        let key = editor.session.doc().layers()[layer]
            .motion
            .key(property, frame);
        key_cel(
            ui,
            editor,
            panel,
            place.cel(row, frame),
            (layer, property, frame),
            key,
        );
    }
}

/// One cel of a track, with its diamond when `key` is there, and what the pointer does there:
/// a click makes its frame current, a drag of the diamond moves the key, a right click opens
/// the menu of keys.
fn key_cel(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    (layer, property, frame): (usize, Property, usize),
    key: Option<Key<Value>>,
) {
    let session = &editor.session;
    let current = session.frame() == frame;
    let properties = &session.doc().layers()[layer];
    let (visible, locked) = (properties.visible, properties.locked);
    let painter = ui.painter();
    if current {
        painter.rect_filled(rect, 0.0, theme::CARD2);
    }
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, LINE_FAINT),
    );
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, LINE_FAINT),
    );
    let (number, named) = (layer + 1, named(property));
    // WHY: only a diamond takes drags: elsewhere a drag reaches the grid, which scrolls.
    let sense = if key.is_some() && !locked {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let response = ui.interact(
        rect,
        Id::new(("timeline-key", layer, property as usize, frame)),
        sense,
    );
    match key {
        Some(key) => {
            let name = TimelineText::Key {
                layer: number,
                property: named,
                frame: frame + 1,
            }
            .to_string();
            response.widget_info(|| {
                let mut info = WidgetInfo::selected(WidgetType::Button, true, current, &name);
                info.current_text_value =
                    curve(key.ease).map(|curve| TimelineText::Curve(curve).to_string());
                info
            });
            let color = if locked {
                theme::DIM
            } else if response.hovered() {
                theme::BLUE
            } else if visible {
                theme::TEXT
            } else {
                theme::DIM
            };
            let diamond = Rect::from_center_size(rect.center(), egui::Vec2::splat(DIAMOND));
            paint_diamond(ui.painter(), diamond, current, color);
        }
        None => {
            let name = TimelineText::TrackCel {
                layer: number,
                property: named,
                frame: frame + 1,
            }
            .to_string();
            response.widget_info(|| {
                WidgetInfo::selected(WidgetType::SelectableLabel, true, current, &name)
            });
        }
    }
    if response.hovered() {
        hover_outline(ui, rect);
    }
    if response.clicked() || response.secondary_clicked() {
        panel.playback.stop();
        commit_rename(editor, panel);
        panel.selection = FrameSelection::single();
        editor.session.set_layer(layer);
        editor.session.set_frame(frame);
    }
    if key.is_some() && response.drag_started_by(PointerButton::Primary) {
        panel.playback.stop();
        commit_rename(editor, panel);
        editor.session.begin_motion_edit();
        panel.grid.key_edit = true;
        let revision = editor.session.revision();
        DragAndDrop::set_payload(
            ui.ctx(),
            KeyDrag {
                layer,
                property,
                frame,
                revision,
            },
        );
    }
    response.context_menu(|ui| key_menu(ui, editor, panel, (layer, property, frame), key));
}

/// The drag of a key under way, if any, at `pointer`: the key follows the column under it,
/// stopping next to the key it would reach, and stays put while the pointer is off the columns.
pub(super) fn drop(ui: &Ui, editor: &mut Editor, place: &Placement, pointer: Pos2) {
    let ctx = ui.ctx().clone();
    let Some(drag) = DragAndDrop::payload::<KeyDrag>(&ctx) else {
        return;
    };
    if drag.revision != editor.session.revision() {
        DragAndDrop::clear_payload(&ctx);
        return;
    }
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    let view = place.view();
    let cels = view.x_range();
    let cels = egui::Rangef::new(cels.min + NAMES_WIDTH, cels.max);
    // Over the names or past the view, the pointer is over no column the key could land on.
    if !cels.contains(pointer.x) {
        return;
    }
    scroll_at_edge(ui, pointer.x, cels, vec2(1.0, 0.0));
    let to = column_under(place, pointer.x);
    if to == drag.frame {
        return;
    }
    let session = &mut editor.session;
    let Some(layer) = session.doc().layers().get(drag.layer) else {
        return;
    };
    // WHY: where the key lands, by the rule the session follows: next to a key in the way.
    let landed = (*layer.motion)
        .clone()
        .move_key(drag.property, drag.frame, to)
        .unwrap_or(drag.frame);
    if session
        .move_key(drag.layer, drag.property, drag.frame, to)
        .is_err()
    {
        DragAndDrop::clear_payload(&ctx);
        return;
    }
    let revision = session.revision();
    DragAndDrop::set_payload(
        &ctx,
        KeyDrag {
            frame: landed,
            revision,
            ..*drag
        },
    );
}

/// Closes the drag of a key on release, or when Esc dropped it: it undoes as one step.
pub(super) fn close_drag(ui: &Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let ctx = ui.ctx();
    if panel.grid.key_edit
        && (!DragAndDrop::has_payload_of_type::<KeyDrag>(ctx)
            || ctx.input(|i| i.pointer.any_released()))
    {
        editor.session.finish_motion_edit();
        panel.grid.key_edit = false;
    }
}

/// The menu of a cel of a track: the curves of its key, the one it has checked, then Delete
/// key, Copy key and Paste key; each greyed when there is nothing to act on or the layer is
/// locked. Paste key puts the copied key on its own property, at the frame clicked.
fn key_menu(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    (layer, property, frame): (usize, Property, usize),
    key: Option<Key<Value>>,
) {
    let open = !editor.session.doc().layers()[layer].locked;
    for (ease, curve) in Ease::PRESETS.into_iter().zip(KeyCurve::ALL) {
        let checked = key.is_some_and(|key| key.ease == ease);
        let entry = egui::Button::new(TimelineText::Curve(curve).show()).selected(checked);
        if ui.add_enabled(open && key.is_some(), entry).clicked() {
            panel.playback.stop();
            // A locked layer greys the entry; the session refuses it anyway.
            let _ = editor.session.set_ease(layer, property, frame, ease);
            ui.close();
        }
    }
    ui.separator();
    let delete = egui::Button::new(TimelineText::DeleteKey.show());
    if ui.add_enabled(open && key.is_some(), delete).clicked() {
        panel.playback.stop();
        let _ = editor.session.delete_key(layer, property, frame);
        ui.close();
    }
    let copy = egui::Button::new(TimelineText::CopyKey.show());
    if ui.add_enabled(key.is_some(), copy).clicked() {
        panel.grid.copied = key.map(|key| (property, key));
        ui.close();
    }
    let paste = egui::Button::new(TimelineText::PasteKey.show());
    if ui
        .add_enabled(open && panel.grid.copied.is_some(), paste)
        .clicked()
    {
        if let Some((property, key)) = panel.grid.copied {
            panel.playback.stop();
            // The right click made this layer and this frame current, where the key goes.
            let _ = editor.session.paste_key(property, key);
        }
        ui.close();
    }
}
