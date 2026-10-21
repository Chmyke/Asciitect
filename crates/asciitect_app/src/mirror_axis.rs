//! The mirror axes on the canvas: a dashed line over the image for each axis that is on, and a
//! triangle handle beyond the edge of the image that moves it by half cells.

use asciitect_core::Mirror;
use eframe::egui::{
    CursorIcon, Key, Painter, PointerButton, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2,
    WidgetInfo, WidgetType, pos2,
};

use crate::editor::Editor;
use crate::resize::{HANDLE_OFFSET, HANDLE_SIZE};
use crate::theme;

/// What hovering an axis handle says.
pub const DRAG_TIP: &str = "Drag to move the axis";

/// Width of the dashed axis, in points.
const AXIS_WIDTH: f32 = 1.5;

/// Length of a dash of the axis, and of the gap after it, in points.
const DASH: f32 = 4.0;
const GAP: f32 = 3.0;

/// Which axis a handle moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// The left-right axis, a vertical line: its handle sits above the image.
    Vertical,
    /// The top-bottom axis, a horizontal line: its handle sits left of the image.
    Horizontal,
}

impl Axis {
    /// Both axes, in the order they take the pointer and are painted.
    pub const BOTH: [Axis; 2] = [Axis::Vertical, Axis::Horizontal];

    /// Accessible name of the axis's handle.
    pub fn name(self) -> &'static str {
        match self {
            Self::Vertical => "Mirror axis left-right",
            Self::Horizontal => "Mirror axis top-bottom",
        }
    }

    /// Where this axis lies in `mirror`, in half cells; `None` when it is off.
    fn of(self, mirror: Mirror) -> Option<u32> {
        match self {
            Self::Vertical => mirror.vertical,
            Self::Horizontal => mirror.horizontal,
        }
    }

    /// `mirror` with this axis at `at`.
    fn moved(self, mirror: Mirror, at: u32) -> Mirror {
        match self {
            Self::Vertical => Mirror {
                vertical: Some(at),
                ..mirror
            },
            Self::Horizontal => Mirror {
                horizontal: Some(at),
                ..mirror
            },
        }
    }

    /// The pointer's travel along the direction the axis moves in.
    fn along(self, travel: Vec2) -> f32 {
        match self {
            Self::Vertical => travel.x,
            Self::Horizontal => travel.y,
        }
    }

    /// Half a cell on screen across the axis, in points, and the cells on that side.
    fn half_cell(self, image: Rect, cols: u32, rows: u32) -> (f32, u32) {
        match self {
            Self::Vertical => (image.width() / (2 * cols) as f32, cols),
            Self::Horizontal => (image.height() / (2 * rows) as f32, rows),
        }
    }

    fn cursor(self) -> CursorIcon {
        match self {
            Self::Vertical => CursorIcon::ResizeHorizontal,
            Self::Horizontal => CursorIcon::ResizeVertical,
        }
    }
}

/// The axis being dragged: where it was, and where the pointer has it now, in half cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisDrag {
    pub axis: Axis,
    pub from: u32,
    pub at: u32,
    /// Where the pointer was pressed, on screen.
    pub start: Pos2,
    /// The axes and the canvas size at the press: the drag only holds while they stay.
    pub mirror: Mirror,
    pub size: (u32, u32),
}

impl AxisDrag {
    /// Whether the drawing is still as it was at the press: an undo, a redo or a resize in the
    /// middle of the drag makes it stale.
    fn holds(&self, mirror: Mirror, size: (u32, u32)) -> bool {
        self.mirror == mirror && self.size == size
    }
}

/// Where the axis at `at` half cells crosses the image on screen: an x for the vertical axis,
/// a y for the horizontal one.
fn line_place(axis: Axis, at: u32, image: Rect, cols: u32, rows: u32) -> f32 {
    let (half, _) = axis.half_cell(image, cols, rows);
    let start = match axis {
        Axis::Vertical => image.min.x,
        Axis::Horizontal => image.min.y,
    };
    start + at as f32 * half
}

/// Where a handle sits around `image`, or `None` when that edge of the image is off `area`.
pub fn handle_rect(
    axis: Axis,
    at: u32,
    area: Rect,
    image: Rect,
    cols: u32,
    rows: u32,
) -> Option<Rect> {
    let place = line_place(axis, at, image, cols, rows);
    let center = match axis {
        Axis::Vertical => pos2(place, image.top() - HANDLE_OFFSET),
        Axis::Horizontal => pos2(image.left() - HANDLE_OFFSET, place),
    };
    area.contains(center)
        .then(|| Rect::from_center_size(center, Vec2::splat(HANDLE_SIZE)))
}

/// Where each axis shows: the dragged one where the pointer has it, the others where they lie.
fn shown(editor: &Editor, axis: Axis) -> Option<u32> {
    let mirror = editor.session.mirror();
    let doc = editor.session.doc();
    match editor.axis_drag {
        Some(drag) if drag.axis == axis && drag.holds(mirror, (doc.cols(), doc.rows())) => {
            Some(drag.at)
        }
        _ => axis.of(mirror),
    }
}

/// Takes the pointer on the handles; returns the hovered one.
pub fn handles(ui: &mut Ui, editor: &mut Editor, area: Rect, image: Rect) -> Option<Axis> {
    let doc = editor.session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let mut hovered = None;
    for axis in Axis::BOTH {
        let Some(rect) =
            shown(editor, axis).and_then(|at| handle_rect(axis, at, area, image, cols, rows))
        else {
            continue;
        };
        let response = ui
            .interact(rect, ui.id().with(axis.name()), Sense::drag())
            .on_hover_text(DRAG_TIP);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, axis.name()));
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(axis.cursor());
        }
        if response.hovered() {
            hovered = Some(axis);
        }
        let mirror = editor.session.mirror();
        if response.drag_started_by(PointerButton::Primary)
            && let Some(at) = axis.of(mirror)
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            editor.axis_drag = Some(AxisDrag {
                axis,
                from: at,
                at,
                start,
                mirror,
                size: (cols, rows),
            });
        }
    }
    follow_drag(ui, editor, image, cols, rows);
    hovered
}

/// Moves the dragged axis with the pointer, by half cells within the image. Escape puts it back
/// where it was; the release applies it, as one undo step, when it moved. A drag whose axes or
/// canvas changed under it (an undo, a redo) ends without a step.
fn follow_drag(ui: &Ui, editor: &mut Editor, image: Rect, cols: u32, rows: u32) {
    let Some(mut drag) = editor.axis_drag else {
        return;
    };
    if ui.input(|i| i.key_pressed(Key::Escape))
        || !drag.holds(editor.session.mirror(), (cols, rows))
    {
        editor.axis_drag = None;
        return;
    }
    // The travel since the press, so that grabbing the triangle off its tip makes no jump. The
    // pointer of this frame counts, the release frame's too; off the window, the axis stays.
    if let Some(pos) = ui.input(|i| i.pointer.latest_pos()) {
        drag.at = moved_to(drag.axis, drag.from, pos - drag.start, image, cols, rows);
    }
    if !ui.input(|i| i.pointer.primary_down()) {
        editor.axis_drag = None;
        if drag.at != drag.from {
            editor
                .session
                .set_mirror(drag.axis.moved(drag.mirror, drag.at));
        }
        return;
    }
    editor.axis_drag = Some(drag);
}

/// Where an axis that was at `from` half cells lies once the pointer travelled `travel`: the
/// nearest half cell, kept within 1 ..= 2 × side − 1.
fn moved_to(axis: Axis, from: u32, travel: Vec2, image: Rect, cols: u32, rows: u32) -> u32 {
    let (half, side) = axis.half_cell(image, cols, rows);
    let steps = (axis.along(travel) / half).round();
    let last = (2.0 * f64::from(side) - 1.0).max(1.0);
    (f64::from(from) + f64::from(steps)).clamp(1.0, last) as u32
}

/// The triangle of a handle in `rect`, its tip toward the image.
fn triangle(axis: Axis, rect: Rect) -> Vec<Pos2> {
    match axis {
        Axis::Vertical => vec![rect.left_top(), rect.right_top(), rect.center_bottom()],
        Axis::Horizontal => vec![rect.left_top(), rect.right_center(), rect.left_bottom()],
    }
}

/// Paints each axis that is on, and its handle, over the cells and the grid.
pub fn paint(painter: &Painter, editor: &Editor, area: Rect, image: Rect, hovered: Option<Axis>) {
    let doc = editor.session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let dragged = editor.axis_drag.map(|drag| drag.axis);
    for axis in Axis::BOTH {
        let Some(at) = shown(editor, axis) else {
            continue;
        };
        let place = line_place(axis, at, image, cols, rows);
        let ends = match axis {
            Axis::Vertical => [pos2(place, image.top()), pos2(place, image.bottom())],
            Axis::Horizontal => [pos2(image.left(), place), pos2(image.right(), place)],
        };
        painter.extend(Shape::dashed_line(
            &ends,
            Stroke::new(AXIS_WIDTH, theme::VIOLET),
            DASH,
            GAP,
        ));
        if let Some(rect) = handle_rect(axis, at, area, image, cols, rows) {
            let active = hovered == Some(axis) || dragged == Some(axis);
            let outline = if active {
                Stroke::new(1.0, theme::TEXT)
            } else {
                Stroke::NONE
            };
            painter.add(Shape::convex_polygon(
                triangle(axis, rect),
                theme::VIOLET,
                outline,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::vec2;

    fn image() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(160.0, 80.0))
    }

    #[test]
    fn an_axis_lies_on_a_border_or_in_the_middle_of_a_cell() {
        // 16 x 8 cells of 10 points.
        assert_eq!(line_place(Axis::Vertical, 16, image(), 16, 8), 180.0);
        assert_eq!(line_place(Axis::Vertical, 1, image(), 16, 8), 105.0);
        assert_eq!(line_place(Axis::Horizontal, 8, image(), 16, 8), 90.0);
        assert_eq!(line_place(Axis::Horizontal, 3, image(), 16, 8), 65.0);
    }

    #[test]
    fn the_travel_moves_the_axis_by_whole_half_cells_inside_the_image() {
        let at = |travel: Vec2| moved_to(Axis::Vertical, 16, travel, image(), 16, 8);
        assert_eq!(at(vec2(0.0, 40.0)), 16, "across the axis only");
        assert_eq!(at(vec2(2.4, 0.0)), 16);
        assert_eq!(at(vec2(2.6, 0.0)), 17);
        assert_eq!(at(vec2(-15.0, 0.0)), 13);
        assert_eq!(at(vec2(1e6, 0.0)), 31);
        assert_eq!(at(vec2(-1e6, 0.0)), 1);
        assert_eq!(
            moved_to(Axis::Horizontal, 8, vec2(0.0, 1e6), image(), 16, 8),
            15
        );
        assert_eq!(
            moved_to(Axis::Vertical, 1, vec2(9.0, 0.0), image(), 1, 1),
            1
        );
    }

    #[test]
    fn a_handle_sits_beyond_the_edge_it_points_at_while_that_edge_shows() {
        let area = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 300.0));
        let top = handle_rect(Axis::Vertical, 16, area, image(), 16, 8).unwrap();
        assert_eq!(top.center(), pos2(180.0, 50.0 - HANDLE_OFFSET));
        assert_eq!(top.size(), Vec2::splat(HANDLE_SIZE));
        let left = handle_rect(Axis::Horizontal, 8, area, image(), 16, 8).unwrap();
        assert_eq!(left.center(), pos2(100.0 - HANDLE_OFFSET, 90.0));
        let high = image().translate(vec2(0.0, -60.0));
        assert_eq!(handle_rect(Axis::Vertical, 16, area, high, 16, 8), None);
    }
}
