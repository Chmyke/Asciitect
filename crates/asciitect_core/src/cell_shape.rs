//! ROLE: The shape of a drawing's cells, and the pixel geometry of one cell that follows from it.
//! INVARIANTS: The glyph box always lies inside the cell; a native cell is exactly the glyph box.

use crate::Font;

/// How a drawing's cells relate to the glyphs they hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellShape {
    /// A cell is as large as a glyph of the font.
    #[default]
    Native,
    /// A cell is a square as long as the glyphs' longer side; the glyph keeps its size and sits
    /// in the middle of it.
    Square,
}

/// The size of one cell in pixels and where its glyph sits in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellGeometry {
    /// Width of a cell, in pixels.
    pub cell_w: u32,
    /// Height of a cell, in pixels.
    pub cell_h: u32,
    /// Distance from the left of the cell to the left of the glyph, in pixels.
    pub glyph_x: u32,
    /// Distance from the top of the cell to the top of the glyph, in pixels.
    pub glyph_y: u32,
    /// Width of a glyph, in pixels.
    pub glyph_w: u32,
    /// Height of a glyph, in pixels.
    pub glyph_h: u32,
}

impl CellGeometry {
    /// The cell of `font`'s glyphs if the cells were of `shape`: the single place that reads the
    /// glyph size off a font.
    pub fn of(font: &Font, shape: CellShape) -> Self {
        Self::new(font.cell_w(), font.cell_h(), shape)
    }

    /// The cell of a font whose glyphs measure `glyph_w` by `glyph_h` pixels. When the padding
    /// of a square cell is odd, the extra pixel goes to the right or the bottom.
    pub fn new(glyph_w: u32, glyph_h: u32, shape: CellShape) -> Self {
        let (cell_w, cell_h) = match shape {
            CellShape::Native => (glyph_w, glyph_h),
            CellShape::Square => {
                let side = glyph_w.max(glyph_h);
                (side, side)
            }
        };
        Self {
            cell_w,
            cell_h,
            glyph_x: (cell_w - glyph_w) / 2,
            glyph_y: (cell_h - glyph_h) / 2,
            glyph_w,
            glyph_h,
        }
    }

    /// The size in pixels of `cols` by `rows` cells, at scale 1.
    pub fn image_size(&self, cols: u32, rows: u32) -> (u64, u64) {
        (
            u64::from(cols) * u64::from(self.cell_w),
            u64::from(rows) * u64::from(self.cell_h),
        )
    }

    /// The pixel of the glyph that pixel (`x`, `y`) of a cell shows, or `None` in the padding
    /// of a square cell.
    pub fn glyph_pixel(&self, x: u32, y: u32) -> Option<(u32, u32)> {
        let glyph_x = x.checked_sub(self.glyph_x)?;
        let glyph_y = y.checked_sub(self.glyph_y)?;
        (glyph_x < self.glyph_w && glyph_y < self.glyph_h).then_some((glyph_x, glyph_y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_follows_the_shape_table() {
        use CellShape::{Native, Square};
        // (glyph_w, glyph_h, shape) -> (cell_w, cell_h, glyph_x, glyph_y)
        let table = [
            (8, 8, Native, (8, 8, 0, 0)),
            (8, 16, Native, (8, 16, 0, 0)),
            (8, 8, Square, (8, 8, 0, 0)),
            (8, 16, Square, (16, 16, 4, 0)),
            (16, 8, Square, (16, 16, 0, 4)),
            (7, 16, Square, (16, 16, 4, 0)),
            (1, 4, Square, (4, 4, 1, 0)),
            (1, 64, Square, (64, 64, 31, 0)),
            (64, 1, Square, (64, 64, 0, 31)),
        ];
        for (glyph_w, glyph_h, shape, (cell_w, cell_h, glyph_x, glyph_y)) in table {
            let expected = CellGeometry {
                cell_w,
                cell_h,
                glyph_x,
                glyph_y,
                glyph_w,
                glyph_h,
            };
            assert_eq!(
                CellGeometry::new(glyph_w, glyph_h, shape),
                expected,
                "{glyph_w}x{glyph_h} {shape:?}"
            );
        }
    }

    #[test]
    fn the_image_grows_with_square_cells() {
        let square = CellGeometry::new(8, 16, CellShape::Square);
        let native = CellGeometry::new(8, 16, CellShape::Native);
        assert_eq!(square.image_size(80, 25), (1280, 400));
        assert_eq!(native.image_size(80, 25), (640, 400));
    }

    #[test]
    fn glyph_pixel_maps_the_cell_to_the_glyph_or_the_padding() {
        let square = CellGeometry::new(8, 16, CellShape::Square);
        assert_eq!(square.glyph_pixel(3, 0), None);
        assert_eq!(square.glyph_pixel(4, 0), Some((0, 0)));
        assert_eq!(square.glyph_pixel(11, 15), Some((7, 15)));
        assert_eq!(square.glyph_pixel(12, 0), None);
        let native = CellGeometry::new(8, 16, CellShape::Native);
        assert_eq!(native.glyph_pixel(7, 15), Some((7, 15)));
    }

    #[test]
    fn glyph_pixel_agrees_with_the_glyph_box_on_every_pixel_of_the_cell() {
        use CellShape::{Native, Square};
        for (glyph_w, glyph_h, shape) in [
            (7, 16, Square),
            (16, 7, Square),
            (1, 4, Square),
            (3, 5, Native),
        ] {
            let g = CellGeometry::new(glyph_w, glyph_h, shape);
            let mut lit = 0;
            for y in 0..g.cell_h {
                for x in 0..g.cell_w {
                    let inside = (g.glyph_x..g.glyph_x + glyph_w).contains(&x)
                        && (g.glyph_y..g.glyph_y + glyph_h).contains(&y);
                    let expected = inside.then(|| (x - g.glyph_x, y - g.glyph_y));
                    assert_eq!(
                        g.glyph_pixel(x, y),
                        expected,
                        "{glyph_w}x{glyph_h} ({x}, {y})"
                    );
                    lit += u32::from(expected.is_some());
                }
            }
            assert_eq!(lit, glyph_w * glyph_h, "every glyph pixel is shown once");
        }
    }
}
