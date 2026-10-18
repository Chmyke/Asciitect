//! Changing the canvas size and the shape of the cells.

use crate::{Anchor, CellShape, DocError, Grid, MAX_CANVAS, Op};

use super::Session;

impl Session {
    /// Resizes the canvas of every layer and frame as one undo step. `anchor` says which
    /// part of the drawing stays put; the reference moves with the cells. Returns whether
    /// content was cut off.
    pub fn resize_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<bool, DocError> {
        let Some((ops, cropped)) = self.prepare_resize(cols, rows, anchor)? else {
            return Ok(false);
        };
        self.one_step(|session| ops.into_iter().for_each(|op| session.record(op)));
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
            for op in resize.into_iter().flat_map(|(ops, _)| ops) {
                session.record(op);
            }
            session.set_cell_shape(shape);
        });
        Ok(cropped)
    }

    /// Checks the size, then ends what belongs to the old canvas and builds the edits that
    /// resize it (the cells, then the reference moved with them), with whether they cut content
    /// off. `None` when the size does not change, and then nothing is touched.
    fn prepare_resize(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<Option<(Vec<Op>, bool)>, DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        let old = (self.doc.cols(), self.doc.rows());
        if old == (cols, rows) {
            return Ok(None);
        }
        self.cancel_selection_gesture();
        self.finish_palette_edit();
        // A stroke in progress ends here: its cells belong to the old canvas.
        if self.drag().is_some() {
            self.end_gesture();
        }
        // So does a drag of the reference: it goes on from where the reference lay.
        self.end_reference_gesture();
        self.text_cursor = None;
        self.selection = None;
        let (dx, dy) = anchor.offsets(old, (cols, rows));
        let reference = self.reference_moved_with_cells(dx, dy);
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
        let mut ops = vec![Op::ReplaceCanvas { cols, rows, cels }];
        ops.extend(reference.map(|placement| Op::PlaceReference { placement }));
        Ok(Some((ops, cropped)))
    }

    /// After an undo or a redo: a selection and a text cursor do not survive a size change.
    pub(super) fn forget_if_resized(&mut self, previous: (u32, u32)) {
        if previous != (self.doc.cols(), self.doc.rows()) {
            self.selection = None;
            self.text_cursor = None;
        }
    }
}
