//! Ways to change the canvas size: the button in the top bar with the small panel it opens,
//! and the handles around the canvas.

use asciitect_core::{Align, Anchor, CellGeometry, CellShape, MAX_CANVAS};
use eframe::egui::{
    Checkbox, CursorIcon, Key, Painter, PointerButton, Popup, PopupCloseBehavior, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::dialogs::number;
use crate::editor::{Editor, HandleDrag, ResizePreview};
use crate::theme;

/// Name of the button that applies the size asked for.
pub const APPLY: &str = "Apply";

/// Name of the box that gives the cells the shape of a square.
pub const SQUARE_CELLS: &str = "Square cells";

/// What the line under the Square cells box says when the font's cells are square already.
pub const ALREADY_SQUARE: &str = "Your font's cells are already square";

/// The sentence under the size panel's fields; its width is the panel's width.
pub const BORDER_HINT: &str = "Drag a canvas border to resize one side.";

/// What hovering the Square cells box says.
const SQUARE_CELLS_TIP: &str = "Widen or heighten each cell to a square; glyphs keep their size";

/// Side of a canvas handle, in points.
const HANDLE_SIZE: f32 = 10.0;

/// How far a handle's center lies outside the canvas image, in points.
const HANDLE_OFFSET: f32 = 9.0;

/// How far from the canvas image the handles reach, in points: the canvas is fitted into the
/// area minus this on every side, so that they stay inside it.
pub const HANDLE_GUTTER: f32 = HANDLE_OFFSET + HANDLE_SIZE / 2.0;

/// How far the size label sits from the pointer while a handle is dragged, in points.
const LABEL_OFFSET: f32 = 14.0;

/// One of the eight grips around the canvas image: four sides and four corners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Handle {
    pub const ALL: [Handle; 8] = [
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    /// Accessible name of the handle.
    pub fn name(self) -> &'static str {
        match self {
            Self::Left => "Resize handle left",
            Self::Right => "Resize handle right",
            Self::Top => "Resize handle top",
            Self::Bottom => "Resize handle bottom",
            Self::TopLeft => "Resize handle top left",
            Self::TopRight => "Resize handle top right",
            Self::BottomLeft => "Resize handle bottom left",
            Self::BottomRight => "Resize handle bottom right",
        }
    }

    /// The part of the drawing that stays put: the side opposite to the handle.
    pub fn anchor(self) -> Anchor {
        let (h, v) = self.pull();
        let stays = |pull: i64| if pull < 0 { Align::End } else { Align::Start };
        Anchor {
            h: stays(h),
            v: stays(v),
        }
    }

    /// The canvas size once this handle moved by `delta` cells, kept within the limits.
    pub fn dragged_size(self, size: (u32, u32), delta: (i32, i32)) -> (u32, u32) {
        let (h, v) = self.pull();
        let side = |size: u32, pull: i64, delta: i32| {
            (i64::from(size) + pull * i64::from(delta)).clamp(1, i64::from(MAX_CANVAS)) as u32
        };
        (side(size.0, h, delta.0), side(size.1, v, delta.1))
    }

    /// How a move to the right, then downward, changes the width and the height:
    /// 1 grows, -1 shrinks, 0 leaves that side alone.
    fn pull(self) -> (i64, i64) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Top => (0, -1),
            Self::Bottom => (0, 1),
            Self::TopLeft => (-1, -1),
            Self::TopRight => (1, -1),
            Self::BottomLeft => (-1, 1),
            Self::BottomRight => (1, 1),
        }
    }

    fn cursor(self) -> CursorIcon {
        match self {
            Self::Left | Self::Right => CursorIcon::ResizeHorizontal,
            Self::Top | Self::Bottom => CursorIcon::ResizeVertical,
            Self::TopLeft | Self::BottomRight => CursorIcon::ResizeNwSe,
            Self::TopRight | Self::BottomLeft => CursorIcon::ResizeNeSw,
        }
    }

    /// Where the handle sits around `image`, or `None` when its center is out of `area`.
    fn rect(self, area: Rect, image: Rect) -> Option<Rect> {
        let (h, v) = self.pull();
        let place = |pull: i64, min: f32, max: f32| match pull {
            -1 => min - HANDLE_OFFSET,
            1 => max + HANDLE_OFFSET,
            _ => (min + max) / 2.0,
        };
        let center = pos2(
            place(h, image.min.x, image.max.x),
            place(v, image.min.y, image.max.y),
        );
        area.contains(center)
            .then(|| Rect::from_center_size(center, Vec2::splat(HANDLE_SIZE)))
    }

    /// The entire border can be dragged. Its hit area stays outside the cells so it
    /// never steals a stroke along the first or last row.
    fn hit_rect(self, area: Rect, image: Rect) -> Option<Rect> {
        let half = HANDLE_SIZE / 2.0;
        let rect = match self {
            Self::Left | Self::Right => {
                let x = if self == Self::Left {
                    image.left() - HANDLE_OFFSET
                } else {
                    image.right() + HANDLE_OFFSET
                };
                Rect::from_min_max(pos2(x - half, image.top()), pos2(x + half, image.bottom()))
            }
            Self::Top | Self::Bottom => {
                let y = if self == Self::Top {
                    image.top() - HANDLE_OFFSET
                } else {
                    image.bottom() + HANDLE_OFFSET
                };
                Rect::from_min_max(pos2(image.left(), y - half), pos2(image.right(), y + half))
            }
            _ => self.rect(area, image)?,
        }
        .intersect(area);
        rect.is_positive().then_some(rect)
    }
}

/// The size button's text, e.g. "80 × 25".
pub fn size_label(cols: u32, rows: u32) -> String {
    format!("{cols} × {rows}")
}

/// What the Square cells box says about the size of a cell, for a font whose glyphs measure
/// `glyph_w` by `glyph_h` pixels, once its cells have `shape`. A font whose glyphs are square
/// already has nothing to ask for, whatever the shape.
pub fn cell_line(glyph_w: u32, glyph_h: u32, shape: CellShape) -> String {
    if glyph_w == glyph_h {
        return ALREADY_SQUARE.to_owned();
    }
    let cell = CellGeometry::new(glyph_w, glyph_h, shape);
    let (w, h) = (cell.cell_w, cell.cell_h);
    match shape {
        CellShape::Native => format!("Each cell: {w} × {h} pixels"),
        CellShape::Square => {
            format!("Each cell: {w} × {h} pixels (glyphs stay {glyph_w} × {glyph_h}, centered)")
        }
    }
}

/// What the size panel keeps between frames: whether it is open, and the size and the cell
/// shape asked for.
#[derive(Default)]
pub struct ResizePanel {
    pub open: bool,
    pub cols: u32,
    pub rows: u32,
    pub anchor: Anchor,
    /// Whether the Square cells box is checked.
    pub square: bool,
}

/// The cell shape that the Square cells box asks for, as it is `checked` or not.
fn shape_of(checked: bool) -> CellShape {
    if checked {
        CellShape::Square
    } else {
        CellShape::Native
    }
}

/// Pins the width of the size panel to that of its hint, so that it is the same whatever the box
/// says: the grey line, which can be longer, wraps inside it.
fn pin_width(ui: &mut Ui) {
    let font = TextStyle::Body.resolve(ui.style());
    let hint = ui
        .painter()
        .layout_no_wrap(BORDER_HINT.to_owned(), font, theme::TEXT);
    ui.set_max_width(hint.size().x.ceil());
}

/// The Square cells box, and under it the size of a cell once it is as checked. `enabled` is
/// false where the box could not change anything: the font's cells are square and the drawing's
/// are not. `glyph` is the width and height of the font's glyphs, in pixels. Returns the box.
fn square_cells(ui: &mut Ui, checked: &mut bool, enabled: bool, glyph: (u32, u32)) -> Response {
    let square_cells = ui
        .add_enabled(enabled, Checkbox::new(checked, SQUARE_CELLS))
        .on_hover_text(SQUARE_CELLS_TIP);
    ui.weak(cell_line(glyph.0, glyph.1, shape_of(*checked)));
    square_cells
}

/// The button showing the canvas size; a click opens or closes the panel under it.
/// While the panel is open the editor previews the size and the cell shape it asks for.
pub fn size_button(ui: &mut Ui, editor: &mut Editor, panel: &mut ResizePanel) {
    let doc = editor.session.doc();
    let (cols, rows) = (doc.cols(), doc.rows());
    let glyph = (doc.font.cell_w(), doc.font.cell_h());
    // Keyed on the drawing, not on the box: a square drawing can always go back to native.
    let can_change_shape = glyph.0 != glyph.1 || doc.cell_shape() == CellShape::Square;
    let button = ui
        .button(size_label(cols, rows))
        .on_hover_text("Canvas size");
    let mut just_opened = false;
    if button.clicked() {
        panel.open = !panel.open;
        if panel.open {
            (panel.cols, panel.rows, panel.anchor) = (cols, rows, Anchor::CENTER);
            panel.square = doc.cell_shape() == CellShape::Square;
            just_opened = true;
        }
    }
    let applied = Popup::from_response(&button)
        .open_bool(&mut panel.open)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            pin_width(ui);
            number(ui, "Columns", &mut panel.cols, MAX_CANVAS);
            number(ui, "Rows", &mut panel.rows, MAX_CANVAS);
            let square_cells = square_cells(ui, &mut panel.square, can_change_shape, glyph);
            ui.weak(BORDER_HINT);
            // The Enter that opened the panel is not an Apply, and on the box it only toggles it.
            let enter = !just_opened
                && !square_cells.has_focus()
                && ui.input(|i| i.key_pressed(Key::Enter));
            ui.button(APPLY).clicked() || enter
        })
        .is_some_and(|shown| shown.inner);
    if applied {
        editor
            .reshape(panel.cols, panel.rows, panel.anchor, shape_of(panel.square))
            .ok();
        panel.open = false;
    }
    // A handle drag on the canvas owns the preview while it lasts; the panel is shut then.
    if panel.open {
        editor.resize_preview = Some(ResizePreview {
            cols: panel.cols,
            rows: panel.rows,
            anchor: panel.anchor,
            shape: shape_of(panel.square),
        });
    } else if editor.handle_drag.is_none() {
        editor.resize_preview = None;
    }
}

/// The handles around `image`: dragging one previews, then applies, a new canvas size in
/// whole cells. Returns the handle under the pointer. They are drawn by `paint_handles`,
/// once the canvas itself is.
pub fn handles(ui: &Ui, editor: &mut Editor, area: Rect, image: Rect) -> Option<Handle> {
    let mut hovered = None;
    for handle in Handle::ALL {
        let Some(rect) = handle.hit_rect(area, image) else {
            continue;
        };
        let response = ui.interact(rect, ui.id().with(handle.name()), Sense::drag());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, handle.name()));
        if response.hovered() || response.dragged() {
            ui.ctx().set_cursor_icon(handle.cursor());
        }
        if response.hovered() {
            hovered = Some(handle);
        }
        if response.drag_started_by(PointerButton::Primary)
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            editor.handle_drag = Some(HandleDrag {
                handle,
                start,
                cancelled: false,
            });
        }
        if editor.handle_drag.is_some_and(|drag| drag.handle == handle) {
            follow_drag(
                ui,
                editor,
                image,
                response.drag_stopped_by(PointerButton::Primary),
            );
        }
    }
    // A drag whose handle vanished (the window was resized under it) ends without applying.
    if let Some(drag) = &mut editor.handle_drag
        && !ui.input(|i| i.pointer.primary_down())
    {
        drag.cancelled = true;
        follow_drag(ui, editor, image, true);
    }
    hovered
}

/// Moves the preview with the pointer; once `finished`, applies the size unless Escape
/// called the drag off.
fn follow_drag(ui: &Ui, editor: &mut Editor, image: Rect, finished: bool) {
    let Some(mut drag) = editor.handle_drag else {
        return;
    };
    drag.cancelled |= ui.input(|i| i.key_pressed(Key::Escape));
    let doc = editor.session.doc();
    let current = (doc.cols(), doc.rows());
    // The pointer may have left the window: keep the last size then.
    let size = ui
        .input(|i| i.pointer.latest_pos())
        .map(|pos| {
            let cell = vec2(
                image.width() / current.0 as f32,
                image.height() / current.1 as f32,
            );
            let moved = (pos - drag.start) / cell;
            let delta = (moved.x.round() as i32, moved.y.round() as i32);
            drag.handle.dragged_size(current, delta)
        })
        .or(editor.resize_preview.map(|p| (p.cols, p.rows)))
        .unwrap_or(current);
    if finished {
        editor.handle_drag = None;
        editor.resize_preview = None;
        if !drag.cancelled && size != current {
            editor.resize(size.0, size.1, drag.handle.anchor()).ok();
            // The canvas was laid out for the old size: draw it again.
            ui.ctx().request_repaint();
        }
    } else {
        editor.handle_drag = Some(drag);
        editor.resize_preview = (!drag.cancelled).then_some(ResizePreview {
            cols: size.0,
            rows: size.1,
            anchor: drag.handle.anchor(),
            shape: editor.session.doc().cell_shape(),
        });
    }
}

/// Where the size label goes while a handle is dragged: below and right of the pointer,
/// flipped to its other side when that would leave `area`, then kept inside.
fn label_rect(pointer: Pos2, size: Vec2, area: Rect) -> Rect {
    let mut min = pointer + Vec2::splat(LABEL_OFFSET);
    if min.x + size.x > area.right() {
        min.x = pointer.x - LABEL_OFFSET - size.x;
    }
    if min.y + size.y > area.bottom() {
        min.y = pointer.y - LABEL_OFFSET - size.y;
    }
    // A pointer far outside the area flips the label out of it too.
    let min = pos2(
        min.x.min(area.right() - size.x).max(area.left()),
        min.y.min(area.bottom() - size.y).max(area.top()),
    );
    Rect::from_min_size(min, size)
}

/// Draws the handles, and the size being asked for next to the pointer during a drag.
pub fn paint_handles(
    painter: &Painter,
    editor: &Editor,
    area: Rect,
    image: Rect,
    hovered: Option<Handle>,
) {
    let dragged = editor.handle_drag.map(|drag| drag.handle);
    for handle in Handle::ALL {
        let Some(rect) = handle.rect(area, image) else {
            continue;
        };
        let active = hovered == Some(handle) || dragged == Some(handle);
        let line = if active { theme::BLUE } else { theme::LINE };
        painter.rect_filled(rect, 2.0, theme::CARD2);
        painter.rect_stroke(rect, 2.0, Stroke::new(1.0, line), StrokeKind::Inside);
    }
    if let Some(preview) = editor.resize_preview.filter(|_| dragged.is_some())
        && let Some(pointer) = painter.ctx().input(|i| i.pointer.latest_pos())
    {
        let font = TextStyle::Body.resolve(&painter.ctx().global_style());
        let label =
            painter.layout_no_wrap(size_label(preview.cols, preview.rows), font, theme::TEXT);
        let rect = label_rect(pointer, label.size(), area);
        painter.galley(rect.min, label, theme::TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cell_line_tells_the_cell_size() {
        use CellShape::{Native, Square};
        assert_eq!(cell_line(8, 16, Native), "Each cell: 8 × 16 pixels");
        assert_eq!(
            cell_line(8, 16, Square),
            "Each cell: 16 × 16 pixels (glyphs stay 8 × 16, centered)"
        );
        assert_eq!(
            cell_line(16, 8, Square),
            "Each cell: 16 × 16 pixels (glyphs stay 16 × 8, centered)"
        );
        assert_eq!(cell_line(8, 8, Square), ALREADY_SQUARE);
        assert_eq!(cell_line(8, 8, Native), ALREADY_SQUARE);
    }

    #[test]
    fn a_visible_border_can_be_dragged_when_its_middle_is_offscreen() {
        let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));
        let image = Rect::from_min_max(pos2(20.0, -100.0), pos2(60.0, 40.0));
        let hit = Handle::Right
            .hit_rect(area, image)
            .expect("visible lower segment");
        assert!(hit.contains(pos2(69.0, 20.0)));
        assert!(!hit.intersects(image));
        assert!(area.contains_rect(hit));
    }

    #[test]
    fn a_handle_moves_its_own_side_and_keeps_the_opposite_one() {
        let size = (10, 6);
        assert_eq!(Handle::Right.dragged_size(size, (3, 9)), (13, 6));
        assert_eq!(Handle::Left.dragged_size(size, (-3, 9)), (13, 6));
        assert_eq!(Handle::Left.dragged_size(size, (4, 0)), (6, 6));
        assert_eq!(Handle::Bottom.dragged_size(size, (9, -2)), (10, 4));
        assert_eq!(Handle::Top.dragged_size(size, (9, -2)), (10, 8));
        assert_eq!(Handle::TopLeft.dragged_size(size, (-1, -1)), (11, 7));
        assert_eq!(Handle::BottomRight.dragged_size(size, (2, 3)), (12, 9));
        let stays = |handle: Handle| (handle.anchor().h, handle.anchor().v);
        assert_eq!(stays(Handle::Right).0, Align::Start);
        assert_eq!(stays(Handle::Left).0, Align::End);
        assert_eq!(stays(Handle::Bottom).1, Align::Start);
        assert_eq!(stays(Handle::Top).1, Align::End);
        assert_eq!(stays(Handle::TopLeft), (Align::End, Align::End));
        assert_eq!(stays(Handle::BottomRight), (Align::Start, Align::Start));
        assert_eq!(stays(Handle::TopRight), (Align::Start, Align::End));
        assert_eq!(stays(Handle::BottomLeft), (Align::End, Align::Start));
    }

    #[test]
    fn a_dragged_size_stays_within_the_limits() {
        assert_eq!(Handle::Left.dragged_size((4, 3), (100, 0)), (1, 3));
        assert_eq!(Handle::Top.dragged_size((4, 3), (0, i32::MAX)), (4, 1));
        assert_eq!(
            Handle::Right.dragged_size((1000, 3), (5000, 0)),
            (MAX_CANVAS, 3)
        );
        assert_eq!(
            Handle::BottomRight.dragged_size((4, 3), (i32::MAX, i32::MAX)),
            (MAX_CANVAS, MAX_CANVAS)
        );
        assert_eq!(Handle::Right.dragged_size((4, 3), (i32::MIN, 0)), (1, 3));
    }

    #[test]
    fn the_size_label_stays_inside_the_area() {
        let area = Rect::from_min_max(pos2(100.0, 50.0), pos2(500.0, 350.0));
        let size = vec2(64.0, 16.0);
        let [left, top, right, bottom] = [area.left(), area.top(), area.right(), area.bottom()];
        let (cx, cy) = (area.center().x, area.center().y);
        let pointers = [
            pos2(cx, cy),
            pos2(left, cy),
            pos2(right, cy),
            pos2(cx, top),
            pos2(cx, bottom),
            pos2(left, top),
            pos2(right, top),
            pos2(left, bottom),
            pos2(right, bottom),
            pos2(left - 80.0, cy),
            pos2(right + 80.0, cy),
            pos2(cx, top - 80.0),
            pos2(cx, bottom + 80.0),
            pos2(right + 500.0, bottom + 500.0),
            pos2(left - 500.0, top - 500.0),
        ];
        for pointer in pointers {
            let rect = label_rect(pointer, size, area);
            assert_eq!(rect.size(), size);
            assert!(area.contains_rect(rect), "{pointer:?} gave {rect:?}");
        }
    }

    #[test]
    fn the_size_label_flips_to_the_other_side_of_the_pointer() {
        let area = Rect::from_min_max(pos2(100.0, 50.0), pos2(500.0, 350.0));
        let size = vec2(64.0, 16.0);
        let free = label_rect(pos2(200.0, 100.0), size, area);
        assert_eq!(
            free.min,
            pos2(214.0, 114.0),
            "below and right of the pointer"
        );
        let near_right = label_rect(pos2(480.0, 100.0), size, area);
        assert!(
            near_right.right() <= 480.0,
            "left of the pointer: {near_right:?}"
        );
        assert_eq!(near_right.top(), 114.0);
        let near_bottom = label_rect(pos2(200.0, 340.0), size, area);
        assert!(
            near_bottom.bottom() <= 340.0,
            "above the pointer: {near_bottom:?}"
        );
        assert_eq!(near_bottom.left(), 214.0);
    }
}
