//! ROLE: the timeline gestures on blocks: stretch, move or copy, split, make unique, clear, extend
//! and merge. Each is one undo step; a refused one (locked layer, index out of range, nothing to
//! do) returns `false` and changes nothing.
//! WHY: every gesture names the blocks it wants over a range of whole blocks and writes them as
//! one `TimelineEdit::Runs`, whose inverse gives back the same sharing; the session only decides
//! which blocks, and refuses what the person may not change.

use super::{Gesture, Session};
use crate::{DocError, FrameCel, Grid, Op, Run, Span, TimelineEdit};

/// Who a frame of the rewritten range belongs to once a block is placed.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Owner {
    /// The block being placed.
    Placed,
    /// A frame the block leaves: an empty drawing of its own.
    Freed,
    /// The block that held it before, by its index among the range's blocks.
    Kept(usize),
}

impl Session {
    /// The frames of the block that holds this layer's drawing in this frame, or `None` if
    /// either index does not exist.
    pub fn block(&self, layer: usize, frame: usize) -> Option<Span> {
        self.doc.block(layer, frame)
    }

    /// Starts a run of block changes that undoes as one step, e.g. while an edge of a block is
    /// being dragged.
    pub fn begin_block_edit(&mut self) {
        if !matches!(self.gesture, Some(Gesture::Blocks)) {
            self.finish_cel_edit();
            self.begin_gesture(Gesture::Blocks);
        }
    }

    /// Closes the run of block changes opened by `begin_block_edit`.
    pub fn finish_block_edit(&mut self) {
        if matches!(self.gesture, Some(Gesture::Blocks)) {
            self.end_gesture();
        }
    }

    /// Gives the block that covers `frame` the frames of `span`. It may take only its own frames
    /// and frames whose drawing on this layer is empty; an empty block it takes in part is
    /// shortened, and each frame it leaves gets an empty drawing of its own.
    pub fn resize_block(&mut self, layer: usize, frame: usize, span: Span) -> bool {
        let Some(block) = self.editable_block(layer, frame) else {
            return false;
        };
        span != block && self.place_block(layer, block, span, false)
    }

    /// Moves the block that covers `frame` so that it starts at `start`, onto its own frames and
    /// empty ones only, as `resize_block`. With `copy`, the block stays and a copy of its
    /// drawing, a drawing of its own, goes there: it may not overlap the block.
    pub fn move_block(&mut self, layer: usize, frame: usize, start: usize, copy: bool) -> bool {
        let Some(block) = self.editable_block(layer, frame) else {
            return false;
        };
        let target = Span {
            start,
            len: block.len,
        };
        let refused = if copy {
            start <= block.end() && block.start <= target.end()
        } else {
            start == block.start
        };
        !refused && self.place_block(layer, block, target, copy)
    }

    /// Cuts the block that covers `frame` in two before `frame`: the second part holds a copy of
    /// the drawing. Refused at the first frame of the block.
    pub fn split_block(&mut self, layer: usize, frame: usize) -> bool {
        let Some(block) = self.editable_block(layer, frame) else {
            return false;
        };
        if frame == block.start {
            return false;
        }
        let grid = self.drawing(layer, frame);
        let runs = vec![
            Run {
                len: frame - block.start,
                grid: grid.clone(),
            },
            Run {
                len: block.end() - frame + 1,
                grid,
            },
        ];
        self.write_runs(layer, block.start, runs)
    }

    /// Gives `frame` a copy of its drawing of its own; the rest of the block keeps the drawing,
    /// on either side. Refused for a block of one frame.
    pub fn make_unique(&mut self, layer: usize, frame: usize) -> bool {
        let Some(block) = self.editable_block(layer, frame) else {
            return false;
        };
        if block.len == 1 {
            return false;
        }
        let grid = self.drawing(layer, frame);
        let lens = [frame - block.start, 1, block.end() - frame];
        let runs = lens
            .into_iter()
            .filter(|&len| len > 0)
            .map(|len| Run {
                len,
                grid: grid.clone(),
            })
            .collect();
        self.write_runs(layer, block.start, runs)
    }

    /// Turns the block that covers `frame` into empty drawings of one frame each. Refused for an
    /// empty block of one frame.
    pub fn clear_block(&mut self, layer: usize, frame: usize) -> bool {
        let Some(block) = self.editable_block(layer, frame) else {
            return false;
        };
        if block.len == 1 && self.free(layer, frame) {
            return false;
        }
        let runs = (0..block.len).map(|_| self.empty_run()).collect();
        self.write_runs(layer, block.start, runs)
    }

    /// Lengthens the block that covers `frame` by one frame to the right: over the next frame
    /// when it is empty, else over a frame inserted right after the block, with the duration of
    /// its last frame, in one step. The current frame stays the same frame. Refused, changing
    /// nothing but `refused()`, when an inserted frame would pass the cell budget.
    pub fn extend_block(&mut self, layer: usize, frame: usize) -> Result<bool, DocError> {
        let Some(block) = self.editable_block(layer, frame) else {
            return Ok(false);
        };
        let next = block.end() + 1;
        if self.free(layer, next) {
            let longer = Span {
                start: block.start,
                len: block.len + 1,
            };
            return Ok(self.place_block(layer, block, longer, false));
        }
        self.require_cells(
            self.doc.layers().len(),
            self.doc.frames().len() + 1,
            self.doc.cols(),
            self.doc.rows(),
        )?;
        self.finish_cel_edit();
        let value = self.doc.frames()[block.end()];
        let mut cels = self.frame_cels(next, |doc, _| Grid::new(doc.cols(), doc.rows()));
        cels[layer] = FrameCel::JoinBefore;
        self.insert_frame_at(next, value, cels);
        if self.frame >= next {
            self.frame += 1;
        }
        Ok(true)
    }

    /// Makes one block of each run of neighbouring blocks of the layer whose drawings are equal.
    /// Empty drawings are left alone: an empty frame stays a block of its own. Refused when
    /// there is nothing to merge.
    pub fn merge_identical(&mut self, layer: usize) -> bool {
        if !self.unlocked(layer) {
            return false;
        }
        let last = self.doc.frames().len() - 1;
        let Some(old) = self.doc.runs(layer, 0, last) else {
            return false;
        };
        // Each merged block with its first frame and whether it took in a neighbour.
        let mut merged: Vec<(usize, Run, bool)> = Vec::new();
        let mut frame = 0;
        for run in old {
            let len = run.len;
            match merged.last_mut() {
                Some((_, prev, joined)) if !run.grid.is_blank() && prev.grid == run.grid => {
                    prev.len += len;
                    *joined = true;
                }
                _ => merged.push((frame, run, false)),
            }
            frame += len;
        }
        let Some(first) = merged.iter().position(|(_, _, joined)| *joined) else {
            return false;
        };
        let end = merged
            .iter()
            .rposition(|(_, _, joined)| *joined)
            .unwrap_or(first);
        let start = merged[first].0;
        let runs = merged.drain(first..=end).map(|(_, run, _)| run).collect();
        self.write_runs(layer, start, runs)
    }

    /// The block that covers `frame` on `layer`, when the layer exists and is not locked.
    ///
    /// WHY: here rather than in `TimelineEdit::Runs`, like the refusal of cell edits: undo and
    /// redo must replay a block edit whatever the lock says now.
    fn editable_block(&self, layer: usize, frame: usize) -> Option<Span> {
        self.unlocked(layer)
            .then(|| self.doc.block(layer, frame))
            .flatten()
    }

    fn unlocked(&self, layer: usize) -> bool {
        self.doc.layers().get(layer).is_some_and(|l| !l.locked)
    }

    /// Whether the drawing of `layer` in `frame` is empty; `false` outside the document.
    fn free(&self, layer: usize, frame: usize) -> bool {
        self.doc.cel(layer, frame).is_some_and(Grid::is_blank)
    }

    /// A copy of the drawing of a case the caller knows exists.
    fn drawing(&self, layer: usize, frame: usize) -> Grid {
        self.doc
            .cel(layer, frame)
            .cloned()
            .unwrap_or_else(|| Grid::new(self.doc.cols(), self.doc.rows()))
    }

    fn empty_run(&self) -> Run {
        Run {
            len: 1,
            grid: Grid::new(self.doc.cols(), self.doc.rows()),
        }
    }

    /// Gives `block` the frames of `target`, or with `copy` a copy of its drawing there and the
    /// block unchanged. The frames of `target` that are not the block's own must be empty; the
    /// blocks met elsewhere in the range keep their other frames. `false`, changing nothing,
    /// when `target` is empty, leaves the frames, or covers a drawn frame.
    fn place_block(&mut self, layer: usize, block: Span, target: Span, copy: bool) -> bool {
        let frames = self.doc.frames().len();
        let fits = target.len > 0
            && target
                .start
                .checked_add(target.len)
                .is_some_and(|end| end <= frames);
        if !fits {
            return false;
        }
        let inside = |span: Span, frame: usize| (span.start..=span.end()).contains(&frame);
        let takes = |frame| copy || !inside(block, frame);
        if (target.start..=target.end()).any(|frame| takes(frame) && !self.free(layer, frame)) {
            return false;
        }
        let (start, end) = self.doc.aligned(
            layer,
            block.start.min(target.start),
            block.end().max(target.end()),
        );
        let Some(old) = self.doc.runs(layer, start, end) else {
            return false;
        };
        let placed = self.drawing(layer, block.start);
        let owners = old
            .iter()
            .enumerate()
            .flat_map(|(i, run)| std::iter::repeat_n(i, run.len));
        let mut runs: Vec<Run> = Vec::new();
        let mut last = None;
        for (frame, i) in (start..).zip(owners) {
            let owner = if inside(target, frame) {
                Owner::Placed
            } else if !copy && inside(block, frame) {
                Owner::Freed
            } else {
                Owner::Kept(i)
            };
            match runs.last_mut() {
                Some(run) if last == Some(owner) && owner != Owner::Freed => run.len += 1,
                _ => runs.push(match owner {
                    Owner::Placed => Run {
                        len: 1,
                        grid: placed.clone(),
                    },
                    Owner::Freed => self.empty_run(),
                    Owner::Kept(i) => Run {
                        len: 1,
                        grid: old[i].grid.clone(),
                    },
                }),
            }
            last = Some(owner);
        }
        self.write_runs(layer, start, runs)
    }

    /// Writes `runs` over the layer from `start` as one undo step, or into the run of block
    /// changes `begin_block_edit` opened; returns whether the document changed.
    fn write_runs(&mut self, layer: usize, start: usize, runs: Vec<Run>) -> bool {
        if !matches!(self.gesture, Some(Gesture::Blocks)) {
            self.finish_cel_edit();
        }
        let revision = self.revision;
        self.commit(Op::Timeline(TimelineEdit::Runs { layer, start, runs }));
        self.revision != revision
    }
}
