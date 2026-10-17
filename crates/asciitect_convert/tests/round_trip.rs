//! ROLE: The round trip of the spec (part 7, point 1): a drawing rendered with its own font,
//! converted back with the Shape method and the palette of the drawing, renders the very same
//! pixels, natively and in square cells, with invented glyphs.
//! INVARIANTS: The renderings are compared, not the cells: a duplicate glyph, a complement in
//! swapped colours or a flat for an empty glyph draw the same pixels, and any of them is right.

use asciitect_convert::Source;
use asciitect_convert::testing::{Lcg, invented_font, random_drawing, shape_grid};
use asciitect_core::{CellGeometry, CellShape, Font, Grid, Palette, Rgb};
use asciitect_render::{Image, render_grid};

/// The first cell whose pixels differ between two renderings of `cols` cells across.
fn first_different_cell(a: &Image, b: &Image, cols: u32, geometry: &CellGeometry) -> (u32, u32) {
    let pixel = a
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(b.rgba.as_chunks::<4>().0)
        .position(|(p, q)| p != q)
        .expect("the renderings differ somewhere") as u32;
    let (x, y) = (pixel % a.width, pixel / a.width);
    let cell = (x / geometry.cell_w, y / geometry.cell_h);
    assert!(cell.0 < cols);
    cell
}

fn round_trip(font: &Font, shape: CellShape, drawing: &Grid, palette: &Palette, what: &str) {
    let before = render_grid(drawing, font, shape, palette, 1).expect("the drawing renders");
    let source = Source {
        width: before.width,
        height: before.height,
        rgba: before.rgba.clone().into(),
    };
    let converted = shape_grid(&source, font, shape, palette.colors(), 50);
    assert_eq!(
        (converted.cols(), converted.rows()),
        (drawing.cols(), drawing.rows())
    );
    let after = render_grid(&converted, font, shape, palette, 1).expect("the result renders");
    if after != before {
        let geometry = CellGeometry::of(font, shape);
        let (x, y) = first_different_cell(&before, &after, drawing.cols(), &geometry);
        let (x, y) = (x as i32, y as i32);
        panic!(
            "{what}: cell ({x}, {y}) was {:?} and came back as {:?}",
            drawing.get(x, y),
            converted.get(x, y)
        );
    }
}

#[test]
fn a_rendered_drawing_converts_back_to_the_same_pixels() {
    let mut rng = Lcg::new(2026);
    for (cell_w, cell_h) in [(8, 16), (7, 9)] {
        for drawing_seed in 0..3 {
            let font = invented_font(cell_w, cell_h, &mut rng);
            let palette = Palette::from_colors(
                (0..6)
                    .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                    .collect(),
            );
            let drawing = random_drawing(12, 6, &font, 6, &mut rng);
            for shape in [CellShape::Native, CellShape::Square] {
                let what = format!("{cell_w}x{cell_h} {shape:?}, drawing {drawing_seed}");
                round_trip(&font, shape, &drawing, &palette, &what);
            }
        }
    }
}
