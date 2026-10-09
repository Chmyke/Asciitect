//! Timeline commands end transient gestures before changing cel addresses.
use super::Session;
use crate::{Dirty, Grid, Layer, Op, TimelineEdit};

impl Session {
    pub fn finish_cel_edit(&mut self) {
        self.finish_duration_edit();
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.cancel_selection_gesture();
        self.cancel_pointer_gesture();
        self.end_text();
        self.selection = None;
    }

    pub fn insert_frame(&mut self, duplicate: bool) {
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
    }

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

    pub fn set_frame_duration(&mut self, ms: u32) {
        if ms == 0 || ms == self.doc.frames()[self.frame].duration_ms {
            return;
        }
        if !self.duration_edit {
            self.finish_cel_edit();
        }
        self.commit(Op::Timeline(TimelineEdit::Duration {
            index: self.frame,
            ms,
        }));
    }

    pub fn insert_layer(&mut self) {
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
    }

    pub fn begin_duration_edit(&mut self) {
        if !self.duration_edit {
            self.finish_cel_edit();
            self.history.begin_group();
            self.duration_edit = true;
        }
    }

    pub fn finish_duration_edit(&mut self) {
        if self.duration_edit {
            self.history.end_group();
            self.duration_edit = false;
        }
    }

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
            self.dirty = Dirty::All;
        }
    }
}
