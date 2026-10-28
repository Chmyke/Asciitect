//! ROLE: the Move layer tool: a drag on the canvas that moves, turns or scales the current layer
//! by setting its motion values.
//! WHY: the drag works in the cells and pixels of the screen, never through the inverse pose, and
//! every placement goes through `set_value`, so a drag is one undo step, writes a key on an
//! animated property and is refused on a locked layer like any other motion edit.

use super::Session;
use crate::{CellPoint, LayerHandle, Property, SCALE, Value};

/// Where a Move layer drag started: what it changes, from which values, around which pivot.
#[derive(Clone, Copy, Debug)]
pub(super) struct Grab {
    handle: LayerHandle,
    /// The cell pressed.
    origin: (i32, i32),
    /// The pivot of scale and rotation on the screen, in pixels.
    pivot: (f64, f64),
    /// What the layer showed at the press.
    position: CellPoint,
    rotation: i32,
    scale: i32,
    /// The pointer's angle around the pivot at the last placement, in degrees.
    angle: f64,
    /// How far the pointer has turned around the pivot since the press, in degrees: it adds up
    /// past a half turn.
    turned: f64,
}

impl Session {
    /// Chooses what the next Move layer drag changes. The interface calls it before each press.
    pub fn set_layer_handle(&mut self, handle: LayerHandle) {
        self.layer_handle = handle;
    }

    /// Whether the current layer refuses edits.
    pub(super) fn layer_locked(&self) -> bool {
        self.doc.layers().get(self.layer).is_some_and(|l| l.locked)
    }

    /// The centre of cell (`x`, `y`) of the screen, in pixels.
    fn pixels(&self, x: i32, y: i32) -> (f64, f64) {
        let geo = self.doc.geometry();
        (
            (f64::from(x) + 0.5) * f64::from(geo.cell_w),
            (f64::from(y) + 0.5) * f64::from(geo.cell_h),
        )
    }

    /// The start of a drag pressed on cell `origin`.
    pub(super) fn grab(&self, origin: (i32, i32)) -> Grab {
        let geo = self.doc.geometry();
        let pose = self.current_pose();
        let motion = self.doc.layers().get(self.layer).map(|l| &*l.motion);
        let shown = |property| motion.map(|m| m.shown(property, self.frame));
        // The pivot sits at the anchor, which the layer's move carries along.
        let pivot = (
            (f64::from(self.doc.cols()) / 2.0 + f64::from(pose.anchor.0 + pose.offset.0))
                * f64::from(geo.cell_w),
            (f64::from(self.doc.rows()) / 2.0 + f64::from(pose.anchor.1 + pose.offset.1))
                * f64::from(geo.cell_h),
        );
        let mut grab = Grab {
            handle: self.layer_handle,
            origin,
            pivot,
            position: pose.offset,
            rotation: 0,
            scale: 100,
            angle: 0.0,
            turned: 0.0,
        };
        if let Some(Value::Point(position)) = shown(Property::Position) {
            grab.position = position;
        }
        if let Some(Value::Number(rotation)) = shown(Property::Rotation) {
            grab.rotation = rotation;
        }
        if let Some(Value::Number(scale)) = shown(Property::Scale) {
            grab.scale = scale;
        }
        let (px, py) = self.pixels(origin.0, origin.1);
        grab.angle = (py - pivot.1).atan2(px - pivot.0).to_degrees();
        grab
    }

    /// Places the layer for the pointer on cell `point` of the screen, as the drag began: one
    /// value of the layer's motion, joined to the drag's step.
    pub(super) fn drag_layer(&mut self, point: (i32, i32)) {
        let Some(mut grab) = self.drag().and_then(|drag| drag.grab) else {
            return;
        };
        let (px, py) = self.pixels(point.0, point.1);
        let (dx, dy) = (px - grab.pivot.0, py - grab.pivot.1);
        // On the pivot there is no direction nor distance: Rotate and Scale keep their last value.
        let on_pivot = dx == 0.0 && dy == 0.0;
        let set = match grab.handle {
            LayerHandle::Move => Some((
                Property::Position,
                Value::Point((
                    grab.position.0.saturating_add(point.0 - grab.origin.0),
                    grab.position.1.saturating_add(point.1 - grab.origin.1),
                )),
            )),
            LayerHandle::Rotate if !on_pivot => {
                let angle = dy.atan2(dx).to_degrees();
                let mut step = angle - grab.angle;
                // The shortest way round from the last angle.
                step -= 360.0 * (step / 360.0).round();
                grab.turned += step;
                grab.angle = angle;
                let degrees = f64::from(grab.rotation) + grab.turned;
                Some((Property::Rotation, Value::Number(degrees.round() as i32)))
            }
            LayerHandle::Scale if !on_pivot => {
                let (sx, sy) = self.pixels(grab.origin.0, grab.origin.1);
                let start = (sx - grab.pivot.0).hypot(sy - grab.pivot.1);
                (start > 0.0).then(|| {
                    let percent = f64::from(grab.scale) * dx.hypot(dy) / start;
                    let percent = percent.clamp(f64::from(*SCALE.start()), f64::from(*SCALE.end()));
                    (Property::Scale, Value::Number(percent.round() as i32))
                })
            }
            _ => None,
        };
        if let Some(super::Gesture::Pointer(drag)) = &mut self.gesture {
            drag.grab = Some(grab);
        }
        if let Some((property, value)) = set {
            // A locked layer never starts a drag, so nothing refuses here.
            let _ = self.set_value(property, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Document, Font, GlyphId, LayerHandle, Property, Refused, Session, Tool, Value};

    fn session(frames: usize) -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        // 21 by 21: the pivot is the middle of cell (10, 10).
        let mut s = Session::new(Document::new(21, 21, font).unwrap());
        for _ in 1..frames {
            s.insert_frame(false).unwrap();
        }
        s.set_frame(0);
        s.tool = Tool::MoveLayer;
        s
    }

    /// A session whose layer has `value` as `property`, constant.
    fn with(property: Property, value: Value) -> Session {
        let mut doc = session(1).doc().clone();
        assert!(doc.layer_mut(0).unwrap().motion.set(property, None, value));
        let mut s = Session::new(doc);
        s.tool = Tool::MoveLayer;
        s
    }

    fn drag(s: &mut Session, handle: LayerHandle, from: (i32, i32), to: (i32, i32)) {
        s.set_layer_handle(handle);
        s.pointer_down(from.0, from.1);
        s.pointer_drag(to.0, to.1);
        s.pointer_up(to.0, to.1);
    }

    fn motion(s: &Session) -> &crate::Motion {
        &s.doc().layers()[0].motion
    }

    #[test]
    fn dragging_moves_the_layer_by_cells() {
        let mut s = session(1);
        drag(&mut s, LayerHandle::Move, (3, 2), (5, 1));
        assert_eq!(motion(&s).position.value, (2, -1));
        // From there, the next drag adds to it.
        drag(&mut s, LayerHandle::Move, (0, 0), (1, 4));
        assert_eq!(motion(&s).position.value, (3, 3));
        // One step each.
        s.undo();
        assert_eq!(motion(&s).position.value, (2, -1));
        s.undo();
        assert!(motion(&s).is_neutral());
        assert!(!s.can_undo());
    }

    #[test]
    fn a_drag_with_many_moves_is_one_step() {
        let mut s = session(1);
        s.set_layer_handle(LayerHandle::Move);
        s.pointer_down(0, 0);
        for i in 1..=6 {
            s.pointer_drag(i, 0);
        }
        s.pointer_up(6, 0);
        assert_eq!(motion(&s).position.value, (6, 0));
        s.undo();
        assert!(motion(&s).is_neutral());
        assert!(!s.can_undo());
    }

    #[test]
    fn shift_drag_rotates_around_the_anchor() {
        let mut s = session(1);
        // Right of the pivot to below it: a quarter turn clockwise.
        drag(&mut s, LayerHandle::Rotate, (15, 10), (10, 15));
        assert_eq!(motion(&s).rotation.value, 90);
        // A full round, past a half turn on the way: it adds up.
        s.set_layer_handle(LayerHandle::Rotate);
        s.pointer_down(15, 10);
        for p in [(10, 15), (5, 10), (10, 5), (15, 10)] {
            s.pointer_drag(p.0, p.1);
        }
        s.pointer_up(15, 10);
        assert_eq!(motion(&s).rotation.value, 90 + 360);
        // An anchor moves the pivot to (14, 10): a quarter turn around it.
        let mut anchored = with(Property::Anchor, Value::Point((4, 0)));
        drag(&mut anchored, LayerHandle::Rotate, (16, 10), (14, 12));
        assert_eq!(anchored.doc().layers()[0].motion.rotation.value, 90);
    }

    #[test]
    fn ctrl_drag_scales() {
        let mut s = session(1);
        // From 5 cells to 10 cells off the pivot: twice as big.
        drag(&mut s, LayerHandle::Scale, (15, 10), (20, 10));
        assert_eq!(motion(&s).scale.value, 200);
        // Pulled onto the pivot, nothing changes.
        drag(&mut s, LayerHandle::Scale, (20, 10), (10, 10));
        assert_eq!(motion(&s).scale.value, 200);
        // The result stops at 1 600 % and at 1 %.
        let mut big = with(Property::Scale, Value::Number(1000));
        drag(&mut big, LayerHandle::Scale, (11, 10), (0, 10));
        assert_eq!(motion(&big).scale.value, 1600);
        let mut small = with(Property::Scale, Value::Number(5));
        drag(&mut small, LayerHandle::Scale, (0, 10), (11, 10));
        assert_eq!(motion(&small).scale.value, 1);
    }

    #[test]
    fn on_an_animated_property_the_drag_sets_a_key() {
        let mut s = session(4);
        s.set_frame(1);
        s.set_animated(Property::Position, true).unwrap();
        s.set_frame(2);
        drag(&mut s, LayerHandle::Move, (0, 0), (3, 3));
        let keys: Vec<_> = motion(&s)
            .position
            .keys
            .iter()
            .map(|k| (k.frame, k.value))
            .collect();
        assert_eq!(keys, [(1, (0, 0)), (2, (3, 3))]);
        assert_eq!(motion(&s).position.value, (0, 0), "the base value stays");
    }

    #[test]
    fn a_locked_layer_refuses_move_layer() {
        let mut s = session(1);
        let mut layer = s.doc().layers()[0].clone();
        layer.locked = true;
        s.update_layer(layer);
        let before = s.doc().clone();
        let undoable = s.can_undo();
        for handle in [LayerHandle::Move, LayerHandle::Rotate, LayerHandle::Scale] {
            drag(&mut s, handle, (15, 10), (10, 15));
            assert_eq!(s.refused(), Some(Refused::LayerLocked));
        }
        assert_eq!(*s.doc(), before);
        assert_eq!(s.can_undo(), undoable);
        assert_eq!(s.gesture_tool(), None);
    }
}
