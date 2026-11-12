//! The handles that transform the selection with the Select tool, in the manner of Photoshop and
//! of the handles of Shotoshot: a square at each corner and in the middle of each side scales
//! the cells (past the opposite side, a mirror), and near a corner but outside the box, the
//! pointer turns them. A turn keeps to steps of 15 degrees, of 45 with Shift; Ctrl leaves it
//! free. Shift keeps the proportions of a scale, Alt scales from the middle. The cells float
//! until they are placed: Enter, Apply, or a press outside the box; Escape gives them back.
//!
//! The geometry and the drags are worked out in screen points by pure functions, which the
//! tests check without a window; `gestures`, `cursor` and `paint` put them on the canvas.

use asciitect_core::{Session, Tool, TransformFrame, transform::Transform};
use eframe::egui::{
    self, Color32, CursorIcon, Modifiers, PointerButton, Pos2, Rect, Response, Shape, Stroke, Ui,
    Vec2, vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Side of a handle, in points.
const HANDLE: f32 = 8.0;
/// How far from a handle a press still takes it, in points.
const HANDLE_REACH: f32 = 7.0;
/// How far from a corner, outside the box, the pointer turns the cells, in points.
const ROTATE_REACH: f32 = 24.0;
/// The steps of a turn: by default, with Shift.
const STEP: f64 = 15.0;
const SHIFT_STEP: f64 = 45.0;
/// The smallest scale a drag gives, so that the cells never fold to nothing.
const LEAST_SCALE: f64 = 0.01;

/// What a press on the frame takes hold of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grip {
    /// The handle at `(i, j)` of the box: -1 left or top, 0 middle, 1 right or bottom.
    Scale(i8, i8),
    /// Near a corner, outside the box.
    Rotate,
}

/// The box of a transformation on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    /// Where the middle of the transformed box is.
    pub center: Pos2,
    /// The untransformed box: its size, in points.
    pub size: Vec2,
    /// The size of a cell, in points.
    pub cell: Vec2,
    pub transform: Transform,
    /// The offset of the transformation, in cells.
    pub offset: (i32, i32),
}

/// `v` turned clockwise by `angle` degrees on the screen, where y goes down.
fn rotated(v: Vec2, angle: f64) -> Vec2 {
    let (sin, cos) = angle.to_radians().sin_cos();
    let (x, y) = (f64::from(v.x), f64::from(v.y));
    vec2((x * cos - y * sin) as f32, (x * sin + y * cos) as f32)
}

impl Frame {
    /// The frame of `frame` on the canvas drawn in `image`, the cells of the current layer
    /// shown where its pose puts them.
    pub fn of(frame: TransformFrame, session: &Session, image: Rect) -> Frame {
        let (cols, rows) = (session.doc().cols(), session.doc().rows());
        let cell = vec2(image.width() / cols as f32, image.height() / rows as f32);
        let (x, y) = crate::canvas_overlay::on_screen(session, (frame.x, frame.y));
        let corner = image.min + vec2(x as f32 * cell.x, y as f32 * cell.y);
        let size = vec2(frame.w as f32 * cell.x, frame.h as f32 * cell.y);
        let offset = vec2(
            frame.offset.0 as f32 * cell.x,
            frame.offset.1 as f32 * cell.y,
        );
        Frame {
            center: corner + size / 2.0 + offset,
            size,
            cell,
            transform: frame.transform,
            offset: frame.offset,
        }
    }

    /// The point `(u, v)` of the box, each from -1 (left, top) to 1 (right, bottom), on the
    /// screen.
    fn point(&self, u: f32, v: f32) -> Pos2 {
        let t = self.transform;
        let local = vec2(
            u * t.scale_x as f32 * self.size.x / 2.0,
            v * t.scale_y as f32 * self.size.y / 2.0,
        );
        self.center + rotated(local, t.angle)
    }

    /// Where the handle `(i, j)` stands.
    pub fn handle(&self, i: i8, j: i8) -> Pos2 {
        self.point(f32::from(i), f32::from(j))
    }

    /// The four corners, round the box.
    pub fn corners(&self) -> [Pos2; 4] {
        [
            self.point(-1.0, -1.0),
            self.point(1.0, -1.0),
            self.point(1.0, 1.0),
            self.point(-1.0, 1.0),
        ]
    }

    /// Whether `pos` lies inside the transformed box.
    pub fn contains(&self, pos: Pos2) -> bool {
        let local = rotated(pos - self.center, -self.transform.angle);
        let half = vec2(
            (self.transform.scale_x as f32 * self.size.x / 2.0).abs(),
            (self.transform.scale_y as f32 * self.size.y / 2.0).abs(),
        );
        local.x.abs() <= half.x && local.y.abs() <= half.y
    }

    /// What a press at `pos` takes: a handle, else the turn near a corner outside the box.
    pub fn grip_at(&self, pos: Pos2) -> Option<Grip> {
        let mut nearest: Option<(f32, Grip)> = None;
        for (i, j) in HANDLES {
            let distance = self.handle(i, j).distance(pos);
            if distance <= HANDLE_REACH && nearest.is_none_or(|(best, _)| distance < best) {
                nearest = Some((distance, Grip::Scale(i, j)));
            }
        }
        if let Some((_, grip)) = nearest {
            return Some(grip);
        }
        let near_corner = self
            .corners()
            .iter()
            .any(|corner| corner.distance(pos) <= ROTATE_REACH);
        (near_corner && !self.contains(pos)).then_some(Grip::Rotate)
    }
}

/// The eight handles: the corners and the middles of the sides.
const HANDLES: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
];

/// A drag of a handle or of the turn: what it started from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub grip: Grip,
    pub start: Pos2,
    pub frame: Frame,
}

/// The modifiers a drag reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keys {
    /// Keeps the proportions of a scale; turns by 45 degrees.
    pub shift: bool,
    /// Scales from the middle.
    pub alt: bool,
    /// Turns freely.
    pub ctrl: bool,
}

impl Keys {
    pub fn of(modifiers: Modifiers) -> Keys {
        Keys {
            shift: modifiers.shift,
            alt: modifiers.alt,
            ctrl: modifiers.command,
        }
    }
}

/// `scale` kept away from zero, its sign kept.
fn kept(scale: f64) -> f64 {
    if scale.abs() < LEAST_SCALE {
        LEAST_SCALE.copysign(if scale == 0.0 { 1.0 } else { scale })
    } else {
        scale
    }
}

/// `angle` brought to the nearest step the keys ask for.
pub fn snapped(angle: f64, keys: Keys) -> f64 {
    if keys.ctrl {
        return angle;
    }
    let step = if keys.shift { SHIFT_STEP } else { STEP };
    let snapped = (angle / step).round() * step;
    // -0 and 360 read as 0.
    if snapped.rem_euclid(360.0).abs() < 1e-9 {
        0.0
    } else {
        snapped
    }
}

impl Drag {
    /// The transformation and the offset, in cells, that the pointer at `pos` gives.
    pub fn at(&self, pos: Pos2, keys: Keys) -> (Transform, (i32, i32)) {
        let frame = self.frame;
        let t0 = frame.transform;
        match self.grip {
            Grip::Rotate => {
                let from = self.start - frame.center;
                let to = pos - frame.center;
                let turn = f64::from(to.y.atan2(to.x) - from.y.atan2(from.x)).to_degrees();
                let transform = Transform {
                    angle: snapped(t0.angle + turn, keys),
                    ..t0
                };
                (transform, frame.offset)
            }
            Grip::Scale(i, j) => {
                let local = rotated(pos - frame.center, -t0.angle);
                let (w, h) = (f64::from(frame.size.x), f64::from(frame.size.y));
                // One axis: the new scale, and where the middle of the box goes along it.
                let axis = |side: i8, pointer: f32, size: f64, scale: f64| -> (f64, f64) {
                    if side == 0 || size <= 0.0 {
                        return (scale, 0.0);
                    }
                    let side = f64::from(side);
                    let pointer = f64::from(pointer);
                    if keys.alt {
                        (kept(pointer / (side * size / 2.0)), 0.0)
                    } else {
                        let anchor = -side * scale * size / 2.0;
                        let scale = kept((pointer - anchor) / (side * size));
                        (scale, anchor + side * scale * size / 2.0)
                    }
                };
                let (mut sx, mut cx) = axis(i, local.x, w, t0.scale_x);
                let (mut sy, mut cy) = axis(j, local.y, h, t0.scale_y);
                if keys.shift {
                    let (kx, ky) = (sx / t0.scale_x, sy / t0.scale_y);
                    let k = match (i, j) {
                        (0, _) => ky,
                        (_, 0) => kx,
                        _ if kx.abs() >= ky.abs() => kx,
                        _ => ky,
                    };
                    // The other side follows, in its own direction, about the middle.
                    (sx, sy) = (kept(t0.scale_x * k), kept(t0.scale_y * k));
                    if i != 0 && !keys.alt {
                        cx = -f64::from(i) * t0.scale_x * w / 2.0 + f64::from(i) * sx * w / 2.0;
                    }
                    if j != 0 && !keys.alt {
                        cy = -f64::from(j) * t0.scale_y * h / 2.0 + f64::from(j) * sy * h / 2.0;
                    }
                    if i == 0 {
                        cx = 0.0;
                    }
                    if j == 0 {
                        cy = 0.0;
                    }
                }
                let moved = rotated(vec2(cx as f32, cy as f32), t0.angle);
                let offset = (
                    frame.offset.0 as f32 + moved.x / frame.cell.x,
                    frame.offset.1 as f32 + moved.y / frame.cell.y,
                );
                let transform = Transform {
                    scale_x: sx,
                    scale_y: sy,
                    angle: t0.angle,
                };
                (
                    transform,
                    (offset.0.round() as i32, offset.1.round() as i32),
                )
            }
        }
    }
}

/// The resize cursor along the direction `direction` on the screen.
fn resize_cursor(direction: Vec2) -> CursorIcon {
    let angle = direction
        .y
        .atan2(direction.x)
        .to_degrees()
        .rem_euclid(180.0);
    match angle {
        a if !(22.5..157.5).contains(&a) => CursorIcon::ResizeHorizontal,
        a if a < 67.5 => CursorIcon::ResizeNwSe,
        a if a < 112.5 => CursorIcon::ResizeVertical,
        _ => CursorIcon::ResizeNeSw,
    }
}

/// The cursor over `grip` of `frame`; the turn draws its own (see `paint`).
pub fn grip_cursor(frame: &Frame, grip: Grip) -> CursorIcon {
    match grip {
        Grip::Scale(i, j) => resize_cursor(frame.handle(i, j) - frame.center),
        Grip::Rotate => CursorIcon::None,
    }
}

/// The frame the handles go around, when they show: the Select tool, a selection or floating
/// cells, no other gesture under way and no text being typed.
pub fn frame(editor: &Editor, image: Rect) -> Option<Frame> {
    let session = &editor.session;
    let busy = session
        .gesture_button()
        .is_some_and(|_| editor.transform_drag.is_none());
    if session.tool != Tool::Select || busy || session.accepts_text() {
        return None;
    }
    session
        .transform_frame()
        .map(|frame| Frame::of(frame, session, image))
}

/// The left button on the handles: a press on one starts a drag of it, a press outside the box
/// of a transformation places the cells first. Returns whether the handles took the pointer,
/// which then starts no gesture of the cells.
pub fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) -> bool {
    let (pos, pressed, down) = ui.input(|input| {
        (
            input.pointer.latest_pos(),
            input.pointer.button_pressed(PointerButton::Primary),
            input.pointer.button_down(PointerButton::Primary),
        )
    });
    let keys = Keys::of(ui.input(|input| input.modifiers));
    if let Some(drag) = editor.transform_drag {
        // Escape or a command dropped the cells under the drag: it ends with them.
        if !down || editor.session.transform_frame().is_none() {
            editor.transform_drag = None;
        } else if let Some(pos) = pos {
            let (transform, offset) = drag.at(pos, keys);
            editor.session.transform_selection(transform, offset);
        }
        return true;
    }
    let (Some(frame), Some(pos)) = (frame(editor, image), pos) else {
        return false;
    };
    if !pressed || !response.hovered() {
        return false;
    }
    if let Some(grip) = frame.grip_at(pos) {
        editor.transform_drag = Some(Drag {
            grip,
            start: pos,
            frame,
        });
        return true;
    }
    if editor.session.is_transforming() && !frame.contains(pos) {
        // As in Photoshop: a press outside the box places the transformation, then goes on as
        // a press of the Select tool.
        editor.session.commit_floating();
    }
    false
}

/// The cursor the handles want where the pointer is, if any.
pub fn cursor(ui: &Ui, editor: &Editor, image: Rect) -> Option<CursorIcon> {
    if let Some(drag) = editor.transform_drag {
        return Some(grip_cursor(&drag.frame, drag.grip));
    }
    let frame = frame(editor, image)?;
    let pos = ui.input(|input| input.pointer.latest_pos())?;
    frame.grip_at(pos).map(|grip| grip_cursor(&frame, grip))
}

/// Paints the box and its handles, and the turning arrow where the pointer turns the cells.
pub fn paint(ui: &Ui, painter: &egui::Painter, editor: &Editor, image: Rect) {
    let Some(frame) = frame(editor, image) else {
        return;
    };
    // The outline of the cells shows an untransformed box already; a turned or stretched one
    // shows the box the handles go round as well.
    if !frame.transform.is_identity() {
        painter.add(Shape::closed_line(
            frame.corners().to_vec(),
            Stroke::new(1.0, theme::DIM),
        ));
    }
    for (i, j) in HANDLES {
        let rect = Rect::from_center_size(frame.handle(i, j), Vec2::splat(HANDLE));
        painter.rect_filled(rect, 0.0, Color32::from_gray(250));
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.5, Color32::from_gray(32)),
            egui::StrokeKind::Inside,
        );
    }
    let turning = editor
        .transform_drag
        .is_some_and(|drag| drag.grip == Grip::Rotate)
        || ui
            .input(|input| input.pointer.latest_pos())
            .is_some_and(|pos| frame.grip_at(pos) == Some(Grip::Rotate));
    if let (true, Some(pos)) = (turning, ui.input(|input| input.pointer.latest_pos())) {
        paint_turn_arrow(painter, pos);
    }
}

/// A curved arrow at `pos`: the cursor of a turn, which egui has none of.
fn paint_turn_arrow(painter: &egui::Painter, pos: Pos2) {
    let radius = 7.0;
    let points: Vec<Pos2> = (0..=12)
        .map(|step| {
            let a = (200.0 + step as f32 * 15.0).to_radians();
            pos + vec2(a.cos(), a.sin()) * radius
        })
        .collect();
    let end = *points.last().unwrap_or(&pos);
    let head = [end + vec2(-4.0, -1.0), end, end + vec2(1.0, 4.0)];
    for stroke in [
        Stroke::new(3.0, Color32::from_gray(32)),
        Stroke::new(1.5, Color32::WHITE),
    ] {
        painter.add(Shape::line(points.clone(), stroke));
        painter.add(Shape::line(head.to_vec(), stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    /// A box of 4 by 2 cells of 10 points, its middle at (100, 100).
    fn frame() -> Frame {
        Frame {
            center: pos2(100.0, 100.0),
            size: vec2(40.0, 20.0),
            cell: vec2(10.0, 10.0),
            transform: Transform::IDENTITY,
            offset: (0, 0),
        }
    }

    fn drag(grip: Grip, start: Pos2) -> Drag {
        Drag {
            grip,
            start,
            frame: frame(),
        }
    }

    #[test]
    fn the_handles_stand_at_the_corners_and_the_middles_of_the_sides() {
        let frame = frame();
        assert_eq!(frame.handle(-1, -1), pos2(80.0, 90.0));
        assert_eq!(frame.handle(1, 0), pos2(120.0, 100.0));
        assert_eq!(frame.handle(0, 1), pos2(100.0, 110.0));
    }

    #[test]
    fn a_press_takes_a_handle_else_the_turn_near_a_corner_outside_the_box() {
        let frame = frame();
        assert_eq!(frame.grip_at(pos2(121.0, 101.0)), Some(Grip::Scale(1, 0)));
        assert_eq!(frame.grip_at(pos2(81.0, 89.0)), Some(Grip::Scale(-1, -1)));
        assert_eq!(frame.grip_at(pos2(130.0, 120.0)), Some(Grip::Rotate));
        assert_eq!(frame.grip_at(pos2(105.0, 100.0)), None, "inside: a move");
        assert_eq!(frame.grip_at(pos2(200.0, 200.0)), None, "far away");
    }

    #[test]
    fn pulling_a_side_keeps_the_opposite_side_and_past_it_mirrors() {
        // The right side, from 120 to 140: twice as wide, the left side still at 80.
        let (t, offset) =
            drag(Grip::Scale(1, 0), pos2(120.0, 100.0)).at(pos2(140.0, 100.0), Keys::default());
        assert_eq!((t.scale_x, t.scale_y), (1.5, 1.0));
        assert_eq!(offset, (1, 0), "the middle moves 10 points right");
        // Past the left side, at 60: a mirror as wide as the box.
        let (t, offset) =
            drag(Grip::Scale(1, 0), pos2(120.0, 100.0)).at(pos2(40.0, 100.0), Keys::default());
        assert_eq!(t.scale_x, -1.0);
        assert_eq!(offset, (-4, 0), "about the left side");
    }

    #[test]
    fn alt_scales_from_the_middle_and_shift_keeps_the_proportions() {
        let alt = Keys {
            alt: true,
            ..Keys::default()
        };
        let (t, offset) = drag(Grip::Scale(1, 0), pos2(120.0, 100.0)).at(pos2(140.0, 100.0), alt);
        assert_eq!(t.scale_x, 2.0);
        assert_eq!(offset, (0, 0));
        let shift = Keys {
            shift: true,
            ..Keys::default()
        };
        let (t, _) = drag(Grip::Scale(1, 1), pos2(120.0, 110.0)).at(pos2(140.0, 112.0), shift);
        assert_eq!(t.scale_x, t.scale_y, "the larger factor for both");
        assert_eq!(t.scale_x, 1.5);
    }

    #[test]
    fn a_turn_keeps_to_steps_of_15_or_45_degrees_ctrl_frees_it() {
        // From the right of the middle to below it: a quarter turn, clockwise on the screen.
        let turn = drag(Grip::Rotate, pos2(150.0, 100.0));
        let (t, _) = turn.at(pos2(100.0, 150.0), Keys::default());
        assert_eq!(t.angle, 90.0);
        // 20 degrees: 15 by default, 0 with Shift, 20 with Ctrl.
        let twenty = pos2(
            100.0 + 50.0 * 20f32.to_radians().cos(),
            100.0 + 50.0 * 20f32.to_radians().sin(),
        );
        assert_eq!(turn.at(twenty, Keys::default()).0.angle, 15.0);
        let shift = Keys {
            shift: true,
            ..Keys::default()
        };
        assert_eq!(turn.at(twenty, shift).0.angle, 0.0);
        let ctrl = Keys {
            ctrl: true,
            ..Keys::default()
        };
        assert!((turn.at(twenty, ctrl).0.angle - 20.0).abs() < 1e-3);
    }

    #[test]
    fn the_cursor_follows_the_side_even_on_a_turned_box() {
        let mut frame = frame();
        assert_eq!(
            grip_cursor(&frame, Grip::Scale(1, 0)),
            CursorIcon::ResizeHorizontal
        );
        assert_eq!(
            grip_cursor(&frame, Grip::Scale(0, 1)),
            CursorIcon::ResizeVertical
        );
        frame.transform.angle = 90.0;
        assert_eq!(
            grip_cursor(&frame, Grip::Scale(1, 0)),
            CursorIcon::ResizeVertical
        );
        assert_eq!(grip_cursor(&frame, Grip::Rotate), CursorIcon::None);
    }
}
