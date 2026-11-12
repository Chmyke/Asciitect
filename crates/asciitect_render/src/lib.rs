//! Turns a frame into pixels. Deterministic: the same input gives the same image.

use std::fmt;

use asciitect_core::effects::MotionCache;
use asciitect_core::{
    CellGeometry, CellRect, CellShape, Document, Font, Glyph, Grid, Palette, Rgb, Stratum,
};
use asciitect_text::ErrorText;

mod reduced;
mod thumbnail;
pub use reduced::{render_reduced, render_reduced_cached, render_reduced_only};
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

impl RenderError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::NoSuchFrame => ErrorText::NoSuchFrame,
            Self::BadScale => ErrorText::BadScale { max: MAX_SCALE },
            Self::OutsideCanvas => ErrorText::RenderOutsideCanvas,
            Self::Empty => ErrorText::RenderEmpty,
            Self::TooLarge => ErrorText::RenderTooLarge,
            Self::OutOfMemory => ErrorText::RenderOutOfMemory,
        }
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for RenderError {}

/// Renders one frame with its visible layers merged, its cells in the shape of the drawing; a
/// faded layer fades over the pixels below it.
pub fn render_frame(doc: &Document, frame: usize, scale: u32) -> Result<Image, RenderError> {
    let strata = doc.strata_rect(frame, whole(doc), None);
    render_strata(doc, strata, scale)
}

/// `render_frame` for a reader that goes through the frames in order (an export): the earlier
/// frames the Trails read come from `cache`, kept by the caller for this drawing as it is.
/// The same image as `render_frame`, byte for byte.
pub fn render_frame_cached(
    doc: &Document,
    frame: usize,
    scale: u32,
    cache: &MotionCache,
) -> Result<Image, RenderError> {
    let strata = doc.strata_rect_cached(frame, whole(doc), None, None, cache);
    render_strata(doc, strata, scale)
}

/// The whole canvas of `doc`.
fn whole(doc: &Document) -> CellRect {
    CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    }
}

/// The image of a whole frame's `strata`; `None` is a frame that does not exist.
fn render_strata(
    doc: &Document,
    strata: Option<Vec<Stratum>>,
    scale: u32,
) -> Result<Image, RenderError> {
    let strata = strata.ok_or(RenderError::NoSuchFrame)?;
    layered(strata, |grid| {
        render_grid(grid, &doc.font, doc.cell_shape(), &doc.palette, scale)
    })
}

/// The image of `strata`, bottom first, each rendered by `render` and faded over the ones below
/// it; one stratum at 100 is `render` of its grid, byte for byte.
pub(crate) fn layered(
    strata: Vec<Stratum>,
    mut render: impl FnMut(&Grid) -> Result<Image, RenderError>,
) -> Result<Image, RenderError> {
    let mut strata = strata.into_iter();
    let first = strata.next().ok_or(RenderError::Empty)?;
    let mut image = render(&first.grid)?;
    fade(&mut image.rgba, first.opacity);
    for stratum in strata {
        let top = render(&stratum.grid)?;
        blend_over(&mut image.rgba, &top.rgba, stratum.opacity);
    }
    Ok(image)
}

/// Fades straight RGBA `pixels` to `opacity` percent: their alpha only, rounded.
fn fade(pixels: &mut [u8], opacity: u8) {
    if opacity >= 100 {
        return;
    }
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel[3] = ((u32::from(pixel[3]) * u32::from(opacity) + 50) / 100) as u8;
    }
}

/// Lays straight RGBA `top` over `base`, of the same size, `top` faded to `opacity` percent: the
/// usual "over" of two images, in integers, rounded to the nearest.
pub(crate) fn blend_over(base: &mut [u8], top: &[u8], opacity: u8) {
    let opacity = u32::from(opacity.min(100));
    for (below, above) in base
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .zip(top.as_chunks::<4>().0)
    {
        let top_alpha = (u32::from(above[3]) * opacity + 50) / 100;
        if top_alpha == 0 {
            continue;
        }
        // Both weights scaled by 255: what shows of the top, and of the base through it.
        let shows = top_alpha * 255;
        let through = u32::from(below[3]) * (255 - top_alpha);
        let total = shows + through;
        for c in 0..3 {
            let mixed = u32::from(above[c]) * shows + u32::from(below[c]) * through;
            below[c] = ((mixed + total / 2) / total) as u8;
        }
        below[3] = ((total + 127) / 255) as u8;
    }
}

/// Renders one rectangle of a frame, layers merged: what an edit touched, not the whole canvas.
/// The cells have the shape of the drawing.
pub fn render_region(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    scale: u32,
) -> Result<Image, RenderError> {
    render_region_as(doc, frame, rect, doc.cell_shape(), scale)
}

/// `render_region` with cells of `shape` instead of the drawing's own: the image a tool preview
/// or an edit panel shows before the shape is applied.
pub fn render_region_as(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    scale: u32,
) -> Result<Image, RenderError> {
    render_region_only(doc, frame, rect, shape, scale, None, None)
}

/// `render_region_as` with the layer `only` alone when it is `Some`, whatever its eye says: the
/// screen of a layer in solo. With `still`, that layer is read without its motion effects nor
/// its groups' (`Document::placed_still`): the canvas under a gesture, never an export.
pub fn render_region_only(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    scale: u32,
    only: Option<usize>,
    still: Option<usize>,
) -> Result<Image, RenderError> {
    render_region_cached(doc, frame, rect, shape, scale, (only, still), None)
}

/// `render_region_only` (`layers` is its `only` and `still`), the earlier frames the Trails read
/// coming from `cache` when there is one (`Document::strata_rect_cached`): what the canvas
/// draws, the same image as without the cache.
pub fn render_region_cached(
    doc: &Document,
    frame: usize,
    rect: CellRect,
    shape: CellShape,
    scale: u32,
    layers: (Option<usize>, Option<usize>),
    cache: Option<&MotionCache>,
) -> Result<Image, RenderError> {
    let (only, still) = layers;
    if frame >= doc.frames().len() {
        return Err(RenderError::NoSuchFrame);
    }
    let strata = match cache {
        Some(cache) => doc.strata_rect_cached(frame, rect, only, still, cache),
        None => doc.strata_rect_still(frame, rect, only, still),
    }
    .ok_or(RenderError::OutsideCanvas)?;
    layered(strata, |grid| {
        render_grid(grid, &doc.font, shape, &doc.palette, scale)
    })
}

/// Renders a grid of cells of `shape`: in a square cell the glyph is centered and the background
/// fills the whole cell. Transparent backgrounds give alpha 0;
/// glyphs or colors that do not exist render as nothing.
pub fn render_grid(
    grid: &Grid,
    font: &Font,
    shape: CellShape,
    palette: &Palette,
    scale: u32,
) -> Result<Image, RenderError> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(RenderError::BadScale);
    }
    let geometry = CellGeometry::of(font, shape);
    let (width, height) = geometry.image_size(grid.cols(), grid.rows());
    let (width, height) = (width * u64::from(scale), height * u64::from(scale));
    if width == 0 || height == 0 {
        return Err(RenderError::Empty);
    }
    if width * height > MAX_PIXELS {
        return Err(RenderError::TooLarge);
    }
    let (width, height, scale) = (width as usize, height as usize, scale as usize);
    let (cell_w, cell_h) = (geometry.cell_w as usize, geometry.cell_h as usize);
    // What each pixel of a cell shows of a glyph, row by row: the same for every cell.
    let shown: Vec<Option<usize>> = (0..geometry.cell_h)
        .flat_map(|y| (0..geometry.cell_w).map(move |x| (x, y)))
        .map(|(x, y)| glyph_bit(&geometry, x, y))
        .collect();
    let cols = grid.cols() as usize;
    let mut rgba = transparent_pixels(width * height * 4)?;
    let row_bytes = cell_w * scale * 4;
    for (index, cell) in grid.cells().iter().enumerate() {
        let bg = cell.bg.and_then(|id| palette.get(id)).map(opaque);
        let ink = cell
            .ink
            .and_then(|ink| Some((font.get(ink.glyph)?, opaque(palette.get(ink.fg)?))));
        if bg.is_none() && ink.is_none() {
            continue;
        }
        let left = (index % cols) * cell_w * scale;
        let top = (index / cols) * cell_h * scale;
        for (cy, bits) in shown.chunks_exact(cell_w).enumerate() {
            let start = ((top + cy * scale) * width + left) * 4;
            let row = &mut rgba[start..start + row_bytes];
            for (pixels, bit) in row.chunks_exact_mut(scale * 4).zip(bits) {
                let lit = ink.and_then(|(glyph, fg)| glyph.bits()[(*bit)?].then_some(fg));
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

/// The index in `Glyph::bits` of the glyph pixel that pixel (`x`, `y`) of a cell shows, or
/// `None` in the padding of a square cell.
fn glyph_bit(geometry: &CellGeometry, x: u32, y: u32) -> Option<usize> {
    let (glyph_x, glyph_y) = geometry.glyph_pixel(x, y)?;
    Some((glyph_y * geometry.glyph_w + glyph_x) as usize)
}

/// Whether pixel (`x`, `y`) of a cell shows a lit pixel of `glyph`.
fn glyph_lit(geometry: &CellGeometry, glyph: &Glyph, x: u32, y: u32) -> bool {
    glyph_bit(geometry, x, y).is_some_and(|bit| glyph.bits()[bit])
}

fn opaque(rgb: Rgb) -> [u8; 4] {
    [rgb.r, rgb.g, rgb.b, 255]
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{Cell, ColorId, GlyphId, Ink, Session};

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
        render_grid(&grid, &font(), CellShape::Native, &palette(), scale)
    }

    /// A 2x4 font whose only glyph lights the top-left and bottom-right pixels: in a square
    /// cell of 4x4 it sits at column 1.
    fn tall_font() -> Font {
        let mut font = Font::new(2, 4).unwrap();
        let mut bits = vec![false; 8];
        bits[0] = true;
        bits[7] = true;
        font.insert(GlyphId(1), None, bits).unwrap();
        font
    }

    /// One square cell of the 2x4 font.
    fn one_square_cell(cell: Cell, scale: u32) -> Result<Image, RenderError> {
        let mut grid = Grid::new(1, 1);
        grid.set(0, 0, cell);
        render_grid(&grid, &tall_font(), CellShape::Square, &palette(), scale)
    }

    /// The document with its cells made square, as one undo step.
    fn squared(doc: Document) -> Document {
        let mut session = Session::new(doc);
        assert!(session.set_cell_shape(CellShape::Square));
        session.doc().clone()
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
        let image = render_grid(&grid, &font(), CellShape::Native, &palette(), 1).unwrap();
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
            render_grid(
                &Grid::new(1024, 1024),
                &big_font,
                CellShape::Native,
                &palette(),
                1
            ),
            Err(RenderError::TooLarge)
        );
        assert_eq!(
            render_grid(
                &Grid::new(0, 3),
                &big_font,
                CellShape::Native,
                &palette(),
                1
            ),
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

    #[test]
    fn a_faded_layer_blends_over_the_pixels_below() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.palette = Palette::from_colors(vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]);
        doc.add_layer("Top");
        let paper = Cell {
            ink: None,
            bg: Some(ColorId(0)),
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, paper);
        doc.cel_mut(1, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(1, 1),
                bg: None,
            },
        );
        let fade = |doc: &mut Document, layer: usize, percent: i32| {
            doc.layer_mut(layer).unwrap().motion.set(
                asciitect_core::Property::Opacity,
                None,
                asciitect_core::Value::Number(percent),
            );
        };
        fade(&mut doc, 1, 50);
        let grey = [128, 128, 128, 255];
        let black = [0, 0, 0, 255];
        let image = render_frame(&doc, 0, 1).unwrap();
        assert_eq!(pixels(&image), vec![grey, black, black, grey]);
        // The same pixels through every renderer of the screen and the previews.
        let whole = CellRect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        };
        assert_eq!(render_region(&doc, 0, whole, 1).unwrap(), image);
        assert_eq!(render_thumbnail(&doc, 0, (2, 2)).unwrap(), image);
        let (_, _, reduced) = render_reduced(&doc, 0, whole, CellShape::Native, 2).unwrap();
        assert_eq!(pixels(&reduced), vec![grey]);
        // A faded bottom layer over nothing keeps its colors and loses alpha.
        fade(&mut doc, 1, 100);
        fade(&mut doc, 0, 25);
        doc.layer_mut(1).unwrap().visible = false;
        let image = render_frame(&doc, 0, 1).unwrap();
        assert_eq!(pixels(&image), vec![[0, 0, 0, 64]; 4]);
    }

    #[test]
    fn blending_rounds_to_the_nearest_and_skips_what_is_clear() {
        let mut base = vec![10, 20, 30, 255, 1, 2, 3, 4];
        blend_over(&mut base, &[250, 250, 250, 255, 9, 9, 9, 0], 100);
        assert_eq!(base, [250, 250, 250, 255, 1, 2, 3, 4]);
        let mut base = vec![0, 0, 0, 0];
        blend_over(&mut base, &[200, 100, 0, 255], 40);
        assert_eq!(base, [200, 100, 0, 102]);
        let mut base = vec![0, 0, 0, 255];
        blend_over(&mut base, &[255, 255, 255, 255], 1);
        assert_eq!(base, [3, 3, 3, 255]);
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

    #[test]
    fn square_cells_center_the_glyph_and_fill_the_background() {
        let image = one_square_cell(
            Cell {
                ink: ink(1, 1),
                bg: Some(ColorId(0)),
            },
            1,
        )
        .unwrap();
        assert_eq!((image.width, image.height), (4, 4));
        let (r, b) = (RED, BLUE);
        assert_eq!(
            pixels(&image),
            [[r, b, r, r], [r; 4], [r; 4], [r, r, b, r]].concat()
        );
    }

    #[test]
    fn square_padding_stays_transparent_without_background() {
        let image = one_square_cell(
            Cell {
                ink: ink(1, 1),
                bg: None,
            },
            1,
        )
        .unwrap();
        assert_eq!((image.width, image.height), (4, 4));
        let (c, b) = (CLEAR, BLUE);
        assert_eq!(
            pixels(&image),
            [[c, b, c, c], [c; 4], [c; 4], [c, c, b, c]].concat()
        );
    }

    #[test]
    fn square_cells_scale_whole() {
        let image = one_square_cell(
            Cell {
                ink: ink(1, 1),
                bg: Some(ColorId(0)),
            },
            2,
        )
        .unwrap();
        assert_eq!((image.width, image.height), (8, 8));
        let all = pixels(&image);
        for y in 0..8 {
            for x in 0..8 {
                let top = (2..4).contains(&x) && (0..2).contains(&y);
                let bottom = (4..6).contains(&x) && (6..8).contains(&y);
                let expected = if top || bottom { BLUE } else { RED };
                assert_eq!(all[y * 8 + x], expected, "({x}, {y})");
            }
        }
    }

    #[test]
    fn an_odd_gap_puts_the_extra_pixel_right() {
        // A glyph 1 wide in a cell 4 wide: of 3 padding pixels, 1 is on the left, 2 on the right.
        let mut font = Font::new(1, 4).unwrap();
        let mut bits = vec![false; 4];
        bits[0] = true;
        font.insert(GlyphId(1), None, bits).unwrap();
        let mut grid = Grid::new(1, 1);
        grid.set(
            0,
            0,
            Cell {
                ink: ink(1, 1),
                bg: None,
            },
        );
        let image = render_grid(&grid, &font, CellShape::Square, &palette(), 1).unwrap();
        assert_eq!((image.width, image.height), (4, 4));
        let mut expected = vec![CLEAR; 16];
        expected[1] = BLUE;
        assert_eq!(pixels(&image), expected);
    }

    #[test]
    fn a_square_region_is_a_crop_of_the_square_frame() {
        let mut doc = Document::new(3, 2, tall_font()).unwrap();
        doc.palette = palette();
        let framed = Cell {
            ink: ink(1, 1),
            bg: Some(ColorId(0)),
        };
        let bare = Cell {
            ink: ink(1, 1),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, framed);
        doc.cel_mut(0, 0).unwrap().set(1, 1, framed);
        doc.cel_mut(0, 0).unwrap().set(2, 1, bare);
        let doc = squared(doc);
        let full = render_frame(&doc, 0, 1).unwrap();
        assert_eq!((full.width, full.height), (12, 8));
        let rect = CellRect {
            x: 1,
            y: 1,
            w: 2,
            h: 1,
        };
        let region = render_region(&doc, 0, rect, 1).unwrap();
        assert_eq!((region.width, region.height), (8, 4));
        assert_eq!(region, crop(&full, 4, 4, 8, 4));
        assert_eq!(
            render_region_as(&doc, 0, rect, CellShape::Native, 1).map(|i| (i.width, i.height)),
            Ok((4, 4)),
            "the shape passed wins over the document's"
        );
    }
}
