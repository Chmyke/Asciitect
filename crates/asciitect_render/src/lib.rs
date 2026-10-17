//! Turns a frame into pixels. Deterministic: the same input gives the same image.

use std::fmt;

use asciitect_core::{CellRect, Document, Font, Grid, Palette, Rgb};

mod reduced;
mod thumbnail;
pub use reduced::render_reduced;
pub use thumbnail::render_thumbnail;

/// Largest image the renderer will allocate, in pixels.
pub const MAX_PIXELS: u64 = 1 << 26;

/// Largest integer zoom.
pub const MAX_SCALE: u32 = 64;

/// RGBA pixels, row by row, four bytes each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// Width, in pixels.
    pub width: u32,
    /// Height, in pixels.
    pub height: u32,
    /// `width * height * 4` bytes, top row first.
    pub rgba: Vec<u8>,
}

/// Why an image could not be rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderError {
    /// The frame does not exist; for a whole frame, also when one of its layers has no cel of
    /// the canvas size.
    NoSuchFrame,
    /// The scale is outside 1 to `MAX_SCALE`.
    BadScale,
    /// The rectangle is empty or reaches outside the canvas, or a layer of the frame has no
    /// cel of the canvas size.
    OutsideCanvas,
    /// The image would have no pixels: a grid without cells, or bounds of zero.
    Empty,
    /// The image would exceed `MAX_PIXELS`.
    TooLarge,
    /// The system could not provide the memory for the image, though it is within
    /// `MAX_PIXELS`.
    OutOfMemory,
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFrame => write!(f, "no such frame"),
            Self::BadScale => write!(f, "scale must be 1 to {MAX_SCALE}"),
            Self::OutsideCanvas => write!(f, "the rectangle reaches outside the canvas"),
            Self::Empty => write!(f, "the image would have no pixels"),
            Self::TooLarge => write!(f, "the image would be too large"),
            Self::OutOfMemory => write!(f, "not enough memory for the image"),
        }
    }
}

impl std::error::Error for RenderError {}

/// Renders one frame with its visible layers merged.
pub fn render_frame(doc: &Document, frame: usize, scale: u32) -> Result<Image, RenderError> {
    let grid = doc.flatten(frame).ok_or(RenderError::NoSuchFrame)?;
    render_grid(&grid, &doc.font, &doc.palette, scale)
}

/// Renders one rectangle of a frame, layers merged: what an edit touched, not the whole canvas.
pub fn render_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    scale: u32,
) -> Result<Image, RenderError> {
    if frame >= doc.frames().len() {
        return Err(RenderError::NoSuchFrame);
    }
    let grid = doc
        .flatten_rect(frame, rect)
        .ok_or(RenderError::OutsideCanvas)?;
    render_grid(&grid, &doc.font, &doc.palette, scale)
}

/// Renders a grid of cells. Transparent backgrounds give alpha 0;
/// glyphs or colors that do not exist render as nothing.
pub fn render_grid(
    grid: &Grid,
    font: &Font,
    palette: &Palette,
    scale: u32,
) -> Result<Image, RenderError> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(RenderError::BadScale);
    }
    let width = u64::from(grid.cols()) * u64::from(font.cell_w()) * u64::from(scale);
    let height = u64::from(grid.rows()) * u64::from(font.cell_h()) * u64::from(scale);
    if width == 0 || height == 0 {
        return Err(RenderError::Empty);
    }
    if width * height > MAX_PIXELS {
        return Err(RenderError::TooLarge);
    }
    let (width, height, scale) = (width as usize, height as usize, scale as usize);
    let (glyph_w, glyph_h) = (font.cell_w() as usize, font.cell_h() as usize);
    let cols = grid.cols() as usize;
    let mut rgba = transparent_pixels(width * height * 4)?;
    let row_bytes = glyph_w * scale * 4;
    for (index, cell) in grid.cells().iter().enumerate() {
        let bg = cell.bg.and_then(|id| palette.get(id)).map(opaque);
        let ink = cell
            .ink
            .and_then(|ink| Some((font.get(ink.glyph)?, opaque(palette.get(ink.fg)?))));
        if bg.is_none() && ink.is_none() {
            continue;
        }
        let left = (index % cols) * glyph_w * scale;
        let top = (index / cols) * glyph_h * scale;
        for gy in 0..glyph_h {
            let start = ((top + gy * scale) * width + left) * 4;
            let row = &mut rgba[start..start + row_bytes];
            let bits = ink.map(|(glyph, fg)| (&glyph.bits()[gy * glyph_w..(gy + 1) * glyph_w], fg));
            for (gx, pixels) in row.chunks_exact_mut(scale * 4).enumerate() {
                let lit = bits.and_then(|(bits, fg)| bits[gx].then_some(fg));
                if let Some(pixel) = lit.or(bg) {
                    for out in pixels.as_chunks_mut::<4>().0 {
                        *out = pixel;
                    }
                }
            }
            // The rows below repeat this one; unpainted pixels stay transparent in both.
            for dy in 1..scale {
                rgba.copy_within(start..start + row_bytes, start + dy * width * 4);
            }
        }
    }
    Ok(Image {
        width: width as u32,
        height: height as u32,
        rgba,
    })
}

/// `bytes` zeroed bytes, which as RGBA is a transparent image. An image holds up to 256 MB, and
/// a browser kills the tab when such an allocation fails: it is refused here instead.
pub(crate) fn transparent_pixels(bytes: usize) -> Result<Vec<u8>, RenderError> {
    let mut pixels = Vec::new();
    pixels
        .try_reserve_exact(bytes)
        .map_err(|_| RenderError::OutOfMemory)?;
    pixels.resize(bytes, 0);
    Ok(pixels)
}

fn opaque(rgb: Rgb) -> [u8; 4] {
    [rgb.r, rgb.g, rgb.b, 255]
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{Cell, ColorId, GlyphId, Ink};

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    /// A 2x2 font whose only glyph lights the top-left and bottom-right pixels.
    fn font() -> Font {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(1), None, vec![true, false, false, true])
            .unwrap();
        font
    }

    fn palette() -> Palette {
        Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)])
    }

    fn ink(glyph: u32, fg: u32) -> Option<Ink> {
        Some(Ink {
            glyph: GlyphId(glyph),
            fg: ColorId(fg),
        })
    }

    fn pixels(image: &Image) -> Vec<[u8; 4]> {
        image.rgba.as_chunks::<4>().0.to_vec()
    }

    fn one_cell(cell: Cell, scale: u32) -> Result<Image, RenderError> {
        let mut grid = Grid::new(1, 1);
        grid.set(0, 0, cell);
        render_grid(&grid, &font(), &palette(), scale)
    }

    #[test]
    fn each_render_error_says_what_went_wrong() {
        assert_eq!(RenderError::NoSuchFrame.to_string(), "no such frame");
        assert_eq!(RenderError::BadScale.to_string(), "scale must be 1 to 64");
        assert_eq!(
            RenderError::OutsideCanvas.to_string(),
            "the rectangle reaches outside the canvas"
        );
        assert_eq!(
            RenderError::Empty.to_string(),
            "the image would have no pixels"
        );
        assert_eq!(
            RenderError::TooLarge.to_string(),
            "the image would be too large"
        );
        assert_eq!(
            RenderError::OutOfMemory.to_string(),
            "not enough memory for the image"
        );
    }

    #[test]
    fn an_image_that_cannot_be_allocated_is_refused() {
        // More than `isize::MAX` bytes: the reservation fails without allocating anything.
        assert_eq!(
            transparent_pixels(usize::MAX),
            Err(RenderError::OutOfMemory)
        );
        assert_eq!(transparent_pixels(8), Ok(vec![0; 8]));
        assert_eq!(transparent_pixels(0), Ok(Vec::new()));
    }

    #[test]
    fn lit_pixels_take_the_foreground_color() {
        let image = one_cell(
            Cell {
                ink: ink(1, 0),
                bg: None,
            },
            1,
        )
        .unwrap();
        assert_eq!((image.width, image.height), (2, 2));
        assert_eq!(pixels(&image), vec![RED, CLEAR, CLEAR, RED]);
    }

    #[test]
    fn the_background_fills_unlit_pixels() {
        let image = one_cell(
            Cell {
                ink: ink(1, 0),
                bg: Some(ColorId(1)),
            },
            1,
        )
        .unwrap();
        assert_eq!(pixels(&image), vec![RED, BLUE, BLUE, RED]);
        let image = one_cell(
            Cell {
                ink: None,
                bg: Some(ColorId(1)),
            },
            1,
        )
        .unwrap();
        assert_eq!(pixels(&image), vec![BLUE; 4]);
    }

    #[test]
    fn cells_land_at_their_own_position() {
        let mut grid = Grid::new(2, 1);
        grid.set(
            1,
            0,
            Cell {
                ink: ink(1, 0),
                bg: None,
            },
        );
        let image = render_grid(&grid, &font(), &palette(), 1).unwrap();
        assert_eq!((image.width, image.height), (4, 2));
        assert_eq!(
            pixels(&image),
            vec![CLEAR, CLEAR, RED, CLEAR, CLEAR, CLEAR, CLEAR, RED]
        );
    }

    #[test]
    fn scale_repeats_each_pixel() {
        let image = one_cell(
            Cell {
                ink: ink(1, 0),
                bg: None,
            },
            2,
        )
        .unwrap();
        assert_eq!((image.width, image.height), (4, 4));
        let (r, c) = (RED, CLEAR);
        assert_eq!(
            pixels(&image),
            vec![r, r, c, c, r, r, c, c, c, c, r, r, c, c, r, r]
        );
    }

    #[test]
    fn bad_scales_and_oversized_images_are_refused() {
        assert_eq!(one_cell(Cell::EMPTY, 0), Err(RenderError::BadScale));
        assert_eq!(
            one_cell(Cell::EMPTY, MAX_SCALE + 1),
            Err(RenderError::BadScale)
        );
        assert_eq!(one_cell(Cell::EMPTY, u32::MAX), Err(RenderError::BadScale));
        let big_font = Font::new(64, 64).unwrap();
        assert_eq!(
            render_grid(&Grid::new(1024, 1024), &big_font, &palette(), 1),
            Err(RenderError::TooLarge)
        );
        assert_eq!(
            render_grid(&Grid::new(0, 3), &big_font, &palette(), 1),
            Err(RenderError::Empty)
        );
    }

    #[test]
    fn dangling_references_render_as_nothing() {
        let image = one_cell(
            Cell {
                ink: ink(99, 0),
                bg: None,
            },
            1,
        )
        .unwrap();
        assert_eq!(pixels(&image), vec![CLEAR; 4]);
        let image = one_cell(
            Cell {
                ink: ink(1, 9),
                bg: Some(ColorId(9)),
            },
            1,
        )
        .unwrap();
        assert_eq!(pixels(&image), vec![CLEAR; 4]);
    }

    #[test]
    fn render_frame_flattens_the_layers() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.palette = Palette::vga_16();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(1)),
            },
        );
        doc.cel_mut(1, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(1, 15),
                bg: None,
            },
        );
        let white = [255, 255, 255, 255];
        let navy = [0, 0, 170, 255];
        let image = render_frame(&doc, 0, 1).unwrap();
        assert_eq!(pixels(&image), vec![white, navy, navy, white]);
        assert_eq!(render_frame(&doc, 5, 1), Err(RenderError::NoSuchFrame));
    }

    fn crop(image: &Image, left: u32, top: u32, width: u32, height: u32) -> Image {
        let mut rgba = Vec::new();
        for y in top..top + height {
            let start = ((y * image.width + left) * 4) as usize;
            rgba.extend_from_slice(&image.rgba[start..start + (width * 4) as usize]);
        }
        Image {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn a_region_is_the_same_pixels_as_that_part_of_the_frame() {
        let mut doc = Document::new(3, 2, font()).unwrap();
        let framed = Cell {
            ink: ink(1, 12),
            bg: Some(ColorId(1)),
        };
        doc.cel_mut(0, 0).unwrap().set(1, 0, framed);
        let bare = Cell {
            ink: ink(1, 14),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(2, 1, bare);
        let full = render_frame(&doc, 0, 3).unwrap();
        let rect = CellRect {
            x: 1,
            y: 0,
            w: 2,
            h: 2,
        };
        let region = render_region(&doc, 0, rect, 3).unwrap();
        assert_eq!((region.width, region.height), (12, 12));
        assert_eq!(region, crop(&full, 6, 0, 12, 12));
        let outside = CellRect {
            x: 2,
            y: 0,
            w: 2,
            h: 1,
        };
        assert!(
            render_region(&doc, 0, outside, 1) == Err(RenderError::OutsideCanvas),
            "outside the canvas"
        );
        assert_eq!(
            render_region(&doc, 1, rect, 1),
            Err(RenderError::NoSuchFrame)
        );
    }
}
