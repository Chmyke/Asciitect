//! ROLE: The value of each cell of a gradient dragged from one cell to another, and the step of
//! a ramp it takes once dithered.
//! INVARIANTS: Distances are measured on screen, in the pixels of the drawing's cells, from
//! centre to centre, so a radial gradient is round whatever the shape of the cells. A value is
//! always in [0, 1]: 0 at the press, 1 at the release and beyond; a stroke of no length gives 0
//! everywhere. A rank is always a step of the ramp, and its dither depends on the cell of the
//! drawing alone, never on the stroke.

use crate::CellGeometry;
use crate::density::swing;

/// How a gradient spreads from the press to the release.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GradientShape {
    /// Along the stroke: the cells at the same place along it take the same value.
    #[default]
    Linear,
    /// In circles around the press, the release on the outer one.
    Radial,
}

impl GradientShape {
    /// Every shape, in the order the interface offers them.
    pub const ALL: [GradientShape; 2] = [Self::Linear, Self::Radial];
}

/// The value, from 0 to 1, of cell `cell` for a gradient of `shape` dragged from cell `from` to
/// cell `to`, in cells of `geometry`: along the stroke for Linear (the projection of the cell
/// on the stroke over its length), around the press for Radial (the distance to the press over
/// the length of the stroke). Brought back into [0, 1]; 0 when the stroke has no length.
pub fn gradient_t(
    shape: GradientShape,
    from: (i32, i32),
    to: (i32, i32),
    cell: (i32, i32),
    geometry: CellGeometry,
) -> f32 {
    let (w, h) = (f64::from(geometry.cell_w), f64::from(geometry.cell_h));
    // Centre to centre: the half cells cancel out.
    let on_screen = |a: (i32, i32), b: (i32, i32)| {
        (
            (i64::from(b.0) - i64::from(a.0)) as f64 * w,
            (i64::from(b.1) - i64::from(a.1)) as f64 * h,
        )
    };
    let stroke = on_screen(from, to);
    let length2 = stroke.0 * stroke.0 + stroke.1 * stroke.1;
    if length2 == 0.0 {
        return 0.0;
    }
    let offset = on_screen(from, cell);
    let t = match shape {
        GradientShape::Linear => (offset.0 * stroke.0 + offset.1 * stroke.1) / length2,
        GradientShape::Radial => ((offset.0 * offset.0 + offset.1 * offset.1) / length2).sqrt(),
    };
    t.clamp(0.0, 1.0) as f32
}

/// The step, in `0..steps`, a cell of value `t` takes in a ramp of `steps` steps, dithered at
/// `strength` from 0 (none) to 100 (more is the same as 100) by the Bayer swing of cell (`x`,
/// `y`) of the drawing: `t * (steps - 1)` plus the swing, rounded to the nearest step. A ramp of
/// one step or none gives 0.
///
/// WHY: the swing stays under half a step, so a value exactly on a step keeps it, and a value
/// between two steps is spread between those two only, the nearer one taking more cells.
pub fn dithered_rank(t: f32, steps: usize, strength: u8, x: u32, y: u32) -> usize {
    let Some(last) = steps.checked_sub(1).filter(|&last| last > 0) else {
        return 0;
    };
    let strength = f32::from(strength.min(100)) / 100.0;
    let rank = t * last as f32 + strength * swing(x, y);
    // A negative rank (or a NaN) casts to 0.
    (rank.round() as usize).min(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CellShape;

    fn cells(w: u32, h: u32) -> CellGeometry {
        CellGeometry::new(w, h, CellShape::Native)
    }

    #[test]
    fn linear_t() {
        let g = cells(8, 8);
        let t = |cell| gradient_t(GradientShape::Linear, (0, 0), (4, 0), cell, g);
        assert_eq!(t((0, 0)), 0.0, "the press");
        assert_eq!(t((4, 0)), 1.0, "the release");
        assert_eq!(t((2, 0)), 0.5, "halfway");
        assert_eq!(t((2, 5)), 0.5, "across the stroke, the same value");
        assert_eq!(t((6, 0)), 1.0, "beyond the release");
        assert_eq!(t((-2, 3)), 0.0, "behind the press");
        // Dragged the other way, the gradient turns round.
        let back = gradient_t(GradientShape::Linear, (4, 0), (0, 0), (1, 0), g);
        assert_eq!(back, 0.75);
    }

    #[test]
    fn linear_t_on_tall_cells_follows_the_screen() {
        // Cells of 8 by 16: a diagonal stroke of one cell is twice as long down as across.
        let g = cells(8, 16);
        let t = gradient_t(GradientShape::Linear, (0, 0), (1, 1), (1, 0), g);
        // (8, 0) projected on (8, 16): 64 / 320.
        assert!((t - 0.2).abs() < 1e-6, "{t}");
    }

    #[test]
    fn radial_is_round_on_screen() {
        let g = cells(8, 16);
        let t = |cell| gradient_t(GradientShape::Radial, (10, 10), (14, 10), cell, g);
        // Two columns and one row are both 16 pixels from the press, on a radius of 32.
        assert_eq!(t((12, 10)), 0.5);
        assert_eq!(t((10, 11)), 0.5);
        assert_eq!(t((8, 10)), 0.5, "on every side");
        assert_eq!(t((10, 12)), 1.0);
        assert_eq!(t((10, 10)), 0.0);
        // Square cells of a font of 8 by 16 are 16 by 16: a column is as far as a row.
        let square = CellGeometry::new(8, 16, CellShape::Square);
        let t = |cell| gradient_t(GradientShape::Radial, (0, 0), (4, 0), cell, square);
        assert_eq!(t((1, 0)), t((0, 1)));
        assert_eq!(t((0, 2)), 0.5);
    }

    #[test]
    fn zero_length_is_zero() {
        let g = cells(8, 16);
        for shape in GradientShape::ALL {
            for cell in [(3, 3), (0, 0), (-5, 9)] {
                assert_eq!(gradient_t(shape, (3, 3), (3, 3), cell, g), 0.0, "{shape:?}");
            }
        }
        // A stroke of one cell is no division by zero either.
        let short = gradient_t(GradientShape::Linear, (0, 0), (1, 0), (1, 0), g);
        assert_eq!(short, 1.0);
    }

    #[test]
    fn rank_without_dither_is_rounded() {
        assert_eq!(dithered_rank(0.0, 3, 0, 1, 2), 0);
        assert_eq!(dithered_rank(1.0, 3, 0, 1, 2), 2);
        assert_eq!(dithered_rank(0.24, 3, 0, 0, 0), 0);
        assert_eq!(dithered_rank(0.26, 3, 0, 0, 0), 1);
        assert_eq!(dithered_rank(0.74, 3, 0, 0, 0), 1);
        assert_eq!(dithered_rank(0.76, 3, 0, 0, 0), 2);
        assert_eq!(dithered_rank(0.5, 10, 0, 0, 0), 5, "4.5 rounds up");
        // No dither: neighbouring cells of the same value take the same step.
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(dithered_rank(0.4, 6, 0, x, y), 2);
            }
        }
        // One step, or none.
        assert_eq!(dithered_rank(0.9, 1, 100, 3, 0), 0);
        assert_eq!(dithered_rank(0.9, 0, 100, 3, 0), 0);
    }

    #[test]
    fn dither_tile() {
        // A quarter of the way along three steps, 0.5 of a step: the cells of level 8 and over
        // round up to the middle step, the others down to the first. Written out, 8 by 4.
        let want = [
            [0, 1, 0, 1, 0, 1, 0, 1],
            [1, 0, 1, 0, 1, 0, 1, 0],
            [0, 1, 0, 1, 0, 1, 0, 1],
            [1, 0, 1, 0, 1, 0, 1, 0],
        ];
        for (y, row) in want.iter().enumerate() {
            for (x, &rank) in row.iter().enumerate() {
                let got = dithered_rank(0.25, 3, 100, x as u32, y as u32);
                assert_eq!(got, rank, "({x}, {y})");
            }
        }
        // On a step, the dither keeps it.
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(dithered_rank(0.5, 3, 100, x, y), 1);
            }
        }
        // At either end, the dither never leaves the ramp.
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(dithered_rank(0.0, 3, 100, x, y), 0);
                assert_eq!(dithered_rank(1.0, 3, 100, x, y), 2);
            }
        }
    }

    #[test]
    fn dither_follows_the_drawing_not_the_stroke() {
        // A cell and the cell four columns or rows away dither alike.
        for t in [0.1, 0.3, 0.45, 0.8] {
            for (x, y) in [(0, 0), (1, 2), (3, 3)] {
                let rank = dithered_rank(t, 4, 60, x, y);
                assert_eq!(dithered_rank(t, 4, 60, x + 4, y), rank);
                assert_eq!(dithered_rank(t, 4, 60, x, y + 8), rank);
            }
        }
    }
}
