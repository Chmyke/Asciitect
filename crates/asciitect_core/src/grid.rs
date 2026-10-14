use std::sync::Arc;

use crate::{ColorId, GlyphId};

/// Largest canvas, in cells per side.
pub const MAX_CANVAS: u32 = 1024;

/// A glyph and the color that tints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub glyph: GlyphId,
    pub fg: ColorId,
}

/// One canvas cell. `bg: None` is a transparent background.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    /// The glyph drawn in the cell; `None` shows only the background.
    pub ink: Option<Ink>,
    pub bg: Option<ColorId>,
}

impl Cell {
    /// No glyph and a transparent background; also the default.
    pub const EMPTY: Cell = Cell {
        ink: None,
        bg: None,
    };

    /// Whether the cell has neither a glyph nor a background.
    pub fn is_empty(self) -> bool {
        self == Self::EMPTY
    }
}

/// A rectangle of the canvas, in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRect {
    /// Left column.
    pub x: u32,
    /// Top row.
    pub y: u32,
    /// Width, in columns.
    pub w: u32,
    /// Height, in rows.
    pub h: u32,
}

/// A rectangle of cells. Coordinates are signed so callers can pass
/// positions outside the canvas and get `None` back.
///
/// Copies share their cells until one of them writes: copying a document (for a backup, an
/// export) copies no cell, and the first write to a shared grid copies that grid only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    cols: u32,
    rows: u32,
    cells: Arc<Vec<Cell>>,
}

impl Grid {
    /// An empty grid of `cols` by `rows` cells.
    pub fn new(cols: u32, rows: u32) -> Self {
        Self {
            cols,
            rows,
            cells: Arc::new(vec![Cell::EMPTY; cols as usize * rows as usize]),
        }
    }

    /// A grid holding `cells`, row by row; the caller guarantees `cols * rows` of them.
    pub(crate) fn from_cells(cols: u32, rows: u32, cells: Vec<Cell>) -> Self {
        debug_assert_eq!(cells.len(), cols as usize * rows as usize);
        Self {
            cols,
            rows,
            cells: Arc::new(cells),
        }
    }

    /// Width, in cells.
    pub fn cols(&self) -> u32 {
        self.cols
    }

    /// Height, in cells.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// All cells, row by row from the top-left.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    /// Whether (`x`, `y`) is a cell of the grid.
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.cols && (y as u32) < self.rows
    }

    /// The cell at (`x`, `y`), or `None` when out of bounds.
    pub fn get(&self, x: i32, y: i32) -> Option<Cell> {
        self.in_bounds(x, y).then(|| self.cells[self.index(x, y)])
    }

    /// Writes a cell and returns the previous one, or `None` when out of bounds.
    pub fn set(&mut self, x: i32, y: i32, cell: Cell) -> Option<Cell> {
        if !self.in_bounds(x, y) {
            return None;
        }
        let index = self.index(x, y);
        Some(std::mem::replace(
            &mut Arc::make_mut(&mut self.cells)[index],
            cell,
        ))
    }

    /// A grid of another size holding these cells moved by (`dx`, `dy`).
    /// Cells that land outside are dropped.
    pub fn resized(&self, cols: u32, rows: u32, dx: i32, dy: i32) -> Grid {
        let mut out = Grid::new(cols, rows);
        for y in 0..self.rows as i32 {
            for x in 0..self.cols as i32 {
                let cell = self.cells[self.index(x, y)];
                if !cell.is_empty() {
                    out.set(x + dx, y + dy, cell);
                }
            }
        }
        out
    }

    /// Whether the two grids share their cells: neither has written since one was copied from
    /// the other.
    pub fn shares_cells_with(&self, other: &Grid) -> bool {
        Arc::ptr_eq(&self.cells, &other.cells)
    }

    fn index(&self, x: i32, y: i32) -> usize {
        y as usize * self.cols as usize + x as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorId, GlyphId};

    #[test]
    fn a_copy_shares_its_cells_until_one_of_them_writes() {
        let mut grid = Grid::new(3, 2);
        let copy = grid.clone();
        assert!(grid.shares_cells_with(&copy));
        let cell = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        grid.set(1, 1, cell);
        assert!(!grid.shares_cells_with(&copy));
        assert_eq!(grid.get(1, 1), Some(cell));
        assert_eq!(copy.get(1, 1), Some(Cell::EMPTY), "the copy is unchanged");
        assert_eq!(grid.set(1, 0, cell), Some(Cell::EMPTY));
    }

    #[test]
    fn get_and_set_respect_bounds() {
        let mut grid = Grid::new(3, 2);
        let cell = Cell {
            ink: Some(Ink {
                glyph: GlyphId(1),
                fg: ColorId(0),
            }),
            bg: None,
        };
        assert_eq!(grid.set(2, 1, cell), Some(Cell::EMPTY));
        assert_eq!(grid.get(2, 1), Some(cell));
        assert_eq!(grid.set(2, 1, Cell::EMPTY), Some(cell));
        for (x, y) in [(-1, 0), (0, -1), (3, 0), (0, 2)] {
            assert!(!grid.in_bounds(x, y));
            assert_eq!(grid.get(x, y), None);
            assert_eq!(grid.set(x, y, cell), None);
        }
        assert!(grid.cells().iter().all(|c| c.is_empty()));
    }
}
