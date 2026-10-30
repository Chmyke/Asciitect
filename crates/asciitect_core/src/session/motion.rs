//! ROLE: the edits of a layer's tracks: constant values, keys, their curves, and the run of
//! value changes a field drag makes. Each is one undo step; a locked layer refuses them all.
//! WHY: every edit computes the layer's whole new `Motion` and writes it as one
//! `TimelineEdit::Motion`, whose inverse is the motion before; the session only decides what the
//! new motion is.

use super::{Gesture, Session, Tool};
use crate::history::Spot;
use crate::{Ease, Key, Motion, Op, Property, Refused, TimelineEdit, TrackId, Value};

impl Session {
    /// Starts a run of motion changes that undoes as one step, e.g. while a value field is being
    /// dragged.
    pub fn begin_motion_edit(&mut self) {
        if !matches!(self.gesture, Some(Gesture::Motion)) {
            self.finish_cel_edit();
            self.begin_gesture(Gesture::Motion);
        }
    }

    /// Whether the motion edits now join one undo step: a run of changes, or a Move layer drag.
    pub(super) fn in_motion_run(&self) -> bool {
        matches!(self.gesture, Some(Gesture::Motion))
            || self.gesture_tool() == Some(Tool::MoveLayer)
    }

    /// Closes the run of motion changes opened by `begin_motion_edit`.
    pub fn finish_motion_edit(&mut self) {
        if matches!(self.gesture, Some(Gesture::Motion)) {
            self.end_gesture();
        }
    }

    /// Sets `property` of the current layer: its constant value or, while it is animated, its
    /// key at the current frame (a new key is linear, an existing one keeps its curve). The
    /// value is clamped to the property's bounds; one of the wrong kind changes nothing.
    pub fn set_value(&mut self, property: Property, value: Value) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_motion(layer, frame, property, |motion| {
            let at = motion.is_animated(property).then_some(frame);
            motion.set(property, at, value);
        })
    }

    /// Animates `property` of the current layer, with a key at the current frame holding the
    /// value it shows; or freezes it: the value it shows at the current frame becomes its
    /// constant value, and its keys go.
    pub fn set_animated(&mut self, property: Property, animated: bool) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_motion(layer, frame, property, |motion| {
            if motion.is_animated(property) == animated {
                return;
            }
            if animated {
                let shown = motion.shown(property, frame);
                motion.set(property, Some(frame), shown);
            } else {
                motion.freeze(property, frame);
            }
        })
    }

    /// Removes the key of `property` at `frame` on `layer`; the last key leaves its value as the
    /// property's constant value.
    pub fn delete_key(
        &mut self,
        layer: usize,
        property: Property,
        frame: usize,
    ) -> Result<(), Refused> {
        self.edit_motion(layer, frame, property, |motion| {
            motion.remove_key(property, frame);
        })
    }

    /// Moves the key of `property` at `from` on `layer` toward frame `to`. It stops next to the
    /// key it would reach, and on the last frame: two keys never share a frame.
    pub fn move_key(
        &mut self,
        layer: usize,
        property: Property,
        from: usize,
        to: usize,
    ) -> Result<(), Refused> {
        let last = self.doc.frames().len() - 1;
        self.edit_motion(layer, from, property, |motion| {
            motion.move_key(property, from, to.min(last));
        })
    }

    /// Sets the curve of the key of `property` at `frame` on `layer`.
    pub fn set_ease(
        &mut self,
        layer: usize,
        property: Property,
        frame: usize,
        ease: Ease,
    ) -> Result<(), Refused> {
        self.edit_motion(layer, frame, property, |motion| {
            motion.set_ease(property, frame, ease);
        })
    }

    /// Sets the key of `property` at the current frame of the current layer to the value and
    /// curve of `key`, whatever frame and layer it was copied from. A key of the wrong kind
    /// changes nothing.
    pub fn paste_key(&mut self, property: Property, key: Key<Value>) -> Result<(), Refused> {
        let (layer, frame) = (self.layer, self.frame);
        self.edit_motion(layer, frame, property, |motion| {
            motion.put_key(property, Key { frame, ..key });
        })
    }

    /// The layer and track an undo or redo of a motion edit just went back to, for the timeline
    /// to unfold; `None` once taken.
    pub fn take_track_to_show(&mut self) -> Option<(usize, TrackId)> {
        self.track_to_show.take()
    }

    /// Records the motion `edit` makes of a copy of `layer`'s, as one undo step or into the run
    /// of motion changes; undoing it goes back to `property` at `frame`. A locked layer refuses,
    /// noting why; an edit that changes nothing, or a layer that does not exist, records nothing.
    fn edit_motion(
        &mut self,
        layer: usize,
        frame: usize,
        property: Property,
        edit: impl FnOnce(&mut Motion),
    ) -> Result<(), Refused> {
        let home = Spot::Key {
            layer,
            frame,
            track: TrackId::Pose(property),
        };
        self.edit_motion_at(layer, home, edit)
    }

    /// `edit_motion`, undoing back to `home`: the edits of the live effects use it too.
    pub(super) fn edit_motion_at(
        &mut self,
        layer: usize,
        home: Spot,
        edit: impl FnOnce(&mut Motion),
    ) -> Result<(), Refused> {
        let Some(current) = self.doc.layers().get(layer) else {
            return Ok(());
        };
        if self.doc.locked_in(layer) {
            self.refuse(Refused::LayerLocked);
            return Err(Refused::LayerLocked);
        }
        let mut motion = (*current.motion).clone();
        edit(&mut motion);
        if motion == *current.motion {
            return Ok(());
        }
        let op = Op::Timeline(TimelineEdit::Motion {
            layer,
            value: Box::new(motion),
        });
        if self.in_motion_run() {
            // The run's own step: each edit joins it.
            self.history.set_home(home);
            self.commit(op);
        } else {
            self.finish_cel_edit();
            self.one_step(|session| {
                session.history.set_home(home);
                session.commit(op);
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::history::Spot;
    use crate::{
        Cell, CellChange, CellRect, ColorId, Dirty, Document, Ease, Font, GlyphId, Ink, Key, Op,
        Property, Refused, Session, TimelineEdit, Value,
    };

    fn session(frames: usize) -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        let mut session = Session::new(Document::new(6, 4, font).unwrap());
        for _ in 1..frames {
            session.insert_frame(false).unwrap();
        }
        session.set_frame(0);
        session
    }

    /// Applies `edit`, undoes it, redoes it: the drawing after the edit, before it, after it.
    fn round_trip(session: &mut Session, edit: impl FnOnce(&mut Session)) {
        let before = session.doc().clone();
        edit(session);
        let after = session.doc().clone();
        assert_ne!(after, before, "the edit changed nothing");
        session.undo();
        assert_eq!(*session.doc(), before);
        session.redo();
        assert_eq!(*session.doc(), after);
    }

    fn scale_keys(session: &Session, layer: usize) -> Vec<(usize, i32, Ease)> {
        session.doc().layers()[layer]
            .motion
            .scale
            .keys
            .iter()
            .map(|k| (k.frame, k.value, k.ease))
            .collect()
    }

    #[test]
    fn set_value_round_trips() {
        let mut s = session(3);
        round_trip(&mut s, |s| {
            s.set_value(Property::Position, Value::Point((2, -1)))
                .unwrap();
        });
        assert_eq!(s.doc().layers()[0].motion.position.value, (2, -1));
        assert!(!s.doc().layers()[0].motion.position.animated());
    }

    #[test]
    fn set_value_on_an_animated_property_sets_the_key_of_the_frame() {
        let mut s = session(3);
        s.set_animated(Property::Scale, true).unwrap();
        s.set_ease(0, Property::Scale, 0, Ease::Hold).unwrap();
        s.set_frame(2);
        round_trip(&mut s, |s| {
            s.set_value(Property::Scale, Value::Number(300)).unwrap()
        });
        s.set_frame(0);
        round_trip(&mut s, |s| {
            s.set_value(Property::Scale, Value::Number(50)).unwrap()
        });
        // The curve of a key stays; a new key is linear.
        assert_eq!(
            scale_keys(&s, 0),
            [(0, 50, Ease::Hold), (2, 300, Ease::LINEAR)]
        );
    }

    #[test]
    fn set_animated_round_trips_both_ways() {
        let mut s = session(5);
        s.set_value(Property::Rotation, Value::Number(30)).unwrap();
        s.set_frame(1);
        round_trip(&mut s, |s| {
            s.set_animated(Property::Rotation, true).unwrap()
        });
        let rotation = &s.doc().layers()[0].motion.rotation;
        assert_eq!(rotation.keys.len(), 1);
        assert_eq!((rotation.keys[0].frame, rotation.keys[0].value), (1, 30));
        s.set_frame(3);
        s.set_value(Property::Rotation, Value::Number(90)).unwrap();
        // Off: the value shown at the current frame becomes the constant, the keys go.
        s.set_frame(2);
        round_trip(&mut s, |s| {
            s.set_animated(Property::Rotation, false).unwrap()
        });
        let rotation = &s.doc().layers()[0].motion.rotation;
        assert!(!rotation.animated());
        assert_eq!(rotation.value, 60);
    }

    #[test]
    fn delete_key_round_trips() {
        let mut s = session(3);
        s.set_animated(Property::Scale, true).unwrap();
        s.set_frame(2);
        s.set_value(Property::Scale, Value::Number(200)).unwrap();
        round_trip(&mut s, |s| s.delete_key(0, Property::Scale, 2).unwrap());
        assert_eq!(scale_keys(&s, 0), [(0, 100, Ease::LINEAR)]);
    }

    #[test]
    fn move_key_round_trips_and_stops_against_the_next_key() {
        let mut s = session(8);
        s.set_animated(Property::Scale, true).unwrap();
        s.set_frame(5);
        s.set_value(Property::Scale, Value::Number(200)).unwrap();
        round_trip(&mut s, |s| s.move_key(0, Property::Scale, 0, 7).unwrap());
        assert_eq!(
            scale_keys(&s, 0),
            [(4, 100, Ease::LINEAR), (5, 200, Ease::LINEAR)]
        );
        // Past the last frame, the key stops on it.
        s.move_key(0, Property::Scale, 5, 99).unwrap();
        assert_eq!(scale_keys(&s, 0)[1].0, 7);
    }

    #[test]
    fn set_ease_round_trips() {
        let mut s = session(3);
        s.set_animated(Property::Scale, true).unwrap();
        round_trip(&mut s, |s| {
            s.set_ease(0, Property::Scale, 0, Ease::EASE_IN_OUT)
                .unwrap();
        });
        assert_eq!(scale_keys(&s, 0), [(0, 100, Ease::EASE_IN_OUT)]);
    }

    #[test]
    fn paste_key_round_trips_on_the_current_frame_of_the_current_layer() {
        let mut s = session(4);
        s.insert_layer().unwrap();
        s.set_frame(3);
        let key = Key {
            frame: 0,
            value: Value::Number(250),
            ease: Ease::Hold,
        };
        round_trip(&mut s, |s| s.paste_key(Property::Scale, key).unwrap());
        assert_eq!(scale_keys(&s, 1), [(3, 250, Ease::Hold)]);
        assert!(scale_keys(&s, 0).is_empty());
        // A key of the wrong kind is not pasted.
        let before = s.doc().clone();
        s.paste_key(Property::Position, key).unwrap();
        assert_eq!(*s.doc(), before);
    }

    #[test]
    fn deleting_the_frame_of_the_only_key_then_undo() {
        let mut s = session(4);
        s.set_frame(2);
        s.set_animated(Property::Scale, true).unwrap();
        s.set_value(Property::Scale, Value::Number(250)).unwrap();
        s.set_ease(0, Property::Scale, 2, Ease::EASE_OUT).unwrap();
        let before = s.doc().clone();
        s.delete_frame();
        let scale = &s.doc().layers()[0].motion.scale;
        assert!(!scale.animated());
        // The property keeps the value of its last key: removing it moves nothing.
        assert_eq!(scale.value, 250);
        s.undo();
        assert_eq!(*s.doc(), before);
        assert_eq!(scale_keys(&s, 0), [(2, 250, Ease::EASE_OUT)]);
    }

    #[test]
    fn inserting_a_frame_shifts_keys_like_tags() {
        let mut s = session(4);
        for frame in [0, 1, 3] {
            s.set_frame(frame);
            s.set_animated(Property::Rotation, true).unwrap();
            s.set_value(Property::Rotation, Value::Number(frame as i32 * 10))
                .unwrap();
        }
        s.set_frame(0);
        // A frame inserted after frame 0, at index 1: keys from index 1 on move by one.
        s.insert_frame(false).unwrap();
        let frames: Vec<_> = s.doc().layers()[0]
            .motion
            .rotation
            .keys
            .iter()
            .map(|k| (k.frame, k.value))
            .collect();
        assert_eq!(frames, [(0, 0), (2, 10), (4, 30)]);
        s.undo();
        let frames: Vec<_> = s.doc().layers()[0]
            .motion
            .rotation
            .keys
            .iter()
            .map(|k| k.frame)
            .collect();
        assert_eq!(frames, [0, 1, 3]);
    }

    #[test]
    fn moving_frames_moves_their_keys() {
        let mut s = session(4);
        for frame in [0, 2] {
            s.set_frame(frame);
            s.set_animated(Property::Scale, true).unwrap();
            s.set_value(Property::Scale, Value::Number(100 + frame as i32))
                .unwrap();
        }
        let before = s.doc().clone();
        s.set_frame(0);
        s.move_frame(3);
        assert_eq!(
            scale_keys(&s, 0),
            [(1, 102, Ease::LINEAR), (3, 100, Ease::LINEAR)]
        );
        s.move_frames(0..=1, 2);
        assert_eq!(
            scale_keys(&s, 0),
            [(1, 100, Ease::LINEAR), (3, 102, Ease::LINEAR)]
        );
        s.undo();
        s.undo();
        assert_eq!(*s.doc(), before);
    }

    #[test]
    fn a_drag_of_the_scale_field_is_one_step() {
        let mut s = session(1);
        s.begin_motion_edit();
        for scale in [110, 120, 130] {
            s.set_value(Property::Scale, Value::Number(scale)).unwrap();
        }
        s.finish_motion_edit();
        assert_eq!(s.doc().layers()[0].motion.scale.value, 130);
        s.undo();
        assert!(s.doc().layers()[0].motion.is_neutral());
        assert!(!s.can_undo());
        s.redo();
        assert_eq!(s.doc().layers()[0].motion.scale.value, 130);
    }

    #[test]
    fn a_locked_layer_refuses_every_motion_edit() {
        let mut s = session(3);
        s.set_animated(Property::Scale, true).unwrap();
        let mut layer = s.doc().layers()[0].clone();
        layer.locked = true;
        s.update_layer(layer);
        let before = s.doc().clone();
        let key = Key {
            frame: 0,
            value: Value::Number(5),
            ease: Ease::Hold,
        };
        let refused = Err(Refused::LayerLocked);
        assert_eq!(s.set_value(Property::Scale, Value::Number(200)), refused);
        assert_eq!(s.set_value(Property::Rotation, Value::Number(9)), refused);
        assert_eq!(s.set_animated(Property::Scale, false), refused);
        assert_eq!(s.set_animated(Property::Rotation, true), refused);
        assert_eq!(s.delete_key(0, Property::Scale, 0), refused);
        assert_eq!(s.move_key(0, Property::Scale, 0, 2), refused);
        assert_eq!(s.set_ease(0, Property::Scale, 0, Ease::Hold), refused);
        assert_eq!(s.paste_key(Property::Scale, key), refused);
        assert_eq!(s.refused(), Some(Refused::LayerLocked));
        assert_eq!(*s.doc(), before);
        // Nothing went into the history: one undo takes back the lock.
        s.undo();
        assert!(!s.doc().layers()[0].locked);
    }

    #[test]
    fn undo_goes_back_to_the_key() {
        let mut s = session(5);
        s.insert_layer().unwrap();
        s.set_layer(0);
        s.set_frame(3);
        s.set_animated(Property::Anchor, true).unwrap();
        s.set_value(Property::Anchor, Value::Point((1, 1))).unwrap();
        let spot = Spot::Key {
            layer: 0,
            frame: 3,
            track: crate::TrackId::Pose(Property::Anchor),
        };
        assert_eq!(s.history.undo_spot(), Some(spot));
        s.set_layer(1);
        s.set_frame(0);
        s.undo();
        assert_eq!((s.layer(), s.frame()), (0, 3));
        assert_eq!(
            s.take_track_to_show(),
            Some((0, crate::TrackId::Pose(Property::Anchor)))
        );
        assert_eq!(s.take_track_to_show(), None);
    }

    #[test]
    fn renaming_or_locking_a_layer_keeps_its_motion() {
        let mut s = session(3);
        s.set_value(Property::Position, Value::Point((3, 2)))
            .unwrap();
        s.set_animated(Property::Scale, true).unwrap();
        let motion = s.doc().layers()[0].motion.clone();
        let mut layer = s.doc().layers()[0].clone();
        layer.name = "Renamed".into();
        layer.locked = true;
        // Even a stale copy of the layer leaves the motion alone: only name and flags change.
        layer.motion = Box::default();
        s.update_layer(layer);
        assert_eq!(s.doc().layers()[0].name, "Renamed");
        assert!(s.doc().layers()[0].locked);
        assert_eq!(s.doc().layers()[0].motion, motion);
        s.undo();
        assert!(!s.doc().layers()[0].locked);
        assert_eq!(s.doc().layers()[0].motion, motion);
    }

    #[test]
    fn painting_a_moved_layer_marks_the_moved_cells() {
        let mut s = session(1);
        s.set_value(Property::Position, Value::Point((3, 1)))
            .unwrap();
        let paint = |doc: &mut Document, x, y| {
            let op = Op::SetCells {
                layer: 0,
                frame: 0,
                changes: vec![CellChange {
                    x,
                    y,
                    cell: Cell {
                        ink: Some(Ink {
                            glyph: GlyphId(35),
                            fg: ColorId(1),
                        }),
                        bg: None,
                    },
                }],
            };
            crate::apply(doc, &op).unwrap().dirty
        };
        let mut doc = s.doc().clone();
        assert_eq!(
            paint(&mut doc, 1, 2),
            Dirty::Cells(CellRect {
                x: 4,
                y: 3,
                w: 1,
                h: 1
            })
        );
        // Moved off the canvas: nothing shown changes.
        assert_eq!(paint(&mut doc, 4, 3), Dirty::None);
        s.set_value(Property::Rotation, Value::Number(90)).unwrap();
        let mut doc = s.doc().clone();
        assert_eq!(paint(&mut doc, 1, 2), Dirty::All);
        // The Motion edit itself redraws everything.
        let mut doc = s.doc().clone();
        let edit = Op::Timeline(TimelineEdit::Motion {
            layer: 0,
            value: Box::default(),
        });
        assert_eq!(crate::apply(&mut doc, &edit).unwrap().dirty, Dirty::All);
    }
}
