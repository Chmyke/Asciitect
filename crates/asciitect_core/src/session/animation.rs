//! Timeline commands end transient gestures before changing cel addresses.
use std::ops::RangeInclusive;

use super::{Gesture, Session};
use crate::{Dirty, DocError, Frame, FrameCel, Grid, Layer, Op, Run, TimelineEdit};

impl Session {
    /// Closes the edits in progress, cancels any pointer or selection gesture, ends text entry and
    /// drops the selection.
    pub fn finish_cel_edit(&mut self) {
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.cancel_selection_gesture();
        self.cancel_pointer_gesture();
        self.end_text();
        self.set_selection(None);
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
        let cels = self.frame_cels(index, |doc, l| {
            if duplicate {
                doc.cel(l, from).unwrap().clone()
            } else {
                Grid::new(doc.cols(), doc.rows())
            }
        });
        self.insert_frame_at(index, value, cels);
        self.frame = index;
        Ok(())
    }

    /// Copies the frames of `frames` right after them, in one undo step, and makes the first
    /// copy current; a range outside the frames changes nothing. Refused, changing nothing but
    /// `refused()`, when the drawing would pass the cell budget.
    pub fn duplicate_frames(&mut self, frames: RangeInclusive<usize>) -> Result<(), DocError> {
        let Some((start, end)) = self.frame_bounds(&frames) else {
            return Ok(());
        };
        self.require_cells(
            self.doc.layers().len(),
            self.doc.frames().len() + (end - start + 1),
            self.doc.cols(),
            self.doc.rows(),
        )?;
        self.finish_cel_edit();
        self.one_step(|session| {
            for (i, from) in (start..=end).enumerate() {
                let value = session.doc.frames()[from];
                let index = end + 1 + i;
                let cels = session.frame_cels(index, |doc, l| doc.cel(l, from).unwrap().clone());
                session.insert_frame_at(index, value, cels);
            }
        });
        self.frame = end + 1;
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
    /// that followed them becomes current, or the last one.
    pub fn delete_frames(&mut self, frames: RangeInclusive<usize>) {
        let Some((start, end)) = self.frame_bounds(&frames) else {
            return;
        };
        if end - start + 1 == self.doc.frames().len() {
            return;
        }
        self.finish_cel_edit();
        self.one_step(|session| {
            for _ in start..=end {
                session.remove_frame_at(start);
            }
        });
        self.frame = start;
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

    /// Moves the frames of `frames`, in their order, so that the first lands at index `to`, in
    /// one undo step. The current frame stays the same frame wherever it goes. A range outside
    /// the frames, or a block that would not fit from `to`, changes nothing.
    pub fn move_frames(&mut self, frames: RangeInclusive<usize>, to: usize) {
        let Some((start, end)) = self.frame_bounds(&frames) else {
            return;
        };
        let length = end - start + 1;
        if to == start || to + length > self.doc.frames().len() {
            return;
        }
        self.finish_cel_edit();
        self.one_step(|session| {
            // Each frame goes to its place in turn, the one nearest the destination first, so
            // the frames still to move keep their indices.
            if to < start {
                for i in 0..length {
                    session.move_frame_from(start + i, to + i);
                }
            } else {
                for i in (0..length).rev() {
                    session.move_frame_from(start + i, to + i);
                }
            }
        });
        let current = self.frame;
        self.frame = if (start..=end).contains(&current) {
            to + (current - start)
        } else if to < start && (to..start).contains(&current) {
            current + length
        } else if to > start && (end + 1..to + length).contains(&current) {
            current - length
        } else {
            current
        };
    }

    /// Sets the current frame's duration in milliseconds; 0, or the current value, changes nothing.
    pub fn set_frame_duration(&mut self, ms: u32) {
        self.set_frames_duration(self.frame..=self.frame, ms);
    }

    /// Sets the duration of every frame of `frames` in milliseconds, in one undo step, or in the
    /// run that `begin_duration_edit` opened. 0, a range outside the frames, or a duration they
    /// all have already changes nothing.
    pub fn set_frames_duration(&mut self, frames: RangeInclusive<usize>, ms: u32) {
        let Some((start, end)) = self.frame_bounds(&frames) else {
            return;
        };
        let edits: Vec<Op> = (start..=end)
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
        let value = Layer {
            name: format!("Layer {}", self.doc.layers().len() + 1),
            visible: true,
            locked: false,
        };
        // An empty frame is a block of one frame: drawing in one frame leaves the others alone.
        let runs = (0..self.doc.frames().len())
            .map(|_| Run {
                len: 1,
                grid: Grid::new(self.doc.cols(), self.doc.rows()),
            })
            .collect();
        self.commit(Op::Timeline(TimelineEdit::Layer {
            index,
            value: Some(value),
            runs,
        }));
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

    /// Deletes the current layer, unless it is the only one or locked.
    pub fn delete_layer(&mut self) {
        if self.doc.layers().len() == 1 || self.locked() {
            return;
        }
        self.finish_cel_edit();
        self.commit(Op::Timeline(TimelineEdit::Layer {
            index: self.layer,
            value: None,
            runs: vec![],
        }));
        self.clamp_active_cel();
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
    /// it current: hiding or locking another layer leaves the edited one alone.
    pub fn update_layer_at(&mut self, index: usize, value: Layer) {
        if self
            .doc
            .layers()
            .get(index)
            .is_none_or(|layer| *layer == value)
        {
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

    /// The ends of `frames` if it is a range of existing frames.
    fn frame_bounds(&self, frames: &RangeInclusive<usize>) -> Option<(usize, usize)> {
        let (start, end) = (*frames.start(), *frames.end());
        (start <= end && end < self.doc.frames().len()).then_some((start, end))
    }

    /// What each layer shows in a frame inserted at `index`, bottom first: the drawing `make`
    /// gives, of its own, except on a layer whose block holds the frames on both sides, which
    /// grows by that frame rather than being cut in two.
    pub(super) fn frame_cels(
        &self,
        index: usize,
        make: impl Fn(&crate::Document, usize) -> Grid,
    ) -> Vec<FrameCel> {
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
                    FrameCel::Own(make(&self.doc, l))
                }
            })
            .collect()
    }

    /// Inserts `value` with its `cels`, one per layer, at `index`; the tags after it shift.
    pub(super) fn insert_frame_at(&mut self, index: usize, value: Frame, cels: Vec<FrameCel>) {
        let mut tags = self.doc.tags.clone();
        for tag in &mut tags {
            if tag.from >= index {
                tag.from += 1;
            }
            if tag.to >= index {
                tag.to += 1;
            }
        }
        self.commit(Op::Timeline(TimelineEdit::Frame {
            index,
            value: Some(value),
            cels,
            tags,
        }));
    }

    /// Removes the frame at `index`; a tag covering only that frame goes with it.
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
        self.commit(Op::Timeline(TimelineEdit::Frame {
            index,
            value: None,
            cels: vec![],
            tags,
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
        self.commit(Op::Timeline(TimelineEdit::MoveFrame {
            from,
            to,
            tags,
            rows: None,
        }));
    }
}
