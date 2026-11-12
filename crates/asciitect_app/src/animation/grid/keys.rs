//! ROLE: the tracks of the grid: a row per property of a layer's pose under the layer's own,
//! then one per animated setting of its live effects; a diamond per key, dragged along its row to
//! move the key, and the menu of a key: its curve (a number's only), delete, copy and paste.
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
use asciitect_core::effects::{Param, ParamValue};
use asciitect_core::{Document, Ease, Key, Property, TrackId, Value};
use asciitect_text::{KeyCurve, LayerProperty, LayerText, Phrase, TimelineText};

/// How much deeper than the layer's name the name of one of its tracks stands.
const TRACK_INDENT: f32 = 12.0;

/// A key being dragged along its track: the frame it is on now, and the drawing's revision
/// after its last move. A drag outlived by another change to the drawing (an undo) stops.
struct KeyDrag {
    layer: usize,
    track: TrackId,
    frame: usize,
    revision: u64,
}

/// The key copied with Copy key, for Paste key: a key of the pose with its property, or a key of
/// an effect's setting, each with its value and its curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum CopiedKey {
    Pose(Property, Key<Value>),
    Param(Key<ParamValue>),
}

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

/// A track, told apart from the others in the ids of the widgets of its row.
fn salt(track: TrackId) -> (usize, usize, usize) {
    match track {
        TrackId::Pose(property) => (0, property as usize, 0),
        TrackId::Param { effect, param } => (1, effect, param),
    }
}

/// The declaration of the setting a track of an effect follows, if `track` is one and `layer`
/// still has it.
fn setting(doc: &Document, layer: usize, track: TrackId) -> Option<&'static Param> {
    let TrackId::Param { effect, param } = track else {
        return None;
    };
    let live = doc.layers().get(layer)?.motion.effects.get(effect)?;
    live.effect.decl().params.get(param)
}

/// The names of the effect and of the setting a track of an effect follows.
fn effect_names(doc: &Document, layer: usize, track: TrackId) -> Option<(String, String)> {
    let TrackId::Param { effect, .. } = track else {
        return None;
    };
    let live = doc.layers().get(layer)?.motion.effects.get(effect)?;
    let param = setting(doc, layer, track)?;
    Some((live.effect.decl().name.to_string(), param.key().to_string()))
}

/// Whether the keys of `track` have curves: a property of the pose, or a number setting that
/// blends (not a held one).
fn has_curves(doc: &Document, layer: usize, track: TrackId) -> bool {
    match track {
        TrackId::Pose(_) => true,
        TrackId::Param { .. } => setting(doc, layer, track).is_some_and(|param| !param.is_held()),
    }
}

/// The curve of the key of `track` at `frame`, when it has one there.
fn key_ease(doc: &Document, layer: usize, track: TrackId, frame: usize) -> Option<Ease> {
    let motion = &doc.layers().get(layer)?.motion;
    match track {
        TrackId::Pose(property) => motion.key(property, frame).map(|key| key.ease),
        TrackId::Param { effect, param } => motion
            .effects
            .get(effect)?
            .key(param, frame)
            .map(|key| key.ease),
    }
}

/// The key of `track` at `frame`, as Copy key takes it.
fn copied(doc: &Document, layer: usize, track: TrackId, frame: usize) -> Option<CopiedKey> {
    let motion = &doc.layers().get(layer)?.motion;
    match track {
        TrackId::Pose(property) => motion
            .key(property, frame)
            .map(|key| CopiedKey::Pose(property, key)),
        TrackId::Param { effect, param } => motion
            .effects
            .get(effect)?
            .key(param, frame)
            .map(CopiedKey::Param),
    }
}

/// Whether `key` may be pasted on `track`: a key of the pose on a track of the pose (it lands
/// on its own property), a key of a setting on a setting of the same kind.
fn pastes_on(doc: &Document, layer: usize, track: TrackId, key: &CopiedKey) -> bool {
    match (key, track) {
        (CopiedKey::Pose(..), TrackId::Pose(_)) => true,
        (CopiedKey::Param(key), TrackId::Param { .. }) => {
            setting(doc, layer, track).is_some_and(|param| {
                std::mem::discriminant(&param.default_value()) == std::mem::discriminant(&key.value)
            })
        }
        _ => false,
    }
}

/// The accessible name of the cel of `track` at `frame`, or of its key when `key`.
fn cel_name(doc: &Document, layer: usize, track: TrackId, frame: usize, key: bool) -> String {
    let (layer, frame) = (layer + 1, frame + 1);
    match (track, effect_names(doc, layer - 1, track)) {
        (TrackId::Pose(property), _) if key => TimelineText::Key {
            layer,
            property: named(property),
            frame,
        }
        .to_string(),
        (TrackId::Pose(property), _) => TimelineText::TrackCel {
            layer,
            property: named(property),
            frame,
        }
        .to_string(),
        (_, Some((effect, param))) if key => TimelineText::EffectKey {
            layer,
            effect,
            param,
            frame,
        }
        .to_string(),
        (_, Some((effect, param))) => TimelineText::EffectTrackCel {
            layer,
            effect,
            param,
            frame,
        }
        .to_string(),
        // A track of an effect that is gone: its row goes with the next frame.
        (_, None) => String::new(),
    }
}

/// The name of the track of `track` of `layer`, in the column of the names, as deep as the
/// layer's name and a step further.
pub(super) fn track_name(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    layer: usize,
    track: TrackId,
) {
    cover(
        ui,
        rect,
        Id::new(("timeline-track-cover", layer, salt(track))),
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
    let doc = editor.session.doc();
    let (name, shown) = match (track, effect_names(doc, layer, track)) {
        (TrackId::Pose(property), _) => (
            TimelineText::Track {
                layer: layer + 1,
                property: named(property),
            }
            .to_string(),
            LayerText::Property(named(property)).show().to_string(),
        ),
        (_, Some((effect, param))) => (
            TimelineText::EffectTrack {
                layer: layer + 1,
                effect: effect.clone(),
                param: param.clone(),
            }
            .to_string(),
            TimelineText::EffectSetting { effect, param }.to_string(),
        ),
        (_, None) => (String::new(), String::new()),
    };
    let response = ui.interact(
        text,
        Id::new(("timeline-track", layer, salt(track))),
        Sense::click(),
    );
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &name));
    ui.painter().with_clip_rect(text).text(
        egui::pos2(text.left(), text.center().y),
        Align2::LEFT_CENTER,
        shown,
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

/// The cels of `track` of `layer` on `row`, among `columns`: a diamond on each frame that holds
/// a key.
pub(super) fn track(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    place: &Placement,
    row: usize,
    (layer, track): (usize, TrackId),
    columns: std::ops::Range<usize>,
) {
    for frame in columns {
        let ease = key_ease(editor.session.doc(), layer, track, frame);
        key_cel(
            ui,
            editor,
            panel,
            place.cel(row, frame),
            (layer, track, frame),
            ease,
        );
    }
}

/// One cel of a track, with its diamond when it holds a key (of curve `ease`), and what the
/// pointer does there: a click makes its frame current, a drag of the diamond moves the key, a
/// right click opens the menu of keys.
fn key_cel(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    (layer, track, frame): (usize, TrackId, usize),
    ease: Option<Ease>,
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
    // WHY: only a diamond takes drags: elsewhere a drag reaches the grid, which scrolls.
    let sense = if ease.is_some() && !locked {
        Sense::click_and_drag()
    } else {
        Sense::click()
    };
    let response = ui.interact(
        rect,
        Id::new(("timeline-key", layer, salt(track), frame)),
        sense,
    );
    let name = cel_name(session.doc(), layer, track, frame, ease.is_some());
    match ease {
        Some(ease) => {
            let curves = has_curves(session.doc(), layer, track);
            response.widget_info(|| {
                let mut info = WidgetInfo::selected(WidgetType::Button, true, current, &name);
                info.current_text_value = curve(ease)
                    .filter(|_| curves)
                    .map(|curve| TimelineText::Curve(curve).to_string());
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
    if ease.is_some() && response.drag_started_by(PointerButton::Primary) {
        panel.playback.stop();
        commit_rename(editor, panel);
        editor.session.begin_motion_edit();
        panel.grid.key_edit = true;
        let revision = editor.session.revision();
        DragAndDrop::set_payload(
            ui.ctx(),
            KeyDrag {
                layer,
                track,
                frame,
                revision,
            },
        );
    }
    response.context_menu(|ui| key_menu(ui, editor, panel, (layer, track, frame), ease));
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
    let last = session.doc().frames().len() - 1;
    // WHY: where the key lands, by the rule the session follows: next to a key in the way.
    let landed = match drag.track {
        TrackId::Pose(property) => (*layer.motion).clone().move_key(property, drag.frame, to),
        TrackId::Param { effect, param } => layer
            .motion
            .effects
            .get(effect)
            .and_then(|live| live.params.get(param))
            .and_then(|track| track.clone().move_key(drag.frame, to.min(last))),
    }
    .unwrap_or(drag.frame);
    let moved = match drag.track {
        TrackId::Pose(property) => session.move_key(drag.layer, property, drag.frame, to),
        TrackId::Param { effect, param } => {
            session.move_effect_key(drag.layer, effect, param, drag.frame, to)
        }
    };
    if moved.is_err() {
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

/// The menu of a cel of a track: the curves of its key, the one it has checked (a number's
/// only: any other setting holds its value until the next key), then Delete key, Copy key and
/// Paste key; each greyed when there is nothing to act on or the layer is locked. Paste key puts
/// a copied key of the pose on its own property, a copied key of a setting on the setting
/// clicked, of the same kind, at the frame clicked.
fn key_menu(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    (layer, track, frame): (usize, TrackId, usize),
    ease: Option<Ease>,
) {
    let doc = editor.session.doc();
    let open = !doc.locked_in(layer);
    if has_curves(doc, layer, track) {
        for (preset, curve) in Ease::PRESETS.into_iter().zip(KeyCurve::ALL) {
            let checked = ease == Some(preset);
            let entry = egui::Button::new(TimelineText::Curve(curve).show()).selected(checked);
            if ui.add_enabled(open && ease.is_some(), entry).clicked() {
                panel.playback.stop();
                // A locked layer greys the entry; the session refuses it anyway.
                let _ = match track {
                    TrackId::Pose(property) => {
                        editor.session.set_ease(layer, property, frame, preset)
                    }
                    TrackId::Param { effect, param } => editor
                        .session
                        .set_effect_ease(layer, effect, param, frame, preset),
                };
                ui.close();
            }
        }
        ui.separator();
    }
    let delete = egui::Button::new(TimelineText::DeleteKey.show());
    if ui.add_enabled(open && ease.is_some(), delete).clicked() {
        panel.playback.stop();
        let _ = match track {
            TrackId::Pose(property) => editor.session.delete_key(layer, property, frame),
            TrackId::Param { effect, param } => editor
                .session
                .delete_effect_key(layer, effect, param, frame),
        };
        ui.close();
    }
    let copy = egui::Button::new(TimelineText::CopyKey.show());
    if ui.add_enabled(ease.is_some(), copy).clicked() {
        panel.grid.copied = copied(editor.session.doc(), layer, track, frame);
        ui.close();
    }
    let pastes = panel
        .grid
        .copied
        .is_some_and(|key| pastes_on(editor.session.doc(), layer, track, &key));
    let paste = egui::Button::new(TimelineText::PasteKey.show());
    if ui.add_enabled(open && pastes, paste).clicked() {
        panel.playback.stop();
        // The right click made this layer and this frame current, where the key goes.
        let _ = match (panel.grid.copied, track) {
            (Some(CopiedKey::Pose(property, key)), _) => editor.session.paste_key(property, key),
            (Some(CopiedKey::Param(key)), TrackId::Param { effect, param }) => {
                editor.session.paste_effect_key(effect, param, key)
            }
            _ => Ok(()),
        };
        ui.close();
    }
}
