//! ROLE: the drawings of a document and the table that tells which drawing each frame of each
//! layer shows. A drawing may serve several consecutive frames of one layer: that run is a block.
//! OWNER: `Document` holds one `CelStore`; nothing else keeps drawings of the document.
//! WHY: one drawing behind several frames is what makes "hold this pose for four frames" a single
//! thing to edit; the table keeps the shape of today's dense model (`frame * layers + layer`) and
//! only adds that a slot may point to a drawing another frame already uses.

use super::DocError;
use super::timeline::{FrameCel, LayerRuns, Run, move_item};
use crate::Grid;

/// A run of consecutive frames, both ends included in `start..=end()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// The first frame of the run.
    pub start: usize,
    /// How many frames the run covers; at least 1.
    pub len: usize,
}

impl Span {
    /// The last frame of the run, included.
    pub fn end(self) -> usize {
        self.start + self.len - 1
    }
}

/// The drawings in a pool, and for each frame of each layer the index of the one it shows.
///
/// `slots[frame * layers + layer]` indexes `grids`. A valid store (see `check`) gives every
/// drawing to frames of one layer only, consecutive ones, and leaves none unused. Every slot
/// points to a drawing: an empty frame is a block of one frame holding an empty drawing.
///
/// INVARIANT: the drawings are numbered in the order the table first meets them, frame by frame
/// and bottom layer first (`renumber`). Equality compares the raw tables, and the project file
/// lists drawings in that order, so two stores of the same sharing are equal only if numbered
/// alike. Every constructor and every edit keeps it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CelStore {
    layers: usize,
    slots: Vec<u32>,
    grids: Vec<Grid>,
}

impl CelStore {
    /// One drawing per case, `grids[frame * layers + layer]`: the model before blocks.
    pub(crate) fn dense(layers: usize, grids: Vec<Grid>) -> Self {
        let slots = (0..grids.len())
            .map(|i| u32::try_from(i).unwrap_or(u32::MAX))
            .collect();
        Self {
            layers,
            slots,
            grids,
        }
    }

    /// A store from its two tables, unchecked (`check` is the check), with the drawings put in
    /// the canonical order when the tables allow it: every slot points to a drawing and every
    /// drawing is used. Tables that do not are kept as they are, for `check` to refuse.
    pub(crate) fn linked(layers: usize, grids: Vec<Grid>, slots: Vec<u32>) -> Self {
        let mut store = Self {
            layers,
            slots,
            grids,
        };
        let mut used = vec![false; store.grids.len()];
        let whole = store
            .slots
            .iter()
            .all(|&slot| used.get_mut(slot as usize).map(|u| *u = true).is_some());
        if whole && !used.contains(&false) {
            store.renumber();
        }
        store
    }

    /// How many frames the table covers.
    fn frames(&self) -> usize {
        self.slots.len().checked_div(self.layers).unwrap_or(0)
    }

    fn slot(&self, layer: usize, frame: usize) -> Option<u32> {
        if layer >= self.layers {
            return None;
        }
        let at = frame.checked_mul(self.layers)?.checked_add(layer)?;
        self.slots.get(at).copied()
    }

    /// The drawing the layer shows in the frame, or `None` outside the table.
    pub(crate) fn get(&self, layer: usize, frame: usize) -> Option<&Grid> {
        self.grids.get(self.slot(layer, frame)? as usize)
    }

    /// `get`, writable: the other frames of the block see what is written.
    pub(crate) fn get_mut(&mut self, layer: usize, frame: usize) -> Option<&mut Grid> {
        let slot = self.slot(layer, frame)?;
        self.grids.get_mut(slot as usize)
    }

    /// Every drawing, once.
    pub(crate) fn grids(&self) -> &[Grid] {
        &self.grids
    }

    /// The table: `slots()[frame * layers + layer]` is an index into `grids()`.
    pub(crate) fn slots(&self) -> &[u32] {
        &self.slots
    }

    /// The frames the block covers that holds this frame of this layer, or `None` outside the
    /// table.
    pub(crate) fn block(&self, layer: usize, frame: usize) -> Option<Span> {
        let slot = self.slot(layer, frame)?;
        let mut start = frame;
        while start > 0 && self.slot(layer, start - 1) == Some(slot) {
            start -= 1;
        }
        let mut end = frame;
        while self.slot(layer, end + 1) == Some(slot) {
            end += 1;
        }
        Some(Span {
            start,
            len: end - start + 1,
        })
    }

    /// Whether every block is one frame long.
    pub(crate) fn is_dense(&self) -> bool {
        (1..self.frames()).all(|frame| {
            (0..self.layers).all(|layer| self.slot(layer, frame) != self.slot(layer, frame - 1))
        })
    }

    /// Whether the table is well formed for `frames` frames: one slot per layer and frame, each
    /// pointing to a drawing; each drawing used, by consecutive frames of one layer only.
    pub(crate) fn check(&self, frames: usize) -> Result<(), DocError> {
        if self.layers.checked_mul(frames) != Some(self.slots.len()) {
            return Err(DocError::CelCount);
        }
        let mut seen = vec![false; self.grids.len()];
        for layer in 0..self.layers {
            let mut previous = None;
            for frame in 0..frames {
                let slot = self.slot(layer, frame);
                if slot == previous {
                    continue;
                }
                // A drawing met again after another one, or on another layer, is split.
                let used = slot
                    .and_then(|slot| seen.get_mut(slot as usize))
                    .ok_or(DocError::BadBlocks)?;
                if std::mem::replace(used, true) {
                    return Err(DocError::BadBlocks);
                }
                previous = slot;
            }
        }
        if seen.contains(&false) {
            return Err(DocError::BadBlocks);
        }
        Ok(())
    }

    /// Replaces the drawings with as many others, in the same order, and returns the previous
    /// ones; the table stays as it is. The caller guarantees the count.
    pub(crate) fn replace_grids(&mut self, grids: Vec<Grid>) -> Vec<Grid> {
        debug_assert_eq!(grids.len(), self.grids.len());
        std::mem::replace(&mut self.grids, grids)
    }

    /// Appends a frame of new drawings, one per layer, bottom first.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn push_frame(&mut self, fresh: impl Iterator<Item = Grid>) {
        for grid in fresh {
            self.slots.push(self.grids.len() as u32);
            self.grids.push(grid);
        }
    }

    /// Appends a layer on top whose frames all have a drawing of their own, one per frame.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn push_layer(&mut self, mut fresh: impl FnMut() -> Grid) {
        let frames = self.frames();
        let old = self.layers;
        let mut slots = Vec::with_capacity(self.slots.len() + frames);
        for row in 0..frames {
            slots.extend_from_slice(&self.slots[row * old..(row + 1) * old]);
            slots.push(self.grids.len() as u32);
            self.grids.push(fresh());
        }
        self.slots = slots;
        self.layers = old + 1;
        self.renumber();
    }

    /// The slot of a case the caller knows is in the table.
    fn at(&self, layer: usize, frame: usize) -> u32 {
        self.slots[frame * self.layers + layer]
    }

    /// Adds a drawing to the pool, used by no slot yet, and returns its index.
    fn push(&mut self, grid: Grid) -> u32 {
        self.grids.push(grid);
        u32::try_from(self.grids.len() - 1).unwrap_or(u32::MAX)
    }

    /// Whether frames `index - 1` and `index` of the layer are one block: a frame inserted at
    /// `index` falls inside it.
    fn joined(&self, layer: usize, index: usize) -> bool {
        index > 0
            && self.slot(layer, index).is_some()
            && self.slot(layer, index - 1) == self.slot(layer, index)
    }

    /// The blocks of the layer over `start..=end`, as (length, slot); the first and last may be
    /// pieces of longer blocks. The caller knows the frames are in the table.
    fn spans(&self, layer: usize, start: usize, end: usize) -> Vec<(usize, u32)> {
        let mut spans: Vec<(usize, u32)> = Vec::new();
        for frame in start..=end {
            let slot = self.at(layer, frame);
            match spans.last_mut() {
                Some((len, last)) if *last == slot => *len += 1,
                _ => spans.push((1, slot)),
            }
        }
        spans
    }

    /// In a debug build, stops at an edit that leaves the table ill formed (see `check`).
    fn debug_check(&self) {
        debug_assert_eq!(
            self.check(self.frames()),
            Ok(()),
            "an edit broke the blocks"
        );
    }

    /// Renumbers the drawings in the order the table first meets them, frame by frame and bottom
    /// layer first, and returns the pool as it was, holding only the drawings no slot uses now.
    ///
    /// WHY: one order for a given sharing makes an edit followed by its inverse give back the
    /// same store, numbers included; a store of one drawing per case keeps `slots[i] == i`.
    fn renumber(&mut self) -> Vec<Option<Grid>> {
        let mut pool: Vec<Option<Grid>> = std::mem::take(&mut self.grids)
            .into_iter()
            .map(Some)
            .collect();
        let mut renamed: Vec<Option<u32>> = vec![None; pool.len()];
        let mut grids = Vec::with_capacity(pool.len());
        for slot in &mut self.slots {
            let old = *slot as usize;
            *slot = match renamed[old] {
                Some(new) => new,
                None => {
                    let new = u32::try_from(grids.len()).unwrap_or(u32::MAX);
                    grids.extend(pool[old].take());
                    renamed[old] = Some(new);
                    new
                }
            };
        }
        self.grids = grids;
        pool
    }

    /// Gives a copy of its drawing to every piece of a block after the first: a drawing met
    /// again on its layer after another one.
    fn split_broken(&mut self) {
        let frames = self.frames();
        let mut seen = vec![false; self.grids.len()];
        for layer in 0..self.layers {
            let mut previous = None;
            let mut current = 0;
            for frame in 0..frames {
                let at = frame * self.layers + layer;
                let slot = self.slots[at];
                if previous != Some(slot) {
                    previous = Some(slot);
                    current = if std::mem::replace(&mut seen[slot as usize], true) {
                        let copy = self.grids[slot as usize].clone();
                        self.push(copy)
                    } else {
                        slot
                    };
                }
                self.slots[at] = current;
            }
        }
    }

    /// Writes the blocks into the layer from `start` on, each with a drawing of its own. The
    /// caller knows they fit, and renumbers afterwards.
    fn write_column(&mut self, layer: usize, start: usize, runs: Vec<Run>) {
        let mut frame = start;
        for run in runs {
            let slot = self.push(run.grid);
            for _ in 0..run.len {
                self.slots[frame * self.layers + layer] = slot;
                frame += 1;
            }
        }
    }

    /// The last frame `runs` cover from `start`, if each is at least a frame long and the last
    /// is in the table.
    fn end_of(&self, start: usize, runs: &[Run]) -> Option<usize> {
        let mut len = 0usize;
        for run in runs {
            if run.len == 0 {
                return None;
            }
            len = len.checked_add(run.len)?;
        }
        let end = start.checked_add(len)?.checked_sub(1)?;
        (end < self.frames()).then_some(end)
    }

    /// Inserts a frame at `index`, each layer showing what `cels` says, bottom first. `false`,
    /// changing nothing, when they do not fit there: not one per layer, a join with no frame on
    /// that side, or a drawing of its own inside a block.
    pub(crate) fn insert_frame(&mut self, index: usize, cels: Vec<FrameCel>) -> bool {
        let frames = self.frames();
        let fits = index <= frames
            && cels.len() == self.layers
            && cels.iter().enumerate().all(|(layer, cel)| match cel {
                FrameCel::Own(_) => !self.joined(layer, index),
                FrameCel::JoinBefore => index > 0,
                FrameCel::JoinAfter => index < frames,
            });
        if !fits {
            return false;
        }
        let mut row = Vec::with_capacity(self.layers);
        for (layer, cel) in cels.into_iter().enumerate() {
            row.push(match cel {
                FrameCel::Own(grid) => self.push(grid),
                FrameCel::JoinBefore => self.at(layer, index - 1),
                FrameCel::JoinAfter => self.at(layer, index),
            });
        }
        let at = index * self.layers;
        self.slots.splice(at..at, row);
        self.renumber();
        self.debug_check();
        true
    }

    /// Removes the frame at `index` and returns what each layer showed there, bottom first:
    /// the drawing of a block of that frame alone, else the side of the block it belonged to.
    /// `None` outside the table.
    pub(crate) fn remove_frame(&mut self, index: usize) -> Option<Vec<FrameCel>> {
        let kinds: Vec<Option<FrameCel>> = (0..self.layers)
            .map(|layer| {
                let block = self.block(layer, index)?;
                Some(if block.len == 1 {
                    None
                } else if block.start == index {
                    Some(FrameCel::JoinAfter)
                } else {
                    Some(FrameCel::JoinBefore)
                })
            })
            .collect::<Option<_>>()?;
        let at = index * self.layers;
        let row: Vec<u32> = self.slots.drain(at..at + self.layers).collect();
        let mut pool = self.renumber();
        self.debug_check();
        kinds
            .into_iter()
            .zip(row)
            .map(|(kind, slot)| kind.or_else(|| pool[slot as usize].take().map(FrameCel::Own)))
            .collect()
    }

    /// Inserts a layer at `index` made of `runs`, in frame order. `false`, changing nothing,
    /// when the index is past the top or the runs do not cover every frame.
    pub(crate) fn insert_layer(&mut self, index: usize, runs: Vec<Run>) -> bool {
        let frames = self.frames();
        if index > self.layers || frames == 0 || self.end_of(0, &runs) != Some(frames - 1) {
            return false;
        }
        let mut column = Vec::with_capacity(frames);
        for run in runs {
            let slot = self.push(run.grid);
            column.extend(std::iter::repeat_n(slot, run.len));
        }
        let old = self.layers;
        let mut slots = Vec::with_capacity(self.slots.len() + frames);
        for (frame, slot) in column.into_iter().enumerate() {
            let row = &self.slots[frame * old..(frame + 1) * old];
            slots.extend_from_slice(&row[..index]);
            slots.push(slot);
            slots.extend_from_slice(&row[index..]);
        }
        self.slots = slots;
        self.layers = old + 1;
        self.renumber();
        self.debug_check();
        true
    }

    /// Removes the layer at `index` and returns its blocks in frame order; `None` outside the
    /// table or for the only layer.
    pub(crate) fn remove_layer(&mut self, index: usize) -> Option<Vec<Run>> {
        let frames = self.frames();
        if index >= self.layers || self.layers == 1 || frames == 0 {
            return None;
        }
        let spans = self.spans(index, 0, frames - 1);
        let old = self.layers;
        self.slots = self
            .slots
            .chunks(old)
            .flat_map(|row| row[..index].iter().chain(&row[index + 1..]))
            .copied()
            .collect();
        self.layers = old - 1;
        let mut pool = self.renumber();
        self.debug_check();
        take_runs(&mut pool, spans)
    }

    /// Moves the frame at `from` to `to`, shifting the frames between, and cuts each block the
    /// move leaves in pieces (see `split_broken`). The caller knows both are in the table.
    pub(crate) fn move_frame(&mut self, from: usize, to: usize) {
        self.rotate(from, to);
        self.split_broken();
        self.renumber();
        self.debug_check();
    }

    /// Moves the row of slots at `from` to `to`, as is. The caller knows both are in the table.
    fn rotate(&mut self, from: usize, to: usize) {
        let n = self.layers;
        if from < to {
            self.slots[from * n..(to + 1) * n].rotate_left(n);
        } else if from > to {
            self.slots[to * n..(from + 1) * n].rotate_right(n);
        }
    }

    /// Moves the layer at `from` to `to` in every frame, with its blocks. The caller knows both
    /// are in the table.
    pub(crate) fn move_layer(&mut self, from: usize, to: usize) {
        let n = self.layers;
        for row in self.slots.chunks_mut(n) {
            move_item(row, from, to);
        }
        self.renumber();
        self.debug_check();
    }

    /// Puts the layers in a new order: the layer at index `k` becomes the one at `olds[k]`, a
    /// permutation of the layers.
    pub(crate) fn permute_layers(&mut self, olds: &[usize]) {
        let n = self.layers;
        debug_assert_eq!(olds.len(), n);
        for row in self.slots.chunks_mut(n) {
            let before = row.to_vec();
            for (slot, &old) in row.iter_mut().zip(olds) {
                *slot = before[old];
            }
        }
        self.renumber();
        self.debug_check();
    }

    /// The start of the first and the end of the last block that `start..=end` meets on the
    /// layer: the range widened to edges of blocks.
    pub(crate) fn aligned(&self, layer: usize, start: usize, end: usize) -> (usize, usize) {
        (
            self.block(layer, start).map_or(start, |block| block.start),
            self.block(layer, end).map_or(end, Span::end),
        )
    }

    /// Copies of the blocks of the layer over `start..=end`, in frame order; `None` when either
    /// end cuts a block or is outside the table.
    pub(crate) fn runs(&self, layer: usize, start: usize, end: usize) -> Option<Vec<Run>> {
        if start > end || end >= self.frames() || layer >= self.layers {
            return None;
        }
        if self.aligned(layer, start, end) != (start, end) {
            return None;
        }
        let copies = self
            .spans(layer, start, end)
            .into_iter()
            .map(|(len, slot)| Run {
                len,
                grid: self.grids[slot as usize].clone(),
            });
        Some(copies.collect())
    }

    /// For each layer, bottom first, where a block of several frames meets `start..=end`: copies
    /// of the blocks the range meets, from the first one's start. The other layers are left out:
    /// a move there cuts nothing, and moving back undoes it exactly. The caller knows the frames
    /// are in the table.
    ///
    /// WHY: a move on a layer of one-frame blocks keeps no copy, as before blocks existed; only
    /// what a move may cut costs memory in the history.
    pub(crate) fn rows(&self, start: usize, end: usize) -> Vec<LayerRuns> {
        (0..self.layers)
            .filter_map(|layer| {
                let (start, end) = self.aligned(layer, start, end);
                let runs = self.runs(layer, start, end)?;
                runs.iter()
                    .any(|run| run.len > 1)
                    .then_some(LayerRuns { layer, start, runs })
            })
            .collect()
    }

    /// Moves the frame at `from` back to `to` and writes `rows` over their layers, each over
    /// frames that hold `from` and `to`: undoes the move that `rows` was read before. `false`,
    /// changing nothing, when they do not fit so.
    pub(crate) fn move_frame_back(&mut self, from: usize, to: usize, rows: Vec<LayerRuns>) -> bool {
        let (start, end) = (from.min(to), from.max(to));
        let fits = end < self.frames()
            && rows.windows(2).all(|pair| pair[0].layer < pair[1].layer)
            && rows.iter().all(|row| {
                row.layer < self.layers
                    && row.start <= start
                    && self.end_of(row.start, &row.runs).is_some_and(|e| e >= end)
            });
        if !fits {
            return false;
        }
        // The layers left out of `rows` were not cut: moving their slots back is exact.
        self.rotate(from, to);
        for row in rows {
            self.write_column(row.layer, row.start, row.runs);
        }
        self.renumber();
        self.debug_check();
        true
    }

    /// Replaces the blocks of the layer from `start` on with `runs` and returns the ones they
    /// replace; `None`, changing nothing, when either end of the range cuts a block or the range
    /// leaves the table.
    pub(crate) fn replace_runs(
        &mut self,
        layer: usize,
        start: usize,
        runs: Vec<Run>,
    ) -> Option<Vec<Run>> {
        if layer >= self.layers || runs.is_empty() {
            return None;
        }
        let end = self.end_of(start, &runs)?;
        if self.aligned(layer, start, end) != (start, end) {
            return None;
        }
        let spans = self.spans(layer, start, end);
        self.write_column(layer, start, runs);
        let mut pool = self.renumber();
        self.debug_check();
        take_runs(&mut pool, spans)
    }
}

/// The blocks `spans` name, their drawings taken from what `renumber` left unused.
fn take_runs(pool: &mut [Option<Grid>], spans: Vec<(usize, u32)>) -> Option<Vec<Run>> {
    spans
        .into_iter()
        .map(|(len, slot)| {
            let grid = pool.get_mut(slot as usize)?.take()?;
            Some(Run { len, grid })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dense_store_has_one_frame_blocks() {
        let s = CelStore::dense(2, (0..6).map(|_| Grid::new(1, 1)).collect());
        assert!(s.is_dense());
        assert_eq!(s.block(1, 2), Some(Span { start: 2, len: 1 }));
        assert_eq!(s.check(3), Ok(()));
    }

    #[test]
    fn linked_slots_make_one_block_and_one_drawing() {
        // one layer, three frames, all on drawing 0
        let s = CelStore::linked(1, vec![Grid::new(1, 1)], vec![0, 0, 0]);
        assert!(!s.is_dense());
        assert_eq!(s.block(0, 1), Some(Span { start: 0, len: 3 }));
        assert!(std::ptr::eq(s.get(0, 0).unwrap(), s.get(0, 2).unwrap()));
    }

    #[test]
    fn a_drawing_split_across_a_gap_or_two_layers_is_refused() {
        let gap = CelStore::linked(1, vec![Grid::new(1, 1), Grid::new(1, 1)], vec![0, 1, 0]);
        assert_eq!(gap.check(3), Err(DocError::BadBlocks));
        let two = CelStore::linked(2, vec![Grid::new(1, 1)], vec![0, 0]);
        assert_eq!(two.check(1), Err(DocError::BadBlocks));
        let unused = CelStore::linked(1, vec![Grid::new(1, 1), Grid::new(1, 1)], vec![0]);
        assert_eq!(unused.check(1), Err(DocError::BadBlocks));
    }

    #[test]
    fn a_missing_drawing_or_a_wrong_slot_count_is_refused() {
        let lost = CelStore::linked(1, vec![Grid::new(1, 1)], vec![0, 5]);
        assert_eq!(lost.check(2), Err(DocError::BadBlocks));
        let short = CelStore::linked(2, vec![Grid::new(1, 1)], vec![0]);
        assert_eq!(short.check(1), Err(DocError::CelCount));
    }

    #[test]
    fn a_linked_store_is_numbered_in_the_order_its_table_meets_the_drawings() {
        // two layers, two frames: layer 0 shows drawing 2 throughout, layer 1 shows 0 then 1
        let grids = vec![Grid::new(1, 1), Grid::new(2, 1), Grid::new(3, 1)];
        let s = CelStore::linked(2, grids, vec![2, 0, 2, 1]);
        assert_eq!(s.slots(), &[0, 1, 0, 2]);
        assert_eq!(s.grids()[0].cols(), 3);
        assert_eq!(s.check(2), Ok(()));
        // a table that `check` refuses is left as it is
        let unused = CelStore::linked(1, vec![Grid::new(1, 1), Grid::new(2, 1)], vec![1]);
        assert_eq!(unused.slots(), &[1]);
        assert_eq!(unused.check(1), Err(DocError::BadBlocks));
    }

    #[test]
    fn outside_the_table_there_is_nothing() {
        let s = CelStore::linked(2, vec![Grid::new(1, 1); 2], vec![0, 1]);
        assert!(s.get(2, 0).is_none() && s.get(0, 1).is_none());
        assert_eq!(s.block(0, 1), None);
    }

    #[test]
    fn runs_stop_at_edges_of_blocks_and_aligned_widens_to_them() {
        // one layer: A B B B C
        let s = CelStore::linked(1, vec![Grid::new(1, 1); 3], vec![0, 1, 1, 1, 2]);
        assert_eq!(s.aligned(0, 2, 2), (1, 3));
        assert_eq!(s.aligned(0, 0, 4), (0, 4));
        assert_eq!(s.runs(0, 2, 3), None);
        assert_eq!(s.runs(0, 1, 5), None);
        let lens: Vec<usize> = s.runs(0, 0, 3).unwrap().iter().map(|r| r.len).collect();
        assert_eq!(lens, vec![1, 3]);
    }

    #[test]
    fn edits_renumber_the_drawings_in_the_order_the_table_meets_them() {
        let mut swapped = CelStore::linked(1, vec![Grid::new(1, 1), Grid::new(2, 1)], vec![1, 0]);
        swapped.move_layer(0, 0);
        assert_eq!(swapped.slots(), &[0, 1]);
        assert_eq!(swapped.grids()[0].cols(), 2);
    }
}
