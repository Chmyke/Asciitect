use std::fmt;

use crate::{Cell, CellRect, ColorId, Document, GlyphId, Grid, MAX_CANVAS, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellChange {
    pub x: u32,
    pub y: u32,
    pub cell: Cell,
}

/// An edit to a document. Every edit goes through an `Op`, so every edit can be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// Writes cells in order; a later change to the same cell wins.
    SetCells {
        layer: usize,
        frame: usize,
        changes: Vec<CellChange>,
    },
    /// Replaces a palette entry, recoloring every cell that refers to it.
    SetPaletteColor { id: ColorId, rgb: Rgb },
    /// Replaces the canvas: its size and every cel, in document order.
    /// A resize is done, and undone, this way.
    ReplaceCanvas {
        cols: u32,
        rows: u32,
        cels: Vec<Grid>,
    },
}

/// The part of the canvas an edit touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirty {
    None,
    Cells(CellRect),
    All,
}

impl Dirty {
    pub fn union(self, other: Dirty) -> Dirty {
        match (self, other) {
            (Dirty::None, dirty) | (dirty, Dirty::None) => dirty,
            (Dirty::All, _) | (_, Dirty::All) => Dirty::All,
            (Dirty::Cells(a), Dirty::Cells(b)) => {
                let x = a.x.min(b.x);
                let y = a.y.min(b.y);
                let right = (a.x + a.w).max(b.x + b.w);
                let bottom = (a.y + a.h).max(b.y + b.h);
                Dirty::Cells(CellRect {
                    x,
                    y,
                    w: right - x,
                    h: bottom - y,
                })
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpError {
    NoSuchCel,
    OutOfBounds,
    UnknownGlyph(GlyphId),
    UnknownColor(ColorId),
    BadCanvas,
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchCel => write!(f, "no such layer or frame"),
            Self::OutOfBounds => write!(f, "cell outside the canvas"),
            Self::UnknownGlyph(id) => write!(f, "unknown glyph {}", id.0),
            Self::UnknownColor(id) => write!(f, "unknown color {}", id.0),
            Self::BadCanvas => write!(f, "the canvas does not fit the document"),
        }
    }
}

impl std::error::Error for OpError {}

#[derive(Debug)]
pub struct Applied {
    /// Applying this restores the document to its state before the edit.
    pub inverse: Op,
    pub dirty: Dirty,
}

/// Applies an edit. A rejected edit leaves the document untouched.
pub fn apply(doc: &mut Document, op: &Op) -> Result<Applied, OpError> {
    match op {
        Op::SetCells {
            layer,
            frame,
            changes,
        } => {
            let grid = doc.cel(*layer, *frame).ok_or(OpError::NoSuchCel)?;
            for change in changes {
                if !grid.in_bounds(change.x as i32, change.y as i32) {
                    return Err(OpError::OutOfBounds);
                }
                check_cell(doc, change.cell)?;
            }
            let grid = doc.cel_mut(*layer, *frame).ok_or(OpError::NoSuchCel)?;
            let mut inverse = Vec::with_capacity(changes.len());
            let mut dirty = Dirty::None;
            for change in changes {
                let previous = grid
                    .set(change.x as i32, change.y as i32, change.cell)
                    .unwrap_or(Cell::EMPTY);
                inverse.push(CellChange {
                    cell: previous,
                    ..*change
                });
                dirty = dirty.union(Dirty::Cells(CellRect {
                    x: change.x,
                    y: change.y,
                    w: 1,
                    h: 1,
                }));
            }
            // Undo in reverse so a cell changed twice gets its first value back.
            inverse.reverse();
            Ok(Applied {
                inverse: Op::SetCells {
                    layer: *layer,
                    frame: *frame,
                    changes: inverse,
                },
                dirty,
            })
        }
        Op::SetPaletteColor { id, rgb } => {
            let previous = doc
                .palette
                .set(*id, *rgb)
                .ok_or(OpError::UnknownColor(*id))?;
            Ok(Applied {
                inverse: Op::SetPaletteColor {
                    id: *id,
                    rgb: previous,
                },
                dirty: if previous == *rgb {
                    Dirty::None
                } else {
                    Dirty::All
                },
            })
        }
        Op::ReplaceCanvas { cols, rows, cels } => {
            let valid = 1..=MAX_CANVAS;
            let fits = valid.contains(cols)
                && valid.contains(rows)
                && cels.len() == doc.cels().len()
                && cels
                    .iter()
                    .all(|grid| grid.cols() == *cols && grid.rows() == *rows);
            if !fits {
                return Err(OpError::BadCanvas);
            }
            for grid in cels {
                for &cell in grid.cells() {
                    check_cell(doc, cell)?;
                }
            }
            let same = doc.cols() == *cols && doc.rows() == *rows && doc.cels() == cels.as_slice();
            let (old_cols, old_rows, old) = doc.replace_canvas(*cols, *rows, cels.clone());
            Ok(Applied {
                inverse: Op::ReplaceCanvas {
                    cols: old_cols,
                    rows: old_rows,
                    cels: old,
                },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
    }
}

/// Fails when a cell refers to a glyph or a color the document does not have.
fn check_cell(doc: &Document, cell: Cell) -> Result<(), OpError> {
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
    fn an_empty_change_list_is_not_dirty() {
        let mut doc = doc();
        assert_eq!(
            apply(&mut doc, &set(Vec::new())).unwrap().dirty,
            Dirty::None
        );
    }
}
