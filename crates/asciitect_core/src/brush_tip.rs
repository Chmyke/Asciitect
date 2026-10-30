//! ROLE: The footprint of a brush tip: which cells around the aimed cell one dab covers, so that
//! a round or square tip looks round or square on screen whatever the shape of the cells.
//! INVARIANTS: A footprint always holds the aimed cell `(0, 0)` exactly once, sorted by row then
//! column; a size 1 tip covers that cell alone.

use crate::CellGeometry;

/// The smallest tip size, in cells.
pub const MIN_SIZE: u8 = 1;
/// The largest tip size, in cells.
pub const MAX_SIZE: u8 = 20;

/// Sub-samples per cell side used to decide whether a round tip covers a cell.
const SAMPLES: i32 = 4;
/// Samples that must fall inside the ellipse for a cell to be covered (half of them).
const MIN_COVERED: i32 = SAMPLES * SAMPLES / 2;

/// The outline of a brush tip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TipShape {
    /// An ellipse that looks like a circle on screen.
    #[default]
    Round,
    /// A rectangle that looks like a square on screen.
    Square,
    /// One row of cells.
    Horizontal,
    /// One column of cells.
    Vertical,
}

impl TipShape {
    /// Every shape, in the order a picker lists them.
    pub const ALL: [TipShape; 4] = [
        TipShape::Round,
        TipShape::Square,
        TipShape::Horizontal,
        TipShape::Vertical,
    ];
}

/// A brush tip: an outline and a size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrushTip {
    /// The outline of the tip.
    pub shape: TipShape,
    /// The longest extent of the tip in cells, from [`MIN_SIZE`] to [`MAX_SIZE`].
    pub size: u8,
}

impl BrushTip {
    /// A tip of `shape` whose `size` is brought back into `MIN_SIZE..=MAX_SIZE`.
    pub fn new(shape: TipShape, size: u8) -> Self {
        Self {
            shape,
            size: size.clamp(MIN_SIZE, MAX_SIZE),
        }
    }
}

impl Default for BrushTip {
    /// A round tip of one cell: the plain pencil.
    fn default() -> Self {
        Self::new(TipShape::Round, MIN_SIZE)
    }
}

/// The offsets, relative to the aimed cell, covered by a tip of `tip`'s shape and size on cells
/// of `geometry`, sorted by row then column.
///
/// An axis of `k` cells spans offsets `-((k - 1) / 2) ..= k / 2`: the extra cell of an even
/// `k` goes to the right or the bottom. Lines count cells as they are; square and round tips
/// are corrected for the proportions of the cell so that their longest side is `size` cells and
/// the other side covers the same distance on screen.
pub fn footprint(tip: BrushTip, geometry: CellGeometry) -> Vec<(i32, i32)> {
    let size = u32::from(tip.size.clamp(MIN_SIZE, MAX_SIZE));
    let (cols, rows) = match tip.shape {
        TipShape::Horizontal => (size, 1),
        TipShape::Vertical => (1, size),
        TipShape::Square | TipShape::Round => corrected_extent(size, geometry),
    };
    let (cols, rows) = (cols as i32, rows as i32);
    let mut cells = Vec::new();
    for y in span(rows) {
        for x in span(cols) {
            let kept = match tip.shape {
                TipShape::Round => (x, y) == (0, 0) || ellipse_covers(x, y, cols, rows),
                _ => true,
            };
            if kept {
                cells.push((x, y));
            }
        }
    }
    cells
}

/// The offsets of an axis `k` cells long.
fn span(k: i32) -> std::ops::RangeInclusive<i32> {
    -((k - 1) / 2)..=k / 2
}

/// The columns and rows of a `size` tip that looks square: the longer side of the cell leads and
/// the other axis is the rounded number of cells covering the same distance (at least one).
pub(crate) fn corrected_extent(size: u32, geometry: CellGeometry) -> (u32, u32) {
    let (w, h) = (geometry.cell_w.max(1), geometry.cell_h.max(1));
    // floor(size * short / long + 0.5), in integers.
    let shrunk = |short: u32, long: u32| ((2 * size * short + long) / (2 * long)).max(1);
    if w <= h {
        (size, shrunk(w, h))
    } else {
        (shrunk(h, w), size)
    }
}

/// Whether the ellipse that fills `cols` by `rows` cells covers cell (`x`, `y`): at least half of
/// its 4 x 4 sample points lie inside. Exact integer arithmetic, in eighths of a cell.
fn ellipse_covers(x: i32, y: i32, cols: i32, rows: i32) -> bool {
    // Semi-axes a = cols / 2 and b = rows / 2 cells, i.e. 4 * cols and 4 * rows eighths.
    let (a, b) = (4 * cols, 4 * rows);
    // An even axis is centred half a cell to the right or the bottom of offset 0.
    let (cx, cy) = (4 * (1 - cols % 2), 4 * (1 - rows % 2));
    let mut inside = 0;
    for sy in 0..SAMPLES {
        for sx in 0..SAMPLES {
            // Sample centres lie at odd multiples of 1 / (2 * SAMPLES) cell inside the cell.
            let px = 8 * x - 4 + (2 * sx + 1) - cx;
            let py = 8 * y - 4 + (2 * sy + 1) - cy;
            if px * px * b * b + py * py * a * a <= a * a * b * b {
                inside += 1;
            }
        }
    }
    inside >= MIN_COVERED
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CellShape;

    fn g(w: u32, h: u32) -> CellGeometry {
        CellGeometry::new(w, h, CellShape::Native)
    }

    fn tip(shape: TipShape, size: u8) -> BrushTip {
        BrushTip::new(shape, size)
    }

    /// The footprint drawn top to bottom, `#` for a covered cell, over its bounding box.
    fn rows(cells: &[(i32, i32)]) -> Vec<String> {
        let ((x0, x1), (y0, y1)) = bounds(cells);
        (y0..=y1)
            .map(|y| {
                (x0..=x1)
                    .map(|x| if cells.contains(&(x, y)) { '#' } else { '.' })
                    .collect()
            })
            .collect()
    }

    fn bounds(cells: &[(i32, i32)]) -> ((i32, i32), (i32, i32)) {
        let xs = cells.iter().map(|c| c.0);
        let ys = cells.iter().map(|c| c.1);
        (
            (xs.clone().min().unwrap(), xs.max().unwrap()),
            (ys.clone().min().unwrap(), ys.max().unwrap()),
        )
    }

    #[test]
    fn size_one_is_one_cell_for_every_shape() {
        for shape in TipShape::ALL {
            for geometry in [g(8, 16), g(16, 8), g(8, 8)] {
                assert_eq!(
                    footprint(tip(shape, 1), geometry),
                    vec![(0, 0)],
                    "{shape:?}"
                );
            }
        }
    }

    #[test]
    fn lines_count_cells_without_correction() {
        let h = footprint(tip(TipShape::Horizontal, 7), g(8, 16));
        assert_eq!(bounds(&h), ((-3, 3), (0, 0)));
        assert_eq!(h.len(), 7);
        let v = footprint(tip(TipShape::Vertical, 4), g(8, 16));
        assert_eq!(bounds(&v), ((0, 0), (-1, 2)));
        assert_eq!(v.len(), 4);
    }

    #[test]
    fn the_square_looks_square() {
        let tall = footprint(tip(TipShape::Square, 7), g(8, 16));
        assert_eq!(tall.len(), 28);
        assert_eq!(bounds(&tall), ((-3, 3), (-1, 2)));
        let wide = footprint(tip(TipShape::Square, 7), g(16, 8));
        assert_eq!(wide.len(), 28);
        assert_eq!(bounds(&wide), ((-1, 2), (-3, 3)));
        assert_eq!(footprint(tip(TipShape::Square, 7), g(8, 8)).len(), 49);
    }

    #[test]
    fn the_round_looks_round() {
        let r7_tall = footprint(tip(TipShape::Round, 7), g(8, 16));
        assert_eq!(r7_tall.len(), 24);
        assert_eq!(bounds(&r7_tall), ((-3, 3), (-1, 2)));
        assert_eq!(rows(&r7_tall), [".#####.", "#######", "#######", ".#####."]);

        let r7 = footprint(tip(TipShape::Round, 7), g(8, 8));
        assert_eq!(r7.len(), 37);
        assert_eq!(
            rows(&r7),
            [
                "..###..", ".#####.", "#######", "#######", "#######", ".#####.", "..###.."
            ]
        );

        let r7_wide = footprint(tip(TipShape::Round, 7), g(16, 8));
        assert_eq!(r7_wide.len(), 24);
        assert_eq!(bounds(&r7_wide), ((-1, 2), (-3, 3)));

        let r4 = footprint(tip(TipShape::Round, 4), g(8, 8));
        assert_eq!(r4.len(), 12);
        assert_eq!(bounds(&r4), ((-1, 2), (-1, 2)));
        assert_eq!(rows(&r4), [".##.", "####", "####", ".##."]);

        assert_eq!(
            footprint(tip(TipShape::Round, 2), g(8, 16)),
            vec![(0, 0), (1, 0)]
        );
        let r3 = footprint(tip(TipShape::Round, 3), g(8, 16));
        assert_eq!(r3.len(), 6);
        assert_eq!(bounds(&r3), ((-1, 1), (0, 1)));

        let r20_tall = footprint(tip(TipShape::Round, 20), g(8, 16));
        assert_eq!(r20_tall.len(), 160);
        assert_eq!(bounds(&r20_tall), ((-9, 10), (-4, 5)));
        assert_eq!(footprint(tip(TipShape::Round, 20), g(8, 8)).len(), 316);
    }

    #[test]
    fn odd_footprints_are_symmetric() {
        for shape in TipShape::ALL {
            for geometry in [g(8, 16), g(8, 8)] {
                for size in (1..=19).step_by(2) {
                    let cells = footprint(tip(shape, size), geometry);
                    // The corrected axis can be even (Round 3 on 8x16 is 3 by 2): an axis is
                    // only centred on the aimed cell when its extent is odd.
                    let ((x0, x1), (y0, y1)) = bounds(&cells);
                    let (odd_x, odd_y) = ((x1 - x0) % 2 == 0, (y1 - y0) % 2 == 0);
                    for &(x, y) in &cells {
                        if odd_x {
                            assert!(cells.contains(&(-x, y)), "{shape:?} {size} mirror x");
                        }
                        if odd_y {
                            assert!(cells.contains(&(x, -y)), "{shape:?} {size} mirror y");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_footprint_holds_the_aimed_cell_once() {
        for shape in TipShape::ALL {
            for geometry in [g(8, 16), g(16, 8), g(8, 8)] {
                for size in MIN_SIZE..=MAX_SIZE {
                    let cells = footprint(tip(shape, size), geometry);
                    assert!(cells.contains(&(0, 0)), "{shape:?} {size}");
                    let mut sorted = cells.clone();
                    sorted.sort_by_key(|&(x, y)| (y, x));
                    sorted.dedup();
                    assert_eq!(sorted, cells, "{shape:?} {size}: sorted, no duplicate");
                    let ((x0, x1), (y0, y1)) = bounds(&cells);
                    let longest = (x1 - x0 + 1).max(y1 - y0 + 1);
                    assert_eq!(longest, i32::from(size), "{shape:?} {size} {geometry:?}");
                }
            }
        }
    }

    #[test]
    fn new_clamps_the_size() {
        assert_eq!(BrushTip::new(TipShape::Round, 0).size, 1);
        assert_eq!(BrushTip::new(TipShape::Round, 99).size, 20);
        assert_eq!(BrushTip::default(), BrushTip::new(TipShape::Round, 1));
    }

    #[test]
    fn square_cells_of_a_tall_font_give_the_same_round_as_an_8x8_font() {
        let square = CellGeometry::new(8, 16, CellShape::Square);
        assert_eq!(
            footprint(tip(TipShape::Round, 7), square),
            footprint(tip(TipShape::Round, 7), g(8, 8))
        );
    }
}
