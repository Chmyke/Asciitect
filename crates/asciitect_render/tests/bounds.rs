//! Cells that are not square, and the largest scale and image the renderer accepts.

use asciitect_core::{Cell, CellShape, ColorId, Document, Font, GlyphId, Grid, Ink, Palette, Rgb};
use asciitect_render::{
    MAX_PIXELS, MAX_SCALE, RenderError, render_frame, render_grid, render_thumbnail,
};

const RED: Rgb = Rgb::new(255, 0, 0);

/// One column of two cells, each a glyph one pixel wide and two tall, lit at the top.
fn tall() -> Document {
    let mut font = Font::new(1, 2).unwrap();
    font.insert(GlyphId(1), None, vec![true, false]).unwrap();
    let mut doc = Document::new(1, 2, font).unwrap();
    doc.palette = Palette::from_colors(vec![RED]);
    for y in 0..2 {
        doc.cel_mut(0, 0).unwrap().set(
            0,
            y,
            Cell {
                ink: Some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId(0),
                }),
                bg: None,
            },
        );
    }
    doc
}

#[test]
fn cells_taller_than_wide_stack_by_their_height() {
    let image = render_frame(&tall(), 0, 1).unwrap();
    assert_eq!((image.width, image.height), (1, 4));
    let red = [255, 0, 0, 255];
    let clear = [0; 4];
    assert_eq!(image.rgba, [red, clear, red, clear].concat());
    assert_eq!(render_thumbnail(&tall(), 0, (320, 200)), Ok(image));
}

#[test]
fn the_largest_scale_and_image_are_accepted() {
    let font = Font::new(1, 1).unwrap();
    let palette = Palette::from_colors(vec![RED]);
    let one = Grid::new(1, 1);
    assert!(render_grid(&one, &font, CellShape::Native, &palette, MAX_SCALE).is_ok());
    assert_eq!(
        render_grid(&one, &font, CellShape::Native, &palette, MAX_SCALE + 1),
        Err(RenderError::BadScale)
    );
    // 128 x 128 cells of 64 x 64 pixels: exactly MAX_PIXELS, then one row of cells more.
    let big = Font::new(64, 64).unwrap();
    assert_eq!(128 * 64 * 128 * 64, MAX_PIXELS);
    assert!(render_grid(&Grid::new(128, 128), &big, CellShape::Native, &palette, 1).is_ok());
    assert_eq!(
        render_grid(&Grid::new(128, 129), &big, CellShape::Native, &palette, 1),
        Err(RenderError::TooLarge)
    );
}

#[test]
fn a_square_canvas_over_the_pixel_limit_is_refused() {
    // 128 x 129 cells of a font 64 x 32: 8192 x 4128 pixels natively, 8192 x 8256 square.
    let font = Font::new(64, 32).unwrap();
    let palette = Palette::from_colors(vec![RED]);
    let grid = Grid::new(128, 129);
    let native = render_grid(&grid, &font, CellShape::Native, &palette, 1).unwrap();
    assert_eq!((native.width, native.height), (8192, 4128));
    assert_eq!(
        render_grid(&grid, &font, CellShape::Square, &palette, 1),
        Err(RenderError::TooLarge)
    );
}

#[test]
fn a_thumbnail_of_a_thin_drawing_keeps_one_row() {
    let doc = Document::new(1024, 1, Font::new(1, 1).unwrap()).unwrap();
    let thumbnail = render_thumbnail(&doc, 0, (320, 200)).unwrap();
    assert_eq!((thumbnail.width, thumbnail.height), (320, 1));
}
