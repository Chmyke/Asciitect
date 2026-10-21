//! Changing the canvas size, the shape of the cells and the mirror axes.

use crate::{Anchor, CellShape, DocError, Grid, MAX_CANVAS, Mirror, Op};

use super::Session;

impl Session {
    /// Where the mirror axes are.
    pub fn mirror(&self) -> Mirror {
        self.doc.mirror()
    }

    /// Moves the mirror axes, or turns them off, as one undo step that marks the drawing
    /// changed. Returns whether they moved: false, changing nothing, when they are as given or
    /// an axis lies outside the canvas.
    pub fn set_mirror(&mut self, mirror: Mirror) -> bool {
        if self.doc.mirror() == mirror || !mirror.fits(self.doc.cols(), self.doc.rows()) {
            return false;
        }
        self.finish_palette_edit();
        self.commit(Op::SetMirror { mirror });
        true
    }

    /// Resizes the canvas of every layer and frame as one undo step. `anchor` says which
    /// part of the drawing stays put. Returns whether content was cut off. Refused, changing
    /// nothing but `refused()`, when the drawing would pass the cell budget. Each mirror axis
    /// that is on goes back to the middle of the new canvas, in the same step.
    pub fn resize_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<bool, DocError> {
        let Some((op, cropped)) = self.prepare_resize(cols, rows, anchor)? else {
            return Ok(false);
        };
        if self.doc.mirror().is_on() {
            self.one_step(|session| session.record_resize(op, cols, rows));
        } else {
            self.commit(op);
        }
        Ok(cropped)
    }

    /// Gives the drawing native or square cells as one undo step. Returns whether the shape
    /// changed. The cells do not change, so a selection and a text cursor stay.
    pub fn set_cell_shape(&mut self, shape: CellShape) -> bool {
        if self.doc.cell_shape() == shape {
            return false;
        }
        self.finish_palette_edit();
        self.commit(Op::SetCellShape { shape });
        true
    }

    /// `resize_canvas` and `set_cell_shape` as one undo step, the mirror axes recentered as in
    /// `resize_canvas`. Returns whether content was cut off. A bad size is refused before
    /// anything is written.
    pub fn reshape_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
        shape: CellShape,
    ) -> Result<bool, DocError> {
        let resize = self.prepare_resize(cols, rows, anchor)?;
        if resize.is_none() && shape == self.doc.cell_shape() {
            return Ok(false);
        }
        // A palette edit is a step of its own: finished inside the step below, it would join it.
        self.finish_palette_edit();
        let cropped = resize.as_ref().is_some_and(|&(_, cropped)| cropped);
        self.one_step(|session| {
            if let Some((op, _)) = resize {
                session.record_resize(op, cols, rows);
            }
            session.set_cell_shape(shape);
        });
        Ok(cropped)
    }

    /// Inside an undo step: writes the resize `op`, and puts each mirror axis that is on back in
    /// the middle of the new canvas.
    ///
    /// WHY: the axes are turned off first. `Op::SetMirror` is refused when an axis lies outside
    /// the canvas it meets, and undo replays the steps backwards, so the old axes must be put back
    /// on the old canvas and the new ones taken off the new canvas, never the other way round.
    fn record_resize(&mut self, op: Op, cols: u32, rows: u32) {
        let mirror = self.doc.mirror();
        if !mirror.is_on() {
            self.commit(op);
            return;
        }
        self.commit(Op::SetMirror {
            mirror: Mirror::OFF,
        });
        self.commit(op);
        self.commit(Op::SetMirror {
            mirror: mirror.centered(cols, rows),
        });
    }

    /// Checks the size, then ends what belongs to the old canvas and builds the edit that
    /// resizes it, with whether it cuts content off. `None` when the size does not change, and
    /// then nothing is touched.
    fn prepare_resize(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<Option<(Op, bool)>, DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        let old = (self.doc.cols(), self.doc.rows());
        if old == (cols, rows) {
            return Ok(None);
        }
        self.require_cells(self.doc.layers().len(), self.doc.frames().len(), cols, rows)?;
        self.cancel_selection_gesture();
        self.finish_palette_edit();
        // A stroke in progress ends here: its cells belong to the old canvas.
        if self.drag().is_some() {
            self.end_gesture();
        }
        self.text_cursor = None;
        self.selection = None;
        let (dx, dy) = anchor.offsets(old, (cols, rows));
        let filled = |cels: &[Grid]| -> usize {
            cels.iter()
                .flat_map(|grid| grid.cells())
                .filter(|cell| !cell.is_empty())
                .count()
        };
        let before = filled(self.doc.cels());
        let cels: Vec<Grid> = self
            .doc
            .cels()
            .iter()
            .map(|grid| grid.resized(cols, rows, dx, dy))
            .collect();
        let cropped = filled(&cels) < before;
        Ok(Some((Op::ReplaceCanvas { cols, rows, cels }, cropped)))
    }

    /// After an undo or a redo: a selection and a text cursor do not survive a size change.
    pub(super) fn forget_if_resized(&mut self, previous: (u32, u32)) {
        if previous != (self.doc.cols(), self.doc.rows()) {
            self.selection = None;
            self.text_cursor = None;
        }
    }
}
