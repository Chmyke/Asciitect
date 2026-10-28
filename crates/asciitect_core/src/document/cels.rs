//! ROLE: the drawings of a document and the table that tells which drawing each frame of each
//! layer shows. A drawing may serve several consecutive frames of one layer: that run is a block.
//! OWNER: `Document` holds one `CelStore`; nothing else keeps drawings of the document.
//! WHY: one drawing behind several frames is what makes "hold this pose for four frames" a single
//! thing to edit; the table keeps the shape of today's dense model (`frame * layers + layer`) and
//! only adds that a slot may point to a drawing another frame already uses.

use super::DocError;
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

    /// A store from its two tables as they are, unchecked: `check` is the check.
    pub(crate) fn linked(layers: usize, grids: Vec<Grid>, slots: Vec<u32>) -> Self {
        Self {
            layers,
            slots,
            grids,
        }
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
    pub(crate) fn push_frame(&mut self, fresh: impl Iterator<Item = Grid>) {
        for grid in fresh {
            self.slots.push(self.grids.len() as u32);
            self.grids.push(grid);
        }
    }

    /// Appends a layer on top whose frames all have a drawing of their own, one per frame.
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
    }

    /// Runs `edit` on the drawings laid out one per case, `grids[frame * layers + layer]`, and
    /// keeps the result as a store of `layers` layers, one drawing per case again. `None`
    /// without calling it when a block holds several frames: those edits know nothing of blocks.
    pub(crate) fn edit_dense<R>(
        &mut self,
        layers: usize,
        edit: impl FnOnce(&mut Vec<Grid>) -> R,
    ) -> Option<R> {
        if !self.is_dense() {
            return None;
        }
        let mut pool: Vec<Option<Grid>> = std::mem::take(&mut self.grids)
            .into_iter()
            .map(Some)
            .collect();
        let mut grids: Vec<Grid> = self
            .slots
            .iter()
            .filter_map(|&slot| pool.get_mut(slot as usize)?.take())
            .collect();
        let result = edit(&mut grids);
        *self = Self::dense(layers, grids);
        Some(result)
    }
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
    fn outside_the_table_there_is_nothing() {
        let s = CelStore::linked(2, vec![Grid::new(1, 1); 2], vec![0, 1]);
        assert!(s.get(2, 0).is_none() && s.get(0, 1).is_none());
        assert_eq!(s.block(0, 1), None);
    }

    #[test]
    fn edit_dense_refuses_blocks_and_reorders_by_slot() {
        let mut blocks = CelStore::linked(1, vec![Grid::new(1, 1)], vec![0, 0]);
        assert_eq!(blocks.edit_dense(1, |_| ()), None);
        let mut swapped = CelStore::linked(1, vec![Grid::new(1, 1), Grid::new(2, 1)], vec![1, 0]);
        let widths = swapped.edit_dense(1, |g| g.iter().map(Grid::cols).collect::<Vec<_>>());
        assert_eq!(widths, Some(vec![2, 1]));
        assert_eq!(swapped.slots(), &[0, 1]);
    }
}
