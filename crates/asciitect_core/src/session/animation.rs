//! Timeline commands end transient gestures before changing cel addresses.
use std::ops::RangeInclusive;

use super::{Gesture, Session};
use crate::{
    Dirty, DocError, Frame, FrameCel, Grid, Layer, Motions, Op, Run, Span, Tag, TimelineEdit,
};

impl Session {
    /// Closes the edits in progress, cancels any pointer or selection gesture, ends text entry and
    /// drops the selection.
    pub fn finish_cel_edit(&mut self) {
        self.settle_cel_edit();
        self.set_selection(None);
    }

    /// `finish_cel_edit` without dropping the selection: a floating paste or a moving selection
    /// is cancelled, the selection at rest stays as it is.
    pub(super) fn settle_cel_edit(&mut self) {
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.cancel_selection_gesture();
        self.cancel_pointer_gesture();
        self.end_text();
    }

    /// Inserts a frame with the current duration after the current one and makes it current;
    /// `duplicate` copies the current cels, otherwise they are empty. Refused, changing nothing
    /// but `refused()`, when the drawing would pass the cell budget.
    pub fn insert_frame(&mut self, duplicate: bool) -> Result<(), DocError> {
        self.require_cells(
            self.doc.layers().len(),
            self.doc.frames().len() + 1,
            self.doc.cols(),
            self.doc.rows(),
        )?;
        self.finish_cel_edit();
        let index = self.frame + 1;
        let value = self.doc.frames()[self.frame];
        let from = self.frame;
        if duplicate {
            self.one_step(|session| session.insert_copy(index, from, value));
        } else {
            let cels = self.frame_cels(index);
            self.insert_frame_at(index, value, cels);
        }
        self.frame = index;
        Ok(())
    }

    /// Copies the frames of `frames`, in one undo step: each run of frames in a row is copied
    /// right after itself, so a frame picked alone gets its copy next to it. The first copy
    /// becomes current. Frames outside the drawing, or none, change nothing. Refused, changing
    /// nothing but `refused()`, when the drawing would pass the cell budget.
    pub fn duplicate_frames(
        &mut self,
        frames: impl IntoIterator<Item = usize>,
    ) -> Result<(), DocError> {
        let Some(frames) = self.frame_list(frames) else {
            return Ok(());
        };
        self.require_cells(
            self.doc.layers().len(),
            self.doc.frames().len() + frames.len(),
            self.doc.cols(),
            self.doc.rows(),
        )?;
        self.finish_cel_edit();
        let runs = runs(&frames);
        self.one_step(|session| {
            // The last run first: the runs before it keep their indices.
            for run in runs.iter().rev() {
                for (i, from) in run.clone().enumerate() {
                    let value = session.doc.frames()[from];
                    session.insert_copy(run.end() + 1 + i, from, value);
                }
            }
        });
        self.frame = *runs[0].end() + 1;
        Ok(())
    }

    /// Deletes the current frame unless it is the only one; a tag covering only that frame goes
    /// with it.
    pub fn delete_frame(&mut self) {
        if self.doc.frames().len() == 1 {
            return;
        }
        self.finish_cel_edit();
        self.remove_frame_at(self.frame);
        self.clamp_active_cel();
    }

    /// Deletes the frames of `frames` in one undo step, unless they are every frame; the frame
    /// that followed the first of them becomes current, or the last one.
    pub fn delete_frames(&mut self, frames: impl IntoIterator<Item = usize>) {
        let Some(frames) = self.frame_list(frames) else {
            return;
        };
        if frames.len() == self.doc.frames().len() {
            return;
        }
        self.finish_cel_edit();
        self.one_step(|session| {
            // The last first: the frames before it keep their indices.
            for &frame in frames.iter().rev() {
                session.remove_frame_at(frame);
            }
        });
        self.frame = frames[0];
        self.clamp_active_cel();
    }

    /// Moves the current frame to index `to`, keeping it current; an index out of range changes
    /// nothing.
    pub fn move_frame(&mut self, to: usize) {
        if to >= self.doc.frames().len() || to == self.frame {
            return;
        }
        self.finish_cel_edit();
        self.move_frame_from(self.frame, to);
        self.frame = to;
    }

    /// Moves the frames of `frames` together, in their order, so that the first lands at index
    /// `to` and the others follow it: frames apart are brought side by side. One undo step. The
    /// current frame stays the same frame wherever it goes. Frames outside the drawing, a block
    /// that would not fit from `to`, or a move that changes no place changes nothing.
    pub fn move_frames(&mut self, frames: impl IntoIterator<Item = usize>, to: usize) {
        let Some(frames) = self.frame_list(frames) else {
            return;
        };
        let count = self.doc.frames().len();
        if to + frames.len() > count {
            return;
        }
        let order = gathered(count, &frames, to);
        if order.iter().enumerate().all(|(index, &was)| index == was) {
            return;
        }
        self.finish_cel_edit();
        let slots = self.doc.cel_slots().to_vec();
        // WHY: frame i of the block goes from frames[i] to to + i. `frames[i] - i` grows with
        // i, so the frames that go left come after those that go right. Those that go left move
        // first, the nearest the destination first, then those that go right, the farthest
        // first: each moves from its own index, which no move before it has shifted. For a run
        // in a row this is the one frame after the other of a block move.
        let split = frames
            .iter()
            .enumerate()
            .position(|(i, &frame)| frame - i >= to)
            .unwrap_or(frames.len());
        self.one_step(|session| {
            for (i, &frame) in frames.iter().enumerate().skip(split) {
                session.move_frame_from(frame, to + i);
            }
            for (i, &frame) in frames.iter().enumerate().take(split).rev() {
                session.move_frame_from(frame, to + i);
            }
            session.join_moved(&slots, &order);
        });
        self.frame = order
            .iter()
            .position(|&was| was == self.frame)
            .unwrap_or(self.frame);
    }

    /// Moves each frame of `frames` one place to the right, or to the left, in one undo step:
    /// the gaps between them stay. The current frame stays the same frame. Frames outside the
    /// drawing, or a first or last frame that has no place to go, change nothing.
    pub fn shift_frames(&mut self, frames: impl IntoIterator<Item = usize>, right: bool) {
        let Some(frames) = self.frame_list(frames) else {
            return;
        };
        let count = self.doc.frames().len();
        let (first, last) = (frames[0], frames[frames.len() - 1]);
        if (right && last + 1 >= count) || (!right && first == 0) {
            return;
        }
        let runs = runs(&frames);
        // The frame each index holds once every run has moved past its neighbour.
        let mut order: Vec<usize> = (0..count).collect();
        for run in &runs {
            let (start, end) = (*run.start(), *run.end());
            if right {
                order[start..=end + 1].rotate_right(1);
            } else {
                order[start - 1..=end].rotate_left(1);
            }
        }
        self.finish_cel_edit();
        let slots = self.doc.cel_slots().to_vec();
        self.one_step(|session| {
            // Each run moves as a block of one place, the one frame after the other, the
            // nearest the destination first; the run farthest that way first, so the others
            // keep their indices.
            if right {
                for run in runs.iter().rev() {
                    for frame in run.clone().rev() {
                        session.move_frame_from(frame, frame + 1);
                    }
                }
            } else {
                for run in &runs {
                    for frame in run.clone() {
                        session.move_frame_from(frame, frame - 1);
                    }
                }
            }
            session.join_moved(&slots, &order);
        });
        self.frame = order
            .iter()
            .position(|&was| was == self.frame)
            .unwrap_or(self.frame);
    }

    /// Sets the current frame's duration in milliseconds; 0, or the current value, changes nothing.
    pub fn set_frame_duration(&mut self, ms: u32) {
        self.set_frames_duration(self.frame..=self.frame, ms);
    }

    /// Sets the duration of every frame of `frames` in milliseconds, in one undo step, or in the
    /// run that `begin_duration_edit` opened. 0, frames outside the drawing, or a duration they
    /// all have already changes nothing.
    pub fn set_frames_duration(&mut self, frames: impl IntoIterator<Item = usize>, ms: u32) {
        let Some(frames) = self.frame_list(frames) else {
            return;
        };
        let edits: Vec<Op> = frames
            .into_iter()
            .filter(|&index| self.doc.frames()[index].duration_ms != ms)
            .map(|index| Op::Timeline(TimelineEdit::Duration { index, ms }))
            .collect();
        if ms == 0 || edits.is_empty() {
            return;
        }
        if matches!(self.gesture, Some(Gesture::Durations)) {
            // Each edit joins the run's own undo step.
            for op in edits {
                self.commit(op);
            }
        } else {
            self.finish_cel_edit();
            self.one_step(|session| {
                for op in edits {
                    session.commit(op);
                }
            });
        }
    }

    /// Adds an empty layer above the current one and makes it current. Refused, changing nothing
    /// but `refused()`, when the drawing would pass the cell budget.
    pub fn insert_layer(&mut self) -> Result<(), DocError> {
        self.require_cells(
            self.doc.layers().len() + 1,
            self.doc.frames().len(),
            self.doc.cols(),
            self.doc.rows(),
        )?;
        self.finish_cel_edit();
        let index = self.layer + 1;
        // Next to the current layer, in its group if it has one.
        let value = Layer {
            depth: self.doc.layers()[self.layer].depth,
            ..Layer::new(
                asciitect_text::LayerText::DefaultLayer {
                    n: self.doc.layers().len() + 1,
                }
                .to_string(),
            )
        };
        // An empty frame is a block of one frame: drawing in one frame leaves the others alone.
        self.commit(self.empty_layer(index, value));
        self.layer = index;
        Ok(())
    }

    /// Starts a run of duration changes that undoes as one step, e.g. while a field is being
    /// edited.
    pub fn begin_duration_edit(&mut self) {
        if !matches!(self.gesture, Some(Gesture::Durations)) {
            self.finish_cel_edit();
            self.begin_gesture(Gesture::Durations);
        }
    }

    /// Closes the run of duration changes opened by `begin_duration_edit`.
    pub fn finish_duration_edit(&mut self) {
        if matches!(self.gesture, Some(Gesture::Durations)) {
            self.end_gesture();
        }
    }

    /// Moves the current layer to index `to`, keeping it current; an index out of range changes
    /// nothing.
    pub fn move_layer(&mut self, to: usize) {
        if to >= self.doc.layers().len() || to == self.layer {
            return;
        }
        self.finish_cel_edit();
        self.commit(Op::Timeline(TimelineEdit::MoveLayer {
            from: self.layer,
            to,
        }));
        self.layer = to;
    }

    /// Replaces the current layer's name and flags as one undoable edit.
    pub fn update_layer(&mut self, value: Layer) {
        self.update_layer_at(self.layer, value);
    }

    /// Replaces the name and flags of the layer at `index` as one undoable edit, without making
    /// it current: hiding or locking another layer leaves the edited one alone. The motion of
    /// `value` is not looked at (the edit leaves it as it is): a copy taken before a motion edit
    /// with the same name and flags records nothing.
    pub fn update_layer_at(&mut self, index: usize, value: Layer) {
        if self.doc.layers().get(index).is_none_or(|layer| {
            (&layer.name, layer.visible, layer.locked, layer.group)
                == (&value.name, value.visible, value.locked, value.group)
        }) {
            return;
        }
        self.finish_cel_edit();
        self.commit(Op::Timeline(TimelineEdit::LayerProperties { index, value }));
    }

    pub(super) fn clamp_active_cel(&mut self) {
        let old = (self.layer, self.frame);
        self.layer = self.layer.min(self.doc.layers().len() - 1);
        self.frame = self.frame.min(self.doc.frames().len() - 1);
        if old != (self.layer, self.frame) {
            self.set_selection(None);
            self.text_cursor = None;
            self.mark(Dirty::All);
        }
    }

    /// The frames of `frames` in order, each once, if there are some and all exist.
    fn frame_list(&self, frames: impl IntoIterator<Item = usize>) -> Option<Vec<usize>> {
        let mut frames: Vec<usize> = frames.into_iter().collect();
        frames.sort_unstable();
        frames.dedup();
        frames
            .last()
            .is_some_and(|&last| last < self.doc.frames().len())
            .then_some(frames)
    }

    /// Once the frames are where `order` says (the frame each index held before), moved one by
    /// one, gives back one drawing to each run of neighbouring frames that showed one drawing
    /// before the move, `slots` being the table of then, into the undo step open: the result of
    /// moving the frames all at once.
    ///
    /// WHY: each move of one frame cuts the blocks it leaves in pieces, the block being moved
    /// included; a move of several frames keeps the sharing that travels with them. The moves
    /// only ever cut, so each such run is made of whole blocks now.
    fn join_moved(&mut self, slots: &[u32], order: &[usize]) {
        let layers = self.doc.layers().len();
        for layer in 0..layers {
            let was = |frame: usize| slots[order[frame] * layers + layer];
            let mut start = 0;
            while start < order.len() {
                let len = (start..order.len())
                    .take_while(|&frame| was(frame) == was(start))
                    .count();
                let whole = Some(Span { start, len });
                if len > 1
                    && self.doc.block(layer, start) != whole
                    && let Some(grid) = self.doc.cel(layer, start).cloned()
                {
                    self.commit(Op::Timeline(TimelineEdit::Runs {
                        layer,
                        start,
                        runs: vec![Run { len, grid }],
                    }));
                }
                start += len;
            }
        }
    }

    /// Inserts at `index` a copy of frame `from`, `value` and a copy of each layer's drawing, each
    /// a drawing of its own, into the undo step open. A block that holds the frames on both sides
    /// of `index` is cut there first, its second piece showing a copy of its drawing: the copy
    /// goes between the two pieces.
    ///
    /// WHY: a copy is a new drawing to retouch on its own, wherever it lands; only an empty
    /// frame inserted inside a block lengthens it (`frame_cels`).
    fn insert_copy(&mut self, index: usize, from: usize, value: Frame) {
        for layer in 0..self.doc.layers().len() {
            let Some(block) = index
                .checked_sub(1)
                .and_then(|before| self.doc.block(layer, before))
                .filter(|block| block.end() >= index)
            else {
                continue;
            };
            let Some(grid) = self.doc.cel(layer, index).cloned() else {
                continue;
            };
            let runs = vec![
                Run {
                    len: index - block.start,
                    grid: grid.clone(),
                },
                Run {
                    len: block.end() - index + 1,
                    grid,
                },
            ];
            self.commit(Op::Timeline(TimelineEdit::Runs {
                layer,
                start: block.start,
                runs,
            }));
        }
        let cels = (0..self.doc.layers().len())
            .map(|layer| {
                let grid = self.doc.cel(layer, from).cloned();
                FrameCel::Own(grid.unwrap_or_else(|| Grid::new(self.doc.cols(), self.doc.rows())))
            })
            .collect();
        self.insert_frame_at(index, value, cels);
    }

    /// What each layer shows in an empty frame inserted at `index`, bottom first: an empty
    /// drawing of its own, except on a layer whose block holds the frames on both sides, which
    /// grows by that frame rather than being cut in two.
    pub(super) fn frame_cels(&self, index: usize) -> Vec<FrameCel> {
        (0..self.doc.layers().len())
            .map(|l| {
                let inside = index > 0
                    && self
                        .doc
                        .block(l, index - 1)
                        .is_some_and(|block| block.end() >= index);
                if inside {
                    FrameCel::JoinBefore
                } else {
                    FrameCel::Own(Grid::new(self.doc.cols(), self.doc.rows()))
                }
            })
            .collect()
    }

    /// Inserts `value` with its `cels`, one per layer, at `index`; the tags after it shift.
    pub(super) fn insert_frame_at(&mut self, index: usize, value: Frame, cels: Vec<FrameCel>) {
        let mut tags: Box<[Tag]> = self.doc.tags.as_slice().into();
        for tag in &mut tags {
            if tag.from >= index {
                tag.from += 1;
            }
            if tag.to >= index {
                tag.to += 1;
            }
        }
        let motions = self.shifted_motions(|f| Some(if f >= index { f + 1 } else { f }));
        self.commit(Op::Timeline(TimelineEdit::Frame {
            index,
            value: Some(value),
            cels,
            tags,
            motions,
        }));
    }

    /// Removes the frame at `index`; a tag covering only that frame goes with it, and so do the
    /// keys on that frame.
    fn remove_frame_at(&mut self, index: usize) {
        let tags = self
            .doc
            .tags
            .iter()
            .filter_map(|t| {
                if t.from == index && t.to == index {
                    return None;
                }
                let mut t = t.clone();
                if t.from > index {
                    t.from -= 1;
                }
                if t.to >= index {
                    t.to -= 1;
                }
                Some(t)
            })
            .collect();
        let motions = self.shifted_motions(|f| match f.cmp(&index) {
            std::cmp::Ordering::Less => Some(f),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(f - 1),
        });
        self.commit(Op::Timeline(TimelineEdit::Frame {
            index,
            value: None,
            cels: vec![],
            tags,
            motions,
        }));
    }

    /// Moves the frame at `from` to index `to`, shifting the frames between.
    fn move_frame_from(&mut self, from: usize, to: usize) {
        // A tag stays a contiguous range containing all its original frames.
        let remap = |i| {
            if i == from {
                to
            } else if from < to && i > from && i <= to {
                i - 1
            } else if to < from && i >= to && i < from {
                i + 1
            } else {
                i
            }
        };
        let tags = self
            .doc
            .tags
            .iter()
            .map(|t| {
                let mut out = t.clone();
                let mapped = (t.from..=t.to).map(remap);
                out.from = mapped.clone().min().unwrap();
                out.to = mapped.max().unwrap();
                out
            })
            .collect();
        // A key goes with its frame.
        let motions = self.shifted_motions(|i| Some(remap(i)));
        self.commit(Op::Timeline(TimelineEdit::MoveFrame {
            from,
            to,
            tags,
            motions,
            rows: None,
        }));
    }

    /// Every layer's motion once `remap` moves its keys, or drops them on `None`, as the tags
    /// are moved; `None` when no layer has a key, which leaves every motion as it is.
    fn shifted_motions(&self, remap: impl Fn(usize) -> Option<usize>) -> Motions {
        let layers = self.doc.layers();
        if !layers.iter().any(|layer| layer.motion.animated()) {
            return None;
        }
        let motions = layers
            .iter()
            .map(|layer| {
                let mut motion = (*layer.motion).clone();
                motion.shift_frames(&remap);
                motion
            })
            .collect();
        Some(Box::new(motions))
    }
}

/// The runs of frames in a row that make up `frames`, sorted and each once, in order.
fn runs(frames: &[usize]) -> Vec<RangeInclusive<usize>> {
    let mut runs: Vec<RangeInclusive<usize>> = Vec::new();
    for &frame in frames {
        match runs.last_mut() {
            Some(run) if *run.end() + 1 == frame => *run = *run.start()..=frame,
            _ => runs.push(frame..=frame),
        }
    }
    runs
}

/// The frame each index holds, out of `count`, once `frames` (sorted, each once) are taken out
/// and put back side by side, in their order, the first at index `to`.
fn gathered(count: usize, frames: &[usize], to: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count)
        .filter(|frame| frames.binary_search(frame).is_err())
        .collect();
    order.splice(to..to, frames.iter().copied());
    order
}

#[cfg(test)]
mod tests {
    use super::{gathered, runs};

    #[test]
    fn frames_apart_are_runs_of_their_own() {
        assert_eq!(runs(&[1, 2, 3, 5, 8, 9]), [1..=3, 5..=5, 8..=9]);
        assert_eq!(runs(&[4]).len(), 1);
        assert_eq!(runs(&[4])[0], 4..=4);
    }

    #[test]
    fn gathered_frames_keep_their_order_from_the_landing() {
        assert_eq!(gathered(6, &[1, 4], 0), [1, 4, 0, 2, 3, 5]);
        assert_eq!(gathered(6, &[1, 4], 2), [0, 2, 1, 4, 3, 5]);
        assert_eq!(gathered(6, &[1, 4], 4), [0, 2, 3, 5, 1, 4]);
        assert_eq!(gathered(4, &[1, 2], 1), [0, 1, 2, 3], "already in place");
    }
}
