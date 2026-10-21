//! Timeline commands end transient gestures before changing cel addresses.
use super::{Gesture, Session};
use crate::{Dirty, DocError, Grid, Layer, Op, TimelineEdit};

impl Session {
    /// Closes the edits in progress, cancels any pointer or selection gesture, ends text entry and
    /// drops the selection.
    pub fn finish_cel_edit(&mut self) {
        self.finish_duration_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.cancel_selection_gesture();
        self.cancel_pointer_gesture();
        self.end_text();
        self.selection = None;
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
        let cels = (0..self.doc.layers().len())
            .map(|l| {
                if duplicate {
                    self.doc.cel(l, self.frame).unwrap().clone()
                } else {
                    Grid::new(self.doc.cols(), self.doc.rows())
                }
            })
            .collect();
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
        self.frame = index;
        Ok(())
    }

    /// Deletes the current frame unless it is the only one; a tag covering only that frame goes
    /// with it.
    pub fn delete_frame(&mut self) {
        if self.doc.frames().len() == 1 {
            return;
        }
        self.finish_cel_edit();
        let index = self.frame;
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
        self.clamp_active_cel();
    }

    /// Moves the current frame to index `to`, keeping it current; an index out of range changes
    /// nothing.
    pub fn move_frame(&mut self, to: usize) {
        if to >= self.doc.frames().len() || to == self.frame {
            return;
        }
        self.finish_cel_edit();
        let from = self.frame;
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
        self.commit(Op::Timeline(TimelineEdit::MoveFrame { from, to, tags }));
        self.frame = to;
    }

    /// Sets the current frame's duration in milliseconds; 0, or the current value, changes nothing.
    pub fn set_frame_duration(&mut self, ms: u32) {
        if ms == 0 || ms == self.doc.frames()[self.frame].duration_ms {
            return;
        }
        if !matches!(self.gesture, Some(Gesture::Durations)) {
            self.finish_cel_edit();
        }
        self.commit(Op::Timeline(TimelineEdit::Duration {
            index: self.frame,
            ms,
        }));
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
        let cels = (0..self.doc.frames().len())
            .map(|_| Grid::new(self.doc.cols(), self.doc.rows()))
            .collect();
        self.commit(Op::Timeline(TimelineEdit::Layer {
            index,
            value: Some(value),
            cels,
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
            cels: vec![],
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
        if self.doc.layers()[self.layer] == value {
            return;
        }
        self.finish_cel_edit();
        self.commit(Op::Timeline(TimelineEdit::LayerProperties {
            index: self.layer,
            value,
        }));
    }

    pub(super) fn clamp_active_cel(&mut self) {
        let old = (self.layer, self.frame);
        self.layer = self.layer.min(self.doc.layers().len() - 1);
        self.frame = self.frame.min(self.doc.frames().len() - 1);
        if old != (self.layer, self.frame) {
            self.selection = None;
            self.text_cursor = None;
            self.mark(Dirty::All);
        }
    }
}
