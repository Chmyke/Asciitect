//! A converted layer joins the drawing with its colors as one undo step, and an undo that takes
//! the colors back leaves nothing of the session naming one of them.

use crate::{ColorId, DocError, NewLayer, Rgb};

use super::{Session, Well};

/// The colors the brush shows, glyph then background, read before an undo or a redo: what it
/// keeps showing if its palette entries go.
pub(super) type BrushColors = (Option<Rgb>, Option<Rgb>);

impl Session {
    /// Adds a converted layer on top of the others, with its colors and the frames it lacks, as
    /// one undo step, and makes it the layer being edited. Refused, changing nothing, when the
    /// drawing changed since the layer was computed (palette length, size, frames), and, changing
    /// nothing but `refused()`, when the layer and its frames would pass the cell budget.
    pub fn apply_conversion(&mut self, layer: NewLayer) -> Result<(), DocError> {
        // The drawing's own font: a font being tried is given up by the first edit.
        layer.check(&self.doc, self.drawing_font())?;
        let (cols, rows) = (self.doc.cols(), self.doc.rows());
        // One grid of the layer per frame of the drawing it makes, its new frames included.
        self.require_cells(self.doc.layers().len() + 1, layer.cels.len(), cols, rows)?;
        self.finish_cel_edit();
        let index = self.doc.layers().len();
        let ops = layer.into_ops(&self.doc);
        self.one_step(|session| {
            for op in ops {
                session.record(op);
            }
        });
        self.layer = index;
        Ok(())
    }

    /// What the brush shows, for `forget_removed_colors`.
    pub(super) fn brush_colors(&self) -> BrushColors {
        (
            self.brush_rgb(Well::Glyph),
            self.brush_rgb(Well::Background),
        )
    }

    /// After an undo or a redo that removed palette colors: a brush color gone becomes a free
    /// color of the same look, `before` being what the brush showed, and a clipboard naming a
    /// color gone is emptied. The palette edit and the floating cells, the other holders of a
    /// color id, never outlive the start of an undo or a redo.
    pub(super) fn forget_removed_colors(&mut self, before: BrushColors) {
        let palette = &self.doc.palette;
        let gone = |id: ColorId| !palette.contains(id);
        let fg_gone = gone(self.brush.fg);
        let bg_gone = self.brush.bg.is_some_and(gone);
        let clip_gone = self.clipboard.as_ref().is_some_and(|clip| {
            clip.cells
                .iter()
                .any(|cell| cell.ink.is_some_and(|ink| gone(ink.fg)) || cell.bg.is_some_and(gone))
        });
        if fg_gone {
            // The palette of a session is never empty (`Session::new`).
            self.brush.fg = ColorId(0);
            if let Some(rgb) = before.0 {
                self.set_free_color(Well::Glyph, rgb);
            }
        }
        if bg_gone {
            self.brush.bg = None;
            if let Some(rgb) = before.1 {
                self.set_free_color(Well::Background, rgb);
            }
        }
        if clip_gone {
            self.clipboard = None;
        }
    }
}
