//! ROLE: What only tests and the measurement probe use, in this crate, in its integration tests
//! and in its examples: random numbers that never change, invented fonts, drawings and pictures,
//! and the stages of the Shape ranking run over a whole picture one at a time, so that the probe
//! can time each and set it against what the engine charges for it.
//! INVARIANTS: Compiled for the tests of the crate and with the `testing` feature, which only the
//! dev-dependencies turn on; a program never sees it. Everything here is deterministic: the same
//! seed gives the same font, the same drawing and the same ranking.

use asciitect_core::{Cell, CellGeometry, CellShape, ColorId, Font, Grid, Ink, Rgb};

use crate::adjust::{Adjusted, adjust, adjust_charged};
use crate::budget::CENTI;
use crate::colours::Colours;
use crate::glyphs::GlyphTable;
use crate::methods::edge_map_charged;
use crate::preselect::{Effort, preselect};
use crate::rank::{self, CellPixels, CellRank, rank_cell_shape};
use crate::sample::{Area, Samples, Source, sample, sample_charged};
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

/// A picture of `side` by `side` pixels that never changes: a diagonal gradient, forty discs,
/// and noise that grows from left to right, so that smooth and rough cells are both there.
pub fn synthetic_picture(side: u32) -> Source {
    let mut rng = Lcg::new(2026);
    let length = side as i32;
    let discs: Vec<(i32, i32, i32, [u8; 3])> = (0..40)
        .map(|_| {
            (
                rng.below(side) as i32,
                rng.below(side) as i32,
                20 + rng.below(120) as i32,
                [rng.byte(), rng.byte(), rng.byte()],
            )
        })
        .collect();
    let last = (length - 1).max(1);
    let mut rgba = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..length {
        for x in 0..length {
            let along = (x + y) * 255 / (2 * last);
            let mut colour = [along, 255 - along, x * 255 / last];
            for &(cx, cy, radius, disc) in &discs {
                let (dx, dy) = (x - cx, y - cy);
                let squared = dx * dx + dy * dy;
                if squared <= radius * radius {
                    // Darker toward the rim.
                    let lit = 256 - squared * 128 / (radius * radius);
                    colour = disc.map(|c| i32::from(c) * lit / 256);
                    break;
                }
            }
            let amount = 4 + x * 28 / last;
            for channel in colour {
                let noise = rng.below(2 * amount as u32 + 1) as i32 - amount;
                rgba.push((channel + noise).clamp(0, 255) as u8);
            }
            rgba.push(255);
        }
    }
    Source {
        width: side,
        height: side,
        rgba: rgba.into(),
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

/// A picture sampled over a drawing: stage E1.
pub struct Sampled(Samples);

/// A picture sampled over a drawing and adjusted with the neutral image settings: stage E2.
pub struct Picture(Adjusted);

/// What ranking a picture produced, in sums fit to compare two runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranking {
    /// The cells the picture covers.
    pub cells: usize,
    /// The candidates kept, over all the cells.
    pub candidates: usize,
    /// The cost of the best candidate of each cell, added up.
    pub best_cost: f64,
}

/// The Shape stages of a picture laid over a drawing of as many whole cells of `font`, in
/// `shape`, as the picture holds, one at a time, so that the probe can time each of them.
pub struct Stages {
    table: GlyphTable,
    cols: u32,
    rows: u32,
}

impl Stages {
    /// The stages for pictures of the size of `source`.
    pub fn new(source: &Source, font: &Font, shape: CellShape) -> Self {
        let geometry = CellGeometry::of(font, shape);
        Self {
            table: GlyphTable::new(font, shape),
            cols: source.width / geometry.cell_w,
            rows: source.height / geometry.cell_h,
        }
    }

    /// The glyphs of the font.
    pub fn glyph_count(&self) -> usize {
        self.table.infos().len()
    }

    /// The cells of the drawing.
    pub fn cells(&self) -> usize {
        self.cols as usize * self.rows as usize
    }

    /// The pixels in a cell.
    pub fn cell_pixels(&self) -> u32 {
        let (cell_w, cell_h) = self.table.cell_size();
        cell_w * cell_h
    }

    /// Stage E1: `source` laid 1:1 from the top left of the drawing.
    pub fn sample(&self, source: &Source) -> Sampled {
        let (cell_w, cell_h) = self.table.cell_size();
        let area = Area {
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
        };
        Sampled(sample(source, area, self.cols, self.rows, cell_w, cell_h))
    }

    /// Stage E1, and the units the engine charges for it.
    pub fn sample_charged(&self, source: &Source) -> (Sampled, u64) {
        let (cell_w, cell_h) = self.table.cell_size();
        let area = Area {
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
        };
        let (samples, centi) = sample_charged(source, area, self.cols, self.rows, cell_w, cell_h);
        (Sampled(samples), centi.div_ceil(CENTI))
    }

    /// Stage E1 with `source` stretched over the whole drawing, whatever its size, and the
    /// units the engine charges for it.
    pub fn sample_stretched_charged(&self, source: &Source) -> (Sampled, u64) {
        let (cell_w, cell_h) = self.table.cell_size();
        let area = Area {
            x: 0,
            y: 0,
            width: self.cols * cell_w,
            height: self.rows * cell_h,
        };
        let (samples, centi) = sample_charged(source, area, self.cols, self.rows, cell_w, cell_h);
        (Sampled(samples), centi.div_ceil(CENTI))
    }

    /// Stage E2, with the neutral image settings.
    pub fn adjust(&self, sampled: &Sampled) -> Picture {
        Picture(adjust(&sampled.0, &Settings::default()))
    }

    /// Stage E2 with the image settings of `settings`, and the units the engine charges for it.
    pub fn adjust_charged(&self, sampled: &Sampled, settings: &Settings) -> (Picture, u64) {
        let (adjusted, centi) = adjust_charged(&sampled.0, settings);
        (Picture(adjusted), centi.div_ceil(CENTI))
    }

    /// The edge map of a picture, and the units the engine charges for it: the strength of the
    /// edges, added up.
    pub fn edge_map_charged(&self, picture: &Picture) -> (f32, u64) {
        let (cell_w, cell_h) = self.table.cell_size();
        let (map, centi) = edge_map_charged(&picture.0, self.cols * cell_w, self.rows * cell_h);
        (map.iter().sum(), centi.div_ceil(CENTI))
    }

    /// Reading every cell of the picture, nothing more: the cells the picture covers.
    pub fn read_cells(&self, picture: &Picture) -> usize {
        let (cell_w, cell_h) = self.table.cell_size();
        let mut covered = 0;
        for y in 0..self.rows {
            for x in 0..self.cols {
                let cell = CellPixels::of(&picture.0, self.cols, cell_w, cell_h, x, y);
                covered += usize::from(cell.is_some());
            }
        }
        covered
    }

    /// Reading every cell and splitting it into its two tones: the pixels in the second tone,
    /// added up.
    pub fn split_cells(&self, picture: &Picture) -> u32 {
        let (cell_w, cell_h) = self.table.cell_size();
        let mut second_tone = 0;
        for y in 0..self.rows {
            for x in 0..self.cols {
                if let Some(cell) = CellPixels::of(&picture.0, self.cols, cell_w, cell_h, x, y) {
                    second_tone += cell
                        .groups()
                        .bits
                        .iter()
                        .map(|word| word.count_ones())
                        .sum::<u32>();
                }
            }
        }
        second_tone
    }

    /// The preselection alone: the glyphs it keeps for every cell, `keep` each, added up.
    pub fn preselect(
        &self,
        picture: &Picture,
        colours: &Colours,
        texture: u8,
        keep: usize,
    ) -> usize {
        let (cell_w, cell_h) = self.table.cell_size();
        let all: Vec<usize> = (0..self.glyph_count()).collect();
        let mut kept = 0;
        for y in 0..self.rows {
            for x in 0..self.cols {
                if let Some(cell) = CellPixels::of(&picture.0, self.cols, cell_w, cell_h, x, y) {
                    kept += preselect(&cell, &self.table, &all, colours, texture, keep).len();
                }
            }
        }
        kept
    }

    /// The ranking of every cell, each ranking only the `keep` glyphs the preselection keeps
    /// for it, or every glyph with `None`. Cells row by row; `None` where the picture leaves a
    /// cell empty.
    fn rank_cells(
        &self,
        picture: &Picture,
        colours: &Colours,
        texture: u8,
        keep: Option<usize>,
    ) -> Vec<Option<CellRank>> {
        let (cell_w, cell_h) = self.table.cell_size();
        let all: Vec<usize> = (0..self.glyph_count()).collect();
        let mut ranking = Vec::with_capacity(self.cells());
        for y in 0..self.rows {
            for x in 0..self.cols {
                let cell = CellPixels::of(&picture.0, self.cols, cell_w, cell_h, x, y);
                ranking.push(cell.map(|cell| {
                    let chosen;
                    let glyphs: &[usize] = match keep {
                        Some(keep) if keep < all.len() => {
                            chosen = preselect(&cell, &self.table, &all, colours, texture, keep);
                            &chosen
                        }
                        _ => &all,
                    };
                    rank_cell_shape(&cell, &self.table, glyphs, &[], colours, texture)
                }));
            }
        }
        ranking
    }

    /// The preselection and the exact ranking of every cell, as `rank_cells`, summed up.
    pub fn rank(
        &self,
        picture: &Picture,
        colours: &Colours,
        texture: u8,
        keep: Option<usize>,
    ) -> Ranking {
        let mut summary = Ranking {
            cells: 0,
            candidates: 0,
            best_cost: 0.0,
        };
        let ranking = self.rank_cells(picture, colours, texture, keep);
        for rank in ranking.iter().flatten() {
            summary.cells += 1;
            summary.candidates += rank.candidates.len();
            summary.best_cost += rank.candidates.first().map_or(0.0, |c| f64::from(c.cost));
        }
        summary
    }
}

/// The colours `Colours::from_image` draws from pictures adjusted with the neutral image
/// settings: at most `n`, sorted by lightness.
pub fn colours_from_image(pictures: &[&Picture], n: u8) -> Colours {
    colours_from_image_charged(pictures, n).0
}

/// `colours_from_image`, and the units the engine charges for it.
pub fn colours_from_image_charged(pictures: &[&Picture], n: u8) -> (Colours, u64) {
    let frames: Vec<&Adjusted> = pictures.iter().map(|picture| &picture.0).collect();
    let (colours, centi) = Colours::from_image_charged(&frames, n);
    (colours, centi.div_ceil(CENTI))
}

/// The units the engine charges for a cell: `rank::cell_units`.
pub fn cell_units(pixels: u32, glyphs: usize, exact: usize, colours: usize) -> u64 {
    rank::cell_units(pixels, glyphs, exact, colours)
}

/// The library font "VGA 8×16", for the tests that need a real font.
#[cfg(test)]
pub(crate) fn vga_8x16() -> Font {
    asciitect_io::builtin_fonts()
        .iter()
        .find(|font| font.name == "VGA 8×16")
        .expect("the library has VGA 8×16")
        .font
        .clone()
}

/// The Shape ranking of every cell of a drawing over which `source` lies 1:1 from its top left:
/// as many whole cells of `font` in `shape` as the picture holds, neutral image settings, every
/// glyph of the font ranked against `colours` at `texture`. Cells row by row; `None` where the
/// picture leaves a cell empty.
#[cfg(test)]
pub(crate) fn rank_picture(
    source: &Source,
    font: &Font,
    shape: CellShape,
    colours: &Colours,
    texture: u8,
) -> Vec<Option<CellRank>> {
    let stages = Stages::new(source, font, shape);
    let picture = stages.adjust(&stages.sample(source));
    stages.rank_cells(&picture, colours, texture, None)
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
    grid_of(source, font, shape, palette, texture, None)
}

/// `shape_grid`, each cell ranking exactly only the glyphs the preselection keeps at `effort`.
pub fn shape_grid_at(
    source: &Source,
    font: &Font,
    shape: CellShape,
    palette: &[Rgb],
    texture: u8,
    effort: Effort,
) -> Grid {
    grid_of(source, font, shape, palette, texture, effort.glyphs())
}

fn grid_of(
    source: &Source,
    font: &Font,
    shape: CellShape,
    palette: &[Rgb],
    texture: u8,
    keep: Option<usize>,
) -> Grid {
    let stages = Stages::new(source, font, shape);
    let picture = stages.adjust(&stages.sample(source));
    let colours = Colours::drawing(palette);
    let ranking = stages.rank_cells(&picture, &colours, texture, keep);
    let (cols, rows) = (stages.cols, stages.rows);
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
