//! Changing the canvas size.

use crate::{Anchor, DocError, Grid, MAX_CANVAS, Op};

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
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        let old = (self.doc.cols(), self.doc.rows());
        if old == (cols, rows) {
            return Ok(false);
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
        self.commit(Op::ReplaceCanvas { cols, rows, cels });
        Ok(cropped)
    }

    /// After an undo or a redo: a selection and a text cursor do not survive a size change.
    pub(super) fn forget_if_resized(&mut self, previous: (u32, u32)) {
        if previous != (self.doc.cols(), self.doc.rows()) {
            self.selection = None;
            self.text_cursor = None;
        }
    }
}
