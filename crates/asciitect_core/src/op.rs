//! ROLE: Validated document edits, their inverses and rendering invalidation.
//! INVARIANTS: Rejected edits change nothing; owned canvas edits transfer their grids.

use std::fmt;

use asciitect_text::ErrorText;

pub use crate::dirty::Dirty;

use crate::{
    Cell, CellRect, CellShape, ColorId, Document, Font, GlyphId, Grid, MAX_CANVAS, Mirror,
    Placement, Reference, Rgb,
};

/// A new value for the cell at column `x`, row `y` of a cel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellChange {
    pub x: u32,
    pub y: u32,
    pub cell: Cell,
}

/// An edit to a document. Every edit goes through an `Op`, so every edit can be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    Timeline(crate::TimelineEdit),
    /// Writes cells in order; a later change to the same cell wins.
    SetCells {
        layer: usize,
        frame: usize,
        changes: Vec<CellChange>,
    },
    /// Replaces the whole drawing shown on `layer` at `frame` (every frame of its block) with
    /// `grid`, of the canvas size. A filter that changes most of a drawing writes it this way.
    ///
    /// WHY: one `CellChange` weighs more than the `Cell` it holds, so a change of most of the
    /// cells is lighter, and quicker to apply and undo, as the drawing itself: the step keeps
    /// the old drawing and the document takes the new one, neither copied.
    SetDrawing {
        layer: usize,
        frame: usize,
        grid: Grid,
    },
    /// Replaces a palette entry, recoloring every cell that refers to it.
    SetPaletteColor {
        id: ColorId,
        rgb: Rgb,
    },
    /// Writes row-major bitmap positions; a later change to the same pixel wins.
    SetGlyphPixels {
        id: GlyphId,
        /// Pairs of a row-major pixel index and whether that pixel is lit.
        changes: Vec<(u32, bool)>,
        /// Where the cells that show the glyph lie, when already known. The edit leaves every
        /// cell alone, and history replays edits in order, so the inverse, undo and redo keep it.
        ///
        /// WHY: finding them scans every cell of every frame, and a stroke edits the glyph once
        /// per pointer move. Every cell edit is an `Op` in the linear `History`, and a glyph edit
        /// or its inverse is only ever (re)applied once the edits made after it are undone, so
        /// the cells are then exactly as they were when it was first applied: what was priced
        /// then still holds. `None` scans.
        ///
        /// Boxed, since a `Dirty` is 132 bytes (its tile bitmap) and every `Op` of the history
        /// would weigh as much as the largest variant.
        footprint: Option<Box<Dirty>>,
    },
    /// Replaces a font while keeping every glyph referred to by the drawing available.
    ReplaceFont {
        font: Font,
    },
    /// Replaces the canvas: its size and every cel, in document order.
    /// A resize is done, and undone, this way.
    ReplaceCanvas {
        cols: u32,
        rows: u32,
        /// One grid of `cols` by `rows` per stored drawing, in `Document::cels` order; a drawing
        /// shared by a block is one grid.
        cels: Vec<Grid>,
    },
    /// Gives the cells another shape, native or square. Only the pixel size of a cell changes;
    /// the cells themselves stay as they are.
    SetCellShape {
        shape: CellShape,
    },
    /// Moves the mirror axes, or turns them off. Refused unless every axis that is on lies
    /// within the canvas.
    SetMirror {
        mirror: Mirror,
    },
    /// Replaces the reference picture, or removes it with `None`. Importing a picture, replacing
    /// it and removing it are done, and undone, this way.
    SetReference {
        reference: Option<Reference>,
    },
    /// Moves, resizes or restyles the reference without touching its picture, so that a drag
    /// does not copy the picture into every step of the history.
    PlaceReference {
        placement: Placement,
    },
    /// Appends colors to the palette, in order. Applying a conversion adds its colors this way.
    AppendColors {
        colors: Vec<Rgb>,
    },
    /// Keeps the first `len` palette colors, the inverse of `AppendColors`; refused while a cell
    /// refers to a color it would remove.
    TruncatePalette {
        len: usize,
    },
}

impl Op {
    /// Heap payload retained by this operation, excluding allocator overhead.
    pub(crate) fn retained_bytes(&self) -> usize {
        match self {
            Self::Timeline(edit) => edit.retained_bytes(),
            Self::SetCells { changes, .. } => {
                changes.capacity() * std::mem::size_of::<CellChange>()
            }
            Self::SetDrawing { grid, .. } => std::mem::size_of_val(grid.cells()),
            Self::SetPaletteColor { .. }
            | Self::SetCellShape { .. }
            | Self::SetMirror { .. }
            | Self::PlaceReference { .. }
            | Self::TruncatePalette { .. } => 0,
            Self::AppendColors { colors } => colors.capacity() * std::mem::size_of::<Rgb>(),
            Self::SetReference { reference } => reference
                .as_ref()
                .map_or(0, |reference| reference.picture.retained_bytes()),
            Self::SetGlyphPixels {
                changes, footprint, ..
            } => {
                changes.capacity() * std::mem::size_of::<(u32, bool)>()
                    + footprint
                        .as_ref()
                        .map_or(0, |_| std::mem::size_of::<Dirty>())
            }
            Self::ReplaceFont { font } => font.retained_bytes(),
            Self::ReplaceCanvas { cels, .. } => {
                cels.capacity() * std::mem::size_of::<Grid>()
                    + cels
                        .iter()
                        .map(|grid| std::mem::size_of_val(grid.cells()))
                        .sum::<usize>()
            }
        }
    }
}

/// Why an edit was refused; the document is left unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpError {
    /// A layer or frame index is out of range, or a timeline edit cannot apply there.
    NoSuchCel,
    /// A cell or glyph pixel lies outside its grid, a tag does not fit the frames, or the
    /// placement of a reference is outside its limits.
    OutOfBounds,
    /// A cell or the edit refers to a glyph missing from the font.
    UnknownGlyph(GlyphId),
    /// A cell or the edit refers to a color missing from the palette.
    UnknownColor(ColorId),
    /// The new canvas size is 0 or above `MAX_CANVAS`, or replacement grids have the wrong size
    /// or count.
    BadCanvas,
    /// A mirror axis lies outside the canvas.
    BadMirror,
    /// The edit places a reference the document does not have.
    NoReference,
    /// A cell refers to a color the edit would remove from the palette.
    ColorInUse(ColorId),
}

impl OpError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::NoSuchCel => ErrorText::NoSuchCel,
            Self::OutOfBounds => ErrorText::OutOfBounds,
            Self::UnknownGlyph(id) => ErrorText::UnknownGlyph { id: id.0 },
            Self::UnknownColor(id) => ErrorText::UnknownColor { id: id.0 },
            Self::BadCanvas => ErrorText::BadCanvas,
            Self::BadMirror => ErrorText::BadMirror,
            Self::NoReference => ErrorText::NoReference,
            Self::ColorInUse(id) => ErrorText::ColorInUse { id: id.0 },
        }
    }
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for OpError {}

/// The outcome of an edit that was accepted.
#[derive(Debug)]
pub struct Applied {
    /// Applying this restores the document to its state before the edit.
    pub inverse: Op,
    /// Whether document content changed, independently of visible canvas damage.
    pub changed: bool,
    /// The part of the canvas to redraw.
    pub dirty: Dirty,
}

/// Where the canvas shows the cells of layer `layer` at frame `frame`: shifted by this offset,
/// the poses of the layer and its groups there; `None` when a change of one cell shows
/// elsewhere too and everything is to redraw. A pose that turns or scales spreads a cell over
/// others; a drawing that other frames show under other poses changes what depends on those
/// frames (the onion skin) elsewhere than at the cells; a motion effect shows the cells
/// elsewhere, and Trails in the next frames too, unless `still`: the layer read without its
/// motion effects nor its groups' (`Document::placed_still`).
fn shown_offset(doc: &Document, layer: usize, frame: usize, still: bool) -> Option<(i32, i32)> {
    let posing = doc.posing(layer, frame);
    let animated = std::iter::once(layer)
        .chain(doc.ancestors(layer))
        .any(|l| doc.layers()[l].motion.pose_animated());
    let elsewhere = animated && doc.block(layer, frame).is_some_and(|block| block.len > 1);
    let moved = !still && doc.moves(layer);
    (posing.is_translation() && !elsewhere && !moved).then_some(posing.offset())
}

/// The canvas cells of `changes` shifted by `offset`, those that land on the canvas.
fn shown_cells(doc: &Document, (dx, dy): (i32, i32), changes: &[CellChange]) -> Dirty {
    let (cols, rows) = (i64::from(doc.cols()), i64::from(doc.rows()));
    let mut dirty = Dirty::None;
    for change in changes {
        let (x, y) = (
            i64::from(change.x) + i64::from(dx),
            i64::from(change.y) + i64::from(dy),
        );
        if (0..cols).contains(&x) && (0..rows).contains(&y) {
            dirty = dirty.union(Dirty::Cells(CellRect {
                x: x as u32,
                y: y as u32,
                w: 1,
                h: 1,
            }));
        }
    }
    dirty
}

/// What the canvas redraws for `op` while it shows layer `still` without its motion effects
/// (under a gesture): for cells written on that layer, those cells where the canvas shows them;
/// `None` for any other edit, which redraws what `apply` says. Read before `op` is applied.
pub(crate) fn still_dirty(doc: &Document, op: &Op, still: usize) -> Option<Dirty> {
    let Op::SetCells {
        layer,
        frame,
        changes,
    } = op
    else {
        return None;
    };
    if *layer != still || doc.cel(*layer, *frame).is_none() {
        return None;
    }
    Some(match shown_offset(doc, *layer, *frame, true) {
        Some(offset) => shown_cells(doc, offset, changes),
        None => Dirty::All,
    })
}

/// Applies an edit. A rejected edit leaves the document untouched.
pub fn apply(doc: &mut Document, op: &Op) -> Result<Applied, OpError> {
    apply_owned(doc, op.clone())
}

/// Applies an edit, transferring its buffers to the document or the inverse.
/// Validation finishes before any mutation; a rejected edit leaves the document untouched.
pub fn apply_owned(doc: &mut Document, op: Op) -> Result<Applied, OpError> {
    match op {
        Op::Timeline(edit) => edit.apply(doc),
        Op::SetCells {
            layer,
            frame,
            mut changes,
        } => {
            let grid = doc.cel(layer, frame).ok_or(OpError::NoSuchCel)?;
            for change in &changes {
                if !grid.in_bounds(change.x as i32, change.y as i32) {
                    return Err(OpError::OutOfBounds);
                }
                check_cell(doc, change.cell)?;
            }
            let offset = shown_offset(doc, layer, frame, false);
            let grid = doc.cel_mut(layer, frame).ok_or(OpError::NoSuchCel)?;
            for change in &mut changes {
                let previous = grid
                    .set(change.x as i32, change.y as i32, change.cell)
                    .unwrap_or(Cell::EMPTY);
                change.cell = previous;
            }
            let dirty = match offset {
                Some(offset) => shown_cells(doc, offset, &changes),
                None if changes.is_empty() => Dirty::None,
                None => Dirty::All,
            };
            // Undo in reverse so a cell changed twice gets its first value back.
            changes.reverse();
            Ok(Applied {
                changed: !changes.is_empty(),
                inverse: Op::SetCells {
                    layer,
                    frame,
                    changes,
                },
                dirty,
            })
        }
        Op::SetDrawing { layer, frame, grid } => {
            let current = doc.cel(layer, frame).ok_or(OpError::NoSuchCel)?;
            if grid.cols() != current.cols() || grid.rows() != current.rows() {
                return Err(OpError::BadCanvas);
            }
            // A run of equal cells is checked once: a drawing a filter made is mostly runs.
            let mut checked = None;
            for &cell in grid.cells() {
                if checked != Some(cell) {
                    check_cell(doc, cell)?;
                    checked = Some(cell);
                }
            }
            let same = *current == grid;
            let slot = doc.cel_mut(layer, frame).ok_or(OpError::NoSuchCel)?;
            let previous = std::mem::replace(slot, grid);
            Ok(Applied {
                changed: !same,
                inverse: Op::SetDrawing {
                    layer,
                    frame,
                    grid: previous,
                },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
        Op::SetPaletteColor { id, rgb } => {
            let previous = doc.palette.set(id, rgb).ok_or(OpError::UnknownColor(id))?;
            Ok(Applied {
                changed: previous != rgb,
                inverse: Op::SetPaletteColor { id, rgb: previous },
                dirty: if previous == rgb {
                    Dirty::None
                } else {
                    Dirty::All
                },
            })
        }
        Op::SetGlyphPixels {
            id,
            mut changes,
            footprint,
        } => {
            let glyph = doc.font.get(id).ok_or(OpError::UnknownGlyph(id))?;
            if changes
                .iter()
                .any(|(index, _)| *index as usize >= glyph.bits().len())
            {
                return Err(OpError::OutOfBounds);
            }
            if changes
                .iter()
                .all(|(index, ink)| glyph.bits()[*index as usize] == *ink)
            {
                return Ok(Applied {
                    changed: false,
                    inverse: Op::SetGlyphPixels {
                        id,
                        changes: Vec::new(),
                        footprint,
                    },
                    dirty: Dirty::None,
                });
            }
            let bits = doc.font.bits_mut(id).ok_or(OpError::UnknownGlyph(id))?;
            for (index, ink) in &mut changes {
                std::mem::swap(&mut bits[*index as usize], ink);
            }
            changes.reverse();
            // A footprint already known goes on to the inverse as it is: no new box.
            let footprint = footprint.unwrap_or_else(|| Box::new(glyph_dirty(doc, id)));
            let dirty = *footprint;
            Ok(Applied {
                changed: true,
                inverse: Op::SetGlyphPixels {
                    id,
                    changes,
                    footprint: Some(footprint),
                },
                dirty,
            })
        }
        Op::ReplaceFont { font } => {
            for grid in doc.cels() {
                for cell in grid.cells() {
                    if let Some(ink) = cell.ink
                        && !font.contains(ink.glyph)
                    {
                        return Err(OpError::UnknownGlyph(ink.glyph));
                    }
                }
            }
            let same = doc.font == font;
            let previous = std::mem::replace(&mut doc.font, font);
            Ok(Applied {
                changed: !same,
                inverse: Op::ReplaceFont { font: previous },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
        Op::ReplaceCanvas { cols, rows, cels } => {
            let valid = 1..=MAX_CANVAS;
            let fits = valid.contains(&cols)
                && valid.contains(&rows)
                && cels.len() == doc.cels().len()
                && cels
                    .iter()
                    .all(|grid| grid.cols() == cols && grid.rows() == rows);
            if !fits {
                return Err(OpError::BadCanvas);
            }
            if !doc.mirror().fits(cols, rows) {
                return Err(OpError::BadMirror);
            }
            for grid in &cels {
                for &cell in grid.cells() {
                    check_cell(doc, cell)?;
                }
            }
            let same = doc.cols() == cols && doc.rows() == rows && doc.cels() == cels.as_slice();
            let (old_cols, old_rows, old) = doc.replace_canvas(cols, rows, cels);
            Ok(Applied {
                changed: !same,
                inverse: Op::ReplaceCanvas {
                    cols: old_cols,
                    rows: old_rows,
                    cels: old,
                },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
        Op::SetCellShape { shape } => {
            let previous = doc.set_cell_shape(shape);
            let same = previous == shape;
            Ok(Applied {
                changed: !same,
                inverse: Op::SetCellShape { shape: previous },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
        Op::SetMirror { mirror } => {
            if !mirror.fits(doc.cols(), doc.rows()) {
                return Err(OpError::BadMirror);
            }
            let previous = doc.set_mirror(mirror);
            // WHY: the axes are drawn over the canvas, not part of the cells; nothing to repaint.
            Ok(Applied {
                changed: previous != mirror,
                inverse: Op::SetMirror { mirror: previous },
                dirty: Dirty::None,
            })
        }
        // WHY: the reference lies under the cells and is in no rendering of them, so neither of
        // these edits has a part of the grid to redraw; `changed` still tells the editor.
        Op::SetReference { reference } => {
            if reference
                .as_ref()
                .is_some_and(|reference| !reference.placement.is_valid())
            {
                return Err(OpError::OutOfBounds);
            }
            let same = doc.reference() == reference.as_ref();
            let previous = doc.set_reference(reference);
            Ok(Applied {
                changed: !same,
                inverse: Op::SetReference {
                    reference: previous,
                },
                dirty: Dirty::None,
            })
        }
        Op::PlaceReference { placement } => {
            let current = doc.placement_mut().ok_or(OpError::NoReference)?;
            if !placement.is_valid() {
                return Err(OpError::OutOfBounds);
            }
            let previous = std::mem::replace(current, placement);
            Ok(Applied {
                changed: previous != placement,
                inverse: Op::PlaceReference {
                    placement: previous,
                },
                dirty: Dirty::None,
            })
        }
        // WHY: no cell refers to a color past the end of the palette, so neither edit changes
        // a cell of the grid; only a live effect, which picks among the entries, shows it.
        Op::AppendColors { colors } => {
            let len = doc.palette.len();
            for &rgb in &colors {
                doc.palette.push(rgb);
            }
            Ok(Applied {
                changed: !colors.is_empty(),
                inverse: Op::TruncatePalette { len },
                dirty: palette_dirty(doc, !colors.is_empty()),
            })
        }
        Op::TruncatePalette { len } => {
            if len > doc.palette.len() {
                return Err(OpError::UnknownColor(ColorId(len as u32)));
            }
            let removed = |id: ColorId| id.0 as usize >= len;
            for cell in doc.cels().iter().flat_map(Grid::cells) {
                let mut used = cell.ink.map(|ink| ink.fg).into_iter().chain(cell.bg);
                if let Some(id) = used.find(|&id| removed(id)) {
                    return Err(OpError::ColorInUse(id));
                }
            }
            let colors = doc.palette.truncate(len);
            Ok(Applied {
                changed: !colors.is_empty(),
                dirty: palette_dirty(doc, !colors.is_empty()),
                inverse: Op::AppendColors { colors },
            })
        }
    }
}

/// What a palette grown or cut redraws: everything when it `changed` and a live effect is on,
/// since Hue and Levels take the nearest entry and Replace color needs its target in the palette.
fn palette_dirty(doc: &Document, changed: bool) -> Dirty {
    let live = doc
        .layers()
        .iter()
        .any(|layer| layer.motion.effects.iter().any(|live| live.on));
    if changed && live {
        Dirty::All
    } else {
        Dirty::None
    }
}

/// Every reference can affect rendering, including other frames and occluded layers.
/// Scans every cell of every frame: price it once and carry it in `Op::SetGlyphPixels`.
/// A glyph a live effect names (Replace glyph, source or target, constant or key) can show in
/// cells that hold another: then everything. So can a layer a motion effect moves.
pub(crate) fn glyph_dirty(doc: &Document, id: GlyphId) -> Dirty {
    let named =
        doc.layers().iter().any(|layer| {
            layer.motion.effects.iter().any(|live| {
                live.on && (live.effect.moves() || live.glyphs().any(|glyph| glyph == id))
            })
        });
    if named {
        return Dirty::All;
    }
    let mut dirty = Dirty::None;
    for grid in doc.cels() {
        for (index, cell) in grid.cells().iter().enumerate() {
            if cell.ink.is_some_and(|ink| ink.glyph == id) {
                dirty = dirty.union(Dirty::Cells(CellRect {
                    x: index as u32 % doc.cols(),
                    y: index as u32 / doc.cols(),
                    w: 1,
                    h: 1,
                }));
            }
        }
    }
    dirty
}

/// Fails when a cell refers to a glyph or a color the document does not have.
pub(crate) fn check_cell(doc: &Document, cell: Cell) -> Result<(), OpError> {
    if let Some(ink) = cell.ink {
        if !doc.font.contains(ink.glyph) {
            return Err(OpError::UnknownGlyph(ink.glyph));
        }
        if !doc.palette.contains(ink.fg) {
            return Err(OpError::UnknownColor(ink.fg));
        }
    }
    if let Some(bg) = cell.bg
        && !doc.palette.contains(bg)
    {
        return Err(OpError::UnknownColor(bg));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_op_stays_as_small_as_it_was_before_glyph_edits_carried_a_footprint() {
        // WHY: every step of the history holds its operations by value, so the largest variant
        // sets the size of each one. 72 bytes is what an `Op` weighed before glyph edits carried
        // a footprint; an inline `Dirty` is 132 bytes (its tile bitmap) and took every `Op` to
        // about 160. The footprint is boxed instead, and counted in `retained_bytes`.
        assert!(
            std::mem::size_of::<Op>() <= 72,
            "an Op weighs {} bytes",
            std::mem::size_of::<Op>()
        );
    }

    #[test]
    fn a_boxed_footprint_is_counted_in_the_bytes_a_glyph_edit_retains() {
        // The history sums these to know when to forget its oldest steps: the box is heap too.
        let edit = |footprint| Op::SetGlyphPixels {
            id: GlyphId(1),
            changes: vec![(0, false), (1, true)],
            footprint,
        };
        let without = edit(None).retained_bytes();
        let with = edit(Some(Box::new(Dirty::All))).retained_bytes();
        assert_eq!(with - without, std::mem::size_of::<Dirty>());
    }

    #[test]
    fn glyph_pixel_edits_are_atomic_and_restore_repeated_pixels_in_order() {
        let mut doc = doc();
        let original = doc.clone();
        assert_eq!(
            apply(
                &mut doc,
                &Op::SetGlyphPixels {
                    id: GlyphId(1),
                    changes: vec![(0, false), (1, false)],
                    footprint: None,
                }
            )
            .unwrap_err(),
            OpError::OutOfBounds
        );
        assert_eq!(doc, original);
        let applied = apply(
            &mut doc,
            &Op::SetGlyphPixels {
                id: GlyphId(1),
                changes: vec![(0, false), (0, true), (0, false)],
                footprint: None,
            },
        )
        .unwrap();
        assert!(!doc.font.pixel(GlyphId(1), 0, 0));
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_glyph_edit_uses_the_footprint_it_carries() {
        let mut doc = doc();
        // The glyph is shown at (2, 1); the footprint names (0, 0), so it can only come from
        // the op: nothing was scanned.
        doc.cel_mut(0, 0).unwrap().set(2, 1, cell(1));
        let known = Dirty::Cells(CellRect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        });
        let applied = apply(
            &mut doc,
            &Op::SetGlyphPixels {
                id: GlyphId(1),
                changes: vec![(0, false)],
                footprint: Some(Box::new(known)),
            },
        )
        .unwrap();
        assert!(applied.changed);
        assert_eq!(applied.dirty, known);
        let Op::SetGlyphPixels {
            footprint, changes, ..
        } = &applied.inverse
        else {
            panic!("a glyph edit inverts to a glyph edit")
        };
        assert_eq!(footprint.as_deref(), Some(&known), "the inverse keeps it");
        assert_eq!(changes, &[(0, true)]);
        let redone = apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(redone.dirty, known);
        let Op::SetGlyphPixels { footprint, .. } = redone.inverse else {
            panic!("a glyph edit inverts to a glyph edit")
        };
        assert_eq!(
            footprint.as_deref(),
            Some(&known),
            "and so does the inverse of the inverse"
        );
    }

    #[test]
    fn a_glyph_edit_without_a_footprint_finds_every_cell_that_shows_the_glyph() {
        let mut doc = doc();
        doc.cel_mut(0, 0).unwrap().set(2, 1, cell(1));
        let shown = Dirty::Cells(CellRect {
            x: 2,
            y: 1,
            w: 1,
            h: 1,
        });
        let applied = apply(
            &mut doc,
            &Op::SetGlyphPixels {
                id: GlyphId(1),
                changes: vec![(0, false)],
                footprint: None,
            },
        )
        .unwrap();
        assert_eq!(applied.dirty, shown);
        let Op::SetGlyphPixels { footprint, .. } = applied.inverse else {
            panic!("a glyph edit inverts to a glyph edit")
        };
        assert_eq!(
            footprint.as_deref(),
            Some(&shown),
            "the scan is kept for the inverse"
        );
    }

    #[test]
    fn a_glyph_a_live_replace_glyph_names_redraws_every_cell() {
        // The flagship demo: retouch a glyph while an animation plays. A live Replace glyph
        // 1 -> 2 shows glyph 2 where the cells hold glyph 1, which no scan of the cells finds.
        use crate::effects::{Effect, LiveEffect, ParamValue};
        let mut doc = doc();
        doc.font.insert(GlyphId(2), Some('b'), vec![true]).unwrap();
        doc.cel_mut(0, 0).unwrap().set(2, 1, cell(1));
        let mut replace = LiveEffect::new(Effect::ReplaceGlyph);
        assert!(replace.set(0, None, ParamValue::Glyph(Some(GlyphId(1)))));
        assert!(replace.set(1, Some(4), ParamValue::Glyph(Some(GlyphId(2)))));
        doc.layer_mut(0).unwrap().motion.effects.push(replace);
        let before = doc.flatten_cell(0, 2, 1);
        let applied = apply(
            &mut doc,
            &Op::SetGlyphPixels {
                id: GlyphId(2),
                changes: vec![(0, false)],
                footprint: None,
            },
        )
        .unwrap();
        assert_eq!(before, doc.flatten_cell(0, 2, 1), "the cell still holds 1");
        assert_eq!(applied.dirty, Dirty::All, "but it shows the glyph edited");
    }

    #[test]
    fn a_palette_grown_or_cut_redraws_a_drawing_with_effects() {
        // Hue and Levels take the nearest entry of the palette, Replace color checks that the
        // palette holds its target: either changes what a cell shows when the palette does.
        use crate::effects::{Effect, LiveEffect};
        let mut doc = doc();
        let grow = Op::AppendColors {
            colors: vec![Rgb::new(1, 2, 3)],
        };
        let plain = apply(&mut doc, &grow).unwrap();
        assert_eq!(
            plain.dirty,
            Dirty::None,
            "without effects, nothing to redraw"
        );
        apply(&mut doc, &plain.inverse).unwrap();
        doc.layer_mut(0)
            .unwrap()
            .motion
            .effects
            .push(LiveEffect::new(Effect::Hue));
        let grown = apply(&mut doc, &grow).unwrap();
        assert_eq!(grown.dirty, Dirty::All);
        let cut = apply(&mut doc, &grown.inverse).unwrap();
        assert_eq!(cut.dirty, Dirty::All);
    }

    #[test]
    fn replacing_a_font_rejects_dangling_cell_references_atomically() {
        let mut doc = doc();
        doc.cel_mut(0, 0).unwrap().set(0, 0, cell(1));
        let before = doc.clone();
        assert_eq!(
            apply(
                &mut doc,
                &Op::ReplaceFont {
                    font: Font::new(1, 1).unwrap()
                }
            )
            .unwrap_err(),
            OpError::UnknownGlyph(GlyphId(1))
        );
        assert_eq!(doc, before);
    }

    #[test]
    fn owned_canvas_replacement_transfers_the_incoming_and_previous_grids() {
        let mut doc = Document::new(2, 2, crate::Font::new(1, 1).unwrap()).unwrap();
        let previous = doc.cels()[0].cells().as_ptr();
        let cels = vec![Grid::new(4, 3)];
        let incoming = cels[0].cells().as_ptr();
        let applied = apply_owned(
            &mut doc,
            Op::ReplaceCanvas {
                cols: 4,
                rows: 3,
                cels,
            },
        )
        .unwrap();
        assert_eq!(
            doc.cels()[0].cells().as_ptr(),
            incoming,
            "the new canvas is moved, not cloned"
        );
        let Op::ReplaceCanvas { cels, .. } = applied.inverse else {
            panic!("canvas inverse")
        };
        assert_eq!(
            cels[0].cells().as_ptr(),
            previous,
            "the original allocation belongs to undo"
        );
    }

    #[test]
    fn a_drawing_is_replaced_whole_and_its_inverse_brings_it_back() {
        let mut font = crate::Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
        let mut doc = Document::new(2, 2, font).unwrap();
        doc.add_frame(100);
        let before = doc.clone();
        let mut grid = Grid::new(2, 2);
        let ink = Some(crate::Ink {
            glyph: GlyphId(1),
            fg: ColorId(1),
        });
        grid.set(1, 0, Cell { ink, bg: None });
        let incoming = grid.cells().as_ptr();
        let op = Op::SetDrawing {
            layer: 0,
            frame: 1,
            grid: grid.clone(),
        };
        let applied = apply_owned(&mut doc, op.clone()).unwrap();
        assert!(applied.changed);
        assert_eq!(applied.dirty, Dirty::All);
        assert_eq!(doc.cel(0, 1), Some(&grid));
        assert_eq!(
            doc.cel(0, 0),
            before.cel(0, 0),
            "the other frame is left alone"
        );
        assert_eq!(
            doc.cel(0, 1).unwrap().cells().as_ptr(),
            incoming,
            "moved, not copied"
        );
        assert_eq!(op.retained_bytes(), 4 * std::mem::size_of::<Cell>());
        let again = apply(&mut doc, &op).unwrap();
        assert!(!again.changed, "the same drawing changes nothing");
        apply_owned(&mut doc, again.inverse).unwrap();
        apply_owned(&mut doc, applied.inverse).unwrap();
        assert_eq!(doc, before);
        // A drawing of another size, a cell the font lacks, a frame that does not exist.
        for (layer, frame, grid, error) in [
            (0, 0, Grid::new(3, 2), OpError::BadCanvas),
            (0, 2, Grid::new(2, 2), OpError::NoSuchCel),
        ] {
            let op = Op::SetDrawing { layer, frame, grid };
            assert_eq!(apply(&mut doc, &op).unwrap_err(), error);
        }
        let mut unknown = Grid::new(2, 2);
        let ink = Some(crate::Ink {
            glyph: GlyphId(7),
            fg: ColorId(1),
        });
        unknown.set(0, 0, Cell { ink, bg: None });
        let op = Op::SetDrawing {
            layer: 0,
            frame: 0,
            grid: unknown,
        };
        assert_eq!(
            apply(&mut doc, &op).unwrap_err(),
            OpError::UnknownGlyph(GlyphId(7))
        );
        assert_eq!(doc, before);
    }

    #[test]
    fn a_canvas_too_small_for_an_axis_that_is_on_is_refused() {
        let mut doc = Document::new(3, 2, crate::Font::new(1, 1).unwrap()).unwrap();
        let mirror = Mirror {
            vertical: Some(5),
            horizontal: None,
        };
        apply(&mut doc, &Op::SetMirror { mirror }).unwrap();
        let before = doc.clone();
        let narrower = Op::ReplaceCanvas {
            cols: 2,
            rows: 2,
            cels: vec![Grid::new(2, 2)],
        };
        assert_eq!(apply(&mut doc, &narrower).unwrap_err(), OpError::BadMirror);
        assert_eq!(doc, before);
        // Taller fits the vertical axis: allowed.
        let taller = Op::ReplaceCanvas {
            cols: 3,
            rows: 4,
            cels: vec![Grid::new(3, 4)],
        };
        assert!(apply(&mut doc, &taller).is_ok());
        // With the axes off, any size goes.
        apply(
            &mut doc,
            &Op::SetMirror {
                mirror: Mirror::OFF,
            },
        )
        .unwrap();
        assert!(apply(&mut doc, &narrower).is_ok());
    }
    use crate::{Font, Grid, Ink};

    fn doc() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        Document::new(3, 2, font).unwrap()
    }

    fn cell(glyph: u32) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph: GlyphId(glyph),
                fg: ColorId(15),
            }),
            bg: None,
        }
    }

    fn set(changes: Vec<CellChange>) -> Op {
        Op::SetCells {
            layer: 0,
            frame: 0,
            changes,
        }
    }

    #[test]
    fn set_cells_returns_an_inverse_that_restores_the_document() {
        let mut doc = doc();
        let original = doc.clone();
        let op = set(vec![
            CellChange {
                x: 0,
                y: 0,
                cell: cell(1),
            },
            CellChange {
                x: 2,
                y: 1,
                cell: cell(1),
            },
        ]);
        let applied = apply(&mut doc, &op).unwrap();
        assert_eq!(doc.cel(0, 0).unwrap().get(2, 1), Some(cell(1)));
        assert_eq!(
            applied.dirty,
            Dirty::Cells(CellRect {
                x: 0,
                y: 0,
                w: 3,
                h: 2
            })
        );
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_cell_changed_twice_in_one_op_is_restored() {
        let mut doc = doc();
        let original = doc.clone();
        let bg_only = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        let op = set(vec![
            CellChange {
                x: 1,
                y: 0,
                cell: cell(1),
            },
            CellChange {
                x: 1,
                y: 0,
                cell: bg_only,
            },
        ]);
        let applied = apply(&mut doc, &op).unwrap();
        assert_eq!(doc.cel(0, 0).unwrap().get(1, 0), Some(bg_only));
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_rejected_op_changes_nothing() {
        let mut doc = doc();
        let original = doc.clone();
        let cases = [
            (
                set(vec![
                    CellChange {
                        x: 0,
                        y: 0,
                        cell: cell(1),
                    },
                    CellChange {
                        x: 3,
                        y: 0,
                        cell: cell(1),
                    },
                ]),
                OpError::OutOfBounds,
            ),
            (
                set(vec![CellChange {
                    x: 0,
                    y: 0,
                    cell: cell(7),
                }]),
                OpError::UnknownGlyph(GlyphId(7)),
            ),
            (
                set(vec![CellChange {
                    x: 0,
                    y: 0,
                    cell: Cell {
                        ink: None,
                        bg: Some(ColorId(99)),
                    },
                }]),
                OpError::UnknownColor(ColorId(99)),
            ),
            (
                set(vec![CellChange {
                    x: 0,
                    y: 0,
                    cell: Cell {
                        ink: Some(Ink {
                            glyph: GlyphId(1),
                            fg: ColorId(99),
                        }),
                        bg: None,
                    },
                }]),
                OpError::UnknownColor(ColorId(99)),
            ),
            (
                Op::SetCells {
                    layer: 4,
                    frame: 0,
                    changes: Vec::new(),
                },
                OpError::NoSuchCel,
            ),
            (
                Op::SetPaletteColor {
                    id: ColorId(99),
                    rgb: Rgb::new(1, 2, 3),
                },
                OpError::UnknownColor(ColorId(99)),
            ),
            (
                Op::ReplaceCanvas {
                    cols: 3,
                    rows: 2,
                    cels: Vec::new(),
                },
                OpError::BadCanvas,
            ),
            (
                Op::ReplaceCanvas {
                    cols: 4,
                    rows: 2,
                    cels: vec![Grid::new(3, 2)],
                },
                OpError::BadCanvas,
            ),
            (
                Op::ReplaceCanvas {
                    cols: 0,
                    rows: 2,
                    cels: vec![Grid::new(0, 2)],
                },
                OpError::BadCanvas,
            ),
        ];
        for (op, expected) in cases {
            assert_eq!(apply(&mut doc, &op).unwrap_err(), expected);
            assert_eq!(doc, original);
        }
    }

    #[test]
    fn set_palette_color_dirties_everything_and_is_reversible() {
        let mut doc = doc();
        let original = doc.clone();
        let applied = apply(
            &mut doc,
            &Op::SetPaletteColor {
                id: ColorId(0),
                rgb: Rgb::new(9, 9, 9),
            },
        )
        .unwrap();
        assert_eq!(doc.palette.get(ColorId(0)), Some(Rgb::new(9, 9, 9)));
        assert_eq!(applied.dirty, Dirty::All);
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_new_cell_shape_dirties_everything_and_is_reversible() {
        let mut doc = doc();
        let original = doc.clone();
        let square = Op::SetCellShape {
            shape: CellShape::Square,
        };
        assert_eq!(square.retained_bytes(), 0);
        let applied = apply(&mut doc, &square).unwrap();
        assert_eq!(doc.cell_shape(), CellShape::Square);
        assert!(applied.changed);
        assert_eq!(applied.dirty, Dirty::All);
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn the_cell_shape_it_already_has_changes_nothing() {
        let mut doc = doc();
        let applied = apply(
            &mut doc,
            &Op::SetCellShape {
                shape: CellShape::Native,
            },
        )
        .unwrap();
        assert!(!applied.changed);
        assert_eq!(applied.dirty, Dirty::None);
    }

    #[test]
    fn dirty_union() {
        let a = Dirty::Cells(CellRect {
            x: 1,
            y: 1,
            w: 1,
            h: 1,
        });
        let b = Dirty::Cells(CellRect {
            x: 3,
            y: 0,
            w: 2,
            h: 1,
        });
        assert_eq!(a.union(Dirty::None), a);
        assert_eq!(Dirty::None.union(b), b);
        assert_eq!(
            a.union(b),
            Dirty::Cells(CellRect {
                x: 1,
                y: 0,
                w: 4,
                h: 2
            })
        );
        assert_eq!(a.union(Dirty::All), Dirty::All);
    }

    #[test]
    fn op_errors_explain_themselves() {
        let cases = [
            (OpError::NoSuchCel, "no such layer or frame"),
            (OpError::OutOfBounds, "cell outside the canvas"),
            (OpError::UnknownGlyph(GlyphId(7)), "unknown glyph 7"),
            (OpError::UnknownColor(ColorId(99)), "unknown color 99"),
            (OpError::BadCanvas, "the canvas does not fit the document"),
            (OpError::ColorInUse(ColorId(70)), "color 70 is still in use"),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn a_replaced_font_retains_every_glyph_bitmap() {
        let mut font = Font::new(8, 8).unwrap();
        for ch in ['a', 'b', 'c'] {
            font.push(Some(ch), vec![true; 64]).unwrap();
        }
        let bitmaps = 3 * (64 + std::mem::size_of::<crate::Glyph>());
        assert!(Op::ReplaceFont { font }.retained_bytes() >= bitmaps);
    }

    #[test]
    fn appended_colors_are_retained_and_a_truncation_retains_nothing() {
        let colors = vec![Rgb::new(1, 2, 3); 10];
        let bytes = 10 * std::mem::size_of::<Rgb>();
        assert!(Op::AppendColors { colors }.retained_bytes() >= bytes);
        assert_eq!(Op::TruncatePalette { len: 3 }.retained_bytes(), 0);
    }

    #[test]
    fn a_palette_edit_retains_no_payload() {
        let op = Op::SetPaletteColor {
            id: ColorId(0),
            rgb: Rgb::new(1, 2, 3),
        };
        assert_eq!(op.retained_bytes(), 0);
    }

    #[test]
    fn timeline_edits_retain_their_grids_tag_names_and_layer_names() {
        use crate::{Frame, Layer, Tag, TimelineEdit};
        let grids = [Grid::new(10, 10), Grid::new(10, 10)];
        let cells = 2 * 100 * std::mem::size_of::<Cell>();
        let tags = vec![Tag {
            name: "t".repeat(500),
            from: 0,
            to: 0,
        }];
        let layer = Layer {
            name: "n".repeat(700),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        };
        let bytes = |edit| Op::Timeline(edit).retained_bytes();
        let frame = bytes(TimelineEdit::Frame {
            index: 0,
            value: Some(Frame { duration_ms: 100 }),
            cels: grids.iter().cloned().map(crate::FrameCel::Own).collect(),
            tags: tags.clone().into(),
            motions: None,
        });
        assert!(frame >= cells + 500, "{frame}");
        let inserted = bytes(TimelineEdit::Layer {
            index: 0,
            value: Some(layer.clone()),
            runs: grids
                .iter()
                .cloned()
                .map(|grid| crate::Run { len: 1, grid })
                .collect(),
        });
        assert!(inserted >= cells + 700, "{inserted}");
        let replaced = bytes(TimelineEdit::Runs {
            layer: 0,
            start: 0,
            runs: vec![crate::Run {
                len: 2,
                grid: grids[0].clone(),
            }],
        });
        assert!(replaced >= cells / 2, "{replaced}");
        let put_back = bytes(TimelineEdit::MoveFrame {
            from: 0,
            to: 1,
            tags: Box::default(),
            motions: None,
            rows: Some(vec![crate::LayerRuns {
                layer: 0,
                start: 0,
                runs: vec![crate::Run {
                    len: 2,
                    grid: grids[1].clone(),
                }],
            }]),
        });
        assert!(put_back >= cells / 2, "{put_back}");
        let moved = bytes(TimelineEdit::MoveFrame {
            from: 0,
            to: 1,
            tags: tags.into(),
            motions: None,
            rows: None,
        });
        assert!(moved >= 500, "{moved}");
        let renamed = bytes(TimelineEdit::LayerProperties {
            index: 0,
            value: layer,
        });
        assert!(renamed >= 700, "{renamed}");
        assert_eq!(bytes(TimelineEdit::Duration { index: 0, ms: 50 }), 0);
        assert_eq!(bytes(TimelineEdit::MoveLayer { from: 0, to: 1 }), 0);
    }

    #[test]
    fn an_empty_change_list_is_not_dirty() {
        let mut doc = doc();
        assert_eq!(
            apply(&mut doc, &set(Vec::new())).unwrap().dirty,
            Dirty::None
        );
    }
}
