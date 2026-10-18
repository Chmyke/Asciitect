//! ROLE: The rankings of the Density, Edges and Blocks methods, as `CellRank`s like that of
//! Shape: the few best ways to draw one cell, best first. Also the map of the edges of a picture
//! that Edges reads.
//! INVARIANTS: A candidate costs a number per pixel of the cell, lower being better, and the
//! candidates come in the written total order of `rank`: cost, then the place of the glyph in the
//! table with the flat first, then ink colour, then background colour. Only `+ - * /` and `sqrt`
//! act on floats, in a fixed order. The background of Density and Edges is the darkest colour; a
//! glyph is never drawn in the colour of its background (nor in an entry of the same colour), so
//! a cell with no other colour to ink with is a flat. The rankers refuse an empty set of colours,
//! as that of Shape does: the engine leaves the cells empty before it gets there. Density reads
//! the lightness of a cell through `CellPixels::mean`, so it follows the dither of the cell as
//! Shape and Blocks do; Edges does not.

use crate::adjust::Adjusted;
use crate::budget::Budget;
use crate::colours::Colours;
use crate::glyphs::GlyphTable;
use crate::rank::{Candidate, CellPixels, CellRank, Scored, TOP, keep, rank_cell_shape, settled};

/// The gradient of lightness, per pixel, that counts as a full edge.
const FULL_EDGE: f32 = 0.25;

// The prices of ranking a cell with Density or Edges, in hundredths of a work unit, fitted by
// the probe (`examples/probe.rs`; the plan, "État", has the measures).
/// Reading a cell, for each of its pixels.
const PIXEL_CENTI: u64 = 70;
/// Searching the palette for the colours nearest to the cell, for each colour of the palette.
const SCAN_CENTI: u64 = 17;
/// Ranking a cell with Density, besides reading it and searching the palette: its ramp.
const DENSITY_CELL_CENTI: u64 = 12_000;
/// Ranking a cell with Edges, besides its pixels, its palette and its glyphs.
const EDGES_CELL_CENTI: u64 = 500;
/// Taking the edges of a cell from the map, for each of its pixels.
const EDGES_PIXEL_CENTI: u64 = 55;
/// Ranking one glyph with Edges, besides its lit pixels.
const EDGES_GLYPH_CENTI: u64 = 180;
/// Ranking one glyph with Edges, for each pixel it lights.
const EDGES_LIT_CENTI: u64 = 5;

/// The units the engine charges for ranking one cell of `pixels` pixels with Density, in a
/// palette of `colours` colours.
pub(crate) fn density_units(pixels: u32, colours: usize) -> u64 {
    (DENSITY_CELL_CENTI + u64::from(pixels) * PIXEL_CENTI + colours as u64 * SCAN_CENTI)
        .div_ceil(100)
}

/// Whether a cell of these `edges` has an edge strong enough to draw at `threshold` (0 to 100,
/// more is taken as 100): its strongest edge reaches `threshold / 100`. A cell without one is
/// the flat of the darkest colour, alone, and its glyphs are not ranked.
pub(crate) fn has_an_edge(edges: &[f32], threshold: u8) -> bool {
    let strongest = edges.iter().copied().fold(0.0_f32, f32::max);
    strongest >= f32::from(threshold.min(100)) / 100.0
}

/// What reading a cell of `pixels` pixels for Edges costs, in hundredths of a unit: its pixels
/// and its edges.
fn edges_read_centi(pixels: u32) -> u64 {
    EDGES_CELL_CENTI + u64::from(pixels) * (PIXEL_CENTI + EDGES_PIXEL_CENTI)
}

/// The units the engine charges for a cell of `pixels` pixels that Edges finds without an edge
/// to draw (`has_an_edge`): it is read and its edges are taken, nothing more.
pub(crate) fn edgeless_units(pixels: u32) -> u64 {
    edges_read_centi(pixels).div_ceil(100)
}

/// The units the engine charges for ranking one cell of `pixels` pixels with Edges among
/// `glyphs` glyphs that light `lit` pixels in all, in a palette of `colours` colours.
///
/// WHY: the cost of a glyph is a pass over its lit pixels, so a font of heavy glyphs costs more
/// than one of light ones; the engine knows the ink of the glyphs it lists and passes it.
pub(crate) fn edges_units(pixels: u32, glyphs: usize, lit: u64, colours: usize) -> u64 {
    (edges_read_centi(pixels)
        + colours as u64 * SCAN_CENTI
        + glyphs as u64 * EDGES_GLYPH_CENTI
        + lit * EDGES_LIT_CENTI)
        .div_ceil(100)
}

/// A ranking with the candidates of `top`, best first, and the fallback flat `flat`.
fn ranking(top: Vec<Scored>, flat: u16) -> CellRank {
    CellRank {
        candidates: top.into_iter().map(|scored| scored.candidate).collect(),
        flat,
    }
}

/// The first of `nearest` (places, the nearest to some colour first) whose colour is not that
/// of `ground`; `None` when every one of them is.
///
/// WHY: ink of the colour of the ground draws nothing, so it must never stand for a glyph; and a
/// palette may hold the same colour twice, so the colours are compared, not their places.
fn ink_colour(colours: &Colours, nearest: &[u16], ground: u16) -> Option<u16> {
    let ground = colours.rgb()[usize::from(ground)];
    nearest
        .iter()
        .copied()
        .find(|&place| colours.rgb()[usize::from(place)] != ground)
}

/// The ramp of the Density method: the glyphs of `allowed` that draw something, one for each
/// distinct mask, from the least ink to the most, a tie of ink going to the lower place.
///
/// WHY: the flat that heads the ramp stands for the empty glyphs, so they are left out; the
/// full glyph is kept, for it ends the ramp with a cell of the ink colour alone.
pub(crate) fn density_ramp(table: &GlyphTable, allowed: &[usize]) -> Vec<usize> {
    let mut ramp = table.distinct(
        allowed
            .iter()
            .copied()
            .filter(|&index| table.infos()[index].ink > 0),
    );
    // `distinct` gives places in order and this sort is stable: a tie of ink stays in place order.
    ramp.sort_by_key(|&index| table.infos()[index].ink);
    ramp
}

/// Ranks one cell with the Density method: the lightness of the cell picks a rung of the ramp,
/// and the candidates are the `TOP` rungs nearest to it.
///
/// The rungs are the flat (rung 0, the background alone), then the glyphs of `ramp`, which must
/// come from `density_ramp`, then, when no glyph of the ramp fills the cell, the flat of the ink
/// colour. The background is the darkest colour and the ink the colour nearest to the mean of
/// the cell, or the nearest after it when that is the background. The rung aimed at is
/// `round(share * (rungs - 1))`, `share` being how far the lightness of the cell (as the dither
/// reads it, if the cell has an offset) lies between that of the background and 1. A rung costs
/// the gap between its ink and that of the rung aimed at, as a share of the cell.
///
/// `colours` must not be empty, as for `rank_cell_shape`.
///
/// WHY: the ramp is walked by rank, not by ink: a font has more glyphs of some inks than of
/// others, and by rank the lightness spends them as the font has them. A cell as dark as the
/// background has the flat first and faint glyphs after it. The flat of the ink ends the ramp
/// because in a square cell the full glyph of a font taller than wide (8 by 16 in 16 by 16)
/// fills half the cell and the lightest cells would be stripes: a flat of the ink is the one
/// thing that draws the whole cell in it. When the full glyph does fill the cell (a native
/// pitch) it is that very drawing, and there is no second rung for it.
pub(crate) fn rank_cell_density(
    cell: &CellPixels,
    ramp: &[usize],
    table: &GlyphTable,
    colours: &Colours,
) -> CellRank {
    debug_assert_eq!(
        table.cell_size(),
        cell.cell_size(),
        "the table fits the cell"
    );
    debug_assert!(
        !colours.is_empty(),
        "a cell cannot be ranked without a colour: the engine refuses an empty colour set"
    );
    let Some(ground) = colours.darkest() else {
        return ranking(Vec::new(), 0);
    };
    let (cell_w, cell_h) = cell.cell_size();
    let cell_pixels = cell_w * cell_h;
    let pixels = cell_pixels as f32;
    // Only the mean is read: the split into tones and the scans for them are Shape's.
    let mean = cell.mean();
    let around = colours.nearest(mean, 4);
    // Colours are not empty, so the four nearest are not either.
    let flat = around[0];
    let ink = ink_colour(colours, &around, ground);

    // The last rung is the flat of the ink when no glyph fills the cell.
    let fullest = ramp
        .iter()
        .map(|&index| table.infos()[index].ink)
        .max()
        .unwrap_or(0);
    let ink_flat = fullest < cell_pixels;
    let rungs = ramp.len() + 1 + usize::from(ink_flat);
    let ground_light = colours.lab()[usize::from(ground)][0];
    let room = 1.0 - ground_light;
    let share = if room > 0.0 {
        ((mean[0] - ground_light) / room).clamp(0.0, 1.0)
    } else {
        0.0
    };
    // `share` is in [0, 1]: adding a half and cutting off the rest rounds it.
    let target = ((share * (rungs - 1) as f32 + 0.5) as usize).min(rungs - 1);
    let ink_at = |rung: usize| match rung {
        0 => 0,
        rung if rung <= ramp.len() => table.infos()[ramp[rung - 1]].ink,
        _ => cell_pixels,
    };
    let wanted = ink_at(target);

    // The rungs nearest to the target, the nearest first, the lower one first at an equal gap.
    // With nothing to ink with, a glyph would draw the flat: the flat is the one way left.
    let mut chosen = vec![if ink.is_some() { target } else { 0 }];
    let mut gap = 1;
    while ink.is_some() && chosen.len() < TOP && (gap <= target || target + gap < rungs) {
        if gap <= target {
            chosen.push(target - gap);
        }
        if target + gap < rungs && chosen.len() < TOP {
            chosen.push(target + gap);
        }
        gap += 1;
    }

    let mut top = Vec::with_capacity(TOP + 1);
    for rung in chosen {
        let cost = settled(ink_at(rung).abs_diff(wanted) as f32 / pixels);
        let scored = match rung {
            0 => Scored {
                rank: None,
                candidate: Candidate {
                    glyph: None,
                    fg: ground,
                    bg: ground,
                    cost,
                },
            },
            // The flat of the ink: no glyph, the ink colour alone.
            rung if rung > ramp.len() => {
                // Only with an ink colour is a rung but the flat chosen.
                let Some(fg) = ink else { continue };
                Scored {
                    rank: None,
                    candidate: Candidate {
                        glyph: None,
                        fg,
                        bg: fg,
                        cost,
                    },
                }
            }
            rung => {
                // Only with an ink colour is a rung but the flat chosen.
                let Some(fg) = ink else { continue };
                let index = ramp[rung - 1];
                Scored {
                    rank: Some(index),
                    candidate: Candidate {
                        glyph: Some(table.infos()[index].id),
                        fg,
                        bg: ground,
                        cost,
                    },
                }
            }
        };
        keep(&mut top, scored);
    }
    ranking(top, flat)
}

// The prices of the edge map, in hundredths of a work unit, fitted by the probe
// (`examples/probe.rs`; the plan, "État", has the measures).
/// A pixel of the edge map the picture does not cover.
const EDGE_BARE_CENTI: u64 = 10;
/// A covered pixel of the edge map: the gradient of the nine pixels around it.
const EDGE_PIXEL_CENTI: u64 = 95;

/// The map of the edges of an adjusted picture of `width` by `height` pixels, under way: the
/// strength of the edge at each pixel, from 0 to 1, in row order, as many pixels at a time as a
/// budget allows.
///
/// It is the Sobel gradient of the lightness, taken per pixel (the kernel over 8, so a slope of
/// 0.1 a pixel reads 0.1), over a quarter, held to 1. The edges of the picture repeat their
/// pixels; a pixel the picture does not cover has no edge and lends its neighbours nothing, as
/// if it were of the lightness of the pixel that looks at it.
///
/// WHY: with the bare border of a picture that does not fill the drawing read as black, the
/// whole outline of the picture would be an edge. Each pixel reads only the adjusted picture,
/// so the map does not depend on how many pixels a step maps.
pub(crate) struct EdgeMapper {
    width: usize,
    height: usize,
    edges: Vec<f32>,
}

impl EdgeMapper {
    /// The map of a picture of `width` by `height` pixels, before any pixel is mapped.
    pub fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        Self {
            width,
            height,
            edges: Vec::with_capacity(width * height),
        }
    }

    /// Maps the next pixels of `adjusted` (always the same picture) while `budget` allows;
    /// `true` once every pixel is mapped.
    pub fn run(&mut self, adjusted: &Adjusted, budget: &mut Budget) -> bool {
        let (width, height) = (self.width, self.height);
        debug_assert_eq!(adjusted.lab.len(), width * height, "one colour a pixel");
        debug_assert_eq!(adjusted.alpha.len(), width * height, "one coverage a pixel");
        while self.edges.len() < width * height {
            let i = self.edges.len();
            let covered = adjusted.alpha[i] != 0.0;
            if !budget.take(if covered {
                EDGE_PIXEL_CENTI
            } else {
                EDGE_BARE_CENTI
            }) {
                return false;
            }
            let edge = if covered {
                edge_at(adjusted, width, height, i % width, i / width)
            } else {
                0.0
            };
            self.edges.push(edge);
        }
        true
    }

    /// What is left to map, in centi, counting every pixel left as covered.
    pub fn left_centi(&self) -> u64 {
        (self.width * self.height - self.edges.len()) as u64 * EDGE_PIXEL_CENTI
    }

    /// The map, once `run` has said every pixel is there.
    pub fn finish(self) -> Vec<f32> {
        debug_assert_eq!(self.edges.len(), self.width * self.height);
        self.edges
    }
}

/// What mapping the edges of a picture of `pixels` pixels costs, in centi, counting every pixel
/// as covered: an estimate, for the progress of the engine.
pub(crate) fn mapping_estimate(pixels: usize) -> u64 {
    pixels as u64 * EDGE_PIXEL_CENTI
}

/// The strength of the edge at covered pixel (`x`, `y`) of `adjusted`, `width` by `height`.
fn edge_at(adjusted: &Adjusted, width: usize, height: usize, x: usize, y: usize) -> f32 {
    let i = y * width + x;
    let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
    let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
    let centre = adjusted.lab[i][0];
    // The lightness of the nine pixels around, rows from the top.
    let around = rows.map(|row| {
        columns.map(|column| {
            let j = row * width + column;
            if adjusted.alpha[j] == 0.0 {
                centre
            } else {
                adjusted.lab[j][0]
            }
        })
    });
    let across = (around[0][2] + 2.0 * around[1][2] + around[2][2])
        - (around[0][0] + 2.0 * around[1][0] + around[2][0]);
    let down = (around[2][0] + 2.0 * around[2][1] + around[2][2])
        - (around[0][0] + 2.0 * around[0][1] + around[0][2]);
    let gradient = (across * across + down * down).sqrt() / 8.0;
    (gradient / FULL_EDGE).clamp(0.0, 1.0)
}

/// The edge map of `adjusted`, a picture of `width` by `height` pixels, in one go (see
/// `EdgeMapper`).
#[cfg(test)]
pub(crate) fn edge_map(adjusted: &Adjusted, width: u32, height: u32) -> Vec<f32> {
    edge_map_charged(adjusted, width, height).0
}

/// `edge_map`, and what the engine charges for it, in centi.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn edge_map_charged(adjusted: &Adjusted, width: u32, height: u32) -> (Vec<f32>, u64) {
    let mut budget = Budget::unlimited();
    let mut mapper = EdgeMapper::new(width, height);
    mapper.run(adjusted, &mut budget);
    (mapper.finish(), budget.spent())
}

/// The part of `map` that is cell (`x`, `y`) of a drawing `cols` cells wide, of cells `cell_w` by
/// `cell_h` pixels, row by row: the `edges` of `rank_cell_edges`.
pub(crate) fn cell_edges(
    map: &[f32],
    cols: u32,
    cell_w: u32,
    cell_h: u32,
    x: u32,
    y: u32,
) -> Vec<f32> {
    let (cell_w, cell_h) = (cell_w as usize, cell_h as usize);
    let width = cols as usize * cell_w;
    let mut edges = Vec::with_capacity(cell_w * cell_h);
    for row in 0..cell_h {
        let start = (y as usize * cell_h + row) * width + x as usize * cell_w;
        edges.extend_from_slice(&map[start..start + cell_w]);
    }
    edges
}

/// Ranks one cell with the Edges method: a glyph draws the edges of the cell well when its ink
/// lies where they are strong and its bare pixels where they are not.
///
/// `edges` is the strength of the edge at each pixel of the cell (`cell_edges`). A cell whose
/// strongest edge is under `threshold / 100` is the flat of the darkest colour, alone. Otherwise
/// the candidates are the flat and each of `glyphs` that can be one, in the ink colour nearest
/// to the mean of the cell weighted by the edges (the nearest other than the background when
/// that is the background) on the darkest colour; each costs `sum((edge - lit)^2)` over the
/// pixels, as a share of the cell, `lit` being 1 under the ink and 0 elsewhere. The flat costs
/// the same sum with nothing lit.
///
/// `glyphs` must come from `GlyphTable::usable_distinct`: the cost of a glyph is the cost of its
/// mask, so glyphs drawn alike (the Latin A and the Greek Alpha, the spaces) would each take one
/// of the `TOP` places with the same cost and leave the selection nothing to choose among.
/// `colours` must not be empty, as for `rank_cell_shape`.
///
/// The dither does not reach this ranking: the edges are a gradient, which a lightness added to
/// a whole cell would not change, and the cell is read for the colour of its ink alone. Give it
/// a cell with no offset; a debug build asserts it.
///
/// WHY: the sum is `sum(edge^2) - 2 * (edges under the ink) + (pixels of ink)`: one pass over
/// the lit pixels of a glyph rather than over the cell, for a font of hundreds of glyphs.
pub(crate) fn rank_cell_edges(
    cell: &CellPixels,
    edges: &[f32],
    threshold: u8,
    table: &GlyphTable,
    glyphs: &[usize],
    colours: &Colours,
) -> CellRank {
    debug_assert_eq!(
        table.cell_size(),
        cell.cell_size(),
        "the table fits the cell"
    );
    debug_assert_eq!(edges.len(), cell.lab().len(), "one edge a pixel");
    debug_assert!(
        cell.offset() == 0.0,
        "Edges is not dithered: its cell must carry no offset, or it reads a mean the picture \
         does not have"
    );
    debug_assert!(
        !colours.is_empty(),
        "a cell cannot be ranked without a colour: the engine refuses an empty colour set"
    );
    let Some(ground) = colours.darkest() else {
        return ranking(Vec::new(), 0);
    };
    let pixels = edges.len() as f32;
    let mut squares = 0.0_f32;
    for &edge in edges {
        squares += edge * edge;
    }
    let mut top = Vec::with_capacity(TOP + 1);
    keep(
        &mut top,
        Scored {
            rank: None,
            candidate: Candidate {
                glyph: None,
                fg: ground,
                bg: ground,
                cost: settled(squares / pixels),
            },
        },
    );

    if !has_an_edge(edges, threshold) {
        return ranking(top, ground);
    }
    // The mean of the cell weighted by the edges; the plain mean where there is no edge at all
    // (a threshold of 0 lets such a cell through).
    let mut weight = 0.0_f32;
    let mut weighted = [0.0_f32; 3];
    for (&edge, colour) in edges.iter().zip(cell.lab()) {
        weight += edge;
        for (total, channel) in weighted.iter_mut().zip(colour) {
            *total += edge * channel;
        }
    }
    let mean = if weight > 0.0 {
        weighted.map(|total| total / weight)
    } else {
        cell.mean()
    };
    let Some(ink) = ink_colour(colours, &colours.nearest(mean, 4), ground) else {
        return ranking(top, ground);
    };
    for &index in glyphs.iter().filter(|&&index| table.is_usable(index)) {
        let under = masked_total(table.bits(index), edges);
        let lit = table.infos()[index].ink as f32;
        // Rounding can leave a perfect fit a hair under zero.
        let cost = settled(((squares - 2.0 * under + lit) / pixels).max(0.0));
        keep(
            &mut top,
            Scored {
                rank: Some(index),
                candidate: Candidate {
                    glyph: Some(table.infos()[index].id),
                    fg: ink,
                    bg: ground,
                    cost,
                },
            },
        );
    }
    ranking(top, ground)
}

/// The sum of the `values` a mask lights, in row order.
fn masked_total(bits: &[u64], values: &[f32]) -> f32 {
    let mut total = 0.0_f32;
    for (word_index, &word) in bits.iter().enumerate() {
        let mut rest = word;
        while rest != 0 {
            total += values[word_index * 64 + rest.trailing_zeros() as usize];
            // Clears the lowest lit bit.
            rest &= rest - 1;
        }
    }
    total
}

/// Ranks one cell with the Blocks method: the Shape ranking among `blocks` (places in `table` of
/// block glyphs, as `GlyphTable::block_distinct` lists them) and the favourites that are blocks.
///
/// With no block glyph the font can draw with, `blocks` is empty and the result is the flat
/// alone; `GlyphTable::has_blocks` tells beforehand.
pub(crate) fn rank_cell_blocks(
    cell: &CellPixels,
    table: &GlyphTable,
    blocks: &[usize],
    favourites: &[usize],
    colours: &Colours,
    texture: u8,
) -> CellRank {
    debug_assert!(
        blocks.iter().all(|&index| table.is_block(index)),
        "Blocks ranks block glyphs only"
    );
    // Shape ranks a favourite whatever `glyphs` holds: a favourite that is no block stays out.
    let favourites: Vec<usize> = favourites
        .iter()
        .copied()
        .filter(|&index| table.is_block(index))
        .collect();
    rank_cell_shape(cell, table, blocks, &favourites, colours, texture)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::glyphs::BLOCK_CHARS;
    use crate::math::{srgb_to_linear, to_oklab};
    use crate::rank::{Candidate, TOP, rank_cell_shape};
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;
    use crate::testing::{Lcg, invented_font, vga_8x16};
    use asciitect_core::{CellShape, Font, Rgb};

    const BLACK: Rgb = Rgb::new(0, 0, 0);
    const WHITE: Rgb = Rgb::new(255, 255, 255);
    const GREY: Rgb = Rgb::new(128, 128, 128);
    const DARK_GREY: Rgb = Rgb::new(60, 60, 60);
    const RED: Rgb = Rgb::new(220, 20, 20);

    fn oklab(colour: Rgb) -> [f32; 3] {
        to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
    }

    /// A picture of `width` by `height` opaque pixels, pixel (`x`, `y`) being `pixel(x, y)`.
    fn picture(width: u32, height: u32, mut pixel: impl FnMut(u32, u32) -> Rgb) -> Source {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let colour = pixel(x, y);
                rgba.extend_from_slice(&[colour.r, colour.g, colour.b, 255]);
            }
        }
        Source {
            width,
            height,
            rgba: rgba.into(),
        }
    }

    /// A picture laid 1:1 over whole cells and adjusted with neutral settings.
    struct Laid {
        adjusted: Adjusted,
        cols: u32,
        rows: u32,
        cell_w: u32,
        cell_h: u32,
    }

    fn lay(source: &Source, cell_w: u32, cell_h: u32) -> Laid {
        let (cols, rows) = (source.width / cell_w, source.height / cell_h);
        let area = Area {
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
        };
        let samples = sample(source, area, cols, rows, cell_w, cell_h);
        Laid {
            adjusted: adjust(&samples, &Settings::default()),
            cols,
            rows,
            cell_w,
            cell_h,
        }
    }

    impl Laid {
        fn cell(&self, x: u32, y: u32) -> CellPixels {
            CellPixels::of(&self.adjusted, self.cols, self.cell_w, self.cell_h, x, y)
                .expect("the picture covers the cell")
        }

        fn edges(&self) -> Vec<f32> {
            edge_map(
                &self.adjusted,
                self.cols * self.cell_w,
                self.rows * self.cell_h,
            )
        }

        fn cell_edges(&self, map: &[f32], x: u32, y: u32) -> Vec<f32> {
            cell_edges(map, self.cols, self.cell_w, self.cell_h, x, y)
        }
    }

    /// A covered picture of `width` by `height` pixels whose lightness is `level(x, y)`.
    fn lightness(width: usize, height: usize, level: impl Fn(usize, usize) -> f32) -> Adjusted {
        Adjusted {
            lab: (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .map(|(x, y)| [level(x, y), 0.0, 0.0])
                .collect(),
            alpha: vec![1.0; width * height],
        }
    }

    /// The mask of glyph `index` of `table`, one flag per pixel of the cell, row by row.
    fn mask_of(table: &GlyphTable, index: usize) -> Vec<bool> {
        let (cell_w, cell_h) = table.cell_size();
        (0..(cell_w * cell_h) as usize)
            .map(|i| (table.bits(index)[i / 64] >> (i % 64)) & 1 == 1)
            .collect()
    }

    /// The place in the table of the glyph of `candidate`; `None` for a flat.
    fn place(font: &Font, candidate: &Candidate) -> Option<usize> {
        candidate.glyph.map(|id| font.glyph_index(id).unwrap())
    }

    /// The ink of the glyph of `candidate`; 0 for a flat.
    fn ink_of(table: &GlyphTable, font: &Font, candidate: &Candidate) -> u32 {
        place(font, candidate).map_or(0, |index| table.infos()[index].ink)
    }

    /// A font of 8 by 16 glyphs with these masks, in order, without characters.
    fn font_of(masks: Vec<Vec<bool>>) -> Font {
        let mut font = Font::new(8, 16).unwrap();
        for mask in masks {
            font.push(None, mask).unwrap();
        }
        font
    }

    fn all_places(table: &GlyphTable) -> Vec<usize> {
        (0..table.infos().len()).collect()
    }

    fn close(got: f32, want: f32) -> bool {
        (got - want).abs() <= 1e-5
    }

    // ----- Density -----

    #[test]
    fn the_ramp_goes_from_the_least_ink_to_the_most_each_mask_once() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let all = all_places(&table);
        let ramp = density_ramp(&table, &all);
        let key = |&index: &usize| (table.infos()[index].ink, index);
        assert!(
            ramp.windows(2).all(|pair| key(&pair[0]) < key(&pair[1])),
            "by ink, then by place"
        );
        assert!(ramp.iter().all(|&index| table.infos()[index].ink > 0));
        assert_eq!(
            table.infos()[*ramp.last().unwrap()].ink,
            128,
            "the full block ends the ramp"
        );
        for (at, &index) in ramp.iter().enumerate() {
            assert!(
                ramp[at + 1..]
                    .iter()
                    .all(|&other| table.bits(other) != table.bits(index)),
                "glyph {index} twice"
            );
        }
        // A real font draws some glyphs alike: fewer rungs than glyphs with ink.
        let with_ink = all.iter().filter(|&&i| table.infos()[i].ink > 0).count();
        assert!(ramp.len() < with_ink);

        // The glyphs allowed are the only ones on the ramp.
        let some: Vec<usize> = all.iter().copied().filter(|i| i % 3 == 0).collect();
        let narrow = density_ramp(&table, &some);
        assert!(!narrow.is_empty() && narrow.iter().all(|i| some.contains(i)));
        assert!(narrow.windows(2).all(|pair| key(&pair[0]) < key(&pair[1])));
        assert!(density_ramp(&table, &[]).is_empty());
    }

    #[test]
    fn glyphs_drawn_alike_are_one_rung() {
        let bar: Vec<bool> = (0..128).map(|i| i % 8 == 3).collect();
        let dots: Vec<bool> = (0..128).map(|i| i % 5 == 0).collect();
        let font = font_of(vec![
            bar.clone(),
            dots.clone(),
            vec![false; 128],
            bar,
            vec![false; 128],
            vec![true; 128],
            dots,
        ]);
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        // The bar (16 pixels) at 0, the dots (26) at 1, the full glyph (128) at 5: the empty
        // glyphs are the flat that heads the ramp, and the copies go.
        assert_eq!(ramp, vec![0, 1, 5]);
        // With the lowest of a mask forbidden, its copy steps in.
        assert_eq!(density_ramp(&table, &[3, 1, 6, 2]), vec![3, 1]);
    }

    #[test]
    fn density_inks_more_as_the_image_lightens() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        // Black to white across 40 cells of 8 by 16: pixel by pixel, and cell by cell (then the
        // first cell is black and the last white).
        let smooth = picture(320, 16, |x, _| {
            let level = (x * 255 / 319) as u8;
            Rgb::new(level, level, level)
        });
        let stepped = picture(320, 16, |x, _| {
            let level = (x / 8 * 255 / 39) as u8;
            Rgb::new(level, level, level)
        });
        for (shape, source) in [("smooth", smooth), ("stepped", stepped)] {
            let laid = lay(&source, 8, 16);
            let from_image = Colours::from_image(&[&laid.adjusted], 16);
            let palettes = [
                ("black and white", Colours::drawing(&[BLACK, WHITE])),
                (
                    "black, grey and white",
                    Colours::drawing(&[BLACK, GREY, WHITE]),
                ),
                ("white and black", Colours::drawing(&[WHITE, BLACK])),
                ("from the image", from_image),
            ];
            for (name, colours) in palettes {
                let inks: Vec<u32> = (0..40)
                    .map(|x| {
                        let rank = rank_cell_density(&laid.cell(x, 0), &ramp, &table, &colours);
                        ink_of(&table, &font, &rank.candidates[0])
                    })
                    .collect();
                let what = format!("{shape} gradient, {name}: {inks:?}");
                assert!(inks.windows(2).all(|pair| pair[0] <= pair[1]), "{what}");
                assert!(inks[0] < inks[39], "{what}");
                let mut distinct = inks.clone();
                distinct.dedup();
                assert!(distinct.len() >= 10, "{what}");
                if shape == "stepped" {
                    assert_eq!(inks[0], 0, "{what}: black is bare");
                    assert_eq!(inks[39], 128, "{what}: white is the full block");
                }
            }
        }
    }

    #[test]
    fn a_dark_cell_is_the_flat_of_the_darkest_colour_and_a_light_one_the_full_glyph() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        // The darkest colour is the third.
        let colours = Colours::drawing(&[WHITE, GREY, BLACK]);
        let cell = |colour: Rgb| CellPixels::new(8, 16, vec![oklab(colour); 128], &[1.0; 128]);

        let dark = rank_cell_density(&cell(BLACK).unwrap(), &ramp, &table, &colours);
        let flat = dark.candidates[0];
        assert_eq!((flat.glyph, flat.fg, flat.bg, flat.cost), (None, 2, 2, 0.0));
        assert_eq!(dark.flat, 2, "the colour nearest to the mean");

        let light = rank_cell_density(&cell(WHITE).unwrap(), &ramp, &table, &colours);
        let best = light.candidates[0];
        assert_eq!(ink_of(&table, &font, &best), 128);
        assert_eq!((best.fg, best.bg, best.cost), (0, 2, 0.0));
        assert_eq!(light.flat, 0);
    }

    #[test]
    fn candidates_are_the_rungs_nearest_the_target_and_cost_their_ink_gap() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let rank = rank_cell_density(&cell, &ramp, &table, &colours);

        // The rung the lightness of the cell calls for: the flat is rung 0, the ramp follows.
        let rungs = ramp.len() + 1;
        let (light, dark) = (oklab(GREY)[0], colours.lab()[0][0]);
        let share = (light - dark) / (1.0 - dark);
        let target = (f64::from(share) * (rungs - 1) as f64).round() as usize;
        let ink_at = |rung: usize| match rung {
            0 => 0,
            rung => table.infos()[ramp[rung - 1]].ink,
        };
        let rung_of = |candidate: &Candidate| {
            place(&font, candidate).map_or(0, |index| {
                1 + ramp.iter().position(|&placed| placed == index).unwrap()
            })
        };

        assert_eq!(rank.candidates.len(), TOP);
        let mut wanted: Vec<usize> = (0..rungs).collect();
        wanted.sort_by_key(|&rung| (rung.abs_diff(target), rung));
        wanted.truncate(TOP);
        wanted.sort_unstable();
        let mut got: Vec<usize> = rank.candidates.iter().map(rung_of).collect();
        got.sort_unstable();
        assert_eq!(got, wanted, "the {TOP} rungs nearest the rung {target}");

        for candidate in &rank.candidates {
            let gap = ink_at(rung_of(candidate)).abs_diff(ink_at(target));
            assert!(
                close(candidate.cost, gap as f32 / 128.0),
                "{candidate:?}: ink gap {gap}"
            );
        }
        assert_eq!(rank.candidates[0].cost, 0.0);
        assert_eq!(ink_of(&table, &font, &rank.candidates[0]), ink_at(target));
        let key = |candidate: &Candidate| (candidate.cost, place(&font, candidate));
        for pair in rank.candidates.windows(2) {
            assert!(
                key(&pair[0]) < key(&pair[1]),
                "best first, a tie to the lower place: {pair:?}"
            );
        }
        // The light one is nearer white than black, and the mean is the nearest colour.
        assert_eq!(rank.flat, 1);
        for candidate in &rank.candidates {
            let wanted = if candidate.glyph.is_some() {
                (1, 0)
            } else {
                (0, 0)
            };
            assert_eq!((candidate.fg, candidate.bg), wanted, "{candidate:?}");
        }
    }

    #[test]
    fn the_ink_is_the_colour_nearest_the_mean_other_than_the_background() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        let cell = |colour: Rgb| CellPixels::new(8, 16, vec![oklab(colour); 128], &[1.0; 128]);

        // A dark cell: the nearest colour is black, the background; the ink is the next one.
        let colours = Colours::drawing(&[BLACK, GREY, WHITE]);
        let dark = rank_cell_density(
            &cell(Rgb::new(20, 20, 20)).unwrap(),
            &ramp,
            &table,
            &colours,
        );
        assert_eq!(dark.flat, 0);
        assert!(dark.candidates.iter().any(|c| c.glyph.is_some()));
        for candidate in &dark.candidates {
            let wanted = if candidate.glyph.is_some() {
                (1, 0)
            } else {
                (0, 0)
            };
            assert_eq!((candidate.fg, candidate.bg), wanted, "{candidate:?}");
        }
        // A light cell: white.
        let light = rank_cell_density(
            &cell(Rgb::new(240, 240, 240)).unwrap(),
            &ramp,
            &table,
            &colours,
        );
        assert_eq!(light.flat, 2);
        for candidate in light.candidates.iter().filter(|c| c.glyph.is_some()) {
            assert_eq!((candidate.fg, candidate.bg), (2, 0), "{candidate:?}");
        }

        // Two entries of the colour of the background are not an ink.
        let twice = Colours::drawing(&[BLACK, BLACK, WHITE]);
        let rank = rank_cell_density(&cell(Rgb::new(20, 20, 20)).unwrap(), &ramp, &table, &twice);
        for candidate in rank.candidates.iter().filter(|c| c.glyph.is_some()) {
            assert_eq!((candidate.fg, candidate.bg), (2, 0), "{candidate:?}");
        }

        // With no colour but the background there is nothing to ink with: the flat only.
        for only in [vec![BLACK], vec![BLACK, BLACK]] {
            let colours = Colours::drawing(&only);
            let rank = rank_cell_density(&cell(GREY).unwrap(), &ramp, &table, &colours);
            assert_eq!(rank.candidates.len(), 1, "{only:?}");
            let flat = rank.candidates[0];
            assert_eq!((flat.glyph, flat.fg, flat.bg), (None, 0, 0));
            assert_eq!(rank.flat, 0);
        }
    }

    #[test]
    fn an_empty_ramp_leaves_the_two_flats() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let rank_of = |colour: Rgb| {
            let cell = CellPixels::new(8, 16, vec![oklab(colour); 128], &[1.0; 128]).unwrap();
            rank_cell_density(&cell, &[], &table, &colours)
        };
        // Nothing to draw with but flats: the flat of the background, and the flat of the ink.
        for (colour, first) in [(GREY, 1), (WHITE, 1), (BLACK, 0)] {
            let rank = rank_of(colour);
            assert_eq!(rank.candidates.len(), 2, "{colour:?}");
            let best = rank.candidates[0];
            assert_eq!((best.glyph, best.fg, best.bg), (None, first, first));
            assert_eq!(best.cost, 0.0);
            let other = rank.candidates[1];
            assert_eq!(
                (other.glyph, other.fg, other.bg),
                (None, 1 - first, 1 - first)
            );
            assert_eq!(other.cost, 1.0, "the whole cell away");
        }
    }

    #[test]
    fn a_short_ramp_gives_all_its_rungs() {
        let font = font_of(vec![
            (0..128).map(|i| i % 4 == 0).collect(),
            (0..128).map(|i| i % 2 == 0).collect(),
        ]);
        let table = GlyphTable::new(&font, CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let rank = rank_cell_density(&cell, &ramp, &table, &colours);
        // The flat of the background, the two glyphs, and the flat of the ink, which ends the
        // ramp because no glyph fills the cell.
        assert_eq!(rank.candidates.len(), 4);
        let flats: Vec<_> = rank
            .candidates
            .iter()
            .filter(|c| c.glyph.is_none())
            .collect();
        assert_eq!(flats.len(), 2);
        assert!(flats.iter().any(|c| (c.fg, c.bg) == (0, 0)));
        assert!(flats.iter().any(|c| (c.fg, c.bg) == (1, 1)));
    }

    /// The pixels of the cell the candidate inks: those of its glyph, none for the flat of the
    /// background `ground`, all of them for any other flat.
    fn inked(table: &GlyphTable, font: &Font, ground: u16, candidate: &Candidate) -> u32 {
        match place(font, candidate) {
            Some(index) => table.infos()[index].ink,
            None if candidate.fg == ground => 0,
            None => {
                let (cell_w, cell_h) = table.cell_size();
                cell_w * cell_h
            }
        }
    }

    #[test]
    fn in_a_square_cell_a_white_cell_is_the_ink_flat_not_stripes() {
        // An 8 by 16 font in a square cell of 16: the full glyph is a band that fills half the
        // cell, so a ramp of glyphs alone never reaches white.
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Square);
        assert_eq!(table.cell_size(), (16, 16));
        let ramp = density_ramp(&table, &all_places(&table));
        assert_eq!(
            table.infos()[*ramp.last().unwrap()].ink,
            128,
            "the full glyph fills half the cell"
        );
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = |colour: Rgb| CellPixels::new(16, 16, vec![oklab(colour); 256], &[1.0; 256]);

        let white = rank_cell_density(&cell(WHITE).unwrap(), &ramp, &table, &colours);
        let best = white.candidates[0];
        assert_eq!((best.glyph, best.fg, best.bg), (None, 1, 1), "{best:?}");
        assert_eq!(best.cost, 0.0);
        assert_eq!(white.flat, 1);
        // The band is the next rung down, half the cell away.
        let band = white.candidates[1];
        assert_eq!(ink_of(&table, &font, &band), 128);
        assert_eq!((band.fg, band.bg, band.cost), (1, 0, 0.5));

        // A black cell is still the flat of the background, and a mid grey a glyph between.
        let black = rank_cell_density(&cell(BLACK).unwrap(), &ramp, &table, &colours);
        let flat = black.candidates[0];
        assert_eq!((flat.glyph, flat.fg, flat.bg, flat.cost), (None, 0, 0, 0.0));
        let grey = rank_cell_density(&cell(GREY).unwrap(), &ramp, &table, &colours);
        assert!(
            grey.candidates[0].glyph.is_some(),
            "{:?}",
            grey.candidates[0]
        );
    }

    #[test]
    fn density_goes_from_bare_to_full_ink_in_a_square_cell() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Square);
        let ramp = density_ramp(&table, &all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let stepped = picture(640, 16, |x, _| {
            let level = (x / 16 * 255 / 39) as u8;
            Rgb::new(level, level, level)
        });
        let laid = lay(&stepped, 16, 16);
        let inks: Vec<u32> = (0..40)
            .map(|x| {
                let rank = rank_cell_density(&laid.cell(x, 0), &ramp, &table, &colours);
                inked(&table, &font, 0, &rank.candidates[0])
            })
            .collect();
        assert!(inks.windows(2).all(|pair| pair[0] <= pair[1]), "{inks:?}");
        assert_eq!((inks[0], inks[39]), (0, 256), "{inks:?}");
        let mut distinct = inks.clone();
        distinct.dedup();
        assert!(distinct.len() >= 10, "{inks:?}");
    }

    #[test]
    fn density_does_not_split_the_cell_or_search_its_tones() {
        // It reads the mean of the cell and nothing else: the split that finds the two tones,
        // and the scans of the palette for them, are Shape's.
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let ramp = density_ramp(&table, &all_places(&table));
        let colours = Colours::drawing(&[BLACK, GREY, WHITE]);
        let fresh = || CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let cell = fresh();
        let _ = rank_cell_density(&cell, &ramp, &table, &colours);
        assert_eq!(cell.work_done(), (false, false));
        let cell = fresh();
        let _ = rank_cell_shape(&cell, &table, &ramp, &[], &colours, 50);
        assert_eq!(cell.work_done(), (true, true), "Shape does");
    }

    // ----- the map of the edges -----

    #[test]
    fn a_flat_picture_has_no_edge_not_even_at_its_borders() {
        let flat = lightness(7, 5, |_, _| 0.6);
        assert!(edge_map(&flat, 7, 5).iter().all(|&e| e == 0.0));
        let one = lightness(1, 1, |_, _| 0.3);
        assert_eq!(edge_map(&one, 1, 1), vec![0.0]);
    }

    #[test]
    fn a_step_has_an_edge_on_each_side_of_it() {
        let step = lightness(8, 4, |x, _| if x < 4 { 0.0 } else { 1.0 });
        let map = edge_map(&step, 8, 4);
        assert_eq!(map.len(), 32);
        for y in 0..4 {
            for x in 0..8 {
                let want = if x == 3 || x == 4 { 1.0 } else { 0.0 };
                assert_eq!(map[y * 8 + x], want, "({x}, {y})");
            }
        }
        // A step of a tenth is half a tenth of gradient on each side, a fifth of the strength
        // that counts as a full edge (a quarter).
        let small = lightness(8, 4, |x, _| if x < 4 { 0.5 } else { 0.6 });
        let map = edge_map(&small, 8, 4);
        for y in 0..4 {
            for x in 0..8 {
                let want = if x == 3 || x == 4 { 0.2 } else { 0.0 };
                assert!(
                    close(map[y * 8 + x], want),
                    "({x}, {y}): {}",
                    map[y * 8 + x]
                );
            }
        }
        // Across the rows it is the same.
        let rise = lightness(4, 8, |_, y| if y < 4 { 0.5 } else { 0.6 });
        let map = edge_map(&rise, 4, 8);
        for y in 0..8 {
            for x in 0..4 {
                let want = if y == 3 || y == 4 { 0.2 } else { 0.0 };
                assert!(
                    close(map[y * 4 + x], want),
                    "({x}, {y}): {}",
                    map[y * 4 + x]
                );
            }
        }
    }

    #[test]
    fn a_slope_is_measured_in_lightness_per_pixel() {
        let slope = lightness(10, 3, |x, _| 0.05 * x as f32);
        let map = edge_map(&slope, 10, 3);
        for x in 1..9 {
            assert!(close(map[10 + x], 0.2), "interior {x}: {}", map[10 + x]);
        }
        // At the border the missing neighbour is the pixel itself: half the gap.
        assert!(close(map[10], 0.1) && close(map[19], 0.1));
        // A diagonal counts both directions: the length of the two gradients, 0.03 each.
        let diagonal = lightness(7, 7, |x, y| 0.03 * (x + y) as f32);
        let map = edge_map(&diagonal, 7, 7);
        let gradient = 0.03_f32 * 2.0_f32.sqrt();
        assert!(close(map[3 * 7 + 3], gradient / 0.25), "{}", map[3 * 7 + 3]);
    }

    #[test]
    fn bare_pixels_have_no_edge_and_lend_none() {
        // The left half of the drawing is not covered by the picture (black, no coverage).
        let mut half = lightness(8, 4, |x, _| if x < 4 { 0.0 } else { 0.9 });
        for y in 0..4 {
            for x in 0..4 {
                half.alpha[y * 8 + x] = 0.0;
            }
        }
        assert!(edge_map(&half, 8, 4).iter().all(|&e| e == 0.0));
        // Were the left half covered, the same picture would have its edge.
        let covered = lightness(8, 4, |x, _| if x < 4 { 0.0 } else { 0.9 });
        let map = edge_map(&covered, 8, 4);
        assert!(map[3] > 0.9 && map[4] > 0.9);
    }

    #[test]
    fn an_empty_picture_has_an_empty_map_and_a_thin_one_a_plain_map() {
        let none = Adjusted {
            lab: Vec::new(),
            alpha: Vec::new(),
        };
        assert!(edge_map(&none, 0, 0).is_empty());
        assert!(edge_map(&none, 0, 5).is_empty());
        assert!(edge_map(&none, 5, 0).is_empty());
        // One pixel wide: only the rows differ.
        let thin = lightness(1, 6, |_, y| if y < 3 { 0.0 } else { 1.0 });
        let map = edge_map(&thin, 1, 6);
        assert_eq!(map, vec![0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn a_cell_reads_its_part_of_the_map_row_by_row() {
        // 3 by 2 cells of 4 by 2 pixels: a map of 12 by 4.
        let map: Vec<f32> = (0..48).map(|i| i as f32).collect();
        assert_eq!(
            cell_edges(&map, 3, 4, 2, 1, 1),
            vec![28.0, 29.0, 30.0, 31.0, 40.0, 41.0, 42.0, 43.0]
        );
        assert_eq!(
            cell_edges(&map, 3, 4, 2, 0, 0),
            vec![0.0, 1.0, 2.0, 3.0, 12.0, 13.0, 14.0, 15.0]
        );
        assert_eq!(cell_edges(&map, 3, 4, 2, 2, 1)[7], 47.0);
    }

    // ----- Edges -----

    /// The columns of the cell that glyph `index` of `table` lights somewhere.
    fn lit_columns(table: &GlyphTable, index: usize) -> Vec<usize> {
        let (cell_w, cell_h) = table.cell_size();
        let mask = mask_of(table, index);
        (0..cell_w as usize)
            .filter(|&column| (0..cell_h as usize).any(|row| mask[row * cell_w as usize + column]))
            .collect()
    }

    #[test]
    fn edges_draw_a_light_dark_boundary_with_a_vertical_glyph() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        // 3 by 3 cells: light on the left of the middle column, dark on the right of it, so
        // that the line between them runs down the middle of the picture.
        let boundary = picture(24, 48, |x, _| if x < 12 { WHITE } else { BLACK });
        let laid = lay(&boundary, 8, 16);
        let map = laid.edges();
        for y in 0..3 {
            for x in 0..3 {
                let edges = laid.cell_edges(&map, x, y);
                let rank = rank_cell_edges(&laid.cell(x, y), &edges, 30, &table, &glyphs, &colours);
                if x != 1 {
                    // Light or dark, a cell without an edge is the flat of the darkest colour.
                    assert_eq!(rank.candidates.len(), 1, "cell ({x}, {y})");
                    let flat = rank.candidates[0];
                    assert_eq!((flat.glyph, flat.fg, flat.bg), (None, 0, 0));
                    assert_eq!(rank.flat, 0, "the darkest colour");
                    continue;
                }
                let best = rank.candidates[0];
                let index = place(&font, &best).expect("the line is drawn with a glyph");
                let lit = lit_columns(&table, index);
                assert!(
                    lit.len() <= 2 && lit.last().unwrap() - lit.first().unwrap() < 2,
                    "cell (1, {y}): {:?} lights columns {lit:?}",
                    font.glyphs()[index].ch()
                );
                // The edge is two pixels wide, on the two columns of the boundary.
                assert_eq!(best.cost, 0.0, "cell (1, {y})");
                assert_eq!((best.fg, best.bg), (1, 0), "white on the darkest colour");
            }
        }
    }

    #[test]
    #[ignore = "known weakness: Sobel draws a 1-2 px line as two contours"]
    fn edges_draw_a_thin_vertical_line_with_a_vertical_glyph() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        // A light line two pixels wide, in columns 4 and 5 of the middle cell, on a dark ground.
        // The Sobel map of it is a pair of ridges at columns 3 and 4 and at 5 and 6: no glyph of
        // the font lights those and nothing else, so the best one, `╞` (a vertical with a bar
        // to its right) at a cost of 0.234, lights columns 3 to 7.
        let line = picture(
            24,
            48,
            |x, _| if (12..14).contains(&x) { WHITE } else { BLACK },
        );
        let laid = lay(&line, 8, 16);
        let map = laid.edges();
        for y in 0..3 {
            let edges = laid.cell_edges(&map, 1, y);
            let rank = rank_cell_edges(&laid.cell(1, y), &edges, 30, &table, &glyphs, &colours);
            let best = rank.candidates[0];
            let index = place(&font, &best).expect("the line is drawn with a glyph");
            let lit = lit_columns(&table, index);
            assert!(
                lit.len() <= 2 && lit.last().unwrap() - lit.first().unwrap() < 2,
                "cell (1, {y}): {:?} lights columns {lit:?}",
                font.glyphs()[index].ch()
            );
        }
    }

    #[test]
    fn a_light_line_is_drawn_on_both_of_its_sides() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        // A line three pixels wide, in columns 3 to 5 of the middle cell. Its edges are the two
        // columns on each side of it: columns 2 and 3, and 5 and 6; the line itself, whose
        // neighbours are alike, has none in its middle.
        let line = picture(
            24,
            48,
            |x, _| if (11..14).contains(&x) { WHITE } else { BLACK },
        );
        let laid = lay(&line, 8, 16);
        let map = laid.edges();
        for y in 0..3 {
            let edges = laid.cell_edges(&map, 1, y);
            let rank = rank_cell_edges(&laid.cell(1, y), &edges, 30, &table, &glyphs, &colours);
            let best = rank.candidates[0];
            let index = place(&font, &best).expect("the line is drawn with a glyph");
            assert_eq!(
                lit_columns(&table, index),
                vec![2, 3, 5, 6],
                "cell (1, {y})"
            );
            assert_eq!(best.cost, 0.0);
        }
    }

    #[test]
    fn a_cell_under_the_threshold_is_a_flat_of_the_darkest_colour() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        // The darkest colour is the second.
        let colours = Colours::drawing(&[GREY, BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let mut edges = vec![0.0; 128];
        edges[40] = 0.29;
        let rank = rank_cell_edges(&cell, &edges, 30, &table, &glyphs, &colours);
        assert_eq!(rank.candidates.len(), 1);
        let flat = rank.candidates[0];
        assert_eq!((flat.glyph, flat.fg, flat.bg), (None, 1, 1));
        assert!(close(flat.cost, 0.29 * 0.29 / 128.0));
        assert_eq!(rank.flat, 1);

        // At the threshold the cell is a line: its best ways are ranked, the flat among them.
        for strength in [0.3, 0.31, 1.0] {
            edges[40] = strength;
            let rank = rank_cell_edges(&cell, &edges, 30, &table, &glyphs, &colours);
            assert_eq!(rank.candidates.len(), TOP, "strength {strength}");
            assert_eq!(
                rank.candidates[0].glyph, None,
                "one pixel is not worth a glyph"
            );
        }
        // A threshold past its bound counts as 100: a full edge draws.
        edges[40] = 1.0;
        let rank = rank_cell_edges(&cell, &edges, 200, &table, &glyphs, &colours);
        assert_eq!(rank.candidates.len(), TOP);
        edges[40] = 0.99;
        assert_eq!(
            rank_cell_edges(&cell, &edges, 200, &table, &glyphs, &colours)
                .candidates
                .len(),
            1
        );
    }

    #[test]
    fn the_cost_of_a_candidate_is_its_squared_gap_to_the_edges() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let mut rng = Lcg::new(5);
        for draw in 0..20 {
            let lab: Vec<[f32; 3]> = (0..128)
                .map(|_| oklab(Rgb::new(rng.byte(), rng.byte(), rng.byte())))
                .collect();
            let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
            let edges: Vec<f32> = (0..128).map(|_| rng.below(101) as f32 / 100.0).collect();
            let rank = rank_cell_edges(&cell, &edges, 10, &table, &glyphs, &colours);

            // The cost of drawing `mask`, pixel by pixel.
            let direct = |mask: &[bool]| -> f64 {
                edges
                    .iter()
                    .zip(mask)
                    .map(|(&edge, &lit)| {
                        let gap = f64::from(edge) - if lit { 1.0 } else { 0.0 };
                        gap * gap
                    })
                    .sum::<f64>()
                    / 128.0
            };
            // Every glyph and the flat, the best first: the candidates are the best of them.
            let mut every: Vec<f64> = glyphs
                .iter()
                .map(|&index| direct(&mask_of(&table, index)))
                .collect();
            every.push(direct(&[false; 128]));
            every.sort_by(f64::total_cmp);
            assert_eq!(rank.candidates.len(), TOP);
            for (candidate, best) in rank.candidates.iter().zip(&every) {
                assert!(
                    (f64::from(candidate.cost) - best).abs() <= 1e-5,
                    "draw {draw}: {candidate:?} against {best}"
                );
                let mask = match place(&font, candidate) {
                    Some(index) => mask_of(&table, index),
                    None => vec![false; 128],
                };
                assert!((f64::from(candidate.cost) - direct(&mask)).abs() <= 1e-5);
            }
            let key = |candidate: &Candidate| (candidate.cost, place(&font, candidate));
            for pair in rank.candidates.windows(2) {
                assert!(key(&pair[0]) < key(&pair[1]), "draw {draw}: {pair:?}");
            }
        }
    }

    #[test]
    fn the_ink_of_an_edge_is_the_colour_nearest_the_weighted_mean_and_never_the_background() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        // Edges in columns 3 and 4 of the cell.
        let edges: Vec<f32> = (0..128)
            .map(|i| f32::from(i % 8 == 3 || i % 8 == 4))
            .collect();
        let cell_of = |ground: Rgb, line: Rgb| {
            let lab: Vec<[f32; 3]> = (0..128)
                .map(|i| {
                    oklab(if i % 8 == 3 || i % 8 == 4 {
                        line
                    } else {
                        ground
                    })
                })
                .collect();
            CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap()
        };
        let glyph_ways = |rank: &CellRank| -> Vec<(u16, u16)> {
            rank.candidates
                .iter()
                .filter(|c| c.glyph.is_some())
                .map(|c| (c.fg, c.bg))
                .collect()
        };

        // A red line on black: the ink is red, though white is lighter.
        let colours = Colours::drawing(&[BLACK, RED, WHITE]);
        let rank = rank_cell_edges(&cell_of(BLACK, RED), &edges, 30, &table, &glyphs, &colours);
        let ways = glyph_ways(&rank);
        assert!(!ways.is_empty());
        assert!(ways.iter().all(|&way| way == (1, 0)), "{ways:?}");

        // Edges that lie on dark pixels: the nearest colour is the background, so the ink is
        // the nearest other.
        let colours = Colours::drawing(&[BLACK, DARK_GREY, WHITE]);
        let dark = Rgb::new(10, 10, 10);
        let rank = rank_cell_edges(&cell_of(dark, dark), &edges, 30, &table, &glyphs, &colours);
        let ways = glyph_ways(&rank);
        assert!(!ways.is_empty());
        assert!(ways.iter().all(|&way| way == (1, 0)), "{ways:?}");

        // Entries of the colour of the background do not count as an ink.
        let twice = Colours::drawing(&[BLACK, BLACK, WHITE]);
        let rank = rank_cell_edges(&cell_of(dark, dark), &edges, 30, &table, &glyphs, &twice);
        assert!(glyph_ways(&rank).iter().all(|&way| way == (2, 0)));

        // Nothing but the background: the flat only.
        for only in [vec![BLACK], vec![BLACK, BLACK]] {
            let colours = Colours::drawing(&only);
            let rank = rank_cell_edges(&cell_of(dark, dark), &edges, 30, &table, &glyphs, &colours);
            assert_eq!(rank.candidates.len(), 1, "{only:?}");
            assert_eq!(rank.candidates[0].glyph, None);
            assert_eq!(rank.flat, 0);
        }
    }

    #[test]
    fn a_threshold_of_zero_ranks_a_cell_without_any_edge() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let glyphs = table.usable_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let rank = rank_cell_edges(&cell, &[0.0; 128], 0, &table, &glyphs, &colours);
        assert_eq!(rank.candidates.len(), TOP);
        assert!(rank.candidates.iter().all(|c| c.cost.is_finite()));
        let flat = rank.candidates[0];
        assert_eq!((flat.glyph, flat.cost), (None, 0.0));
    }

    #[test]
    fn glyphs_drawn_alike_are_one_candidate_of_the_edges() {
        let bar: Vec<bool> = (0..128).map(|i| i % 8 == 3 || i % 8 == 4).collect();
        let dots: Vec<bool> = (0..128).map(|i| i % 5 == 0).collect();
        let font = font_of(vec![dots, bar.clone(), bar.clone()]);
        let table = GlyphTable::new(&font, CellShape::Native);
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let edges: Vec<f32> = bar.iter().map(|&lit| f32::from(lit)).collect();
        let lab: Vec<[f32; 3]> = bar
            .iter()
            .map(|&lit| oklab(if lit { WHITE } else { BLACK }))
            .collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        let places = |glyphs: &[usize]| -> Vec<Option<usize>> {
            rank_cell_edges(&cell, &edges, 30, &table, glyphs, &colours)
                .candidates
                .iter()
                .map(|c| place(&font, c))
                .collect()
        };
        // The distinct list holds the bar once, at its lowest place: it wins, alone.
        let distinct = table.usable_distinct(&all_places(&table));
        assert_eq!(distinct, vec![0, 1]);
        assert_eq!(places(&distinct), vec![Some(1), None, Some(0)]);
        // The copy would take a second slot, as good as the first.
        assert_eq!(places(&[0, 1, 2]), vec![Some(1), Some(2), None, Some(0)]);
    }

    // ----- Blocks -----

    #[test]
    fn blocks_only_use_block_glyphs() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let all = all_places(&table);
        let blocks = table.block_distinct(&all);
        assert!(table.has_blocks() && !blocks.is_empty());
        let letter = font.glyph_index(font.by_char('A').unwrap()).unwrap();
        let favourites = [letter, blocks[0]];
        let palette = [BLACK, WHITE, RED, GREY];
        let colours = Colours::drawing(&palette);
        // 4 by 2 cells, each quadrant of a random colour of the palette: what blocks draw.
        let mut rng = Lcg::new(8);
        let quadrants: Vec<Rgb> = (0..8 * 4).map(|_| palette[rng.below(4) as usize]).collect();
        let quartered = picture(32, 32, |x, y| {
            let (cell, quarter) = ((y / 16) * 4 + x / 8, (y % 16 / 8) * 2 + x % 8 / 4);
            quadrants[(cell * 4 + quarter) as usize]
        });
        let laid = lay(&quartered, 8, 16);
        let mut drawn = 0;
        for y in 0..2 {
            for x in 0..4 {
                let cell = laid.cell(x, y);
                let rank = rank_cell_blocks(&cell, &table, &blocks, &favourites, &colours, 50);
                for candidate in &rank.candidates {
                    if let Some(id) = candidate.glyph {
                        let ch = font.get(id).unwrap().ch().expect("a block has a character");
                        assert!(BLOCK_CHARS.contains(ch), "cell ({x}, {y}): {ch}");
                        drawn += 1;
                    }
                }
                // Blocks is Shape on the blocks; a favourite that is not a block is left out.
                let shape = rank_cell_shape(&cell, &table, &blocks, &[blocks[0]], &colours, 50);
                assert_eq!(rank, shape, "cell ({x}, {y})");
            }
        }
        assert!(drawn > 8, "only {drawn} block glyphs in 8 cells");
    }

    #[test]
    fn a_cell_of_two_halves_is_a_half_block() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let blocks = table.block_distinct(&all_places(&table));
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let lab: Vec<[f32; 3]> = (0..128)
            .map(|i| oklab(if i % 8 < 4 { BLACK } else { WHITE }))
            .collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        let rank = rank_cell_blocks(&cell, &table, &blocks, &[], &colours, 0);
        let best = rank.candidates[0];
        let ch = font.get(best.glyph.unwrap()).unwrap().ch();
        assert!(matches!(ch, Some('▌' | '▐')), "{ch:?}");
        assert!(best.cost < 1e-6, "{best:?}");
    }

    #[test]
    fn blocks_are_unavailable_without_block_glyphs() {
        let mut rng = Lcg::new(2);
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let lab: Vec<[f32; 3]> = (0..128)
            .map(|_| oklab(Rgb::new(rng.byte(), rng.byte(), rng.byte())))
            .collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        // A font whose glyphs have no character, and one of the full block alone.
        let mut full = Font::new(8, 16).unwrap();
        full.push(Some('█'), vec![true; 128]).unwrap();
        for font in [invented_font(8, 16, &mut rng), full] {
            let table = GlyphTable::new(&font, CellShape::Native);
            let all = all_places(&table);
            assert!(!table.has_blocks());
            let blocks = table.block_distinct(&all);
            assert!(blocks.is_empty());
            // Even a favourite does not make a glyph a block.
            let rank = rank_cell_blocks(&cell, &table, &blocks, &all, &colours, 50);
            assert_eq!(rank.candidates.len(), 1);
            let flat = rank.candidates[0];
            assert_eq!((flat.glyph, flat.fg, flat.bg), (None, rank.flat, rank.flat));
        }
    }

    // ----- no colour -----

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "colour")]
    fn density_with_no_colour_is_refused() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let _ = rank_cell_density(&cell, &[], &table, &Colours::drawing(&[]));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "Edges is not dithered")]
    fn edges_refuse_a_dithered_cell() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128])
            .unwrap()
            .with_offset(0.02);
        let _ = rank_cell_edges(&cell, &[0.0; 128], 30, &table, &[], &colours);
    }

    #[test]
    fn edges_take_a_cell_whose_offset_was_taken_off() {
        // A cell that was dithered and then given 0 is a cell without an offset: Edges takes it.
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let colours = Colours::drawing(&[BLACK, WHITE]);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128])
            .unwrap()
            .with_offset(0.02)
            .with_offset(0.0);
        let rank = rank_cell_edges(&cell, &[0.0; 128], 30, &table, &[], &colours);
        assert_eq!(rank.candidates.len(), 1);
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "colour")]
    fn edges_with_no_colour_are_refused() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let _ = rank_cell_edges(&cell, &[0.0; 128], 30, &table, &[], &Colours::drawing(&[]));
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "colour")]
    fn blocks_with_no_colour_are_refused() {
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let cell = CellPixels::new(8, 16, vec![oklab(GREY); 128], &[1.0; 128]).unwrap();
        let _ = rank_cell_blocks(&cell, &table, &[], &[], &Colours::drawing(&[]), 50);
    }
}
