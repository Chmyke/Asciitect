//! ROLE: What only tests use, in this crate and in its integration tests: random numbers that
//! never change, invented fonts and drawings, and the Shape ranking run over a whole picture
//! before the engine that runs it step by step exists.
//! INVARIANTS: Compiled for the tests of the crate and with the `testing` feature, which only the
//! dev-dependencies turn on; a program never sees it. Everything here is deterministic: the same
//! seed gives the same font, the same drawing and the same ranking.

use asciitect_core::{Cell, CellGeometry, CellShape, ColorId, Font, Grid, Ink, Rgb};

use crate::adjust::adjust;
use crate::colours::Colours;
use crate::glyphs::GlyphTable;
use crate::rank::{CellPixels, CellRank, rank_cell_shape};
use crate::sample::{Area, Source, sample};
use crate::settings::Settings;

/// A linear congruential generator: the same seed, the same numbers, on every platform.
pub struct Lcg(u64);

impl Lcg {
    /// A generator started from `seed`.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 32 random bits.
    pub fn next_u32(&mut self) -> u32 {
        // Knuth's MMIX constants; the high bits are the random ones.
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 32) as u32
    }

    /// A number from 0 to `bound - 1`; `bound` must not be 0.
    pub fn below(&mut self, bound: u32) -> u32 {
        self.next_u32() % bound
    }

    /// A random byte.
    pub fn byte(&mut self) -> u8 {
        (self.next_u32() >> 24) as u8
    }
}

/// A font of `cell_w` by `cell_h` made up for a test: random glyphs, each lit at its own density
/// from a tenth to nine tenths, then a duplicate of the first, the complement of the second, an
/// empty glyph and a full one.
///
/// WHY: duplicates and complements draw the very pixels of another glyph (in swapped colours for
/// a complement), and an empty or a full glyph draws a flat: a conversion may pick any of these,
/// and only the rendering tells whether it is right.
pub fn invented_font(cell_w: u32, cell_h: u32, rng: &mut Lcg) -> Font {
    let pixels = (cell_w * cell_h) as usize;
    let mut masks: Vec<Vec<bool>> = (0..20)
        .map(|_| {
            let density = 10 + rng.below(81);
            (0..pixels).map(|_| rng.below(100) < density).collect()
        })
        .collect();
    masks.push(masks[0].clone());
    masks.push(masks[1].iter().map(|&lit| !lit).collect());
    masks.push(vec![false; pixels]);
    masks.push(vec![true; pixels]);
    let mut font = Font::new(cell_w, cell_h).expect("the test sizes are valid");
    for mask in masks {
        font.push(None, mask).expect("the mask fits the cell");
    }
    font
}

/// A drawing of `cols` by `rows` cells over a palette of `colours` entries: each cell has a
/// background, and five in six have a glyph of `font` in an ink that may be the background.
pub fn random_drawing(cols: u32, rows: u32, font: &Font, colours: u32, rng: &mut Lcg) -> Grid {
    let glyphs = font.glyphs();
    let mut grid = Grid::new(cols, rows);
    for y in 0..rows {
        for x in 0..cols {
            let bg = ColorId(rng.below(colours));
            let ink = (rng.below(6) != 0).then(|| Ink {
                glyph: glyphs[rng.below(glyphs.len() as u32) as usize].id(),
                fg: ColorId(rng.below(colours)),
            });
            grid.set(x as i32, y as i32, Cell { ink, bg: Some(bg) });
        }
    }
    grid
}

/// The Shape ranking of every cell of a drawing over which `source` lies 1:1 from its top left:
/// as many whole cells of `font` in `shape` as the picture holds, neutral image settings, every
/// glyph of the font ranked against `colours` at `texture`. Cells row by row; `None` where the
/// picture leaves a cell empty.
pub(crate) fn rank_picture(
    source: &Source,
    font: &Font,
    shape: CellShape,
    colours: &Colours,
    texture: u8,
) -> Vec<Option<CellRank>> {
    let geometry = CellGeometry::of(font, shape);
    let (cell_w, cell_h) = (geometry.cell_w, geometry.cell_h);
    let (cols, rows) = (source.width / cell_w, source.height / cell_h);
    let area = Area {
        x: 0,
        y: 0,
        width: source.width,
        height: source.height,
    };
    let adjusted = adjust(
        &sample(source, area, cols, rows, cell_w, cell_h),
        &Settings::default(),
    );
    let table = GlyphTable::new(font, shape);
    let glyphs: Vec<usize> = (0..table.infos().len()).collect();
    let mut ranking = Vec::with_capacity(cols as usize * rows as usize);
    for y in 0..rows {
        for x in 0..cols {
            let cell = CellPixels::of(&adjusted, cols, cell_w, cell_h, x, y);
            ranking.push(
                cell.map(|cell| rank_cell_shape(&cell, &table, &glyphs, &[], colours, texture)),
            );
        }
    }
    ranking
}

/// The best candidate of every cell of `rank_picture`, with the palette of the drawing as the
/// colours, as a drawing: a place of the palette is its `ColorId`.
pub fn shape_grid(
    source: &Source,
    font: &Font,
    shape: CellShape,
    palette: &[Rgb],
    texture: u8,
) -> Grid {
    let geometry = CellGeometry::of(font, shape);
    let (cols, rows) = (
        source.width / geometry.cell_w,
        source.height / geometry.cell_h,
    );
    let colours = Colours::drawing(palette);
    let ranking = rank_picture(source, font, shape, &colours, texture);
    let mut grid = Grid::new(cols, rows);
    for (index, rank) in ranking.iter().enumerate() {
        let Some(best) = rank.as_ref().and_then(|rank| rank.candidates.first()) else {
            continue;
        };
        let cell = Cell {
            ink: best.glyph.map(|glyph| Ink {
                glyph,
                fg: ColorId(u32::from(best.fg)),
            }),
            bg: Some(ColorId(u32::from(best.bg))),
        };
        let (x, y) = (index as u32 % cols, index as u32 / cols);
        grid.set(x as i32, y as i32, cell);
    }
    grid
}
