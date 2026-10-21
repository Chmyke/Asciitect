//! Changing the canvas size and the shape of the cells.

use crate::{Anchor, CellShape, DocError, Grid, MAX_CANVAS, Op};

use super::Session;

impl Session {
    /// Resizes the canvas of every layer and frame as one undo step. `anchor` says which
    /// part of the drawing stays put. Returns whether content was cut off. Refused, changing
    /// nothing but `refused()`, when the drawing would pass the cell budget.
    pub fn resize_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<bool, DocError> {
        let Some((op, cropped)) = self.prepare_resize(cols, rows, anchor)? else {
            return Ok(false);
        };
        self.commit(op);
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

    /// `resize_canvas` and `set_cell_shape` as one undo step. Returns whether content was cut
    /// off. A bad size is refused before anything is written.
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
                session.commit(op);
            }
            session.set_cell_shape(shape);
        });
        Ok(cropped)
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
