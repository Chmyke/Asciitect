use crate::{Cell, Grid, Mask};

/// Cells of a straight line, both ends included, ordered from `from` to `to` (Bresenham).
pub fn line_cells(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = from;
    let dx = (to.0 - x).abs();
    let dy = -(to.1 - y).abs();
    let step_x = if x < to.0 { 1 } else { -1 };
    let step_y = if y < to.1 { 1 } else { -1 };
    let mut error = dx + dy;
    let mut cells = Vec::new();
    loop {
        cells.push((x, y));
        if (x, y) == to {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += step_x;
        }
        if doubled <= dx {
            error += dx;
            y += step_y;
        }
    }
    cells
}

/// Outline of the rectangle spanned by two corners, each cell once.
pub fn rect_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    let mut cells = Vec::new();
    for x in x0..=x1 {
        cells.push((x, y0));
        if y1 != y0 {
            cells.push((x, y1));
        }
    }
    for y in (y0 + 1)..y1 {
        cells.push((x0, y));
        if x1 != x0 {
            cells.push((x1, y));
        }
    }
    cells
}

/// Cells equal to the start cell on the channels `mask` has on, connected to it by their sides.
pub fn flood_cells(grid: &Grid, start: (i32, i32), mask: Mask) -> Vec<(i32, i32)> {
    let Some(target) = grid.get(start.0, start.1) else {
        return Vec::new();
    };
    let cols = grid.cols() as usize;
    let mut seen = vec![false; cols * grid.rows() as usize];
    let mut region = Vec::new();
    let mut pending = vec![start];
    seen[start.1 as usize * cols + start.0 as usize] = true;
    while let Some((x, y)) = pending.pop() {
        region.push((x, y));
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if !grid.get(nx, ny).is_some_and(|cell| mask.same(cell, target)) {
                continue;
            }
            let index = ny as usize * cols + nx as usize;
            if !seen[index] {
                seen[index] = true;
                pending.push((nx, ny));
            }
        }
    }
    region
}

/// Every cell equal to `model` on the channels `mask` has on, touching or not, row by row.
pub fn matching_cells(grid: &Grid, model: Cell, mask: Mask) -> Vec<(i32, i32)> {
    let mut found = Vec::new();
    for y in 0..grid.rows() as i32 {
        for x in 0..grid.cols() as i32 {
            if grid.get(x, y).is_some_and(|cell| mask.same(cell, model)) {
                found.push((x, y));
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, ColorId, GlyphId, Ink};

    #[test]
    fn line_includes_both_ends_in_order() {
        assert_eq!(
            line_cells((0, 0), (3, 0)),
            vec![(0, 0), (1, 0), (2, 0), (3, 0)]
        );
        assert_eq!(line_cells((2, 2), (0, 0)), vec![(2, 2), (1, 1), (0, 0)]);
        assert_eq!(line_cells((5, 5), (5, 5)), vec![(5, 5)]);
    }

    #[test]
    fn steep_line_has_one_cell_per_row() {
        let cells = line_cells((0, 0), (1, 4));
        assert_eq!(cells.len(), 5);
        assert_eq!(cells.first(), Some(&(0, 0)));
        assert_eq!(cells.last(), Some(&(1, 4)));
        for (row, cell) in cells.iter().enumerate() {
            assert_eq!(cell.1, row as i32);
        }
    }

    #[test]
    fn rect_is_an_outline_without_duplicates() {
        let mut cells = rect_cells((2, 2), (0, 0));
        cells.sort_unstable();
        assert_eq!(
            cells,
            vec![
                (0, 0),
                (0, 1),
                (0, 2),
                (1, 0),
                (1, 2),
                (2, 0),
                (2, 1),
                (2, 2)
            ]
        );
        assert_eq!(rect_cells((1, 1), (1, 1)), vec![(1, 1)]);
        assert_eq!(rect_cells((0, 0), (0, 2)).len(), 3);
        assert_eq!(rect_cells((0, 0), (2, 0)).len(), 3);
    }

    #[test]
    fn flood_stops_at_different_cells() {
        // . . X .
        // . X . .
        let wall = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        let mut grid = Grid::new(4, 2);
        grid.set(2, 0, wall);
        grid.set(1, 1, wall);
        let mut region = flood_cells(&grid, (0, 0), Mask::ALL);
        region.sort_unstable();
        assert_eq!(region, vec![(0, 0), (0, 1), (1, 0)]);
        let mut walls = flood_cells(&grid, (2, 0), Mask::ALL);
        walls.sort_unstable();
        assert_eq!(walls, vec![(2, 0)], "diagonal neighbors are not connected");
    }

    #[test]
    fn flood_from_outside_is_empty() {
        assert!(flood_cells(&Grid::new(2, 2), (-1, 0), Mask::ALL).is_empty());
        assert!(flood_cells(&Grid::new(2, 2), (0, 2), Mask::ALL).is_empty());
    }

    const A: GlyphId = GlyphId(1);
    const B: GlyphId = GlyphId(2);
    const RED: ColorId = ColorId(1);
    const GREEN: ColorId = ColorId(2);

    /// A 4 x 1 grid without backgrounds: (A, red), (A, green), (B, red), (A, red).
    fn inks() -> Grid {
        let mut grid = Grid::new(4, 1);
        for (x, (glyph, fg)) in [(A, RED), (A, GREEN), (B, RED), (A, RED)]
            .into_iter()
            .enumerate()
        {
            let ink = Some(Ink { glyph, fg });
            grid.set(x as i32, 0, Cell { ink, bg: None });
        }
        grid
    }

    fn only(glyph: bool, color: bool, background: bool) -> Mask {
        Mask::new(glyph, color, background).expect("a non-empty mask")
    }

    fn sorted(mut cells: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
        cells.sort_unstable();
        cells
    }

    #[test]
    fn flood_compares_only_the_masked_channels() {
        let grid = inks();
        let region = |mask| sorted(flood_cells(&grid, (0, 0), mask));
        assert_eq!(region(only(true, false, false)), vec![(0, 0), (1, 0)]);
        assert_eq!(region(only(false, true, false)), vec![(0, 0)]);
        assert_eq!(
            region(only(false, false, true)),
            vec![(0, 0), (1, 0), (2, 0), (3, 0)]
        );
        assert_eq!(region(Mask::ALL), vec![(0, 0)]);
    }

    #[test]
    fn matching_cells_finds_cells_that_do_not_touch() {
        let grid = inks();
        let model = grid.get(0, 0).unwrap();
        let found = |mask| matching_cells(&grid, model, mask);
        assert_eq!(
            found(only(true, false, false)),
            vec![(0, 0), (1, 0), (3, 0)]
        );
        assert_eq!(
            found(only(false, true, false)),
            vec![(0, 0), (2, 0), (3, 0)]
        );
    }
}
