//! The grid of the timeline: the layers down the left, the frames along the top, a cel where
//! they cross, marked when it holds a drawing; a drawing held over several frames shows as a
//! bar, whose edges pull and whose middle drags. It builds only what is in view, so a long
//! animation costs no more to show than a short one; the names and the frame numbers stay in
//! place while the cels scroll under them.
use eframe::egui::text::TextWrapping;
use std::ops::RangeInclusive;

use eframe::egui::{
    self, Align, Align2, Color32, DragAndDrop, Id, Key, LayerId, Layout, Order, PointerButton,
    Rect, Response, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2,
    WidgetInfo, WidgetText, WidgetType, vec2,
};

use super::selection::FrameSelection;
use super::{AnimationPanel, transport};
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::theme;
use asciitect_core::{Grid, Session, Span};
use asciitect_text::{Phrase, TimelineText};

/// Width of the column of layers, in points: the room of the names, 240, and that of the three
/// switches, the eye, the padlock and the solo, each `TOGGLE_SIZE` wide with 2 between.
const NAMES_WIDTH: f32 = 240.0 + TOGGLE_SIZE + 2.0;

/// Height of the row of frame numbers, each over its duration.
const HEADER_HEIGHT: f32 = 40.0;

/// Height of the row of a layer.
const ROW_HEIGHT: f32 = 30.0;

/// Side of the eye and the padlock of a layer.
const TOGGLE_SIZE: f32 = 24.0;

/// The longest frame number a column shows whole, and the longest duration, in milliseconds:
/// a longer one is cut rather than widening the column.
const LONGEST_NUMBER: &str = "9999";
const LONGEST_DURATION: &str = "99999";

/// Room between a column's edges and its texts.
const COLUMN_PADDING: f32 = 6.0;

/// The tint of the frames of a run picked with Shift, other than the current one.
const PICKED: Color32 = Color32::from_rgba_premultiplied(9, 17, 26, 26);

/// The tint of the number of the current frame.
const CURRENT_HEADER: Color32 = Color32::from_rgba_premultiplied(14, 27, 41, 41);

/// The current cel: where the current frame's column and the current layer's row cross.
const CURRENT_BOTH: Color32 = Color32::from_rgb(36, 46, 60);

/// How near an edge of the view a drag makes the grid scroll, in points.
const EDGE: f32 = 24.0;

/// How far the grid scrolls at each frame of the screen while a drag is at its edge.
const EDGE_STEP: f32 = 8.0;

/// Frames being dragged by their numbers: one, or the run they belong to, and the drawing's
/// revision when the drag started: a drag outlived by a change to the drawing (an undo) lands
/// nowhere.
struct FrameDrag {
    frames: RangeInclusive<usize>,
    revision: u64,
}

/// A layer being dragged by its name, with the drawing's revision as for `FrameDrag`.
struct LayerDrag {
    layer: usize,
    revision: u64,
}

/// A side of a block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// A block being dragged in the grid, with the drawing's revision as for `FrameDrag`.
enum BlockDrag {
    /// One edge, pulled live: `fixed` is the frame at the other end, which the block keeps; the
    /// revision follows each change the pull makes.
    Edge {
        layer: usize,
        fixed: usize,
        side: Side,
        revision: u64,
    },
    /// The whole drawing, moved where it is let go, or copied there with Alt; `grab` is how
    /// far into the block it was taken.
    Move {
        layer: usize,
        block: Span,
        grab: usize,
        revision: u64,
    },
}

/// What the grid keeps from one frame of the screen to the next.
#[derive(Default)]
pub struct GridState {
    rename: Option<Rename>,
    /// Whether a pulled edge has opened a run of block changes, which the release closes.
    block_edit: bool,
    /// The current frame when the grid was last shown: another one now means it changed from
    /// elsewhere (a button, playback, an undo), and the grid brings it into view.
    seen_frame: Option<usize>,
    /// Where the grid was scrolled to when last shown, and the size of its view.
    offset: Vec2,
    view: Vec2,
}

/// A layer's name being typed, in place of its name.
struct Rename {
    layer: usize,
    /// The layer count and the layer's name when the field opened: a change of either (an
    /// undo, a layer moved) closes the field, so a name never lands on another layer.
    layers: usize,
    original: String,
    name: String,
    /// Whether the field has been given the keyboard yet.
    focused: bool,
}

/// Where the grid sits on screen this frame, and which part of it is in view.
struct Placement {
    /// The screen position of the grid's top left corner, scrolled.
    origin: egui::Pos2,
    /// The part of the grid in view, in the grid's own coordinates.
    viewport: Rect,
    column: f32,
    frames: usize,
    layers: usize,
}

impl Placement {
    /// The frames whose columns are in view, if any.
    fn columns(&self) -> std::ops::Range<usize> {
        let first = (self.viewport.min.x / self.column).floor().max(0.0) as usize;
        let last = ((self.viewport.max.x - NAMES_WIDTH) / self.column)
            .ceil()
            .max(0.0) as usize;
        first.min(self.frames)..last.min(self.frames)
    }

    /// The rows in view, the top one first; row `r` shows layer `layers - 1 - r`.
    fn rows(&self) -> std::ops::Range<usize> {
        let first = (self.viewport.min.y / ROW_HEIGHT).floor().max(0.0) as usize;
        let last = ((self.viewport.max.y - HEADER_HEIGHT) / ROW_HEIGHT)
            .ceil()
            .max(0.0) as usize;
        first.min(self.layers)..last.min(self.layers)
    }

    fn cel(&self, row: usize, frame: usize) -> Rect {
        Rect::from_min_size(
            self.origin
                + vec2(
                    NAMES_WIDTH + frame as f32 * self.column,
                    HEADER_HEIGHT + row as f32 * ROW_HEIGHT,
                ),
            vec2(self.column, ROW_HEIGHT),
        )
    }

    /// The name of the layer of `row`, held at the left edge of the view.
    fn name(&self, row: usize) -> Rect {
        Rect::from_min_size(
            self.origin + vec2(self.viewport.min.x, HEADER_HEIGHT + row as f32 * ROW_HEIGHT),
            vec2(NAMES_WIDTH, ROW_HEIGHT),
        )
    }

    /// The number of `frame`, held at the top edge of the view.
    fn header(&self, frame: usize) -> Rect {
        Rect::from_min_size(
            self.origin
                + vec2(
                    NAMES_WIDTH + frame as f32 * self.column,
                    self.viewport.min.y,
                ),
            vec2(self.column, HEADER_HEIGHT),
        )
    }

    /// The corner above the names, held at the top left of the view.
    fn corner(&self) -> Rect {
        Rect::from_min_size(
            self.origin + self.viewport.min.to_vec2(),
            vec2(NAMES_WIDTH, HEADER_HEIGHT),
        )
    }

    /// The whole view on screen.
    fn view(&self) -> Rect {
        self.viewport.translate(self.origin.to_vec2())
    }
}

/// Shows the grid in the rest of `ui`.
pub(super) fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let session = &editor.session;
    let frames = session.doc().frames().len();
    let layers = session.doc().layers().len();
    if panel
        .grid
        .rename
        .as_ref()
        .is_some_and(|rename| !rename.holds(session.doc().layers()))
    {
        panel.grid.rename = None;
    }
    let column = column_width(ui);
    let size = vec2(
        NAMES_WIDTH + frames as f32 * column,
        HEADER_HEIGHT + layers as f32 * ROW_HEIGHT,
    );
    let mut area = egui::ScrollArea::both()
        .id_salt("timeline-cels")
        .auto_shrink([false, false]);
    if let Some(x) = scroll_to_show(&panel.grid, session.frame(), column) {
        area = area.horizontal_scroll_offset(x);
    }
    let plain = ui.style().clone();
    let output = ui
        .scope(|ui| {
            theme::lane_scroll_bar(ui);
            area.show_viewport(ui, |ui, viewport| {
                ui.set_style(plain.clone());
                ui.set_min_size(size);
                let place = Placement {
                    origin: ui.max_rect().min,
                    viewport,
                    column,
                    frames,
                    layers,
                };
                cels(ui, editor, panel, &place);
                names(ui, editor, panel, &place);
                headers(ui, editor, panel, &place);
                corner(ui, editor, panel, &place);
                drops(ui, editor, panel, &place);
            })
        })
        .inner;
    // The release, or Esc, which drops the drag, closes the pull: it undoes as one step.
    let ctx = ui.ctx();
    if panel.grid.block_edit
        && (!DragAndDrop::has_payload_of_type::<BlockDrag>(ctx)
            || ctx.input(|i| i.pointer.any_released()))
    {
        editor.session.finish_block_edit();
        panel.grid.block_edit = false;
    }
    panel.grid.offset = output.state.offset;
    panel.grid.view = output.inner_rect.size();
    panel.grid.seen_frame = Some(editor.session.frame());
}

/// The horizontal scroll that shows `current`'s column, when it became current from
/// elsewhere and is out of view; `None` leaves the scroll to the person.
fn scroll_to_show(grid: &GridState, current: usize, column: f32) -> Option<f32> {
    if grid.seen_frame? == current || grid.view.x <= NAMES_WIDTH {
        return None;
    }
    let left = NAMES_WIDTH + current as f32 * column;
    if left < grid.offset.x + NAMES_WIDTH {
        Some(left - NAMES_WIDTH)
    } else if left + column > grid.offset.x + grid.view.x {
        Some(left + column - grid.view.x)
    } else {
        None
    }
}

/// The width of every frame column: its number and its duration, whole up to the longest.
fn column_width(ui: &Ui) -> f32 {
    let width = |text: &str, style: TextStyle| {
        WidgetText::from(text)
            .into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, style)
            .size()
            .x
    };
    (width(LONGEST_NUMBER, TextStyle::Body).max(width(LONGEST_DURATION, TextStyle::Small))
        + 2.0 * COLUMN_PADDING)
        .ceil()
}

/// The frames the timeline acts on now.
fn picked(editor: &Editor, selection: &FrameSelection) -> std::ops::RangeInclusive<usize> {
    let session = &editor.session;
    selection.frames(
        session.frame(),
        session.frames_revision(),
        session.doc().frames().len(),
    )
}

fn cels(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let picked = picked(editor, &panel.selection);
    let columns = place.columns();
    for row in place.rows() {
        let layer = place.layers - 1 - row;
        // WHY: the bars span several cels, so every cel of the row is filled before them and
        // marked after them; each block is looked up once, not once per cel.
        let blocks = blocks_in(&editor.session, layer, columns.clone());
        for f in columns.clone() {
            cel_ground(ui, editor, &picked, place.cel(row, f), layer, f);
        }
        let visible = editor.session.doc().layers()[layer].visible;
        let fade = if visible { 0.35 } else { 0.2 };
        for block in blocks.iter().filter(|block| block.len > 1) {
            let (first, last) = shown_part(*block, &columns);
            let bar = Rect::from_min_max(place.cel(row, first).min, place.cel(row, last).max)
                .shrink2(vec2(0.0, BAR_INSET));
            ui.painter()
                .rect_filled(bar, 4.0, theme::DIM.gamma_multiply(fade));
        }
        for block in blocks {
            let (first, last) = shown_part(block, &columns);
            for f in first..=last {
                cel(ui, editor, panel, place.cel(row, f), layer, f, block);
            }
        }
    }
}

/// How far a bar stands in from the top and the bottom of its row.
const BAR_INSET: f32 = 6.0;

/// How near the left or right edge of a block the pointer takes that edge, in points.
const EDGE_ZONE: f32 = 5.0;

/// The blocks of `layer` that cover `columns`, in frame order.
fn blocks_in(session: &Session, layer: usize, columns: std::ops::Range<usize>) -> Vec<Span> {
    let mut blocks = Vec::new();
    let mut frame = columns.start;
    while frame < columns.end {
        let Some(block) = session.block(layer, frame) else {
            break;
        };
        blocks.push(block);
        frame = block.end() + 1;
    }
    blocks
}

/// The first and the last frame of `block` among `columns`, which it meets.
fn shown_part(block: Span, columns: &std::ops::Range<usize>) -> (usize, usize) {
    (
        block.start.max(columns.start),
        block.end().min(columns.end - 1),
    )
}

/// The ground of the cel of `layer` and `frame`: the tint of the current and picked ones, the
/// lines between the cels.
fn cel_ground(
    ui: &Ui,
    editor: &Editor,
    picked: &RangeInclusive<usize>,
    rect: Rect,
    layer: usize,
    frame: usize,
) {
    let session = &editor.session;
    let current_layer = session.layer() == layer;
    let current_frame = session.frame() == frame;
    let fill = match (current_layer, current_frame) {
        (true, true) => Some(CURRENT_BOTH),
        (true, false) | (false, true) => Some(theme::CARD2),
        (false, false) => picked.contains(&frame).then_some(PICKED),
    };
    let painter = ui.painter();
    if let Some(fill) = fill {
        painter.rect_filled(rect, 0.0, fill);
    }
    if picked.contains(&frame) && !current_frame && current_layer {
        painter.rect_filled(rect, 0.0, PICKED);
    }
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme::LINE),
    );
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, LINE_FAINT),
    );
}

/// The mark of the cel of `layer` and `frame` in `block`, and what the pointer does there: a
/// click picks it, a drag near an edge of the block pulls that edge, a drag elsewhere on a
/// drawing moves it, a right click opens the menu of the block.
fn cel(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    layer: usize,
    frame: usize,
    block: Span,
) {
    let session = &editor.session;
    let current_layer = session.layer() == layer;
    let current_frame = session.frame() == frame;
    let properties = &session.doc().layers()[layer];
    let (visible, locked) = (properties.visible, properties.locked);
    let drawn = session
        .doc()
        .cel(layer, frame)
        .is_some_and(|cel| !cel.is_blank());
    let painter = ui.painter();
    // The other frames of a block hold the same drawing: only its first one is marked.
    if frame == block.start {
        let center = rect.center();
        if drawn {
            let color = if visible {
                theme::TEXT
            } else {
                theme::DIM.gamma_multiply(0.5)
            };
            painter.circle_filled(center, 4.5, color);
        } else {
            let fade = if visible { 0.7 } else { 0.35 };
            painter.circle_stroke(
                center,
                4.5,
                Stroke::new(1.5, theme::DIM.gamma_multiply(fade)),
            );
        }
    }
    if current_layer && current_frame {
        painter.rect_stroke(
            rect.shrink2(vec2(4.0, 3.0)),
            4.0,
            Stroke::new(2.0, theme::BLUE),
            StrokeKind::Inside,
        );
    }
    let name = TimelineText::CelName {
        layer: layer + 1,
        frame: frame + 1,
    }
    .to_string();
    let response = ui.interact(
        rect,
        Id::new(("timeline-cel", layer, frame)),
        Sense::click_and_drag(),
    );
    response.widget_info(|| {
        let mut info = WidgetInfo::selected(
            WidgetType::SelectableLabel,
            true,
            current_layer && current_frame,
            &name,
        );
        let value = if block.len > 1 {
            TimelineText::CelHeld {
                from: block.start + 1,
                to: block.end() + 1,
            }
        } else if drawn {
            TimelineText::CelDrawn
        } else {
            TimelineText::CelEmpty
        };
        info.current_text_value = Some(value.to_string());
        info
    });
    // An empty frame of its own has no edge to pull: every empty cel would have two.
    let pullable = !locked && (drawn || block.len > 1);
    let edge = |x: f32| pullable.then(|| edge_at(x, rect, frame, block)).flatten();
    if response.hovered() {
        hover_outline(ui, rect);
        if response.hover_pos().and_then(|pos| edge(pos.x)).is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
    }
    if response.clicked() || response.secondary_clicked() {
        panel.playback.stop();
        commit_rename(editor, panel);
        panel.selection = FrameSelection::single();
        editor.session.set_layer(layer);
        editor.session.set_frame(frame);
    }
    if response.drag_started_by(PointerButton::Primary) {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .unwrap_or(rect.center());
        let revision = editor.session.revision();
        let drag = match edge(origin.x) {
            Some(Side::Right) => Some(BlockDrag::Edge {
                layer,
                fixed: block.start,
                side: Side::Right,
                revision,
            }),
            Some(Side::Left) => Some(BlockDrag::Edge {
                layer,
                fixed: block.end(),
                side: Side::Left,
                revision,
            }),
            None => (drawn && !locked).then_some(BlockDrag::Move {
                layer,
                block,
                grab: frame - block.start,
                revision,
            }),
        };
        if let Some(drag) = drag {
            panel.playback.stop();
            commit_rename(editor, panel);
            DragAndDrop::set_payload(ui.ctx(), drag);
        }
    }
    response.context_menu(|ui| cel_menu(ui, editor, panel, layer, frame));
}

/// The edge of `block` that `x` is near, in the cel `rect` of `frame`; only the cels at the
/// ends of a block have one.
fn edge_at(x: f32, rect: Rect, frame: usize, block: Span) -> Option<Side> {
    if frame == block.end() && x >= rect.right() - EDGE_ZONE {
        Some(Side::Right)
    } else if frame == block.start && x <= rect.left() + EDGE_ZONE {
        Some(Side::Left)
    } else {
        None
    }
}

/// The lines between the columns, fainter than those between the rows.
const LINE_FAINT: Color32 = Color32::from_rgba_premultiplied(22, 26, 31, 140);

fn names(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    // A field whose row scrolled out of view is not built, so it loses the keyboard: it keeps
    // what was typed and closes, as on a click elsewhere, rather than coming back without a
    // cursor.
    if panel
        .grid
        .rename
        .as_ref()
        .is_some_and(|rename| !place.rows().contains(&(place.layers - 1 - rename.layer)))
    {
        panel.playback.stop();
        commit_rename(editor, panel);
    }
    for row in place.rows() {
        let layer = place.layers - 1 - row;
        let rect = place.name(row);
        cover(ui, rect, Id::new(("timeline-row-cover", row)));
        let session = &editor.session;
        let current = session.layer() == layer;
        let properties = session.doc().layers()[layer].clone();
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, if current { theme::CARD2 } else { theme::BG });
        painter.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            Stroke::new(1.0, theme::LINE),
        );
        painter.vline(
            rect.right() - 0.5,
            rect.y_range(),
            Stroke::new(1.0, theme::LINE),
        );
        let toggle = |i: f32| {
            Rect::from_center_size(
                egui::pos2(
                    rect.left() + 6.0 + TOGGLE_SIZE / 2.0 + i * (TOGGLE_SIZE + 2.0),
                    rect.center().y,
                ),
                Vec2::splat(TOGGLE_SIZE),
            )
        };
        let (eye, lock, solo) = (toggle(0.0), toggle(1.0), toggle(2.0));
        let number = layer + 1;
        let shown = layer_toggle(
            ui,
            eye,
            if properties.visible {
                (Face::Icon(Icon::Eye), theme::TEXT)
            } else {
                (Face::Icon(Icon::EyeClosed), theme::DIM)
            },
            &TimelineText::LayerVisible { number }.show(),
            &if properties.visible {
                TimelineText::HideLayer
            } else {
                TimelineText::ShowLayer
            }
            .show(),
            properties.visible,
        );
        let held = layer_toggle(
            ui,
            lock,
            if properties.locked {
                (Face::Icon(Icon::Lock), theme::TEXT)
            } else {
                (Face::Icon(Icon::Unlock), theme::DIM.gamma_multiply(0.4))
            },
            &TimelineText::LayerLocked { number }.show(),
            &if properties.locked {
                TimelineText::UnlockLayer
            } else {
                TimelineText::LockLayer
            }
            .show(),
            properties.locked,
        );
        let alone = editor.session.solo() == Some(layer);
        let solo = layer_toggle(
            ui,
            solo,
            (
                Face::Letter(TimelineText::SoloMark.show()),
                if alone {
                    theme::BLUE
                } else {
                    theme::DIM.gamma_multiply(0.4)
                },
            ),
            &TimelineText::LayerSolo { number }.show(),
            &if alone {
                TimelineText::UnsoloLayer
            } else {
                TimelineText::SoloLayer
            }
            .show(),
            alone,
        );
        if solo.clicked() {
            // A way of looking at the drawing: a playback goes on, showing the layer alone.
            commit_rename(editor, panel);
            editor.session.toggle_solo(layer);
        } else if shown.clicked() || held.clicked() {
            let mut changed = properties.clone();
            if shown.clicked() {
                changed.visible = !changed.visible;
            } else {
                changed.locked = !changed.locked;
            }
            panel.playback.stop();
            editor.session.update_layer_at(layer, changed);
        }
        let name_rect =
            Rect::from_x_y_ranges(solo.rect.right() + 8.0..=rect.right() - 6.0, rect.y_range());
        if panel
            .grid
            .rename
            .as_ref()
            .is_some_and(|rename| rename.layer == layer)
        {
            name_field(ui, editor, panel, name_rect);
        } else {
            layer_name(ui, editor, panel, name_rect, layer, &properties, current);
        }
        if dimmed(editor.session.solo(), layer) {
            ui.painter()
                .rect_filled(rect, 0.0, theme::BG.gamma_multiply(DIMMED_ALPHA));
        }
    }
}

/// Whether the row of `layer` is dimmed: another layer is in `solo`, so this one is not shown.
fn dimmed(solo: Option<usize>, layer: usize) -> bool {
    solo.is_some_and(|solo| solo != layer)
}

/// How much of the row's own color the dimming of a row hides, from 0 to 1.
const DIMMED_ALPHA: f32 = 0.55;

/// What a switch of a layer shows.
enum Face {
    Icon(Icon),
    /// A letter, as the solo has.
    Letter(std::borrow::Cow<'static, str>),
}

/// The eye, the padlock or the solo of a layer: a switch drawn as `face` in its `color`.
fn layer_toggle(
    ui: &Ui,
    rect: Rect,
    (face, color): (Face, Color32),
    name: &str,
    tip: &str,
    on: bool,
) -> Response {
    let response = ui
        .interact(rect, Id::new(("timeline-toggle", name)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, name));
    let color = if response.hovered() {
        ui.painter().rect_filled(rect, 4.0, theme::CARD2);
        theme::BLUE
    } else {
        color
    };
    match face {
        Face::Icon(icon) => icons::paint(ui.painter(), rect, icon, color),
        Face::Letter(letter) => {
            let font = TextStyle::Button.resolve(ui.style());
            ui.painter()
                .text(rect.center(), Align2::CENTER_CENTER, letter, font, color);
        }
    }
    response.on_hover_text(tip)
}

fn layer_name(
    ui: &Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    rect: Rect,
    layer: usize,
    properties: &asciitect_core::Layer,
    current: bool,
) {
    let response = ui.interact(
        rect,
        Id::new(("timeline-name", layer)),
        Sense::click_and_drag(),
    );
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::SelectableLabel, true, current, &properties.name)
    });
    let color = if current {
        theme::BLUE
    } else if properties.visible {
        theme::TEXT
    } else {
        theme::DIM
    };
    let galley = WidgetText::from(properties.name.as_str()).into_galley_impl(
        ui.ctx(),
        ui.style(),
        TextWrapping {
            max_width: rect.width(),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        },
        TextStyle::Body.into(),
        Align::Center,
    );
    let cut = galley.elided;
    let at = egui::pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, color);
    if response.hovered() {
        hover_outline(ui, rect.expand2(vec2(4.0, -3.0)));
    }
    let response = if cut {
        response.on_hover_text(&properties.name)
    } else {
        response
    };
    let dragged = response.drag_started_by(PointerButton::Primary);
    if response.double_clicked() {
        open_rename(editor, panel, layer);
    } else if response.clicked() || dragged || response.secondary_clicked() {
        panel.playback.stop();
        commit_rename(editor, panel);
        editor.session.set_layer(layer);
    }
    if dragged {
        let revision = editor.session.revision();
        DragAndDrop::set_payload(ui.ctx(), LayerDrag { layer, revision });
    }
    response.context_menu(|ui| layer_menu(ui, editor, panel));
}

/// Opens the name field of `layer` where its name is.
fn open_rename(editor: &Editor, panel: &mut AnimationPanel, layer: usize) {
    let session = &editor.session;
    let name = session.doc().layers()[layer].name.clone();
    panel.grid.rename = Some(Rename {
        layer,
        layers: session.doc().layers().len(),
        original: name.clone(),
        name,
        focused: false,
    });
}

impl Rename {
    /// Whether the layer the field opened for is still where it was.
    fn holds(&self, layers: &[asciitect_core::Layer]) -> bool {
        layers.len() == self.layers && layers[self.layer].name == self.original
    }
}

/// Keeps the name typed in the open field, if any, and closes it: a click elsewhere validates
/// what was typed. An empty name, or a field whose layer is no longer there, changes nothing.
fn commit_rename(editor: &mut Editor, panel: &mut AnimationPanel) {
    let Some(rename) = panel.grid.rename.take() else {
        return;
    };
    let layers = editor.session.doc().layers();
    let name = rename.name.trim();
    if name.is_empty() || !rename.holds(layers) {
        return;
    }
    let mut layer = layers[rename.layer].clone();
    layer.name = name.to_owned();
    editor.session.update_layer_at(rename.layer, layer);
}

/// The field a layer's name is typed in, where the name was. Enter or a click elsewhere keeps
/// the name, Esc drops it; an empty name changes nothing.
fn name_field(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, rect: Rect) {
    let Some(rename) = &mut panel.grid.rename else {
        return;
    };
    let field = egui::TextEdit::singleline(&mut rename.name)
        .desired_width(rect.width())
        .margin(vec2(4.0, 2.0));
    let response = ui.put(rect.shrink2(vec2(0.0, 3.0)), field);
    if !rename.focused {
        response.request_focus();
        rename.focused = true;
        return;
    }
    if !response.lost_focus() {
        return;
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        panel.grid.rename = None;
        return;
    }
    panel.playback.stop();
    commit_rename(editor, panel);
}

fn headers(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let picked = picked(editor, &panel.selection);
    let strip = Rect::from_min_size(place.view().min, vec2(place.view().width(), HEADER_HEIGHT));
    ui.painter().rect_filled(strip, 0.0, theme::BG);
    for f in place.columns() {
        let rect = place.header(f);
        let session = &editor.session;
        let current = session.frame() == f;
        let ms = session.doc().frames()[f].duration_ms;
        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        if current {
            painter.rect_filled(rect, 0.0, CURRENT_HEADER);
            let bar = Rect::from_min_size(rect.min, vec2(rect.width(), 3.0));
            painter.rect_filled(bar, 0.0, theme::BLUE);
        } else if picked.contains(&f) {
            painter.rect_filled(rect, 0.0, PICKED);
        }
        painter.vline(
            rect.right() - 0.5,
            rect.y_range(),
            Stroke::new(1.0, LINE_FAINT),
        );
        painter.text(
            egui::pos2(rect.center().x, rect.top() + 15.0),
            Align2::CENTER_CENTER,
            (f + 1).to_string(),
            TextStyle::Body.resolve(ui.style()),
            if current { theme::BLUE } else { theme::TEXT },
        );
        painter.text(
            egui::pos2(rect.center().x, rect.top() + 30.0),
            Align2::CENTER_CENTER,
            ms.to_string(),
            TextStyle::Small.resolve(ui.style()),
            theme::DIM,
        );
        let number = f + 1;
        let name = TimelineText::Frame { number }.to_string();
        let response = ui.interact(
            rect,
            Id::new(("timeline-frame", f)),
            Sense::click_and_drag(),
        );
        response.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::SelectableLabel,
                true,
                picked.contains(&f),
                &name,
            )
        });
        if response.hovered() {
            hover_outline(ui, rect);
        }
        let response = response.on_hover_text(TimelineText::FrameTip { number, ms }.show());
        if response.clicked() {
            panel.playback.stop();
            commit_rename(editor, panel);
            let session = &mut editor.session;
            if ui.input(|i| i.modifiers.shift) {
                panel
                    .selection
                    .extend(session.frame(), f, session.frames_revision());
            } else {
                panel.selection = FrameSelection::single();
            }
            session.set_frame(f);
        }
        let dragged = response.drag_started_by(PointerButton::Primary);
        if (dragged || response.secondary_clicked()) && !picked.contains(&f) {
            panel.playback.stop();
            commit_rename(editor, panel);
            panel.selection = FrameSelection::single();
            editor.session.set_frame(f);
        }
        if dragged {
            let frames = if picked.contains(&f) {
                picked.clone()
            } else {
                f..=f
            };
            let revision = editor.session.revision();
            DragAndDrop::set_payload(ui.ctx(), FrameDrag { frames, revision });
        }
        response.context_menu(|ui| frame_menu(ui, editor, panel));
    }
    ui.painter().hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, theme::LINE),
    );
}

/// The corner above the names: the actions on layers.
fn corner(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let rect = place.corner();
    cover(ui, rect, Id::new("timeline-corner-cover"));
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::BG);
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, theme::LINE),
    );
    painter.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, theme::LINE),
    );
    let inside = rect.shrink2(vec2(8.0, 0.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inside)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.label(
                egui::RichText::new(TimelineText::Layers.show())
                    .small()
                    .weak(),
            );
            ui.add_space(6.0);
            let session = &editor.session;
            let layer = session.layer();
            let count = session.doc().layers().len();
            let locked = session.doc().layers()[layer].locked;
            let add = icons::button(
                ui,
                Icon::AddLayer,
                &TimelineText::AddLayer.show(),
                &TimelineText::AddLayerTip.show(),
                false,
                true,
            );
            let delete_tip = if count == 1 {
                TimelineText::KeepsOneLayer
            } else if locked {
                TimelineText::LayerIsLocked
            } else {
                TimelineText::DeleteLayerTip
            };
            let delete = icons::button(
                ui,
                Icon::Trash,
                &TimelineText::DeleteLayer.show(),
                &delete_tip.show(),
                false,
                count > 1 && !locked,
            );
            let up = icons::button(
                ui,
                Icon::MoveLayerUp,
                &TimelineText::MoveLayerUp.show(),
                &TimelineText::MoveLayerUpTip.show(),
                false,
                layer + 1 < count,
            );
            let down = icons::button(
                ui,
                Icon::MoveLayerDown,
                &TimelineText::MoveLayerDown.show(),
                &TimelineText::MoveLayerDownTip.show(),
                false,
                layer > 0,
            );
            if add.clicked() {
                layer_action(editor, panel, LayerAction::Add);
            } else if delete.clicked() {
                layer_action(editor, panel, LayerAction::Delete);
            } else if up.clicked() {
                layer_action(editor, panel, LayerAction::Up);
            } else if down.clicked() {
                layer_action(editor, panel, LayerAction::Down);
            }
        },
    );
}

/// Takes the clicks and drags over `rect`, a part held in place over the scrolled cels, so its
/// empty parts reach nothing hidden under it; the widgets drawn on it after come first.
/// The frame numbers need none: what lies under them is cels of the same columns, behind
/// numbers that take the clicks.
fn cover(ui: &Ui, rect: Rect, id: Id) {
    ui.interact(rect, id, Sense::click_and_drag());
}

/// The thin accent around what the pointer is over; it changes no size.
fn hover_outline(ui: &Ui, rect: Rect) {
    ui.painter().rect_stroke(
        rect.shrink(1.0),
        3.0,
        Stroke::new(1.0, theme::BLUE),
        StrokeKind::Inside,
    );
}

/// What the layer icons and the layer menu do to the current layer.
#[derive(Clone, Copy)]
enum LayerAction {
    Add,
    Delete,
    Up,
    Down,
    /// Joins the neighbouring frames of the layer that hold the same drawing; in the menu only.
    Merge,
}

fn layer_action(editor: &mut Editor, panel: &mut AnimationPanel, action: LayerAction) {
    panel.playback.stop();
    commit_rename(editor, panel);
    let session = &mut editor.session;
    let layer = session.layer();
    match action {
        // Past the cell budget it is refused, and the notice of the refusal says so.
        LayerAction::Add => {
            session.insert_layer().ok();
        }
        LayerAction::Delete => session.delete_layer(),
        LayerAction::Up => session.move_layer(layer + 1),
        LayerAction::Down => {
            if let Some(below) = layer.checked_sub(1) {
                session.move_layer(below);
            }
        }
        LayerAction::Merge => {
            session.merge_identical(layer);
        }
    }
}

/// Whether two neighbouring blocks of `layer` hold the same drawing, not an empty one: what
/// `Session::merge_identical` would join.
fn mergeable(session: &Session, layer: usize) -> bool {
    let doc = session.doc();
    let mut previous: Option<&Grid> = None;
    let mut frame = 0;
    while let (Some(block), Some(grid)) = (session.block(layer, frame), doc.cel(layer, frame)) {
        if !grid.is_blank() && previous == Some(grid) {
            return true;
        }
        previous = Some(grid);
        frame = block.end() + 1;
    }
    false
}

/// What the menu of a cel does to the block that holds its drawing.
#[derive(Clone, Copy)]
enum BlockAction {
    Split,
    Unique,
    Delete,
    Extend,
}

/// The menu of a cel: the actions on the block that holds its drawing there, each greyed when
/// the session would refuse it.
fn cel_menu(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    layer: usize,
    frame: usize,
) {
    let session = &editor.session;
    let Some(block) = session.block(layer, frame) else {
        return;
    };
    let open = !session.doc().layers()[layer].locked;
    let empty = session.doc().cel(layer, frame).is_some_and(Grid::is_blank);
    let entries = [
        (
            TimelineText::SplitBlock,
            open && frame != block.start,
            BlockAction::Split,
        ),
        (
            TimelineText::MakeUnique,
            open && block.len > 1,
            BlockAction::Unique,
        ),
        (
            TimelineText::DeleteBlock,
            open && !(block.len == 1 && empty),
            BlockAction::Delete,
        ),
        (TimelineText::ExtendBlock, open, BlockAction::Extend),
    ];
    for (label, enabled, action) in entries {
        if ui
            .add_enabled(enabled, egui::Button::new(label.show()))
            .clicked()
        {
            panel.playback.stop();
            commit_rename(editor, panel);
            let session = &mut editor.session;
            match action {
                BlockAction::Split => {
                    session.split_block(layer, frame);
                }
                BlockAction::Unique => {
                    session.make_unique(layer, frame);
                }
                BlockAction::Delete => {
                    session.clear_block(layer, frame);
                }
                // Past the cell budget it is refused, and the notice of the refusal says so.
                BlockAction::Extend => {
                    session.extend_block(layer, frame).ok();
                }
            }
            ui.close();
        }
    }
}

/// The menu of a frame number: the actions of the bar on the frames the timeline acts on.
fn frame_menu(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let picked = transport::picked(editor, panel);
    let count = editor.session.doc().frames().len();
    let all = picked.end() - picked.start() + 1 == count;
    if ui.button(TimelineText::AddFrame.show()).clicked() {
        transport::add_frame(editor, panel);
        ui.close();
    }
    if ui.button(TimelineText::DuplicateFrame.show()).clicked() {
        transport::duplicate_frames(editor, panel);
        ui.close();
    }
    if ui
        .add_enabled(!all, egui::Button::new(TimelineText::DeleteFrame.show()))
        .clicked()
    {
        transport::delete_frames(editor, panel);
        ui.close();
    }
    if ui
        .add_enabled(
            *picked.start() > 0,
            egui::Button::new(TimelineText::MoveFrameLeft.show()),
        )
        .clicked()
    {
        transport::move_frames(editor, panel, false);
        ui.close();
    }
    if ui
        .add_enabled(
            picked.end() + 1 < count,
            egui::Button::new(TimelineText::MoveFrameRight.show()),
        )
        .clicked()
    {
        transport::move_frames(editor, panel, true);
        ui.close();
    }
}

/// The menu of a layer name: the actions of the layer icons, and renaming.
fn layer_menu(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let session = &editor.session;
    let layer = session.layer();
    let count = session.doc().layers().len();
    let locked = session.doc().layers()[layer].locked;
    let entries = [
        (TimelineText::AddLayer, true, Some(LayerAction::Add)),
        (
            TimelineText::DeleteLayer,
            count > 1 && !locked,
            Some(LayerAction::Delete),
        ),
        (
            TimelineText::MoveLayerUp,
            layer + 1 < count,
            Some(LayerAction::Up),
        ),
        (
            TimelineText::MoveLayerDown,
            layer > 0,
            Some(LayerAction::Down),
        ),
        (TimelineText::RenameLayer, true, None),
        (
            TimelineText::MergeIdentical,
            !locked && mergeable(session, layer),
            Some(LayerAction::Merge),
        ),
    ];
    for (label, enabled, action) in entries {
        if ui
            .add_enabled(enabled, egui::Button::new(label.show()))
            .clicked()
        {
            match action {
                Some(action) => layer_action(editor, panel, action),
                None => open_rename(editor, panel, layer),
            }
            ui.close();
        }
    }
}

/// Where a drag of frames or of a layer would land, shown by a line; on release, the move.
/// A drag near an edge of the view scrolls the grid; a drop outside the grid does nothing.
fn drops(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let ctx = ui.ctx().clone();
    let Some(pointer) = ctx.pointer_latest_pos() else {
        return;
    };
    let view = place.view();
    let released = ctx.input(|i| i.pointer.primary_released());
    let painter = ctx
        .layer_painter(LayerId::new(Order::Foreground, Id::new("timeline-drop")))
        .with_clip_rect(view);
    let line = Stroke::new(2.0, theme::BLUE);
    let revision = editor.session.revision();
    if let Some(drag) = DragAndDrop::payload::<FrameDrag>(&ctx) {
        if drag.revision != revision {
            return;
        }
        let cels = Rect::from_x_y_ranges(view.left() + NAMES_WIDTH..=view.right(), view.y_range());
        if !cels.contains(pointer) {
            return;
        }
        scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
        let gap = ((pointer.x - place.origin.x - NAMES_WIDTH) / place.column)
            .round()
            .clamp(0.0, place.frames as f32);
        let x = place.origin.x + NAMES_WIDTH + gap * place.column;
        painter.vline(x, view.y_range(), line);
        if released {
            drop_frames(editor, panel, drag.frames.clone(), gap as usize);
        }
    } else if let Some(drag) = DragAndDrop::payload::<LayerDrag>(&ctx) {
        if drag.revision != revision {
            return;
        }
        let rows =
            Rect::from_x_y_ranges(view.x_range(), view.top() + HEADER_HEIGHT..=view.bottom());
        if !rows.contains(pointer) {
            return;
        }
        scroll_at_edge(ui, pointer.y, rows.y_range(), vec2(0.0, 1.0));
        let gap = ((pointer.y - place.origin.y - HEADER_HEIGHT) / ROW_HEIGHT)
            .round()
            .clamp(0.0, place.layers as f32);
        let y = place.origin.y + HEADER_HEIGHT + gap * ROW_HEIGHT;
        painter.hline(view.x_range(), y, line);
        if released {
            drop_layer(editor, panel, drag.layer, place.layers, gap as usize);
        }
    } else if let Some(drag) = DragAndDrop::payload::<BlockDrag>(&ctx) {
        let cels = Rect::from_x_y_ranges(view.left() + NAMES_WIDTH..=view.right(), view.y_range());
        let frame = column_under(place, pointer.x);
        match *drag {
            BlockDrag::Edge {
                layer,
                fixed,
                side,
                revision: was,
            } => {
                if was != revision {
                    DragAndDrop::clear_payload(&ctx);
                    return;
                }
                ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                if cels.x_range().contains(pointer.x) {
                    scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
                }
                pull_edge(editor, panel, layer, fixed, side, frame);
                let revision = editor.session.revision();
                DragAndDrop::set_payload(
                    &ctx,
                    BlockDrag::Edge {
                        layer,
                        fixed,
                        side,
                        revision,
                    },
                );
            }
            BlockDrag::Move {
                layer,
                block,
                grab,
                revision: was,
            } => {
                if was != revision || !cels.contains(pointer) {
                    return;
                }
                scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
                let start = frame.saturating_sub(grab).min(place.frames - block.len);
                let row = place.layers - 1 - layer;
                let landing = Rect::from_min_max(
                    place.cel(row, start).min,
                    place.cel(row, start + block.len - 1).max,
                );
                painter.with_clip_rect(cels).rect_stroke(
                    landing.shrink2(vec2(1.0, 3.0)),
                    4.0,
                    line,
                    StrokeKind::Inside,
                );
                if released {
                    let copy = ctx.input(|i| i.modifiers.alt);
                    panel.playback.stop();
                    commit_rename(editor, panel);
                    editor.session.move_block(layer, block.start, start, copy);
                }
            }
        }
    }
}

/// The frame whose column is under `x`, kept within the frames.
fn column_under(place: &Placement, x: f32) -> usize {
    let column = ((x - place.origin.x - NAMES_WIDTH) / place.column).floor();
    column.clamp(0.0, place.frames.saturating_sub(1) as f32) as usize
}

/// Moves the `side` edge of the block that keeps `fixed` toward `frame`, over empty frames
/// only: it stops before the first drawing in the way. Each change joins the run of block
/// changes the release closes.
fn pull_edge(
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    layer: usize,
    fixed: usize,
    side: Side,
    frame: usize,
) {
    let session = &editor.session;
    let Some(block) = session.block(layer, fixed) else {
        return;
    };
    let empty = |f: usize| session.doc().cel(layer, f).is_some_and(Grid::is_blank);
    let span = match side {
        Side::Right => {
            let mut end = frame.max(block.start).min(block.end());
            if frame > block.end() {
                end = block.end();
                while end < frame && empty(end + 1) {
                    end += 1;
                }
            }
            Span {
                start: block.start,
                len: end - block.start + 1,
            }
        }
        Side::Left => {
            let mut start = frame.min(block.end()).max(block.start);
            if frame < block.start {
                start = block.start;
                while start > frame && empty(start - 1) {
                    start -= 1;
                }
            }
            Span {
                start,
                len: block.end() - start + 1,
            }
        }
    };
    if span == block {
        return;
    }
    panel.playback.stop();
    editor.session.begin_block_edit();
    panel.grid.block_edit = true;
    editor.session.resize_block(layer, fixed, span);
}

/// Scrolls the grid along `axis` while the pointer at `at` is near an end of `span`.
fn scroll_at_edge(ui: &Ui, at: f32, span: egui::Rangef, axis: Vec2) {
    let step = if at < span.min + EDGE {
        EDGE_STEP
    } else if at > span.max - EDGE {
        -EDGE_STEP
    } else {
        return;
    };
    ui.scroll_with_delta(axis * step);
    ui.ctx().request_repaint();
}

/// Moves `frames` to the gap before frame `gap`; a gap inside them or at their ends changes
/// nothing. The frames stay picked and the current one stays current.
fn drop_frames(
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    frames: RangeInclusive<usize>,
    gap: usize,
) {
    let (start, end) = (*frames.start(), *frames.end());
    let length = end - start + 1;
    let to = if gap <= start {
        gap
    } else if gap > end + 1 {
        gap - length
    } else {
        return;
    };
    panel.playback.stop();
    editor.session.move_frames(frames, to);
    let session = &editor.session;
    if length > 1 {
        panel.selection.set(
            to..=to + length - 1,
            session.frame(),
            session.frames_revision(),
        );
    } else {
        panel.selection = FrameSelection::single();
    }
}

/// Moves `layer` to the gap before row `gap`, the top row being 0; a gap at its own row's
/// edges changes nothing.
fn drop_layer(
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    layer: usize,
    layers: usize,
    gap: usize,
) {
    let row = layers - 1 - layer;
    if gap == row || gap == row + 1 {
        return;
    }
    let landing = if gap > row { gap - 1 } else { gap };
    panel.playback.stop();
    commit_rename(editor, panel);
    editor.session.set_layer(layer);
    editor.session.move_layer(layers - 1 - landing);
}

#[cfg(test)]
mod tests {
    use super::dimmed;

    #[test]
    fn the_rows_of_the_layers_that_are_not_in_solo_are_dimmed() {
        assert!(!dimmed(None, 0), "no solo, no row is dimmed");
        assert!(!dimmed(Some(1), 1), "the layer in solo is not");
        assert!(dimmed(Some(1), 0));
        assert!(dimmed(Some(1), 2));
    }
}
