//! The grid of the timeline: the layers down the left, the frames along the top, a cel where
//! they cross, marked when it holds a drawing; a drawing held over several frames shows as a
//! bar, whose edges pull and whose middle drags. A layer's triangle unfolds the tracks of its
//! pose under its row, then those of the animated settings of its live effects, a diamond per
//! key. It builds only what is in view, so a long animation
//! costs no more to show than a short one; the names and the frame numbers stay in place while
//! the cels scroll under them.
use eframe::egui::text::TextWrapping;
use std::collections::BTreeSet;

use eframe::egui::{
    self, Align, Align2, Color32, DragAndDrop, Id, Key, LayerId, Layout, Order, PointerButton,
    Rect, Response, Sense, Stroke, StrokeKind, TextStyle, TextWrapMode, Ui, UiBuilder, Vec2,
    WidgetInfo, WidgetText, WidgetType, vec2,
};

use super::selection::FrameSelection;
use super::{AnimationPanel, commands, transport};
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};
use crate::theme;
use asciitect_core::{Document, Property, Span, TimelineEdit, TrackId};
use asciitect_text::{Phrase, TimelineText};

mod blocks;
mod keys;

/// Width of the column of layers, in points: the room of the names, 240, and that of the three
/// switches, the eye, the padlock and the solo, each `TOGGLE_SIZE` wide with 2 between.
const NAMES_WIDTH: f32 = 240.0 + TOGGLE_SIZE + 2.0;

/// Height of the row of frame numbers, each over its duration when it starts a run of frames
/// of one duration. The row keeps its height either way: a new duration moves nothing.
const HEADER_HEIGHT: f32 = 40.0;

/// Height of the row of a layer.
const ROW_HEIGHT: f32 = 30.0;

/// Side of the eye and the padlock of a layer.
const TOGGLE_SIZE: f32 = 24.0;

/// Width of the triangle that unfolds the tracks of a layer, after its three switches.
const FOLD_WIDTH: f32 = 16.0;

/// Where a layer's name starts in its row, from the left of the column: after its three
/// switches, 2 apart, and its triangle.
const NAME_LEFT: f32 = 6.0 + 3.0 * (TOGGLE_SIZE + 2.0) + FOLD_WIDTH + 4.0;

/// How far the name of a layer moves right for each group that holds it, in points.
const INDENT: f32 = 14.0;

/// How wide the triangle of a group row is, before its name, in points.
const GROUP_FOLD: f32 = 14.0;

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

/// The veil over the columns of frames being dragged: lifted from where they are.
const LIFTED: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 110);

/// How far the label of a drag of frames sits from the pointer, in points.
const DRAG_LABEL_OFFSET: Vec2 = vec2(14.0, 18.0);

/// How near an edge of the view a drag makes the grid scroll, in points.
const EDGE: f32 = 24.0;

/// How far the grid scrolls at each frame of the screen while a drag is at its edge.
const EDGE_STEP: f32 = 8.0;

/// Frames being dragged by their numbers: one, or the frames picked it belongs to (sorted), and
/// the drawing's revision when the drag started: a drag outlived by a change to the drawing (an
/// undo) lands nowhere.
struct FrameDrag {
    frames: Vec<usize>,
    revision: u64,
}

/// A layer being dragged by its name, with the drawing's revision as for `FrameDrag`.
struct LayerDrag {
    layer: usize,
    revision: u64,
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
    /// The layers whose tracks are unfolded under their row: a way of looking, not saved.
    unfolded: BTreeSet<usize>,
    /// Whether the drag of a diamond has opened a run of motion changes, which the release
    /// closes.
    key_edit: bool,
    /// The key Copy key took, for Paste key.
    copied: Option<keys::CopiedKey>,
}

impl GridState {
    /// Unfolds the tracks of `layer` under its row.
    pub(super) fn unfold(&mut self, layer: usize) {
        self.unfolded.insert(layer);
    }

    /// Keeps the unfolded tracks under their layers once `edit` is done, as the history follows
    /// a layer: a layer that moves keeps its tracks open, one that goes takes them with it.
    fn follow(&mut self, edit: &TimelineEdit) {
        self.unfolded = self
            .unfolded
            .iter()
            .filter_map(|&layer| edit.follow_layer(layer))
            .collect();
    }
}

/// What a row of the grid shows: a layer, or a track of a layer under it, of its pose or of a
/// setting of one of its live effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Layer(usize),
    Track(usize, TrackId),
}

/// The rows of the grid, the top one first: the layers from the top one down, each followed by
/// its tracks when they are unfolded (those of its pose, then one per animated setting of its
/// effects, in the order of the stack and of each declaration); the layers of a closed group
/// are left out.
fn lines(doc: &Document, unfolded: &BTreeSet<usize>) -> Vec<Line> {
    let layers = doc.layers().len();
    let mut lines = Vec::with_capacity(layers + unfolded.len() * Property::ALL.len());
    for layer in (0..layers).rev() {
        let hidden = doc
            .ancestors(layer)
            .any(|group| doc.layers()[group].group.is_some_and(|g| !g.open));
        if hidden {
            continue;
        }
        lines.push(Line::Layer(layer));
        if unfolded.contains(&layer) {
            lines.extend(Property::ALL.map(|property| Line::Track(layer, TrackId::Pose(property))));
            let effects = doc.layers()[layer].motion.effects.iter().enumerate();
            for (effect, live) in effects {
                let animated = (0..live.params.len()).filter(|&param| live.is_animated(param));
                lines.extend(
                    animated.map(|param| Line::Track(layer, TrackId::Param { effect, param })),
                );
            }
        }
    }
    lines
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
    lines: Vec<Line>,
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

    /// The rows in view, the top one first; row `r` shows `lines[r]`.
    fn rows(&self) -> std::ops::Range<usize> {
        let first = (self.viewport.min.y / ROW_HEIGHT).floor().max(0.0) as usize;
        let last = ((self.viewport.max.y - HEADER_HEIGHT) / ROW_HEIGHT)
            .ceil()
            .max(0.0) as usize;
        let rows = self.lines.len();
        first.min(rows)..last.min(rows)
    }

    /// The row of `layer` itself, above its tracks.
    fn row_of(&self, layer: usize) -> usize {
        row_of(&self.lines, layer)
    }

    /// The gap between the shown layers nearest `y` and its height on screen: a layer dropped
    /// there lands between whole layers, never between a layer and its tracks. The gap is told
    /// by the index the lowest layer of what is dropped takes before anything moves: just above
    /// the layer below the gap, or under all of the last shown layer (`Document::subtree`).
    fn layer_gap(&self, doc: &Document, y: f32) -> (usize, f32) {
        let rows: Vec<(usize, usize)> = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(row, line)| match *line {
                Line::Layer(layer) => Some((row, layer)),
                Line::Track(..) => None,
            })
            .collect();
        let at = |row: usize| self.origin.y + HEADER_HEIGHT + row as f32 * ROW_HEIGHT;
        let gaps = rows.iter().map(|&(row, layer)| (layer + 1, at(row))).chain(
            rows.last()
                .map(|&(_, layer)| (doc.subtree(layer).start, at(self.lines.len()))),
        );
        gaps.min_by(|(_, a), (_, b)| (a - y).abs().total_cmp(&(b - y).abs()))
            .unwrap_or((0, at(0)))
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

/// The row of `layer` itself among `lines`.
fn row_of(lines: &[Line], layer: usize) -> usize {
    lines
        .iter()
        .position(|line| *line == Line::Layer(layer))
        .unwrap_or(0)
}

/// Shows the grid in the rest of `ui`.
pub(super) fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    // An undo or a redo of a key edit unfolds its track and brings it into view.
    let reveal = editor.session.take_track_to_show();
    if let Some((layer, _)) = reveal {
        panel.grid.unfold(layer);
    }
    let session = &editor.session;
    // Folded, the grid is its column of layers: no frame has a column.
    let frames = if panel.timeline_open() {
        session.doc().frames().len()
    } else {
        0
    };
    let layers = session.doc().layers().len();
    panel.grid.unfolded.retain(|&layer| layer < layers);
    let lines = lines(session.doc(), &panel.grid.unfolded);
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
        HEADER_HEIGHT + lines.len() as f32 * ROW_HEIGHT,
    );
    let mut area = egui::ScrollArea::both()
        .id_salt("timeline-cels")
        .auto_shrink([false, false]);
    if let Some(x) = scroll_to_show(&panel.grid, session.frame(), column) {
        area = area.horizontal_scroll_offset(x);
    }
    let shown = reveal.and_then(|(layer, track)| {
        let row = lines.iter().position(|l| *l == Line::Track(layer, track))?;
        scroll_to_row(&panel.grid, row)
    });
    if let Some(y) = shown {
        area = area.vertical_scroll_offset(y);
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
                    lines: lines.clone(),
                };
                cels(ui, editor, panel, &place);
                names(ui, editor, panel, &place);
                headers(ui, editor, panel, &place);
                corner(ui, editor, panel, &place);
                drops(ui, editor, panel, &place);
            })
        })
        .inner;
    blocks::close_pull(ui, editor, panel);
    keys::close_drag(ui, editor, panel);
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

/// The vertical scroll that shows `row`, when it is out of view; `None` leaves the scroll as
/// it is.
fn scroll_to_row(grid: &GridState, row: usize) -> Option<f32> {
    if grid.view.y <= HEADER_HEIGHT + ROW_HEIGHT {
        return None;
    }
    let top = row as f32 * ROW_HEIGHT;
    let room = grid.view.y - HEADER_HEIGHT;
    if top < grid.offset.y {
        Some(top)
    } else if top + ROW_HEIGHT > grid.offset.y + room {
        Some(top + ROW_HEIGHT - room)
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

/// The frames the timeline acts on now, sorted.
fn picked(editor: &Editor, selection: &FrameSelection) -> Vec<usize> {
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
        let layer = match place.lines[row] {
            Line::Layer(layer) => layer,
            Line::Track(layer, track) => {
                keys::track(
                    ui,
                    editor,
                    panel,
                    place,
                    row,
                    (layer, track),
                    columns.clone(),
                );
                continue;
            }
        };
        for f in columns.clone() {
            cel_ground(ui, editor, &picked, place.cel(row, f), layer, f);
        }
        // A group holds no drawing: its row is one bar the length of the animation.
        if editor.session.doc().layers()[layer].group.is_some() {
            group_bar(ui, place, row, &columns);
            continue;
        }
        // WHY: the bars span several cels, so every cel of the row is filled before them and
        // marked after them; each block is looked up once, not once per cel.
        let spans = blocks::blocks_in(&editor.session, layer, columns.clone());
        let visible = editor.session.doc().layers()[layer].visible;
        blocks::bars(ui, place, row, &spans, &columns, visible);
        for block in spans {
            let (first, last) = blocks::shown_part(block, &columns);
            for f in first..=last {
                cel(ui, editor, panel, place.cel(row, f), layer, f, block);
            }
        }
    }
}

/// The ground of the cel of `layer` and `frame`: the tint of the current and picked ones, the
/// lines between the cels.
fn cel_ground(ui: &Ui, editor: &Editor, picked: &[usize], rect: Rect, layer: usize, frame: usize) {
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
    let handles = blocks::Handles::new(rect, layer, frame, block, drawn, locked);
    let response = ui.interact(
        rect,
        Id::new(("timeline-cel", layer, frame)),
        handles.sense(),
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
    handles.handle(ui, editor, panel, &response);
    response.context_menu(|ui| blocks::cel_menu(ui, editor, panel, layer, frame));
}

/// The lines between the columns, fainter than those between the rows.
const LINE_FAINT: Color32 = Color32::from_rgba_premultiplied(22, 26, 31, 140);

/// The bar of a group row over the columns in view: a band through every frame, since what a
/// group shows is what its layers show.
fn group_bar(ui: &Ui, place: &Placement, row: usize, columns: &std::ops::Range<usize>) {
    let (Some(first), Some(last)) = (columns.clone().next(), columns.clone().last()) else {
        return;
    };
    let band = place
        .cel(row, first)
        .union(place.cel(row, last))
        .shrink2(vec2(1.0, ROW_HEIGHT * 0.3));
    ui.painter()
        .rect_filled(band, 3.0, theme::LINE.gamma_multiply(1.6));
}

fn names(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    // A field whose row scrolled out of view is not built, so it loses the keyboard: it keeps
    // what was typed and closes, as on a click elsewhere, rather than coming back without a
    // cursor.
    if panel
        .grid
        .rename
        .as_ref()
        .is_some_and(|rename| !place.rows().contains(&place.row_of(rename.layer)))
    {
        panel.playback.stop();
        commit_rename(editor, panel);
    }
    for row in place.rows() {
        let rect = place.name(row);
        let layer = match place.lines[row] {
            Line::Layer(layer) => layer,
            Line::Track(layer, track) => {
                keys::track_name(ui, editor, panel, rect, layer, track);
                continue;
            }
        };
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
        let open = panel.grid.unfolded.contains(&layer);
        let fold = Rect::from_min_size(
            egui::pos2(
                rect.left() + 6.0 + 3.0 * (TOGGLE_SIZE + 2.0),
                rect.center().y - TOGGLE_SIZE / 2.0,
            ),
            vec2(FOLD_WIDTH, TOGGLE_SIZE),
        );
        let fold = layer_toggle(
            ui,
            fold,
            (
                Face::Fold(open),
                if properties.motion.animated() {
                    theme::TEXT
                } else {
                    theme::DIM
                },
            ),
            &TimelineText::LayerTracks { number }.show(),
            &if open {
                TimelineText::HideTracks
            } else {
                TimelineText::ShowTracks
            }
            .show(),
            open,
        );
        if fold.clicked() {
            // A way of looking at the layer: nothing in the drawing changes.
            if !panel.grid.unfolded.remove(&layer) {
                panel.grid.unfolded.insert(layer);
            }
            ui.ctx().request_repaint();
        }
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
            // A way of looking at the drawing, or of guarding it: a playback goes on, as for the
            // solo, unless something else changed since the last frame.
            let before = editor.session.revision();
            editor.session.update_layer_at(layer, changed);
            if panel.revision == before {
                panel.revision = editor.session.revision();
            }
        }
        let indent = NAME_LEFT + f32::from(properties.depth) * INDENT;
        let name_left = if let Some(group) = properties.group {
            let fold = Rect::from_min_size(
                egui::pos2(rect.left() + indent, rect.center().y - TOGGLE_SIZE / 2.0),
                vec2(GROUP_FOLD, TOGGLE_SIZE),
            );
            let fold = layer_toggle(
                ui,
                fold,
                (Face::Fold(group.open), theme::TEXT),
                &TimelineText::GroupContent { number }.show(),
                &if group.open {
                    TimelineText::CloseGroup
                } else {
                    TimelineText::OpenGroup
                }
                .show(),
                group.open,
            );
            if fold.clicked() {
                let mut changed = properties.clone();
                changed.group = Some(asciitect_core::Group { open: !group.open });
                panel.playback.stop();
                commit_rename(editor, panel);
                editor.session.update_layer_at(layer, changed);
            }
            indent + GROUP_FOLD + 2.0
        } else {
            indent
        };
        let name_rect = Rect::from_x_y_ranges(
            (rect.left() + name_left).min(rect.right() - 6.0)..=rect.right() - 6.0,
            rect.y_range(),
        );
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
        if dimmed(alone_shown(&editor.session), layer) {
            ui.painter()
                .rect_filled(rect, 0.0, theme::BG.gamma_multiply(DIMMED_ALPHA));
        }
    }
}

/// The layers the solo shows: the layer in solo and, for a group, what it holds.
fn alone_shown(session: &asciitect_core::Session) -> Option<std::ops::Range<usize>> {
    session.solo().map(|solo| session.doc().subtree(solo))
}

/// Whether the row of `layer` is dimmed: a solo shows other layers, so this one is not shown.
fn dimmed(alone: Option<std::ops::Range<usize>>, layer: usize) -> bool {
    alone.is_some_and(|alone| !alone.contains(&layer))
}

/// How much of the row's own color the dimming of a row hides, from 0 to 1.
const DIMMED_ALPHA: f32 = 0.55;

/// What a switch of a layer shows.
enum Face {
    Icon(Icon),
    /// A letter, as the solo has.
    Letter(std::borrow::Cow<'static, str>),
    /// The triangle of the tracks, open or not.
    Fold(bool),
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
        Face::Fold(open) => crate::layer_panel::paint_fold(ui.painter(), rect, open, color),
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

/// Whether frame `f` shows its duration under its number: the first frame does, then each one
/// whose duration differs from the frame before it. A steady animation shows one number.
fn starts_run(frames: &[asciitect_core::Frame], f: usize) -> bool {
    f == 0
        || frames.get(f - 1).map(|before| before.duration_ms)
            != frames.get(f).map(|frame| frame.duration_ms)
}

fn headers(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let picked = picked(editor, &panel.selection);
    let strip = Rect::from_min_size(place.view().min, vec2(place.view().width(), HEADER_HEIGHT));
    ui.painter().rect_filled(strip, 0.0, theme::BG);
    for f in place.columns() {
        let rect = place.header(f);
        let session = &editor.session;
        let current = session.frame() == f;
        let frames = session.doc().frames();
        let ms = frames[f].duration_ms;
        let unit = panel.duration_unit;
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
        if starts_run(frames, f) {
            painter.text(
                egui::pos2(rect.center().x, rect.top() + 30.0),
                Align2::CENTER_CENTER,
                super::transport::duration_number(ms, unit),
                TextStyle::Small.resolve(ui.style()),
                theme::DIM,
            );
        }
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
        let duration = super::transport::duration_text(ms, unit);
        let response = response.on_hover_text(TimelineText::FrameTip { number, duration }.show());
        if response.clicked() {
            panel.playback.stop();
            commit_rename(editor, panel);
            let session = &mut editor.session;
            let modifiers = ui.input(|i| i.modifiers);
            let to = if modifiers.shift {
                panel
                    .selection
                    .extend(session.frame(), f, session.frames_revision());
                f
            } else if modifiers.command {
                panel
                    .selection
                    .toggle(session.frame(), f, session.frames_revision())
            } else {
                panel.selection = FrameSelection::single();
                f
            };
            session.set_frame(to);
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
                vec![f]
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
            let locked = session.doc().locked_in(layer);
            let subtree = session.doc().subtree(layer);
            let delete_reason = if subtree.len() == count {
                Some(TimelineText::KeepsOneLayer)
            } else {
                locked.then_some(TimelineText::LayerIsLocked)
            };
            let keyboard = Keyboard::of(ui.ctx());
            for (icon, action, reason) in [
                (Icon::AddLayer, Action::NewLayer, None),
                (Icon::Trash, Action::DeleteLayer, delete_reason),
                (Icon::MoveLayerUp, Action::MoveLayerUp, None),
                (Icon::MoveLayerDown, Action::MoveLayerDown, None),
            ] {
                let enabled = commands::can(editor, panel, action) == Some(true);
                let what = reason.map_or_else(|| action.what(), |r| r.show().into_owned());
                let name = action.label();
                let tip = keyboard.tip_as(action, &name, &what);
                if icons::button(ui, icon, &name, &tip, false, enabled).clicked() {
                    commands::act(editor, panel, action, ui.input(|i| i.time));
                }
            }
            // At the end of the corner, in the same place whether the timeline is open or not.
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let open = panel.timeline_open();
                let action = Action::ToggleTimeline;
                let tip = keyboard.tip_as(action, &action.label(), &action.what());
                let animate = ui
                    .add(egui::Button::selectable(open, TimelineText::Animate.show()))
                    .on_hover_text(tip);
                if animate.clicked() {
                    panel.set_timeline_open(!open);
                }
            });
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
pub(super) enum LayerAction {
    Add,
    Delete,
    Up,
    Down,
    /// Joins the neighbouring frames of the layer that hold the same drawing; in the menu only.
    Merge,
    /// Wraps the layer in a new group, or takes the group apart; in the menu only.
    Group,
    Ungroup,
}

pub(super) fn layer_action(editor: &mut Editor, panel: &mut AnimationPanel, action: LayerAction) {
    panel.playback.stop();
    commit_rename(editor, panel);
    let session = &mut editor.session;
    let layer = session.layer();
    let revision = session.revision();
    match action {
        // Past the cell budget it is refused, and the notice of the refusal says so.
        LayerAction::Add => {
            session.insert_layer().ok();
        }
        LayerAction::Delete
        | LayerAction::Up
        | LayerAction::Down
        | LayerAction::Group
        | LayerAction::Ungroup => {
            let edits = match action {
                LayerAction::Delete => session.delete_layer(),
                LayerAction::Up => session.step_layer(true).into_iter().collect(),
                LayerAction::Down => session.step_layer(false).into_iter().collect(),
                LayerAction::Group => session.group_layer().unwrap_or_default(),
                _ => session.ungroup(),
            };
            for edit in &edits {
                panel.grid.follow(edit);
            }
            return;
        }
        LayerAction::Merge => {
            session.merge_identical(layer);
        }
    }
    if session.revision() == revision {
        return;
    }
    // The edit just done, for the unfolded tracks to follow their layers.
    let now = session.layer();
    let edit = match action {
        LayerAction::Add => {
            let Some(value) = session.doc().layers().get(now).cloned() else {
                return;
            };
            TimelineEdit::Layer {
                index: now,
                value: Some(value),
                runs: Vec::new(),
            }
        }
        _ => return,
    };
    panel.grid.follow(&edit);
}

/// The menu of a frame number: the actions of the bar on the frames the timeline acts on.
fn frame_menu(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let picked = transport::picked(editor, panel);
    let count = editor.session.doc().frames().len();
    let all = picked.len() == count;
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
            picked[0] > 0,
            egui::Button::new(TimelineText::MoveFrameLeft.show()),
        )
        .clicked()
    {
        transport::move_frames(editor, panel, false);
        ui.close();
    }
    if ui
        .add_enabled(
            picked[picked.len() - 1] + 1 < count,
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
    let doc = session.doc();
    let layer = session.layer();
    let count = doc.layers().len();
    let subtree = doc.subtree(layer);
    let locked = doc.locked_in(layer);
    let is_group = doc.layers()[layer].group.is_some();
    let entries = [
        (TimelineText::AddLayer, true, Some(LayerAction::Add)),
        (
            TimelineText::DeleteLayer,
            subtree.len() < count && !locked,
            Some(LayerAction::Delete),
        ),
        (
            TimelineText::MoveLayerUp,
            !locked && subtree.end < count,
            Some(LayerAction::Up),
        ),
        (
            TimelineText::MoveLayerDown,
            !locked && subtree.start > 0,
            Some(LayerAction::Down),
        ),
        (TimelineText::RenameLayer, true, None),
        (
            TimelineText::MergeIdentical,
            !locked && !is_group && blocks::mergeable(session, layer),
            Some(LayerAction::Merge),
        ),
        (
            TimelineText::GroupLayer,
            !locked && doc.layers()[layer].depth < asciitect_core::MAX_DEPTH,
            Some(LayerAction::Group),
        ),
        (
            TimelineText::Ungroup,
            is_group && !locked,
            Some(LayerAction::Ungroup),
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
        lifted(
            &ctx,
            &painter.with_clip_rect(cels),
            place,
            &drag.frames,
            pointer,
        );
        if !cels.contains(pointer) {
            return;
        }
        scroll_at_edge(ui, pointer.x, cels.x_range(), vec2(1.0, 0.0));
        let gap = ((pointer.x - place.origin.x - NAMES_WIDTH) / place.column)
            .round()
            .clamp(0.0, place.frames as f32) as usize;
        // Only a gap where the frames would move gets the line: elsewhere, nothing would change.
        if frame_landing(&drag.frames, gap).is_some() {
            let x = place.origin.x + NAMES_WIDTH + gap as f32 * place.column;
            painter.vline(x, view.y_range(), line);
            for (y, dir) in [(view.top(), 1.0), (view.bottom(), -1.0)] {
                let tip = egui::pos2(x, y + dir * 6.0);
                let base = [egui::pos2(x - 5.0, y), egui::pos2(x + 5.0, y)];
                painter.add(egui::Shape::convex_polygon(
                    vec![base[0], base[1], tip],
                    theme::BLUE,
                    Stroke::NONE,
                ));
            }
        }
        if released {
            drop_frames(editor, panel, drag.frames.clone(), gap);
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
        let (gap, y) = place.layer_gap(editor.session.doc(), pointer.y);
        // How deep it lands: as far right as the pointer is, within what the gap allows.
        let level = ((pointer.x - view.left() - NAME_LEFT) / INDENT)
            .floor()
            .max(0.0) as u8;
        let Some((to, depth)) = landing(&editor.session, drag.layer, gap, level) else {
            return;
        };
        let left = view.left() + NAME_LEFT + f32::from(depth) * INDENT;
        painter.hline(left.min(view.right())..=view.right(), y, line);
        if released {
            drop_layer(editor, panel, drag.layer, to, depth);
        }
    } else {
        blocks::drop(ui, editor, panel, place, pointer, &painter);
        keys::drop(ui, editor, place, pointer);
    }
}

/// What shows that `frames` are being dragged: their columns veiled and outlined where they
/// still are, each run in a row as one, a grabbing hand, and a label by the pointer telling how
/// many move.
fn lifted(
    ctx: &egui::Context,
    painter: &egui::Painter,
    place: &Placement,
    frames: &[usize],
    pointer: egui::Pos2,
) {
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    let view = place.view();
    for run in frames.chunk_by(|a, b| a + 1 == *b) {
        let left = place.header(run[0]).left();
        let right = place.header(run[run.len() - 1]).right();
        let columns = Rect::from_x_y_ranges(left..=right, view.y_range());
        painter.rect_filled(columns, 0.0, LIFTED);
        painter.rect_stroke(
            columns.shrink(1.0),
            0.0,
            Stroke::new(1.0, theme::BLUE),
            egui::StrokeKind::Inside,
        );
    }
    let count = frames.len();
    egui::Area::new(Id::new("timeline-frame-drag"))
        .order(Order::Tooltip)
        .fixed_pos(pointer + DRAG_LABEL_OFFSET)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.label(TimelineText::MovingFrames { count }.show());
            });
        });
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

/// Where the first of `frames` (sorted, each once) lands when they are dropped in the gap
/// before frame `gap`, the others following it; none where nothing would move: a gap inside or
/// at the ends of frames in a row. Frames apart always move, brought side by side.
fn frame_landing(frames: &[usize], gap: usize) -> Option<usize> {
    let to = gap - frames.partition_point(|&frame| frame < gap);
    let (first, last) = (frames[0], frames[frames.len() - 1]);
    let in_a_row = last - first + 1 == frames.len();
    (!(in_a_row && to == first)).then_some(to)
}

/// Moves `frames` to the gap before frame `gap`, side by side; a gap where nothing would move
/// changes nothing. The frames stay picked and the current one stays current.
fn drop_frames(editor: &mut Editor, panel: &mut AnimationPanel, frames: Vec<usize>, gap: usize) {
    let Some(to) = frame_landing(&frames, gap) else {
        return;
    };
    let length = frames.len();
    panel.playback.stop();
    editor.session.move_frames(frames, to);
    let session = &editor.session;
    if length > 1 {
        panel.selection.set(
            (to..to + length).collect(),
            session.frame(),
            session.frames_revision(),
        );
    } else {
        panel.selection = FrameSelection::single();
    }
}

/// Where `layer` and what it holds land when dropped at `gap` (the index its lowest layer takes
/// before anything moves, `Placement::layer_gap`) with the pointer `level` indents in: the index
/// among the other layers, and the depth nearest `level` that the place allows.
fn landing(
    session: &asciitect_core::Session,
    layer: usize,
    gap: usize,
    level: u8,
) -> Option<(usize, u8)> {
    let subtree = session.doc().subtree(layer);
    // A gap inside what is dragged leaves it where it is, at a new depth perhaps.
    let to = if gap <= subtree.start {
        gap
    } else if gap >= subtree.end {
        gap - subtree.len()
    } else {
        subtree.start
    };
    let depths = session.depths_for(layer, to)?;
    Some((to, level.clamp(*depths.start(), *depths.end())))
}

/// Puts `layer` and what it holds at index `to` among the other layers, at depth `depth`.
fn drop_layer(editor: &mut Editor, panel: &mut AnimationPanel, layer: usize, to: usize, depth: u8) {
    panel.playback.stop();
    commit_rename(editor, panel);
    editor.session.set_layer(layer);
    if let Some(edit) = editor.session.place_layer(to, depth) {
        panel.grid.follow(&edit);
    }
}

#[cfg(test)]
mod tests {
    use super::{Line, dimmed, frame_landing, lines, starts_run};
    use asciitect_core::{Document, Font, Frame, Group, Property, TrackId};
    use std::collections::BTreeSet;

    #[test]
    fn a_duration_shows_where_a_run_of_one_duration_starts() {
        let frames: Vec<Frame> = [120, 120, 400, 400, 120]
            .into_iter()
            .map(|duration_ms| Frame { duration_ms })
            .collect();
        let shown: Vec<bool> = (0..frames.len()).map(|f| starts_run(&frames, f)).collect();
        assert_eq!(shown, [true, false, true, false, true]);
    }

    fn two() -> Document {
        let mut doc = Document::new(2, 2, Font::new(1, 1).unwrap()).unwrap();
        doc.add_layer("top");
        doc
    }

    #[test]
    fn frames_land_only_where_they_would_move() {
        // Frames 3 to 5 (indices 2..=4) of a drawing.
        let frames = [2, 3, 4];
        assert_eq!(frame_landing(&frames, 0), Some(0));
        assert_eq!(frame_landing(&frames, 1), Some(1));
        for gap in 2..=5 {
            assert_eq!(frame_landing(&frames, gap), None, "gap {gap}");
        }
        assert_eq!(frame_landing(&frames, 6), Some(3));
        assert_eq!(frame_landing(&frames, 8), Some(5));
    }

    #[test]
    fn frames_apart_land_side_by_side_at_any_gap() {
        // Frames 2 and 5 (indices 1 and 4) of a drawing of 6.
        let frames = [1, 4];
        assert_eq!(frame_landing(&frames, 0), Some(0));
        assert_eq!(frame_landing(&frames, 1), Some(1), "just before the first");
        assert_eq!(frame_landing(&frames, 3), Some(2));
        assert_eq!(frame_landing(&frames, 5), Some(3), "just after the last");
        assert_eq!(frame_landing(&frames, 6), Some(4));
    }

    #[test]
    fn the_tracks_of_an_unfolded_layer_follow_its_row() {
        let unfolded = BTreeSet::from([0]);
        let rows = lines(&two(), &unfolded);
        assert_eq!(rows.len(), 7);
        assert_eq!(rows[0], Line::Layer(1));
        assert_eq!(rows[1], Line::Layer(0));
        assert_eq!(rows[2], Line::Track(0, TrackId::Pose(Property::Position)));
        assert_eq!(rows[5], Line::Track(0, TrackId::Pose(Property::Rotation)));
        assert_eq!(rows[6], Line::Track(0, TrackId::Pose(Property::Opacity)));
    }

    #[test]
    fn a_closed_group_hides_the_rows_of_its_layers() {
        let mut doc = two();
        doc.layer_mut(1).unwrap().group = Some(Group { open: true });
        doc.layer_mut(0).unwrap().depth = 1;
        assert_eq!(lines(&doc, &BTreeSet::new()).len(), 2);
        doc.layer_mut(1).unwrap().group = Some(Group { open: false });
        assert_eq!(lines(&doc, &BTreeSet::new()), [Line::Layer(1)]);
    }

    #[test]
    fn the_rows_of_the_layers_that_are_not_in_solo_are_dimmed() {
        assert!(!dimmed(None, 0), "no solo, no row is dimmed");
        assert!(!dimmed(Some(1..2), 1), "the layer in solo is not");
        assert!(dimmed(Some(1..2), 0));
        assert!(dimmed(Some(1..2), 2));
        assert!(!dimmed(Some(0..2), 0), "nor what a group in solo holds");
    }

    #[test]
    fn an_unfolded_layer_lists_its_animated_effect_settings() {
        use asciitect_core::LiveEffect;
        use asciitect_core::effects::{Effect, ParamValue};
        let mut doc = two();
        let mut hue = LiveEffect::new(Effect::Hue);
        hue.set(1, Some(0), ParamValue::Number(10));
        hue.set(2, Some(0), ParamValue::Number(10));
        let mut glyph = LiveEffect::new(Effect::ReplaceGlyph);
        glyph.set(0, Some(0), ParamValue::Glyph(None));
        let mut motion = (*doc.layers()[0].motion).clone();
        motion.effects = vec![hue, LiveEffect::new(Effect::Levels), glyph];
        *doc.layer_mut(0).unwrap().motion = motion;
        let rows = lines(&doc, &BTreeSet::from([0]));
        let param = |effect, param| Line::Track(0, TrackId::Param { effect, param });
        assert_eq!(rows.len(), 2 + Property::ALL.len() + 3);
        assert_eq!(rows[6], Line::Track(0, TrackId::Pose(Property::Opacity)));
        // In the order of the stack, then of the declaration; a setting without keys has none.
        assert_eq!(rows[7..], [param(0, 1), param(0, 2), param(2, 0)]);
    }
}
