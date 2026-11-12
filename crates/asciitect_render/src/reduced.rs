//! ROLE: A frame shown smaller than its pixels, for a canvas too large to show whole.
//! INVARIANTS: Integer and deterministic; a block shows ink if any of its pixels does, so a
//! line one pixel wide never vanishes.

use asciitect_core::effects::MotionCache;
use asciitect_core::{CellGeometry, CellRect, CellShape, Document};

use crate::{Image, MAX_PIXELS, RenderError, glyph_lit};

/// The frame reduced by `step` in both directions, layers merged, its cells of `shape`: each
/// pixel stands for a block of `step` by `step` pixels (fewer at the right and bottom edges).
/// The block shows the ink of its first lit pixel, in reading order, else the first background
/// it covers, else nothing. Of `rect`, returns every block that touches it, whole, and where
/// they start in the reduced image: pasted there, they are what the whole reduced frame shows.
/// With `step` 1 it is `render_region_as`.
pub fn render_reduced(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    step: u32,
) -> Result<(u32, u32, Image), RenderError> {
    render_reduced_only(doc, frame, rect, shape, step, None, None)
}

/// `render_reduced` with the layer `only` alone when it is `Some`, whatever its eye says, and
/// layer `still` without its motion effects (`render_region_only`).
pub fn render_reduced_only(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    step: u32,
    only: Option<usize>,
    still: Option<usize>,
) -> Result<(u32, u32, Image), RenderError> {
    render_reduced_cached(doc, frame, rect, shape, step, (only, still), None)
}

/// `render_reduced_only` (`layers` is its `only` and `still`), the earlier frames the Trails read
/// coming from `cache` when there is one (`Document::strata_rect_cached`): the same image.
pub fn render_reduced_cached(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    step: u32,
    layers: (Option<usize>, Option<usize>),
    cache: Option<&MotionCache>,
) -> Result<(u32, u32, Image), RenderError> {
    let (only, still) = layers;
    if step == 0 {
        return Err(RenderError::BadScale);
    }
    let geometry = CellGeometry::of(&doc.font, shape);
    let (cw, ch) = (geometry.cell_w, geometry.cell_h);
    if step == 1 {
        // The same pixels, by the renderer that paints each glyph row once.
        let image = crate::render_region_cached(doc, frame, rect, shape, 1, (only, still), cache)?;
        return Ok((rect.x * cw, rect.y * ch, image));
    }
    if frame >= doc.frames().len() {
        return Err(RenderError::NoSuchFrame);
    }
    let inside = rect.w > 0
        && rect.h > 0
        && u64::from(rect.x) + u64::from(rect.w) <= u64::from(doc.cols())
        && u64::from(rect.y) + u64::from(rect.h) <= u64::from(doc.rows());
    if !inside {
        return Err(RenderError::OutsideCanvas);
    }
    // At most 1024 cells of 64 pixels a side: it fits.
    let (full_w, full_h) = geometry.image_size(doc.cols(), doc.rows());
    let (full_w, full_h) = (full_w as u32, full_h as u32);
    // The blocks that touch the rectangle's pixels, and the cells those blocks cover.
    let (x0, x1) = (rect.x * cw / step, ((rect.x + rect.w) * cw).div_ceil(step));
    let (y0, y1) = (rect.y * ch / step, ((rect.y + rect.h) * ch).div_ceil(step));
    let (right, bottom) = ((x1 * step).min(full_w), (y1 * step).min(full_h));
    let (first_x, first_y) = (x0 * step / cw, y0 * step / ch);
    let cells = CellRect {
        x: first_x,
        y: first_y,
        w: (right.saturating_sub(1) / cw + 1).saturating_sub(first_x),
        h: (bottom.saturating_sub(1) / ch + 1).saturating_sub(first_y),
    };
    let strata = match cache {
        Some(cache) => doc.strata_rect_cached(frame, cells, only, still, cache),
        None => doc.strata_rect_still(frame, cells, only, still),
    }
    .ok_or(RenderError::OutsideCanvas)?;
    let (width, height) = (x1 - x0, y1 - y0);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(RenderError::TooLarge);
    }
    let rgb = |id| doc.palette.get(id).map(|c| [c.r, c.g, c.b, 255]);
    // Each stratum reduced on its own, then faded over the ones below it.
    let image = crate::layered(strata, |grid| {
        let mut rgba = crate::transparent_pixels(width as usize * height as usize * 4)?;
        for y in y0..y1 {
            // A block is cut by the edge of the frame only.
            let (from_y, to_y) = (y * step, ((y + 1) * step).min(full_h));
            for x in x0..x1 {
                let (from_x, to_x) = (x * step, ((x + 1) * step).min(full_w));
                let mut shown = None;
                'block: for sy in from_y..to_y {
                    let row = (sy / ch - cells.y) * cells.w;
                    let mut sx = from_x;
                    // The row of the block crosses cells: each is looked at once, and its pixels
                    // only if it has ink to show.
                    while sx < to_x {
                        let cell = grid.cells()[(row + sx / cw - cells.x) as usize];
                        let span_end = ((sx / cw + 1) * cw).min(to_x);
                        let bg = cell.bg.and_then(rgb);
                        let ink = cell
                            .ink
                            .and_then(|ink| Some((doc.font.get(ink.glyph)?, rgb(ink.fg)?)));
                        if let Some((glyph, color)) = ink
                            && (sx..span_end)
                                .any(|px| glyph_lit(&geometry, glyph, px % cw, sy % ch))
                        {
                            shown = Some(color);
                            break 'block;
                        }
                        if shown.is_none() {
                            shown = bg;
                        }
                        sx = span_end;
                    }
                }
                if let Some(color) = shown {
                    let at = (((y - y0) * width + (x - x0)) * 4) as usize;
                    rgba[at..at + 4].copy_from_slice(&color);
                }
            }
        }
        Ok(Image {
            width,
            height,
            rgba,
        })
    })?;
    Ok((x0, y0, image))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render_region_as;
    use asciitect_core::{Cell, ColorId, Font, GlyphId, Ink, Palette, Rgb};

    const SHAPES: [CellShape; 2] = [CellShape::Native, CellShape::Square];

    /// 7 by 5 cells of 3 by 2 pixels: a thin vertical line glyph, inks and backgrounds mixed.
    fn drawing() -> Document {
        let mut font = Font::new(3, 2).unwrap();
        font.insert(
            GlyphId(1),
            Some('|'),
            vec![false, true, false, false, true, false],
        )
        .unwrap();
        let mut doc = Document::new(7, 5, font).unwrap();
        doc.palette = Palette::from_colors(vec![
            Rgb::new(200, 0, 0),
            Rgb::new(0, 0, 200),
            Rgb::new(0, 90, 0),
        ]);
        let mut n = 3u32;
        for y in 0..5 {
            for x in 0..7 {
                n = n.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let ink = (n >> 16).is_multiple_of(2).then_some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId((n >> 18) % 2),
                });
                let bg = (n >> 20).is_multiple_of(3).then_some(ColorId(2));
                doc.cel_mut(0, 0).unwrap().set(x, y, Cell { ink, bg });
            }
        }
        doc
    }

    fn whole(doc: &Document) -> CellRect {
        CellRect {
            x: 0,
            y: 0,
            w: doc.cols(),
            h: doc.rows(),
        }
    }

    #[test]
    fn step_one_follows_the_shape() {
        let doc = drawing();
        for shape in SHAPES {
            let cell = CellGeometry::new(3, 2, shape);
            for rect in [
                whole(&doc),
                CellRect {
                    x: 2,
                    y: 1,
                    w: 3,
                    h: 2,
                },
            ] {
                let (x, y, image) = render_reduced(&doc, 0, rect, shape, 1).unwrap();
                assert_eq!((x, y), (rect.x * cell.cell_w, rect.y * cell.cell_h));
                assert_eq!(image, render_region_as(&doc, 0, rect, shape, 1).unwrap());
            }
        }
    }

    #[test]
    fn a_block_shows_ink_if_any_of_its_pixels_does() {
        let doc = drawing();
        for shape in SHAPES {
            let full = render_region_as(&doc, 0, whole(&doc), shape, 1).unwrap();
            for step in [2, 3, 4, 7] {
                let (_, _, small) = render_reduced(&doc, 0, whole(&doc), shape, step).unwrap();
                assert_eq!(small.width, full.width.div_ceil(step));
                assert_eq!(small.height, full.height.div_ceil(step));
                for y in 0..small.height {
                    for x in 0..small.width {
                        let mut block = Vec::new();
                        for sy in y * step..((y + 1) * step).min(full.height) {
                            for sx in x * step..((x + 1) * step).min(full.width) {
                                let at = ((sy * full.width + sx) * 4) as usize;
                                block.push(<[u8; 4]>::try_from(&full.rgba[at..at + 4]).unwrap());
                            }
                        }
                        let ink = block
                            .iter()
                            .find(|p| p[3] != 0 && (p[0] == 200 || p[2] == 200));
                        let at = ((y * small.width + x) * 4) as usize;
                        let shown = &small.rgba[at..at + 4];
                        let context = format!("{shape:?}, step {step} at {x},{y}");
                        match ink {
                            Some(color) => assert_eq!(shown, color, "{context}"),
                            None => assert_eq!(
                                shown,
                                block.iter().find(|p| p[3] != 0).unwrap_or(&[0; 4]),
                                "{context}"
                            ),
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn regions_put_together_make_the_whole_reduced_frame() {
        let doc = drawing();
        for shape in SHAPES {
            for step in [2, 4] {
                let (_, _, all) = render_reduced(&doc, 0, whole(&doc), shape, step).unwrap();
                let mut mended = Image {
                    width: all.width,
                    height: all.height,
                    rgba: vec![0; all.rgba.len()],
                };
                for y in 0..doc.rows() {
                    for x in 0..doc.cols() {
                        let cell = CellRect { x, y, w: 1, h: 1 };
                        let Ok((px, py, image)) = render_reduced(&doc, 0, cell, shape, step) else {
                            continue;
                        };
                        for row in 0..image.height {
                            let to = (((py + row) * all.width + px) * 4) as usize;
                            let from = (row * image.width * 4) as usize;
                            let len = (image.width * 4) as usize;
                            mended.rgba[to..to + len]
                                .copy_from_slice(&image.rgba[from..from + len]);
                        }
                    }
                }
                assert_eq!(mended, all, "{shape:?}, step {step}");
            }
        }
    }

    /// 3 by 2 cells of a font 2 by 4: square cells make an image of 12 by 8 pixels.
    fn tall_drawing() -> Document {
        let mut font = Font::new(2, 4).unwrap();
        let mut bits = vec![false; 8];
        bits[0] = true;
        bits[7] = true;
        font.insert(GlyphId(1), None, bits).unwrap();
        let mut doc = Document::new(3, 2, font).unwrap();
        doc.palette = Palette::from_colors(vec![Rgb::new(200, 0, 0), Rgb::new(0, 90, 0)]);
        for (x, y) in [(0, 0), (1, 0), (2, 1)] {
            let cell = Cell {
                ink: Some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId(0),
                }),
                bg: Some(ColorId(1)),
            };
            doc.cel_mut(0, 0).unwrap().set(x, y, cell);
        }
        doc
    }

    #[test]
    fn reduced_square_cells_follow_the_square_image() {
        let doc = tall_drawing();
        let square = CellShape::Square;
        let (x, y, image) = render_reduced(&doc, 0, whole(&doc), square, 2).unwrap();
        assert_eq!((x, y, image.width, image.height), (0, 0, 6, 4));
        let cell = CellRect {
            x: 1,
            y: 0,
            w: 1,
            h: 1,
        };
        let (x, y, image) = render_reduced(&doc, 0, cell, square, 2).unwrap();
        assert_eq!((x, y, image.width, image.height), (2, 0, 2, 2));
        let (_, _, native) = render_reduced(&doc, 0, whole(&doc), CellShape::Native, 2).unwrap();
        assert_eq!((native.width, native.height), (3, 4));
    }

    #[test]
    fn a_cell_inside_a_block_gives_that_whole_block_and_errors_are_typed() {
        let doc = drawing();
        // Cell 1 covers source columns 3..6, inside the first block of 8.
        let cell = CellRect {
            x: 1,
            y: 0,
            w: 1,
            h: 1,
        };
        let (x, y, image) = render_reduced(&doc, 0, cell, CellShape::Native, 8).unwrap();
        assert_eq!((x, y, image.width, image.height), (0, 0, 1, 1));
        let empty = CellRect { w: 0, ..cell };
        assert_eq!(
            render_reduced(&doc, 0, empty, CellShape::Native, 2).unwrap_err(),
            RenderError::OutsideCanvas
        );
        assert_eq!(
            render_reduced(&doc, 0, cell, CellShape::Native, 0).unwrap_err(),
            RenderError::BadScale
        );
        assert_eq!(
            render_reduced(&doc, 1, cell, CellShape::Native, 2).unwrap_err(),
            RenderError::NoSuchFrame
        );
        let outside = CellRect {
            x: 6,
            y: 0,
            w: 2,
            h: 1,
        };
        assert_eq!(
            render_reduced(&doc, 0, outside, CellShape::Native, 2).unwrap_err(),
            RenderError::OutsideCanvas
        );
    }
}
