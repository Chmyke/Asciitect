use std::collections::HashSet;

use crate::region::{bit, set, words_for};
use crate::{Cell, Grid, Mask, Region};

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

/// Outline of the ellipse inscribed in the box spanned by two corners, each cell once.
///
/// Built from Alois Zingl's inscribed-ellipse algorithm (2012), then thinned where a corner of
/// the outline would pile up into a full 2 x 2 block (even sides meet on the middle line).
/// Boxes at most two cells wide or high are drawn whole.
pub fn ellipse_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (x0, y0) = (a.0.min(b.0), a.1.min(b.1));
    let (w, h) = ((a.0 - b.0).abs() + 1, (a.1 - b.1).abs() + 1);
    if w <= 2 || h <= 2 {
        return filled_rect_cells(a, b);
    }
    let raw = zingl_ellipse(a, b);
    let (half_w, half_h) = ((w - 1) / 2, (h - 1) / 2);
    let mut quarter: HashSet<(i32, i32)> = raw
        .iter()
        .map(|&(x, y)| (x - x0, y - y0))
        .filter(|&(x, y)| x <= half_w && y <= half_h)
        .collect();
    if half_h >= 1 {
        // A side run on the middle row would be a stub, or double up with its mirror.
        for x in 1..=half_w {
            if quarter.remove(&(x, half_h)) {
                quarter.insert((x, half_h - 1));
            }
        }
    }
    if half_w >= 1 {
        // The same on the middle column.
        for y in 1..=half_h {
            if quarter.remove(&(half_w, y)) {
                quarter.insert((half_w - 1, y));
            }
        }
    }
    let mut seen = HashSet::new();
    let mut cells = Vec::new();
    for (x, y) in quarter {
        for cell in [
            (x, y),
            (w - 1 - x, y),
            (x, h - 1 - y),
            (w - 1 - x, h - 1 - y),
        ] {
            if seen.insert(cell) {
                cells.push((x0 + cell.0, y0 + cell.1));
            }
        }
    }
    cells.sort_unstable();
    cells
}

/// Zingl's raw inscribed ellipse for a box at least 3 cells wide and high, each cell once.
///
/// The algorithm loses the tips of tall narrow boxes, so those are drawn transposed.
fn zingl_ellipse(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    if (a.1 - b.1).abs() > (a.0 - b.0).abs() {
        let flat = zingl_flat((a.1, a.0), (b.1, b.0));
        return flat.into_iter().map(|(x, y)| (y, x)).collect();
    }
    zingl_flat(a, b)
}

/// Zingl's algorithm proper, for a box at least as wide as it is high.
fn zingl_flat(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x0, mut y0) = (i64::from(a.0.min(b.0)), i64::from(a.1.min(b.1)));
    let (mut x1, y_end) = (i64::from(a.0.max(b.0)), i64::from(a.1.max(b.1)));
    let width = x1 - x0;
    let height = y_end - y0;
    let odd = height & 1;
    let mut dx = 4 * (1 - width) * height * height;
    let mut dy = 4 * (odd + 1) * width * width;
    let mut error = dx + dy + odd * width * width;
    y0 += (height + 1) / 2;
    let mut y1 = y0 - odd;
    let step_x = 8 * height * height;
    let step_y = 8 * width * width;
    let mut seen = HashSet::new();
    let mut cells = Vec::new();
    let mut plot = |x: i64, y: i64| {
        let cell = (x as i32, y as i32);
        if seen.insert(cell) {
            cells.push(cell);
        }
    };
    loop {
        plot(x1, y0);
        plot(x0, y0);
        plot(x0, y1);
        plot(x1, y1);
        let doubled = 2 * error;
        if doubled <= dy {
            y0 += 1;
            y1 -= 1;
            dy += step_y;
            error += dy;
        }
        if doubled >= dx || 2 * error > dy {
            x0 += 1;
            x1 -= 1;
            dx += step_x;
            error += dx;
        }
        if x0 > x1 {
            break;
        }
    }
    // Flat ellipses stop early: finish the two tips.
    while y0 - y1 < height {
        plot(x0 - 1, y0);
        plot(x1 + 1, y0);
        y0 += 1;
        plot(x0 - 1, y1);
        plot(x1 + 1, y1);
        y1 -= 1;
    }
    cells
}

/// The ellipse inscribed in the box, outline and inside.
pub fn filled_ellipse_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    filled_ellipse_within(a, b, Within::EVERYWHERE)
}

/// Every cell of the box spanned by two corners.
pub fn filled_rect_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    filled_rect_within(a, b, Within::EVERYWHERE)
}

/// Outline of the rectangle spanned by two corners, `cols` columns thick on its left and right
/// sides and `rows` rows on its top and bottom, each cell once, row by row. Thicker than half the
/// box, it is the whole box; one by one, it is `rect_cells`.
pub fn thick_rect_cells(a: (i32, i32), b: (i32, i32), cols: u32, rows: u32) -> Vec<(i32, i32)> {
    if cols <= 1 && rows <= 1 {
        return rect_cells(a, b);
    }
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    let (cols, rows) = (i64::from(cols.max(1)), i64::from(rows.max(1)));
    let mut cells = Vec::new();
    for y in y0..=y1 {
        if i64::from(y - y0) < rows || i64::from(y1 - y) < rows {
            cells.extend((x0..=x1).map(|x| (x, y)));
            continue;
        }
        // The left band, then what the right band adds to it.
        let left_end = (i64::from(x0) + cols - 1).min(i64::from(x1)) as i32;
        cells.extend((x0..=left_end).map(|x| (x, y)));
        let right_start = (i64::from(x1) - cols + 1).max(i64::from(left_end) + 1);
        if right_start <= i64::from(x1) {
            cells.extend((right_start as i32..=x1).map(|x| (x, y)));
        }
    }
    cells
}

/// Outline of the ellipse inscribed in the box spanned by two corners, `cols` columns thick on
/// its left and right and `rows` rows on its top and bottom: the cells of the filled ellipse that
/// the filled ellipse of the box shrunk by `cols` columns on each side and `rows` rows at the top
/// and bottom does not hold, each cell once, row by row. When that inner box is empty, the whole
/// filled ellipse; one by one, it is `ellipse_cells`.
pub fn thick_ellipse_cells(a: (i32, i32), b: (i32, i32), cols: u32, rows: u32) -> Vec<(i32, i32)> {
    if cols <= 1 && rows <= 1 {
        return ellipse_cells(a, b);
    }
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    let (cols, rows) = (i64::from(cols.max(1)), i64::from(rows.max(1)));
    let inner = (
        (i64::from(x0) + cols, i64::from(y0) + rows),
        (i64::from(x1) - cols, i64::from(y1) - rows),
    );
    let hole = (inner.0.0 <= inner.1.0 && inner.0.1 <= inner.1.1).then(|| {
        let corner = |(x, y): (i64, i64)| (x as i32, y as i32);
        let (from, to) = (corner(inner.0), corner(inner.1));
        (from.1, ellipse_spans(from, to))
    });
    let mut cells = Vec::new();
    for (y, span) in (y0..).zip(ellipse_spans(a, b)) {
        let Some((left, right)) = span else {
            continue;
        };
        let cut = hole
            .as_ref()
            .and_then(|(top, spans)| spans.get(usize::try_from(y - top).ok()?).copied()?);
        match cut {
            Some((in_left, in_right)) => {
                cells.extend((left..=right.min(in_left - 1)).map(|x| (x, y)));
                cells.extend((left.max(in_right + 1)..=right).map(|x| (x, y)));
            }
            None => cells.extend((left..=right).map(|x| (x, y))),
        }
    }
    cells
}

/// The leftmost and rightmost outline cell of each row of the ellipse inscribed in the box, from
/// its top row; `None` for a row the outline misses.
fn ellipse_spans(a: (i32, i32), b: (i32, i32)) -> Vec<Option<(i32, i32)>> {
    let top = a.1.min(b.1);
    let mut rows: Vec<Option<(i32, i32)>> = vec![None; (a.1.max(b.1) - top) as usize + 1];
    for (x, y) in ellipse_cells(a, b) {
        let span = &mut rows[(y - top) as usize];
        *span = Some(span.map_or((x, x), |(left, right)| (left.min(x), right.max(x))));
    }
    rows
}

/// The columns and rows, both ends included, a filled shape is limited to: its cells elsewhere
/// could never be drawn, and a shape dragged far off the canvas would build millions of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Within {
    pub(crate) x: (i32, i32),
    pub(crate) y: (i32, i32),
}

impl Within {
    /// No limit.
    pub(crate) const EVERYWHERE: Within = Within {
        x: (i32::MIN, i32::MAX),
        y: (i32::MIN, i32::MAX),
    };
}

/// `filled_ellipse_cells`, limited to `within`.
pub(crate) fn filled_ellipse_within(
    a: (i32, i32),
    b: (i32, i32),
    within: Within,
) -> Vec<(i32, i32)> {
    let top = a.1.min(b.1);
    // The leftmost and rightmost outline cell of each row, from the top.
    let mut rows: Vec<Option<(i32, i32)>> = vec![None; (a.1.max(b.1) - top) as usize + 1];
    for (x, y) in ellipse_cells(a, b) {
        let span = &mut rows[(y - top) as usize];
        *span = Some(span.map_or((x, x), |(left, right)| (left.min(x), right.max(x))));
    }
    let mut filled = Vec::new();
    for (y, span) in (top..).zip(rows) {
        let Some((left, right)) = span else {
            continue;
        };
        if y < within.y.0 || y > within.y.1 {
            continue;
        }
        filled.extend((left.max(within.x.0)..=right.min(within.x.1)).map(|x| (x, y)));
    }
    filled
}

/// `filled_rect_cells`, limited to `within`.
pub(crate) fn filled_rect_within(a: (i32, i32), b: (i32, i32), within: Within) -> Vec<(i32, i32)> {
    let (x0, x1) = (a.0.min(b.0).max(within.x.0), a.0.max(b.0).min(within.x.1));
    let (y0, y1) = (a.1.min(b.1).max(within.y.0), a.1.max(b.1).min(within.y.1));
    (y0..=y1)
        .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
        .collect()
}

/// The corner opposite `start` once the box toward `pointer` is made square on screen, for
/// cells of `cell_w` by `cell_h` pixels: the longer side in pixels decides.
pub fn square_corner(
    start: (i32, i32),
    pointer: (i32, i32),
    cell_w: u32,
    cell_h: u32,
) -> (i32, i32) {
    let (cell_w, cell_h) = (i64::from(cell_w.max(1)), i64::from(cell_h.max(1)));
    let cols = i64::from((pointer.0 - start.0).abs()) + 1;
    let rows = i64::from((pointer.1 - start.1).abs()) + 1;
    let (width_px, height_px) = (cols * cell_w, rows * cell_h);
    // Nearest whole number of cells covering `pixels`, halves rounding up, never below one.
    let cells_for = |pixels: i64, cell: i64| ((2 * pixels + cell) / (2 * cell)).max(1);
    let (cols, rows) = if width_px >= height_px {
        (cols, cells_for(width_px, cell_h))
    } else {
        (cells_for(height_px, cell_w), rows)
    };
    let sign_x = if pointer.0 < start.0 { -1 } else { 1 };
    let sign_y = if pointer.1 < start.1 { -1 } else { 1 };
    (
        start.0 + sign_x * (cols - 1) as i32,
        start.1 + sign_y * (rows - 1) as i32,
    )
}

/// Cells equal to the start cell on the channels `mask` has on, connected to it by their sides.
pub fn flood_cells(grid: &Grid, start: (i32, i32), mask: Mask) -> Vec<(i32, i32)> {
    flood_cells_within(grid, start, mask, |_| true)
}

/// `flood_cells` kept to the cells `inside` accepts: it neither starts nor passes outside them,
/// as a fill inside a selection does.
pub fn flood_cells_within(
    grid: &Grid,
    start: (i32, i32),
    mask: Mask,
    inside: impl Fn((i32, i32)) -> bool,
) -> Vec<(i32, i32)> {
    let Some(target) = grid.get(start.0, start.1).filter(|_| inside(start)) else {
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
            if !inside((nx, ny)) || !grid.get(nx, ny).is_some_and(|cell| mask.same(cell, target)) {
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

/// The cells of `flood_cells` as a region, built without a list of cells: one bit per cell of
/// the grid, filled a row run at a time (scanline), so that a whole picture costs a few bits
/// per cell and the pending runs stay few. `None` outside the grid.
pub(crate) fn flood_region(grid: &Grid, start: (i32, i32), mask: Mask) -> Option<Region> {
    let target = grid.get(start.0, start.1)?;
    let (cols, rows) = (grid.cols() as usize, grid.rows() as usize);
    let cells = grid.cells();
    let mut taken = vec![0u64; words_for((cols * rows) as u64)];
    let free =
        |taken: &[u64], index: usize| !bit(taken, index as u64) && mask.same(cells[index], target);
    let mut pending = vec![(start.0 as usize, start.1 as usize)];
    while let Some((x, y)) = pending.pop() {
        let row = y * cols;
        if bit(&taken, (row + x) as u64) {
            continue;
        }
        let (mut left, mut right) = (x, x);
        while left > 0 && free(&taken, row + left - 1) {
            left -= 1;
        }
        while right + 1 < cols && free(&taken, row + right + 1) {
            right += 1;
        }
        for col in left..=right {
            set(&mut taken, (row + col) as u64);
        }
        // One seed per run of free cells in the rows above and below the run just taken.
        for next in [y.checked_sub(1), Some(y + 1).filter(|&next| next < rows)]
            .into_iter()
            .flatten()
        {
            let mut in_run = false;
            for col in left..=right {
                let open = free(&taken, next * cols + col);
                if open && !in_run {
                    pending.push((col, next));
                }
                in_run = open;
            }
        }
    }
    Region::from_bits(0, 0, cols as u32, rows as u32, taken)
}

/// The cells of `matching_cells` as a region, built without a list of cells.
pub(crate) fn matching_region(grid: &Grid, model: Cell, mask: Mask) -> Option<Region> {
    let cols = grid.cols() as usize;
    let cells = grid.cells();
    Region::from_predicate(0, 0, grid.cols(), grid.rows(), |x, y| {
        mask.same(cells[y as usize * cols + x as usize], model)
    })
}

/// The cells a lasso takes inside the canvas `0..cols` by `0..rows`: the cells of `path` (the
/// cells the pointer went through, in order), those of the straight line closing it back to its
/// start, and the cells whose centre the closed polygon of the path's centres surrounds by the
/// nonzero rule, so that a loop crossing itself takes all it goes round. `None` when none of
/// them is inside the canvas. The cost is linear in the path and in the box of the result.
pub(crate) fn lasso_region(path: &[(i32, i32)], cols: u32, rows: u32) -> Option<Region> {
    let (&first, &last) = (path.first()?, path.last()?);
    let closing = line_cells(last, first);
    // The polygon's corners are the cell coordinates themselves: shifting every centre by half a
    // cell changes no inside.
    let border = || path.iter().chain(closing.iter()).copied();
    let (mut left, mut top) = (i64::MAX, i64::MAX);
    let (mut right, mut bottom) = (i64::MIN, i64::MIN);
    for (x, y) in border() {
        left = left.min(i64::from(x));
        right = right.max(i64::from(x));
        top = top.min(i64::from(y));
        bottom = bottom.max(i64::from(y));
    }
    let (left, top) = (left.max(0), top.max(0));
    let (right, bottom) = (
        right.min(i64::from(cols) - 1),
        bottom.min(i64::from(rows) - 1),
    );
    if right < left || bottom < top {
        return None;
    }
    let height = (bottom - top + 1) as usize;
    // Per row of the box, the spans of taken columns, both ends included.
    let mut spans: Vec<Vec<(i64, i64)>> = vec![Vec::new(); height];
    for (x, y) in border() {
        let (x, y) = (i64::from(x), i64::from(y));
        if (left..=right).contains(&x) && (top..=bottom).contains(&y) {
            spans[(y - top) as usize].push((x, x));
        }
    }
    // Where each side of the polygon crosses each row, with +1 going down and -1 going up: a
    // side covers the rows from its upper end, included, to its lower end, excluded.
    let mut crossings: Vec<Vec<(i64, i32)>> = vec![Vec::new(); height];
    let corners = path.iter().chain(std::iter::once(&first));
    for (&a, &b) in path.iter().zip(corners.skip(1)) {
        if a.1 == b.1 {
            continue;
        }
        let (high, low, turn) = if a.1 < b.1 { (a, b, 1) } else { (b, a, -1) };
        let (x0, y0) = (i64::from(high.0), i64::from(high.1));
        let (x1, y1) = (i64::from(low.0), i64::from(low.1));
        for y in y0.max(top)..y1.min(bottom + 1) {
            // The first column at or right of where the side meets the row (an exact ceiling).
            let (numerator, denominator) = ((y - y0) * (x1 - x0), y1 - y0);
            let column = x0 - (-numerator).div_euclid(denominator);
            crossings[(y - top) as usize].push((column, turn));
        }
    }
    for (row, mut found) in crossings.into_iter().enumerate() {
        found.sort_unstable();
        let mut winding = 0;
        for (index, &(column, turn)) in found.iter().enumerate() {
            winding += turn;
            // Past the last crossing the winding is back to zero.
            let Some(&(next, _)) = found.get(index + 1) else {
                break;
            };
            let (from, to) = (column.max(left), (next - 1).min(right));
            if winding != 0 && from <= to {
                spans[row].push((from, to));
            }
        }
    }
    for row in &mut spans {
        row.sort_unstable();
        let mut merged: Vec<(i64, i64)> = Vec::with_capacity(row.len());
        for &(from, to) in row.iter() {
            match merged.last_mut() {
                Some(previous) if from <= previous.1 + 1 => previous.1 = previous.1.max(to),
                _ => merged.push((from, to)),
            }
        }
        *row = merged;
    }
    let (w, h) = ((right - left + 1) as u32, height as u32);
    Region::from_predicate(left as i32, top as i32, w, h, |x, y| {
        let row = &spans[(i64::from(y) - top) as usize];
        let x = i64::from(x);
        let at = row.partition_point(|&(from, _)| from <= x);
        at > 0 && x <= row[at - 1].1
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, ColorId, GlyphId, Ink};

    /// A 31 x 17 grid of three kinds of cells laid out by a fixed pseudo-random rule: many
    /// islands, holes and runs.
    fn speckled() -> Grid {
        let mut grid = Grid::new(31, 17);
        let mut seed = 12_345u32;
        for y in 0..17 {
            for x in 0..31 {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let cell = match (seed >> 16) % 3 {
                    0 => Cell::EMPTY,
                    kind => Cell {
                        ink: Some(Ink {
                            glyph: GlyphId(1),
                            fg: ColorId(kind),
                        }),
                        bg: None,
                    },
                };
                grid.set(x, y, cell);
            }
        }
        grid
    }

    #[test]
    fn the_regions_of_flood_and_matching_hold_the_same_cells_as_their_lists() {
        let grid = speckled();
        let masks = [
            Mask::ALL,
            Mask::new(true, false, false).unwrap(),
            Mask::new(false, true, false).unwrap(),
        ];
        for mask in masks {
            for y in 0..17 {
                for x in 0..31 {
                    assert_eq!(
                        flood_region(&grid, (x, y), mask),
                        Region::from_cells(flood_cells(&grid, (x, y), mask)),
                        "flood from ({x}, {y}) with {mask:?}"
                    );
                }
            }
            for y in 0..3 {
                let model = grid.get(y, y).unwrap();
                assert_eq!(
                    matching_region(&grid, model, mask),
                    Region::from_cells(matching_cells(&grid, model, mask)),
                    "matching ({y}, {y}) with {mask:?}"
                );
            }
        }
        assert_eq!(flood_region(&grid, (31, 0), Mask::ALL), None);
        assert_eq!(flood_region(&grid, (-1, 0), Mask::ALL), None);
    }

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

    /// Every box from 1 x 1 to 12 x 12 in the four drag directions, plus two long ones.
    fn boxes() -> impl Iterator<Item = ((i32, i32), (i32, i32))> {
        let small = (1..=12).flat_map(|w| {
            (1..=12).flat_map(move |h| {
                [
                    ((0, 0), (w - 1, h - 1)),
                    ((w - 1, 0), (0, h - 1)),
                    ((0, h - 1), (w - 1, 0)),
                    ((w - 1, h - 1), (0, 0)),
                ]
            })
        });
        small.chain([((0, 0), (79, 24)), ((0, 0), (200, 3))])
    }

    fn bounds(a: (i32, i32), b: (i32, i32)) -> (i32, i32, i32, i32) {
        (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }

    #[test]
    fn an_ellipse_stays_in_its_box_and_touches_its_four_sides() {
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            let cells = ellipse_cells(a, b);
            assert!(
                cells
                    .iter()
                    .all(|&(x, y)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
            );
            assert!(cells.iter().any(|c| c.0 == x0), "{a:?} {b:?}");
            assert!(cells.iter().any(|c| c.0 == x1), "{a:?} {b:?}");
            assert!(cells.iter().any(|c| c.1 == y0), "{a:?} {b:?}");
            assert!(cells.iter().any(|c| c.1 == y1), "{a:?} {b:?}");
        }
    }

    #[test]
    fn an_ellipse_lists_each_cell_once() {
        for (a, b) in boxes() {
            let cells = ellipse_cells(a, b);
            let mut unique = sorted(cells.clone());
            unique.dedup();
            assert_eq!(unique.len(), cells.len(), "{a:?} {b:?}");
        }
    }

    #[test]
    fn an_ellipse_is_symmetric_in_its_box() {
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            let cells = sorted(ellipse_cells(a, b));
            let left_right = sorted(cells.iter().map(|&(x, y)| (x0 + x1 - x, y)).collect());
            let top_bottom = sorted(cells.iter().map(|&(x, y)| (x, y0 + y1 - y)).collect());
            assert_eq!(cells, left_right, "left-right {a:?} {b:?}");
            assert_eq!(cells, top_bottom, "top-bottom {a:?} {b:?}");
        }
    }

    #[test]
    fn an_ellipse_is_a_closed_loop() {
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            if x1 - x0 < 2 || y1 - y0 < 2 {
                continue;
            }
            let cells = ellipse_cells(a, b);
            let near = |p: (i32, i32), q: (i32, i32)| {
                p != q && (p.0 - q.0).abs() <= 1 && (p.1 - q.1).abs() <= 1
            };
            for &cell in &cells {
                let neighbours = cells.iter().filter(|&&other| near(cell, other)).count();
                assert!(neighbours >= 2, "{cell:?} in {a:?} {b:?}");
            }
            let mut reached = vec![cells[0]];
            let mut seen = vec![false; cells.len()];
            seen[0] = true;
            while let Some(from) = reached.pop() {
                for (i, &other) in cells.iter().enumerate() {
                    if !seen[i] && near(from, other) {
                        seen[i] = true;
                        reached.push(other);
                    }
                }
            }
            assert!(seen.iter().all(|&s| s), "one piece {a:?} {b:?}");
        }
    }

    #[test]
    fn an_ellipse_has_no_full_two_by_two_block() {
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            if x1 - x0 < 2 || y1 - y0 < 2 {
                continue;
            }
            let cells = ellipse_cells(a, b);
            let has = |x, y| cells.contains(&(x, y));
            for &(x, y) in &cells {
                assert!(
                    !(has(x + 1, y) && has(x, y + 1) && has(x + 1, y + 1)),
                    "block at {:?} in {a:?} {b:?}",
                    (x, y)
                );
            }
        }
    }

    #[test]
    fn a_one_line_box_gives_its_segment() {
        assert_eq!(
            sorted(ellipse_cells((2, 5), (7, 5))),
            vec![(2, 5), (3, 5), (4, 5), (5, 5), (6, 5), (7, 5)]
        );
        assert_eq!(ellipse_cells((3, 3), (3, 3)), vec![(3, 3)]);
    }

    #[test]
    fn a_filled_ellipse_holds_its_outline_and_runs_without_gaps() {
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            let filled = filled_ellipse_cells(a, b);
            assert!(
                filled
                    .iter()
                    .all(|&(x, y)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
            );
            for cell in ellipse_cells(a, b) {
                assert!(filled.contains(&cell), "{cell:?} in {a:?} {b:?}");
            }
            for y in y0..=y1 {
                let mut xs: Vec<i32> = filled.iter().filter(|c| c.1 == y).map(|c| c.0).collect();
                xs.sort_unstable();
                assert!(!xs.is_empty(), "row {y} in {a:?} {b:?}");
                assert_eq!(
                    xs.len() as i32,
                    xs[xs.len() - 1] - xs[0] + 1,
                    "row {y} {a:?} {b:?}"
                );
            }
        }
    }

    #[test]
    fn a_filled_rect_is_its_whole_box() {
        let cells = filled_rect_cells((4, 1), (1, 3));
        assert_eq!(cells.len(), 12);
        assert_eq!(sorted(cells.clone()).len(), 12);
        let mut unique = sorted(cells);
        unique.dedup();
        assert_eq!(unique.len(), 12);
    }

    /// `cells` drawn over the box from `(x0, y0)`, `w` by `h`: `#` for a cell, `.` for none.
    fn drawn(cells: &[(i32, i32)], (x0, y0): (i32, i32), w: i32, h: i32) -> Vec<String> {
        (y0..y0 + h)
            .map(|y| {
                (x0..x0 + w)
                    .map(|x| if cells.contains(&(x, y)) { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    fn unique(cells: &[(i32, i32)]) -> bool {
        let mut once = sorted(cells.to_vec());
        once.dedup();
        once.len() == cells.len()
    }

    #[test]
    fn thick_rect_of_one_is_the_outline() {
        for (a, b) in boxes() {
            assert_eq!(
                sorted(thick_rect_cells(a, b, 1, 1)),
                sorted(rect_cells(a, b)),
                "{a:?} {b:?}"
            );
        }
        assert_eq!(thick_rect_cells((1, 1), (1, 1), 1, 1), vec![(1, 1)]);
        assert_eq!(thick_rect_cells((0, 0), (0, 4), 1, 1).len(), 5);
        assert_eq!(thick_rect_cells((0, 0), (6, 2), 1, 1).len(), 16);
    }

    #[test]
    fn thick_ellipse_of_one_is_the_outline() {
        for (a, b) in boxes() {
            assert_eq!(
                sorted(thick_ellipse_cells(a, b, 1, 1)),
                sorted(ellipse_cells(a, b)),
                "{a:?} {b:?}"
            );
        }
    }

    #[test]
    fn thick_rect_ring() {
        let cells = thick_rect_cells((0, 0), (5, 4), 2, 1);
        assert!(unique(&cells));
        assert_eq!(
            drawn(&cells, (-1, -1), 8, 7),
            [
                "........", ".######.", ".##..##.", ".##..##.", ".##..##.", ".######.", "........",
            ]
        );
        let tall = thick_rect_cells((7, 6), (0, 0), 3, 2);
        assert!(unique(&tall));
        assert_eq!(
            drawn(&tall, (0, 0), 8, 7),
            [
                "########", "########", "###..###", "###..###", "###..###", "########", "########",
            ]
        );
    }

    #[test]
    fn thick_ellipse_ring() {
        for (a, b) in boxes() {
            for (cols, rows) in [(2, 1), (2, 2), (3, 2), (5, 5)] {
                let cells = thick_ellipse_cells(a, b, cols, rows);
                assert!(unique(&cells), "{a:?} {b:?} {cols} {rows}");
                let filled = filled_ellipse_cells(a, b);
                for cell in &cells {
                    assert!(filled.contains(cell), "{cell:?} in {a:?} {b:?}");
                }
                for cell in ellipse_cells(a, b) {
                    assert!(cells.contains(&cell), "outline {cell:?} in {a:?} {b:?}");
                }
            }
        }
        // A 13 by 9 ellipse two cells thick keeps its middle empty.
        let ring = thick_ellipse_cells((0, 0), (12, 8), 2, 2);
        assert!(!ring.contains(&(6, 4)));
        assert!(ring.contains(&(1, 4)) && ring.contains(&(11, 4)));
        assert!(ring.len() > ellipse_cells((0, 0), (12, 8)).len());
    }

    #[test]
    fn too_thick_is_filled() {
        assert_eq!(
            sorted(thick_rect_cells((0, 0), (2, 2), 20, 20)),
            sorted(filled_rect_cells((0, 0), (2, 2)))
        );
        assert_eq!(thick_rect_cells((0, 0), (2, 2), 20, 20).len(), 9);
        assert_eq!(
            sorted(thick_rect_cells((0, 0), (30, 3), 2, 2)),
            sorted(filled_rect_cells((0, 0), (30, 3)))
        );
        for (a, b) in [((0, 0), (9, 0)), ((0, 0), (4, 4)), ((3, 2), (0, 0))] {
            assert_eq!(
                sorted(thick_ellipse_cells(a, b, 20, 20)),
                sorted(filled_ellipse_cells(a, b)),
                "{a:?} {b:?}"
            );
            assert_eq!(
                sorted(thick_ellipse_cells(a, b, 3, 3)),
                sorted(filled_ellipse_cells(a, b)),
                "{a:?} {b:?}"
            );
        }
        for (a, b) in boxes() {
            let (x0, y0, x1, y1) = bounds(a, b);
            let inside = |&(x, y): &(i32, i32)| (x0..=x1).contains(&x) && (y0..=y1).contains(&y);
            assert!(thick_rect_cells(a, b, 20, 20).iter().all(inside));
            assert!(thick_ellipse_cells(a, b, 20, 20).iter().all(inside));
        }
    }

    #[test]
    fn square_corner_makes_a_square_on_screen() {
        assert_eq!(square_corner((0, 0), (5, 3), 8, 16), (7, 3)); // 6x4 cells: 48 < 64 px, so 8x4
        assert_eq!(square_corner((0, 0), (9, 1), 8, 16), (9, 4)); // 10x2: 80 > 32, so 10x5
        assert_eq!(square_corner((10, 10), (7, 9), 8, 16), (7, 9)); // up-left: 4x2, 32 = 32
        assert_eq!(square_corner((10, 10), (4, 10), 8, 16), (4, 13)); // 7x1 left: 3.5 rounds up
        assert_eq!(square_corner((0, 0), (3, 6), 8, 8), (6, 6));
        assert_eq!(square_corner((0, 0), (3, 6), 16, 16), (6, 6));
        assert_eq!(square_corner((0, 0), (2, 1), 16, 8), (2, 5)); // 3x2: 48 > 16, so 3x6
        assert_eq!(square_corner((5, 5), (5, 5), 8, 16), (6, 5)); // 1x1: 16 px, so 2x1
    }
}
