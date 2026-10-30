//! ROLE: Sample a frame into bounded preview pixels without allocating the full image.
//! INVARIANTS: Nearest-neighbor samples match the full renderer, including transparency.

use asciitect_core::{Cell, CellRect, Document};

use crate::{Image, MAX_PIXELS, RenderError, glyph_lit};

/// Samples the pixels of the frame, its cells in the shape of the drawing, into `bounds`; large
/// documents never allocate a full flattened frame.
pub fn render_thumbnail(
    doc: &Document,
    frame: usize,
    bounds: (u32, u32),
) -> Result<Image, RenderError> {
    if frame >= doc.frames().len() {
        return Err(RenderError::NoSuchFrame);
    }
    if bounds.0 == 0 || bounds.1 == 0 {
        return Err(RenderError::Empty);
    }
    let geometry = doc.geometry();
    let (cell_w, cell_h) = (geometry.cell_w, geometry.cell_h);
    // At most 1024 cells of 64 pixels a side: it fits.
    let (full_w, full_h) = geometry.image_size(doc.cols(), doc.rows());
    let (full_w, full_h) = (full_w as u32, full_h as u32);
    let (width, height) = fit_size((full_w, full_h), bounds);
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(RenderError::TooLarge);
    }
    // Where a pixel of the preview samples the frame: its cell, and its pixel in the cell.
    let sample = |lookup: &dyn Fn(i32, i32) -> Option<Cell>| -> Result<Image, RenderError> {
        let mut rgba = crate::transparent_pixels(width as usize * height as usize * 4)?;
        for y in 0..height {
            let source_y = (u64::from(y) * u64::from(full_h) / u64::from(height)) as u32;
            for x in 0..width {
                let source_x = (u64::from(x) * u64::from(full_w) / u64::from(width)) as u32;
                let cell = lookup((source_x / cell_w) as i32, (source_y / cell_h) as i32)
                    .ok_or(RenderError::NoSuchFrame)?;
                let ink = cell.ink.and_then(|ink| {
                    let glyph = doc.font.get(ink.glyph)?;
                    glyph_lit(&geometry, glyph, source_x % cell_w, source_y % cell_h)
                        .then(|| doc.palette.get(ink.fg))
                        .flatten()
                });
                if let Some(rgb) = ink.or_else(|| cell.bg.and_then(|id| doc.palette.get(id))) {
                    let offset = (y as usize * width as usize + x as usize) * 4;
                    rgba[offset..offset + 4].copy_from_slice(&[rgb.r, rgb.g, rgb.b, 255]);
                }
            }
        }
        Ok(Image {
            width,
            height,
            rgba,
        })
    };
    // Every layer placed once, live effects included, for all the pixels.
    let composition = doc.evaluate(frame).ok_or(RenderError::NoSuchFrame)?;
    if !composition.fades() {
        return sample(&|x, y| doc.composed_cell(&composition, x, y));
    }
    // A faded layer: its stratum is sampled apart and faded over the ones below it, as the
    // full renderer does. The strata hold cells, not pixels.
    let canvas = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    let strata = doc
        .strata_rect(frame, canvas, None)
        .ok_or(RenderError::NoSuchFrame)?;
    crate::layered(strata, |grid| sample(&|x, y| grid.get(x, y)))
}

fn fit_size(full: (u32, u32), bounds: (u32, u32)) -> (u32, u32) {
    if full.0 <= bounds.0 && full.1 <= bounds.1 {
        full
    } else if u64::from(full.0) * u64::from(bounds.1) > u64::from(full.1) * u64::from(bounds.0) {
        (
            bounds.0,
            (u64::from(full.1) * u64::from(bounds.0) / u64::from(full.0)).max(1) as u32,
        )
    } else {
        (
            (u64::from(full.0) * u64::from(bounds.1) / u64::from(full.1)).max(1) as u32,
            bounds.1,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{Cell, CellShape, ColorId, Font, GlyphId, Ink, Palette, Rgb, Session};

    fn drawing() -> Document {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(3), None, vec![true, false, false, true])
            .unwrap();
        let mut doc = Document::new(3, 2, font).unwrap();
        doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
        doc.cel_mut(0, 0).unwrap().set(
            1,
            0,
            Cell {
                ink: Some(Ink {
                    glyph: GlyphId(3),
                    fg: ColorId(0),
                }),
                bg: None,
            },
        );
        doc.add_layer("Top");
        doc.cel_mut(1, 0).unwrap().set(
            0,
            1,
            Cell {
                ink: None,
                bg: Some(ColorId(1)),
            },
        );
        doc
    }

    #[test]
    fn a_preview_that_fits_is_the_exact_native_image() {
        let doc = drawing();
        assert_eq!(
            render_thumbnail(&doc, 0, (320, 200)),
            crate::render_frame(&doc, 0, 1)
        );
    }

    /// 3 by 2 cells of a font 2 by 4, square: an image of 12 by 8 pixels with a glyph and a
    /// background in most cells.
    fn square_drawing() -> Document {
        let mut font = Font::new(2, 4).unwrap();
        let mut bits = vec![false; 8];
        bits[0] = true;
        bits[7] = true;
        font.insert(GlyphId(3), None, bits).unwrap();
        let mut doc = Document::new(3, 2, font).unwrap();
        doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
        let framed = |fg| Cell {
            ink: Some(Ink {
                glyph: GlyphId(3),
                fg: ColorId(fg),
            }),
            bg: Some(ColorId(1 - fg)),
        };
        let bare = Cell {
            ink: Some(Ink {
                glyph: GlyphId(3),
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, framed(0));
        doc.cel_mut(0, 0).unwrap().set(1, 0, bare);
        doc.cel_mut(0, 0).unwrap().set(2, 0, framed(1));
        doc.cel_mut(0, 0).unwrap().set(1, 1, framed(0));
        let mut session = Session::new(doc);
        assert!(session.set_cell_shape(CellShape::Square));
        session.doc().clone()
    }

    #[test]
    fn a_square_thumbnail_matches_its_frame() {
        let doc = square_drawing();
        let frame = crate::render_frame(&doc, 0, 1).unwrap();
        assert_eq!((frame.width, frame.height), (12, 8));
        assert_eq!(render_thumbnail(&doc, 0, (320, 200)), Ok(frame));
    }

    #[test]
    fn a_shrunk_square_thumbnail_samples_the_square_frame() {
        let doc = square_drawing();
        let full = crate::render_frame(&doc, 0, 1).unwrap();
        for bounds in [(6, 4), (5, 5), (7, 3), (12, 7), (4, 8)] {
            let preview = render_thumbnail(&doc, 0, bounds).unwrap();
            assert!(preview.width <= bounds.0 && preview.height <= bounds.1);
            assert!(preview.width < full.width || preview.height < full.height);
            for y in 0..preview.height {
                for x in 0..preview.width {
                    let (sx, sy) = (
                        x * full.width / preview.width,
                        y * full.height / preview.height,
                    );
                    let (at, from) = ((y * preview.width + x) * 4, (sy * full.width + sx) * 4);
                    assert_eq!(
                        preview.rgba[at as usize..at as usize + 4],
                        full.rgba[from as usize..from as usize + 4],
                        "{bounds:?} at {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn shrinking_samples_the_corresponding_pixels_of_the_full_render() {
        let doc = drawing();
        let full = crate::render_frame(&doc, 0, 1).unwrap();
        let preview = render_thumbnail(&doc, 0, (4, 2)).unwrap();
        assert_eq!((preview.width, preview.height), (3, 2));
        let expected: Vec<u8> = [0_usize, 2, 4, 12, 14, 16]
            .into_iter()
            .flat_map(|pixel| full.rgba[pixel * 4..pixel * 4 + 4].iter().copied())
            .collect();
        assert_eq!(preview.rgba, expected);
    }

    #[test]
    fn an_oversized_export_still_has_a_bounded_preview() {
        let mut doc = Document::new(1024, 1024, Font::new(64, 64).unwrap()).unwrap();
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(0)),
            },
        );
        assert_eq!(crate::render_frame(&doc, 0, 1), Err(RenderError::TooLarge));
        let preview = render_thumbnail(&doc, 0, (320, 200)).unwrap();
        assert_eq!((preview.width, preview.height), (200, 200));
        assert_eq!(preview.rgba.len(), 200 * 200 * 4);
        assert_eq!(preview.rgba[3], 255);
        assert_eq!(&preview.rgba[4..8], &[0, 0, 0, 0]);
    }

    #[test]
    fn a_preview_uses_the_requested_frame_and_visible_layers() {
        let mut doc = drawing();
        doc.add_frame(100);
        doc.layer_mut(1).unwrap().visible = false;
        let first = render_thumbnail(&doc, 0, (320, 200)).unwrap();
        let second = render_thumbnail(&doc, 1, (320, 200)).unwrap();
        assert_ne!(first, second);
        assert_eq!(Ok(first), crate::render_frame(&doc, 0, 1));
        assert!(second.rgba.iter().all(|&byte| byte == 0));
        assert_eq!(
            render_thumbnail(&doc, 9, (320, 200)),
            Err(RenderError::NoSuchFrame)
        );
    }

    #[test]
    fn an_area_large_enough_for_an_oversized_frame_still_gets_no_full_size_preview() {
        // 129 by 128 cells of 64 pixels: 8256 by 8192 pixels, just over `MAX_PIXELS`.
        let doc = Document::new(129, 128, Font::new(64, 64).unwrap()).unwrap();
        assert_eq!(
            8256 * 8192 - MAX_PIXELS,
            64 * 8192,
            "one column of cells too many"
        );
        assert_eq!(
            render_thumbnail(&doc, 0, (8256, 8192)),
            Err(RenderError::TooLarge)
        );
        assert_eq!(
            render_thumbnail(&doc, 0, (u32::MAX, u32::MAX)),
            Err(RenderError::TooLarge)
        );
        let preview = render_thumbnail(&doc, 0, (320, 200)).unwrap();
        assert_eq!((preview.width, preview.height), (201, 200));
    }

    #[test]
    fn a_preview_builds_the_live_effects_once_per_layer_not_per_pixel() {
        use asciitect_core::LiveEffect;
        use asciitect_core::effects::{Effect, chain_builds};
        let mut doc = drawing();
        for layer in 0..2 {
            doc.layer_mut(layer)
                .unwrap()
                .motion
                .effects
                .push(LiveEffect::new(Effect::ReplaceColor));
        }
        let before = chain_builds();
        let preview = render_thumbnail(&doc, 0, (320, 200)).unwrap();
        let built = chain_builds() - before;
        assert_eq!(built, 2, "one chain per layer, for 6 by 4 pixels");
        assert_eq!(Ok(preview), crate::render_frame(&doc, 0, 1));
    }

    #[test]
    fn an_empty_preview_area_is_refused() {
        let doc = drawing();
        assert_eq!(render_thumbnail(&doc, 0, (0, 200)), Err(RenderError::Empty));
        assert_eq!(render_thumbnail(&doc, 0, (320, 0)), Err(RenderError::Empty));
    }
}
