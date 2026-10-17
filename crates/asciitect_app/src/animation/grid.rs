//! The grid of the timeline: the layers down the left, the frames along the top, a cel where
//! they cross, marked when it holds a drawing. It builds only what is in view, so a long
//! animation costs no more to show than a short one; the names and the frame numbers stay in
//! place while the cels scroll under them.
use eframe::egui::text::TextWrapping;
use eframe::egui::{
    self, Align, Align2, Color32, Id, Key, Layout, Rect, Response, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, UiBuilder, Vec2, WidgetInfo, WidgetText, WidgetType, vec2,
};

use super::AnimationPanel;
use super::selection::FrameSelection;
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::theme;

/// Width of the column of layers, in points.
const NAMES_WIDTH: f32 = 240.0;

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

/// What the grid keeps from one frame of the screen to the next.
#[derive(Default)]
pub struct GridState {
    rename: Option<Rename>,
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
    /// The drawing's revision and layer count when the field opened: any change to the
    /// drawing closes the field, so a name never lands on another layer.
    revision: u64,
    layers: usize,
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
        let last = ((self.viewport.max.x - NAMES_WIDTH) / self.column).ceil().max(0.0) as usize;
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
    if panel.grid.rename.as_ref().is_some_and(|rename| {
        rename.layer != session.layer()
            || rename.revision != session.revision()
            || rename.layers != layers
    }) {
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
            })
        })
        .inner;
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
        session.revision(),
        session.doc().frames().len(),
    )
}

fn cels(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let picked = picked(editor, &panel.selection);
    let faint = LINE_FAINT;
    for row in place.rows() {
        let layer = place.layers - 1 - row;
        for f in place.columns() {
            let session = &editor.session;
            let rect = place.cel(row, f);
            let current_layer = session.layer() == layer;
            let current_frame = session.frame() == f;
            let fill = match (current_layer, current_frame) {
                (true, true) => Some(CURRENT_BOTH),
                (true, false) | (false, true) => Some(theme::CARD2),
                (false, false) => picked.contains(&f).then_some(PICKED),
            };
            let painter = ui.painter();
            if let Some(fill) = fill {
                painter.rect_filled(rect, 0.0, fill);
            }
            if picked.contains(&f) && !current_frame && current_layer {
                painter.rect_filled(rect, 0.0, PICKED);
            }
            painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
            painter.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, faint));
            let drawn = session.doc().cel(layer, f).is_some_and(|cel| !cel.is_blank());
            let visible = session.doc().layers()[layer].visible;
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
                painter.circle_stroke(center, 4.5, Stroke::new(1.5, theme::DIM.gamma_multiply(fade)));
            }
            if current_layer && current_frame {
                painter.rect_stroke(
                    rect.shrink2(vec2(4.0, 3.0)),
                    4.0,
                    Stroke::new(2.0, theme::BLUE),
                    StrokeKind::Inside,
                );
            }
            let name = format!("Layer {}, frame {}", layer + 1, f + 1);
            let response = ui.interact(rect, Id::new(("timeline-cel", layer, f)), Sense::click());
            response.widget_info(|| {
                let mut info = WidgetInfo::selected(
                    WidgetType::SelectableLabel,
                    true,
                    current_layer && current_frame,
                    &name,
                );
                info.current_text_value = Some(if drawn { "drawn" } else { "empty" }.into());
                info
            });
            if response.hovered() {
                hover_outline(ui, rect);
            }
            if response.clicked() {
                panel.playback.stop();
                panel.grid.rename = None;
                panel.selection = FrameSelection::single();
                editor.session.set_layer(layer);
                editor.session.set_frame(f);
            }
        }
    }
}

/// The lines between the columns, fainter than those between the rows.
const LINE_FAINT: Color32 = Color32::from_rgba_premultiplied(22, 26, 31, 140);

fn names(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    for row in place.rows() {
        let layer = place.layers - 1 - row;
        let rect = place.name(row);
        let session = &editor.session;
        let current = session.layer() == layer;
        let properties = session.doc().layers()[layer].clone();
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, if current { theme::CARD2 } else { theme::BG });
        painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
        painter.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, theme::LINE));
        let toggle = |i: f32| {
            Rect::from_center_size(
                egui::pos2(
                    rect.left() + 6.0 + TOGGLE_SIZE / 2.0 + i * (TOGGLE_SIZE + 2.0),
                    rect.center().y,
                ),
                Vec2::splat(TOGGLE_SIZE),
            )
        };
        let (eye, lock) = (toggle(0.0), toggle(1.0));
        let number = layer + 1;
        let shown = layer_toggle(
            ui,
            eye,
            if properties.visible {
                (Icon::Eye, theme::TEXT)
            } else {
                (Icon::EyeClosed, theme::DIM)
            },
            &format!("Layer {number} visible"),
            if properties.visible {
                "Hide the layer"
            } else {
                "Show the layer"
            },
            properties.visible,
        );
        let held = layer_toggle(
            ui,
            lock,
            if properties.locked {
                (Icon::Lock, theme::TEXT)
            } else {
                (Icon::Unlock, theme::DIM.gamma_multiply(0.4))
            },
            &format!("Layer {number} locked"),
            if properties.locked {
                "Unlock the layer"
            } else {
                "Lock the layer: drawing leaves it alone"
            },
            properties.locked,
        );
        if shown.clicked() || held.clicked() {
            let mut changed = properties.clone();
            if shown.clicked() {
                changed.visible = !changed.visible;
            } else {
                changed.locked = !changed.locked;
            }
            panel.playback.stop();
            editor.session.update_layer_at(layer, changed);
        }
        let name_rect = Rect::from_x_y_ranges(lock.right() + 8.0..=rect.right() - 6.0, rect.y_range());
        if panel.grid.rename.as_ref().is_some_and(|rename| rename.layer == layer) {
            name_field(ui, editor, panel, name_rect);
        } else {
            layer_name(ui, editor, panel, name_rect, layer, &properties, current);
        }
    }
}

/// The eye or the padlock of a layer: a switch drawn as `icon` in its `color`.
fn layer_toggle(
    ui: &Ui,
    rect: Rect,
    (icon, color): (Icon, Color32),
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
    icons::paint(ui.painter(), rect, icon, color);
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
    let response = ui.interact(rect, Id::new(("timeline-name", layer)), Sense::click());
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
    if response.double_clicked() {
        panel.grid.rename = Some(Rename {
            layer,
            revision: editor.session.revision(),
            layers: editor.session.doc().layers().len(),
            name: properties.name.clone(),
            focused: false,
        });
    } else if response.clicked() {
        panel.playback.stop();
        panel.grid.rename = None;
        editor.session.set_layer(layer);
    }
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
    let rename = panel.grid.rename.take().expect("the field is open");
    let name = rename.name.trim();
    if ui.input(|i| i.key_pressed(Key::Escape)) || name.is_empty() {
        return;
    }
    let mut layer = editor.session.doc().layers()[rename.layer].clone();
    layer.name = name.to_owned();
    panel.playback.stop();
    editor.session.update_layer_at(rename.layer, layer);
}

fn headers(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel, place: &Placement) {
    let picked = picked(editor, &panel.selection);
    let strip = Rect::from_min_size(
        place.view().min,
        vec2(place.view().width(), HEADER_HEIGHT),
    );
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
        painter.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, LINE_FAINT));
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
        let name = format!("Frame {}", f + 1);
        let response = ui.interact(rect, Id::new(("timeline-frame", f)), Sense::click());
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, picked.contains(&f), &name)
        });
        if response.hovered() {
            hover_outline(ui, rect);
        }
        let response = response.on_hover_text(format!("{name} · {ms} ms"));
        if response.clicked() {
            panel.playback.stop();
            panel.grid.rename = None;
            let session = &mut editor.session;
            if ui.input(|i| i.modifiers.shift) {
                panel
                    .selection
                    .extend(session.frame(), f, session.revision());
            } else {
                panel.selection = FrameSelection::single();
            }
            session.set_frame(f);
        }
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
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, theme::BG);
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, theme::LINE));
    painter.vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, theme::LINE));
    let inside = rect.shrink2(vec2(8.0, 0.0));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inside)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.label(egui::RichText::new("Layers").small().weak());
            ui.add_space(6.0);
            let session = &editor.session;
            let layer = session.layer();
            let count = session.doc().layers().len();
            let locked = session.doc().layers()[layer].locked;
            let add = icons::button(ui, Icon::AddLayer, "Add layer", "Add a layer above", false, true);
            let delete_tip = if count == 1 {
                "A drawing keeps at least one layer"
            } else if locked {
                "Layer is locked"
            } else {
                "Delete the layer"
            };
            let delete = icons::button(
                ui,
                Icon::Trash,
                "Delete layer",
                delete_tip,
                false,
                count > 1 && !locked,
            );
            let up = icons::button(
                ui,
                Icon::MoveLayerUp,
                "Move layer up",
                "Move the layer up",
                false,
                layer + 1 < count,
            );
            let down = icons::button(
                ui,
                Icon::MoveLayerDown,
                "Move layer down",
                "Move the layer down",
                false,
                layer > 0,
            );
            let session = &mut editor.session;
            let acted = add.clicked() || delete.clicked() || up.clicked() || down.clicked();
            if add.clicked() {
                session.insert_layer();
            } else if delete.clicked() {
                session.delete_layer();
            } else if up.clicked() {
                session.move_layer(layer + 1);
            } else if down.clicked() {
                session.move_layer(layer - 1);
            }
            if acted {
                panel.playback.stop();
                panel.grid.rename = None;
            }
        },
    );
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
