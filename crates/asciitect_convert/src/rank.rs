//! ROLE: Stage E4 of the engine for the Shape method: how well each glyph, in its best two
//! colours, draws one cell, and the few best ways to draw it, kept for the selection. Also what
//! ranking a cell costs, in the work units of the engine.
//! INVARIANTS: The cost of a glyph in two colours is the formula of the plan in closed form: a
//! detail term (pixel by pixel) and a texture term (quarter by quarter) weighed by
//! `texture / 100`, over the pixels of the cell; it equals the same sums taken pixel by pixel.
//! Every sum runs over the pixels in row order. Candidates are sorted by a written total order:
//! cost, then the place of the glyph in the table with the flat first, then fg, then bg. A glyph
//! whose mask is empty or full in the cell is never a candidate: the flat draws the same. A
//! favourite glyph always keeps its best way of two different colours, even when the flat would
//! draw the cell better. The dither of a cell is an offset to its mean (`with_offset`): a cell
//! with an offset ranks, up to rounding, as the cell whose every pixel is that much lighter.

use std::array::from_fn;
use std::borrow::Cow;
use std::cmp::Ordering;
use std::sync::OnceLock;

use asciitect_core::GlyphId;

use crate::adjust::Adjusted;
use crate::colours::{Colours, distance};
use crate::glyphs::{GlyphTable, quarter_of, quarter_pixels};

/// The candidates a cell keeps, besides the best one of each favourite glyph.
pub const TOP: usize = 8;

/// One way to draw a cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    /// `None` is the flat candidate: no glyph, background only (then `fg == bg`).
    pub glyph: Option<GlyphId>,
    /// The place of the ink colour in the `Colours` of the ranking.
    pub fg: u16,
    /// The place of the background colour.
    pub bg: u16,
    /// How far the drawn cell is from the picture, per pixel: lower is better.
    pub cost: f32,
}

/// The ranking of one cell.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CellRank {
    /// The best `TOP` candidates, and the best pair of two different colours of each favourite
    /// glyph not among them; best first.
    pub candidates: Vec<Candidate>,
    /// The colour of the flat the selection falls back on when no candidate is left: the colour
    /// nearest to the mean of the cell for Shape, Blocks and Density, the darkest colour for
    /// Edges, whose cells are lines on a dark ground.
    pub flat: u16,
}

/// The pixels of one cell, ready for the ranking.
pub(crate) struct CellPixels {
    /// Width of the cell, in pixels.
    cell_w: u32,
    /// Height of the cell, in pixels.
    cell_h: u32,
    /// The pixels in OKLab, row by row; a partly covered pixel is already drawn toward the mean.
    lab: Vec<[f32; 3]>,
    /// The mean of `lab`, before the dither moves it: read it through `mean()`.
    mean: [f32; 3],
    /// The lightness the dither adds to every pixel of the cell, so to its mean: 0 for a cell
    /// that is not dithered.
    offset: f32,
    /// `lab` minus `mean`, pixel for pixel: the sums of the cost are taken on these.
    centered: Vec<[f32; 3]>,
    /// The sum of `centered`: nearly zero, but kept as summed so that the formula holds exactly.
    sum: [f32; 3],
    /// The sum of the squared lengths of `centered`.
    squares: f32,
    /// The sums of `centered` over each quarter, in the order of `glyphs::quarter_of`.
    quarter_sums: [[f32; 3]; 4],
    /// The pixels in each quarter, in the same order.
    quarter_pixels: [u32; 4],
    /// The split of the pixels into two tones, made the first time it is asked: the
    /// preselection and the colour shortlist both read it.
    groups: OnceLock<Groups>,
    /// The palette colours nearest to the mean and to each tone, with the fingerprint of the
    /// colours they were searched in, made the first time they are asked, for the same reason.
    nearest: OnceLock<(u64, Nearest)>,
}

impl CellPixels {
    /// The cell from its pixels in OKLab, row by row, and their coverage; `None` when the
    /// picture covers less than half of it on average: the cell stays empty.
    ///
    /// WHY: a partly covered pixel counts at its coverage. It is drawn toward the mean of the
    /// cell, weighted by coverage, by as much as it lacks, so that the black of a pixel the
    /// picture does not reach never reads as dark ink; the mean of the cell is then that
    /// weighted mean. The sums of the ranking are taken on the pixels minus their mean: a cost
    /// is a difference of such sums, and around the mean they are of the size of the contrasts
    /// in the cell rather than of its colours, so rounding cannot swamp a close call.
    pub fn new(cell_w: u32, cell_h: u32, mut lab: Vec<[f32; 3]>, alpha: &[f32]) -> Option<Self> {
        let pixels = cell_w as usize * cell_h as usize;
        debug_assert_eq!(lab.len(), pixels, "one colour a pixel");
        debug_assert_eq!(alpha.len(), pixels, "one coverage a pixel");
        if pixels == 0 {
            return None;
        }
        let mut coverage = 0.0_f32;
        let mut weighted = [0.0_f32; 3];
        for (colour, &share) in lab.iter().zip(alpha) {
            coverage += share;
            add_assign(&mut weighted, scaled(*colour, share));
        }
        if coverage / (pixels as f32) < 0.5 {
            return None;
        }
        // At least half the cell is covered, so this does not divide by zero.
        let weighted = weighted.map(|total| total / coverage);
        for (colour, &share) in lab.iter_mut().zip(alpha) {
            if share < 1.0 {
                let lack = 1.0 - share;
                *colour = from_fn(|c| share * colour[c] + lack * weighted[c]);
            }
        }

        let mut total = [0.0_f32; 3];
        for &colour in &lab {
            add_assign(&mut total, colour);
        }
        let mean = total.map(|total| total / pixels as f32);
        let centered: Vec<[f32; 3]> = lab.iter().map(|&colour| relative(colour, mean)).collect();
        let mut sum = [0.0_f32; 3];
        let mut squares = 0.0_f32;
        let mut quarter_sums = [[0.0_f32; 3]; 4];
        for y in 0..cell_h {
            for x in 0..cell_w {
                let pixel = centered[(y * cell_w + x) as usize];
                add_assign(&mut sum, pixel);
                add_assign(&mut quarter_sums[quarter_of(cell_w, cell_h, x, y)], pixel);
                squares += dot(pixel, pixel);
            }
        }
        Some(Self {
            cell_w,
            cell_h,
            lab,
            mean,
            offset: 0.0,
            centered,
            sum,
            squares,
            quarter_sums,
            quarter_pixels: quarter_pixels(cell_w, cell_h),
            groups: OnceLock::new(),
            nearest: OnceLock::new(),
        })
    }

    /// The cell at column `x`, row `y` of a drawing `cols` cells wide whose cells are `cell_w`
    /// by `cell_h` pixels, read from the adjusted picture of the drawing.
    pub fn of(
        adjusted: &Adjusted,
        cols: u32,
        cell_w: u32,
        cell_h: u32,
        x: u32,
        y: u32,
    ) -> Option<Self> {
        let (cell_w_px, cell_h_px) = (cell_w as usize, cell_h as usize);
        let width = cols as usize * cell_w_px;
        let mut lab = Vec::with_capacity(cell_w_px * cell_h_px);
        let mut alpha = Vec::with_capacity(cell_w_px * cell_h_px);
        for row in 0..cell_h_px {
            let start = (y as usize * cell_h_px + row) * width + x as usize * cell_w_px;
            lab.extend_from_slice(&adjusted.lab[start..start + cell_w_px]);
            alpha.extend_from_slice(&adjusted.alpha[start..start + cell_w_px]);
        }
        Self::new(cell_w, cell_h, lab, &alpha)
    }

    /// The cell as it reads when every pixel is `offset` lighter (darker when negative): how
    /// the dither lays a cell on the colours it may use. It replaces any offset the cell had,
    /// and drops what the cell found out about its colours, so it is meant to come first,
    /// before the cell is ranked.
    ///
    /// WHY: nothing is recomputed and no pixel is copied. The sums of the ranking are taken
    /// around the mean (`centered`, `sum`, `squares`, the sums of the quarters, the split of the
    /// tones): when every pixel gains `offset` the mean gains it too, and all of them stay where
    /// they are. The sums taken from zero move by the amounts the plan lists, `n * offset` for
    /// the lightness and `2 * offset * S_L + N * offset^2` for its squares, and the centring
    /// takes exactly those out again. What the offset does move is where the mean lies among
    /// the colours it is compared to: the nearest colours, the flat, and the target of
    /// Density, and with it the cost of each colour, through `mean()`. The pixels in `lab()`
    /// are not changed.
    pub fn with_offset(mut self, offset: f32) -> Self {
        self.offset = offset;
        self.groups = OnceLock::new();
        self.nearest = OnceLock::new();
        self
    }

    /// Whether the split into two tones and the search of the palette for them were made.
    #[cfg(test)]
    pub fn work_done(&self) -> (bool, bool) {
        (self.groups.get().is_some(), self.nearest.get().is_some())
    }

    /// The size of the cell, in pixels.
    pub fn cell_size(&self) -> (u32, u32) {
        (self.cell_w, self.cell_h)
    }

    /// The pixels in OKLab, row by row, as the picture has them: before the dither.
    pub fn lab(&self) -> &[[f32; 3]] {
        &self.lab
    }

    /// The mean colour of the cell, in OKLab, as the dither reads it: the mean of the pixels,
    /// lighter by the offset of the cell.
    pub fn mean(&self) -> [f32; 3] {
        [self.mean[0] + self.offset, self.mean[1], self.mean[2]]
    }

    /// The mean colour of the pixels of the cell, in OKLab, before the dither moves it: what the
    /// size of the offset is measured on.
    pub fn plain_mean(&self) -> [f32; 3] {
        self.mean
    }

    /// The lightness the dither adds to every pixel of the cell: 0 for a cell that is not
    /// dithered.
    pub fn offset(&self) -> f32 {
        self.offset
    }

    /// The two groups the pixels split into.
    pub fn groups(&self) -> &Groups {
        self.groups.get_or_init(|| self.split())
    }

    /// The colours of `colours` nearest to the mean of the cell and to each of its tones.
    ///
    /// WHY: each is a scan of the whole palette, and the palette may hold tens of thousands of
    /// colours; the shortlist of the ranking and the preselection both need them, so the cell
    /// keeps what it found for the first colours it was asked about. Asked about other colours
    /// (another fingerprint) it searches again and keeps nothing: the answer is always that of
    /// the colours given.
    pub fn nearest_colours(&self, colours: &Colours) -> Cow<'_, Nearest> {
        let fingerprint = colours.fingerprint();
        let (kept, nearest) = self
            .nearest
            .get_or_init(|| (fingerprint, Nearest::of(self, colours)));
        if *kept == fingerprint {
            Cow::Borrowed(nearest)
        } else {
            Cow::Owned(Nearest::of(self, colours))
        }
    }

    /// The pixel farthest from the first pixel seeds one group, the pixel farthest from that
    /// seed seeds the other, and every pixel joins the nearer seed, the first on a tie.
    fn split(&self) -> Groups {
        let pixels = &self.centered;
        let first = farthest(pixels, pixels[0]);
        let second = farthest(pixels, pixels[first]);
        let seeds = [pixels[first], pixels[second]];
        let mut bits = vec![0_u64; pixels.len().div_ceil(64)];
        let mut sums = [[0.0_f32; 3]; 2];
        let mut counts = [0_u32; 2];
        for (index, &pixel) in pixels.iter().enumerate() {
            let group = usize::from(distance(pixel, seeds[1]) < distance(pixel, seeds[0]));
            bits[index / 64] |= (group as u64) << (index % 64);
            add_assign(&mut sums[group], pixel);
            counts[group] += 1;
        }
        let mean = self.mean();
        let means = from_fn(|group| {
            (counts[group] > 0).then(|| {
                let count = counts[group] as f32;
                from_fn(|c| mean[c] + sums[group][c] / count)
            })
        });
        Groups { bits, means }
    }
}

/// How the pixels of a cell split into two tones.
pub(crate) struct Groups {
    /// Pixel `i` is bit `i % 64` of word `i / 64`, as in the mask of a glyph; set when the pixel
    /// joined the second group. The bits past the last pixel are 0.
    pub bits: Vec<u64>,
    /// The mean of each group, in OKLab. The second is `None` when every pixel joined the first:
    /// the cell is of one colour.
    pub means: [Option<[f32; 3]>; 2],
}

/// The palette colours nearest to a cell, nearest first, each search a scan of the palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Nearest {
    /// The four nearest to the mean of the cell.
    pub around: Vec<u16>,
    /// The two nearest to the mean of each tone; `None` for a tone the cell does not have.
    pub tones: [Option<Vec<u16>>; 2],
}

impl Nearest {
    fn of(cell: &CellPixels, colours: &Colours) -> Self {
        Self {
            around: colours.nearest(cell.mean(), 4),
            tones: cell
                .groups()
                .means
                .map(|mean| mean.map(|mean| colours.nearest(mean, 2))),
        }
    }
}

/// The first of `pixels` farthest from `from`; `pixels` must not be empty.
fn farthest(pixels: &[[f32; 3]], from: [f32; 3]) -> usize {
    let mut best = (0, distance(pixels[0], from));
    for (index, &pixel) in pixels.iter().enumerate().skip(1) {
        let gap = distance(pixel, from);
        if gap > best.1 {
            best = (index, gap);
        }
    }
    best.0
}

/// What the cost of one cell needs at one setting of detail against texture, besides the glyph.
struct Costs<'a> {
    cell: &'a CellPixels,
    /// The weight of the detail term, `1 - texture / 100`.
    detail: f32,
    /// The weight of the texture term, `texture / 100`.
    texture: f32,
    /// The part of the cost no colour changes: `detail * Qs + texture * sum_k |S_k|^2 / n_k`.
    constant: f32,
    /// The pixels of the cell.
    pixels: f32,
}

impl<'a> Costs<'a> {
    fn new(cell: &'a CellPixels, texture: u8) -> Self {
        let texture = f32::from(texture.min(100)) / 100.0;
        let detail = 1.0 - texture;
        let mut quarters = 0.0_f32;
        for (&sum, &count) in cell.quarter_sums.iter().zip(&cell.quarter_pixels) {
            // An empty quarter, in a cell one pixel wide or high, adds nothing.
            if count > 0 {
                quarters += dot(sum, sum) / count as f32;
            }
        }
        Self {
            cell,
            detail,
            texture,
            constant: detail * cell.squares + texture * quarters,
            pixels: cell.lab.len() as f32,
        }
    }

    /// The least-squares system of glyph `index` of `table` over the cell (plan, task 3, step 3):
    /// `a11`, `a12` and `a22` from the lit pixels and the share of each quarter they light,
    /// `b_fg` and `b_bg` from the one sum that depends on both the glyph and the cell, that of
    /// the pixels under the mask.
    ///
    /// WHY: the determinant is not `a11 * a22 - a12^2`, a difference of two nearly equal
    /// products when the quarters are lit alike. The Lagrange identity gives it as a sum of
    /// non-negative terms, and the one that carries texture alone, the squared gaps between the
    /// shares the quarters light, is exactly 0 when those shares are equal.
    fn fit(&self, table: &GlyphTable, index: usize) -> Fit {
        let cell = self.cell;
        let lit = table.infos()[index].ink as f32;
        let mut on = 0.0_f32;
        let mut across = 0.0_f32;
        let mut off = 0.0_f32;
        // Sum over the quarters of the share lit times the sum of the quarter: `T_F`.
        let mut toward_fg = [0.0_f32; 3];
        let covers = table.quarter_cover(index);
        let quarters = cell
            .quarter_pixels
            .iter()
            .zip(covers)
            .zip(&cell.quarter_sums);
        for ((&count, share), &sum) in quarters {
            let count = count as f32;
            on += count * share * share;
            across += count * share * (1.0 - share);
            off += count * (1.0 - share) * (1.0 - share);
            add_assign(&mut toward_fg, scaled(sum, share));
        }
        let mut apart = 0.0_f32;
        for first in 0..4 {
            for second in first + 1..4 {
                let gap = covers[first] - covers[second];
                let (n_first, n_second) = (
                    cell.quarter_pixels[first] as f32,
                    cell.quarter_pixels[second] as f32,
                );
                apart += n_first * n_second * gap * gap;
            }
        }
        let unlit = self.pixels - lit;
        let under = masked_sum(table.bits(index), &cell.centered);
        let (detail, texture) = (self.detail, self.texture);
        Fit {
            a11: detail * lit + texture * on,
            a12: texture * across,
            a22: detail * unlit + texture * off,
            det: detail * detail * lit * unlit
                + detail * texture * (lit * off + unlit * on)
                + texture * texture * apart,
            b_fg: from_fn(|c| detail * under[c] + texture * toward_fg[c]),
            b_bg: from_fn(|c| {
                detail * (cell.sum[c] - under[c]) + texture * (cell.sum[c] - toward_fg[c])
            }),
        }
    }

    /// The cost of the flat of `colour`, given relative to the mean of the cell: the cost of any
    /// glyph with ink and background both `colour`.
    fn flat(&self, colour: [f32; 3]) -> f32 {
        let varying = self.pixels * dot(colour, colour) - 2.0 * dot(self.cell.sum, colour);
        settled(((self.detail + self.texture) * varying + self.constant) / self.pixels)
    }
}

/// A glyph over a cell: the least-squares system in its ink and background colours, the same
/// for the three channels. Colours are relative to the mean of the cell.
struct Fit {
    a11: f32,
    a12: f32,
    a22: f32,
    /// `a11 * a22 - a12^2`, computed without the cancellation of that difference.
    det: f32,
    b_fg: [f32; 3],
    b_bg: [f32; 3],
}

impl Fit {
    /// The ink and background colours of lowest cost, free of any palette.
    ///
    /// WHY: when the system is degenerate the glyph cannot tell ink from background (an empty
    /// or full mask at detail only, every quarter lit alike at texture only): many pairs are
    /// then as good, and the mean for both is one of them.
    fn free(&self) -> ([f32; 3], [f32; 3]) {
        let det = self.det;
        let size = self.a11 + self.a22;
        if det <= 1e-9 * size * size {
            // Relative to the mean of the cell, the mean is zero.
            return ([0.0; 3], [0.0; 3]);
        }
        (
            from_fn(|c| (self.a22 * self.b_fg[c] - self.a12 * self.b_bg[c]) / det),
            from_fn(|c| (self.a11 * self.b_bg[c] - self.a12 * self.b_fg[c]) / det),
        )
    }

    /// The cost of the glyph in ink `fg` and background `bg`.
    fn cost(&self, costs: &Costs, fg: [f32; 3], bg: [f32; 3]) -> f32 {
        let channel = |c: usize| {
            let (f, b) = (fg[c], bg[c]);
            self.a11 * f * f + 2.0 * self.a12 * f * b + self.a22 * b * b
                - 2.0 * (self.b_fg[c] * f + self.b_bg[c] * b)
        };
        let varying = channel(0) + channel(1) + channel(2);
        settled((varying + costs.constant) / costs.pixels)
    }
}

/// `cost` with a negative zero made positive.
///
/// WHY: `total_cmp` puts -0 before +0, yet a cost of zero is one cost however it was reached:
/// the order of two such candidates must fall to the glyph and the colours, as for any tie.
pub(crate) fn settled(cost: f32) -> f32 {
    cost + 0.0
}

/// The sum of the `pixels` a mask lights, in row order.
fn masked_sum(bits: &[u64], pixels: &[[f32; 3]]) -> [f32; 3] {
    let mut sum = [0.0_f32; 3];
    for (word_index, &word) in bits.iter().enumerate() {
        let mut rest = word;
        while rest != 0 {
            add_assign(
                &mut sum,
                pixels[word_index * 64 + rest.trailing_zeros() as usize],
            );
            // Clears the lowest lit bit.
            rest &= rest - 1;
        }
    }
    sum
}

fn add_assign(total: &mut [f32; 3], v: [f32; 3]) {
    total[0] += v[0];
    total[1] += v[1];
    total[2] += v[2];
}

fn scaled(v: [f32; 3], by: f32) -> [f32; 3] {
    v.map(|c| c * by)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `colour` relative to `mean`: what `Fit` and `Costs::flat` take.
fn relative(colour: [f32; 3], mean: [f32; 3]) -> [f32; 3] {
    [
        colour[0] - mean[0],
        colour[1] - mean[1],
        colour[2] - mean[2],
    ]
}

/// A candidate with the place of its glyph in the table, which orders it.
#[derive(Clone, Copy)]
pub(crate) struct Scored {
    /// The place of the glyph in the table; `None` for the flat.
    pub rank: Option<usize>,
    pub candidate: Candidate,
}

/// The total order of the candidates: cost, then the place of the glyph with the flat first,
/// then fg, then bg.
fn order(a: &Scored, b: &Scored) -> Ordering {
    a.candidate
        .cost
        .total_cmp(&b.candidate.cost)
        .then(a.rank.cmp(&b.rank))
        .then(a.candidate.fg.cmp(&b.candidate.fg))
        .then(a.candidate.bg.cmp(&b.candidate.bg))
}

/// A colour a cell tries.
#[derive(Clone, Copy)]
struct Listed {
    /// Its place in the `Colours`.
    place: u16,
    /// Its OKLab, relative to the mean of the cell.
    colour: [f32; 3],
    /// The cost of its flat.
    flat: f32,
}

/// The flat of a listed colour.
fn flat_of(colour: Listed) -> Scored {
    Scored {
        rank: None,
        candidate: Candidate {
            glyph: None,
            fg: colour.place,
            bg: colour.place,
            cost: colour.flat,
        },
    }
}

/// The colours a cell tries: the four nearest to its mean, then the two nearest to the mean of
/// each of its two groups of pixels, each once, in that order.
///
/// WHY: trying every pair of a palette of thousands for every glyph would cost millions; the
/// colours that can draw a cell well lie near its mean or near one of its two tones.
fn short_list(cell: &CellPixels, colours: &Colours) -> Vec<u16> {
    let nearest = cell.nearest_colours(colours);
    let mut list = nearest.around.clone();
    for &place in nearest.tones.iter().flatten().flatten() {
        if !list.contains(&place) {
            list.push(place);
        }
    }
    list
}

/// The positions in `list` of the two colours nearest to `target`, nearest first, a tie to the
/// lower place in the `Colours`; the same twice when the list holds one. `list` must not be
/// empty.
fn two_nearest(list: &[Listed], target: [f32; 3]) -> [usize; 2] {
    let nearer = |a: usize, b: usize| {
        distance(list[a].colour, target)
            .total_cmp(&distance(list[b].colour, target))
            .then(list[a].place.cmp(&list[b].place))
            .is_lt()
    };
    let mut first = 0;
    let mut second: Option<usize> = None;
    for at in 1..list.len() {
        if nearer(at, first) {
            second = Some(first);
            first = at;
        } else if second.is_none_or(|second| nearer(at, second)) {
            second = Some(at);
        }
    }
    [first, second.unwrap_or(first)]
}

/// The best ways to draw the cell with one glyph.
#[derive(Clone, Copy)]
struct Best {
    /// The pair of lowest cost; the flat of that colour when both are the same.
    any: Scored,
    /// The pair of lowest cost among those of two different colours: `None` when the colours
    /// tried leave no such pair: when the palette holds one colour, or when the two nearest to
    /// the free ink and to the free background are one colour held twice.
    apart: Option<Scored>,
}

/// The best ways to draw the cell with glyph `index` of `table`: its ink among the two listed
/// colours nearest to its free ink, its background among the two nearest to its free
/// background, the pair of lowest cost. A pair of one colour, at one place or at two (a
/// palette may hold a colour twice), is the flat of that colour.
///
/// WHY: the colours are compared, not their places, as `methods` does: ink of the colour of
/// the ground draws nothing, so a glyph in it would be a flat under another name, and as the
/// best of a favourite it would stand for a glyph the cell does not show.
fn best_of_glyph(
    costs: &Costs,
    table: &GlyphTable,
    index: usize,
    list: &[Listed],
    colours: &Colours,
) -> Best {
    let fit = costs.fit(table, index);
    let (free_fg, free_bg) = fit.free();
    let id = table.infos()[index].id;
    let rgb = colours.rgb();
    let pair = |fg: usize, bg: usize| {
        let (fg, bg) = (list[fg], list[bg]);
        if rgb[usize::from(fg.place)] == rgb[usize::from(bg.place)] {
            return flat_of(fg);
        }
        Scored {
            rank: Some(index),
            candidate: Candidate {
                glyph: Some(id),
                fg: fg.place,
                bg: bg.place,
                cost: fit.cost(costs, fg.colour, bg.colour),
            },
        }
    };
    let (fgs, bgs) = (two_nearest(list, free_fg), two_nearest(list, free_bg));
    let mut any = pair(fgs[0], bgs[0]);
    let mut apart = any.rank.map(|_| any);
    for (fg, bg) in [(fgs[0], bgs[1]), (fgs[1], bgs[0]), (fgs[1], bgs[1])] {
        let scored = pair(fg, bg);
        if order(&scored, &any).is_lt() {
            any = scored;
        }
        // Only a pair of two colours carries a glyph; the flat of a colour has no rank.
        if scored.rank.is_some() && apart.is_none_or(|kept| order(&scored, &kept).is_lt()) {
            apart = Some(scored);
        }
    }
    Best { any, apart }
}

/// Offers `scored` to `top`, the best candidates so far in order, at most `TOP`: it takes its
/// place, unless it is already there (the same flat reached through another glyph) or comes
/// after the last of a full list.
pub(crate) fn keep(top: &mut Vec<Scored>, scored: Scored) {
    let at = top.partition_point(|kept| order(kept, &scored).is_lt());
    if at == TOP || top.get(at).is_some_and(|kept| order(kept, &scored).is_eq()) {
        return;
    }
    top.insert(at, scored);
    top.truncate(TOP);
}

/// Ranks one cell with the Shape method: the flat of the colour nearest to its mean, and each
/// glyph of `glyphs` and of `favourites` (places in `table`) in its best two colours of
/// `colours`, weighed by `texture` (0, detail only, to 100, texture only). A favourite left out
/// of `glyphs` is ranked all the same.
///
/// `colours` must not be empty: the engine refuses an empty set before it ranks, and a debug
/// build asserts it. Were it empty all the same, there would be no candidate and `flat` would be
/// 0, naming a colour that does not exist.
///
/// WHY: the best of each favourite is kept even when it is not among the `TOP`, so that the
/// selection can prefer a favourite nearly as good without ranking the cell again. It is the
/// best pair of two different colours: a favourite whose best colours are one colour would
/// otherwise draw a flat, and that flat is no favourite, so it would vanish from the cell.
pub(crate) fn rank_cell_shape(
    cell: &CellPixels,
    table: &GlyphTable,
    glyphs: &[usize],
    favourites: &[usize],
    colours: &Colours,
    texture: u8,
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
    let costs = Costs::new(cell, texture);
    let mean = cell.mean();
    let list: Vec<Listed> = short_list(cell, colours)
        .into_iter()
        .map(|place| {
            let colour = relative(colours.lab()[usize::from(place)], mean);
            Listed {
                place,
                colour,
                flat: costs.flat(colour),
            }
        })
        .collect();
    // The colour nearest to the mean comes first in the list.
    let Some(&nearest) = list.first() else {
        return CellRank {
            candidates: Vec::new(),
            flat: 0,
        };
    };
    let mut top = Vec::with_capacity(TOP + 1);
    keep(&mut top, flat_of(nearest));

    // The favourites that can be candidates, each once and by place, with their best once
    // ranked.
    let mut wanted: Vec<usize> = favourites
        .iter()
        .copied()
        .filter(|&index| table.is_usable(index))
        .collect();
    wanted.sort_unstable();
    wanted.dedup();
    let mut favourite_best: Vec<Option<Best>> = vec![None; wanted.len()];
    for &index in glyphs.iter().filter(|&&index| table.is_usable(index)) {
        let best = best_of_glyph(&costs, table, index, &list, colours);
        keep(&mut top, best.any);
        if let Ok(at) = wanted.binary_search(&index) {
            favourite_best[at] = Some(best);
        }
    }
    for (&index, best) in wanted.iter().zip(&mut favourite_best) {
        if best.is_none() {
            let ranked = best_of_glyph(&costs, table, index, &list, colours);
            keep(&mut top, ranked.any);
            *best = Some(ranked);
        }
    }
    let extra: Vec<Scored> = favourite_best
        .into_iter()
        .flatten()
        .filter_map(|best| best.apart)
        .filter(|scored| top.iter().all(|kept| kept.rank != scored.rank))
        .collect();
    if !extra.is_empty() {
        // The extra of a favourite whose best pair is a flat can cost less than the last of
        // `top`, and `top` may not be full (the flats of several glyphs are one): put the whole
        // list in order.
        top.extend(extra);
        top.sort_by(order);
    }
    CellRank {
        candidates: top.into_iter().map(|scored| scored.candidate).collect(),
        flat: nearest.place,
    }
}

// The coefficients of `cell_units`, in hundredths of a unit, fitted by the probe
// (`examples/probe.rs`; the plan, "État", has the measures they come from).
/// Setting a cell up: its pixels in OKLab, its two tones, the colours it tries.
const CELL_CENTI: u64 = 25_000;
/// Setting a cell up, for each of its pixels.
const PIXEL_CENTI: u64 = 150;
/// Ranking one glyph exactly: its least squares and its best pairs of colours.
const GLYPH_CENTI: u64 = 1_150;
/// Ranking one glyph exactly, for each pixel of the cell.
const GLYPH_PIXEL_CENTI: u64 = 2;
/// Ranking exactly a glyph the preselection kept, more: it is a good fit, so it often takes
/// a place among the best candidates, which every other glyph rarely does.
const KEPT_GLYPH_CENTI: u64 = 1_000;
/// Scoring one glyph in the preselection.
const SCORE_CENTI: u64 = 60;
/// Scoring one glyph in the preselection, for each 64 pixels of the cell (a word of its mask).
const SCORE_WORD_CENTI: u64 = 26;
/// Searching the palette for the colours nearest to a cell, for each colour of the palette.
const PALETTE_CENTI: u64 = 50;

/// The units a worker charges for ranking one cell of `pixels` pixels among `glyphs` glyphs, of
/// which `exact` are ranked exactly, in a palette of `colours` colours: with `exact < glyphs`
/// the preselection scores all `glyphs` and keeps `exact` of them; with `exact >= glyphs`
/// nothing is scored and every glyph is ranked. It grows with `pixels`, `glyphs`, `colours`,
/// and `exact` as long as the preselection happens; ranking every glyph is the one drop, for it
/// costs less than ranking all but one after a preselection.
///
/// WHY: the work is measured, not guessed: the probe times the ranking of a whole picture and
/// the coefficients are those that make a million units last 8.5 ms, within a third, on every
/// measure. The palette is an argument because the shortlist of colours scans all of it for
/// each cell: at the most a palette holds, that scan outweighs everything else, and a step
/// that counted only the glyphs would run many times its share.
pub(crate) fn cell_units(pixels: u32, glyphs: usize, exact: usize, colours: usize) -> u64 {
    let pixels = u64::from(pixels);
    let glyphs = glyphs as u64;
    let exact = (exact as u64).min(glyphs);
    let words = pixels.div_ceil(64);
    let mut centi = CELL_CENTI + pixels * PIXEL_CENTI + colours as u64 * PALETTE_CENTI;
    centi += exact * (GLYPH_CENTI + pixels * GLYPH_PIXEL_CENTI);
    if exact < glyphs {
        centi += exact * KEPT_GLYPH_CENTI + glyphs * (SCORE_CENTI + words * SCORE_WORD_CENTI);
    }
    centi.div_ceil(100)
}

/// The units a worker charges for ranking one cell of `pixels` pixels with the Shape ranking
/// (Shape, or Blocks), among `glyphs` glyphs of which the preselection keeps `keep` (`None`:
/// no preselection, every glyph ranked exactly), with `favourites` favourites ranked exactly
/// besides, in a palette of `colours` colours.
pub(crate) fn shape_units(
    pixels: u32,
    glyphs: usize,
    keep: Option<usize>,
    favourites: usize,
    colours: usize,
) -> u64 {
    let exact = keep.map_or(glyphs, |keep| keep.min(glyphs));
    let favourites = favourites as u64 * (GLYPH_CENTI + u64::from(pixels) * GLYPH_PIXEL_CENTI);
    cell_units(pixels, glyphs, exact, colours) + favourites.div_ceil(100)
}

/// Reading a cell the picture leaves empty, for each of its pixels, in hundredths of a unit: as
/// much as reading any cell (the probe measures 0.7 a pixel), since it is read before its
/// coverage is known.
const EMPTY_PIXEL_CENTI: u64 = 70;

/// The units a worker charges for a cell of `pixels` pixels that turns out empty: it is read,
/// found too little covered, and not ranked.
pub(crate) fn empty_cell_units(pixels: u32) -> u64 {
    (u64::from(pixels) * EMPTY_PIXEL_CENTI).div_ceil(100).max(1)
}

/// The cost of drawing `cell` with `mask` (lit pixels, row by row) in ink `fg` on background
/// `bg`, summed pixel by pixel in `f64`: the reference the closed form is checked against.
#[cfg(test)]
pub(crate) fn direct_cost(
    cell: &CellPixels,
    mask: &[bool],
    fg: [f32; 3],
    bg: [f32; 3],
    texture: u8,
) -> f32 {
    let share = f64::from(texture.min(100)) / 100.0;
    let (cell_w, cell_h) = cell.cell_size();
    let (fg, bg) = (fg.map(f64::from), bg.map(f64::from));
    let mut detail = 0.0_f64;
    let mut quarter_sum = [[0.0_f64; 3]; 4];
    let mut quarter_lit = [0_u32; 4];
    let mut quarter_count = [0_u32; 4];
    for y in 0..cell_h {
        for x in 0..cell_w {
            let i = (y * cell_w + x) as usize;
            let quarter = quarter_of(cell_w, cell_h, x, y);
            let pixel = cell.lab[i].map(f64::from);
            let drawn = if mask[i] { fg } else { bg };
            for c in 0..3 {
                detail += (pixel[c] - drawn[c]) * (pixel[c] - drawn[c]);
                quarter_sum[quarter][c] += pixel[c];
            }
            quarter_count[quarter] += 1;
            quarter_lit[quarter] += u32::from(mask[i]);
        }
    }
    let mut texture_term = 0.0_f64;
    for quarter in 0..4 {
        if quarter_count[quarter] == 0 {
            continue;
        }
        let count = f64::from(quarter_count[quarter]);
        let lit = f64::from(quarter_lit[quarter]) / count;
        for c in 0..3 {
            let gap = quarter_sum[quarter][c] / count - (bg[c] + (fg[c] - bg[c]) * lit);
            texture_term += count * gap * gap;
        }
    }
    let pixels = f64::from(cell_w * cell_h);
    (((1.0 - share) * detail + share * texture_term) / pixels) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{srgb_to_linear, to_oklab};
    use crate::testing::{Lcg, rank_picture, shape_grid};
    use asciitect_core::{CellShape, Font, Rgb};

    /// A font of `cell_w` by `cell_h` whose glyphs are `masks`, in order.
    fn font_of(cell_w: u32, cell_h: u32, masks: Vec<Vec<bool>>) -> Font {
        let mut font = Font::new(cell_w, cell_h).unwrap();
        for mask in masks {
            font.push(None, mask).unwrap();
        }
        font
    }

    /// A glyph mask of `cell_w` by `cell_h` lit at a random density from a tenth to nine tenths.
    fn random_mask(cell_w: u32, cell_h: u32, rng: &mut Lcg) -> Vec<bool> {
        let density = 10 + rng.below(81);
        (0..cell_w * cell_h)
            .map(|_| rng.below(100) < density)
            .collect()
    }

    fn random_rgb(rng: &mut Lcg) -> Rgb {
        Rgb::new(rng.byte(), rng.byte(), rng.byte())
    }

    fn oklab(colour: Rgb) -> [f32; 3] {
        to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
    }

    /// A fully covered cell of random pixels around two random colours.
    fn random_cell(cell_w: u32, cell_h: u32, rng: &mut Lcg) -> CellPixels {
        let (one, two) = (random_rgb(rng), random_rgb(rng));
        cell_around(cell_w, cell_h, one, two, rng)
    }

    /// A fully covered cell of random pixels, each a little lighter than `one` or `two`.
    fn cell_around(cell_w: u32, cell_h: u32, one: Rgb, two: Rgb, rng: &mut Lcg) -> CellPixels {
        let lab: Vec<[f32; 3]> = (0..cell_w * cell_h)
            .map(|_| {
                let base = if rng.below(2) == 0 { one } else { two };
                let noise = |v: u8, rng: &mut Lcg| v.saturating_add(rng.byte() / 8);
                oklab(Rgb::new(
                    noise(base.r, rng),
                    noise(base.g, rng),
                    noise(base.b, rng),
                ))
            })
            .collect();
        let alpha = vec![1.0; lab.len()];
        CellPixels::new(cell_w, cell_h, lab, &alpha).expect("a covered cell is not empty")
    }

    /// The mask of glyph `index` of `table`, one flag per pixel of the cell, row by row.
    fn mask_of(table: &GlyphTable, index: usize) -> Vec<bool> {
        let (cell_w, cell_h) = table.cell_size();
        (0..(cell_w * cell_h) as usize)
            .map(|i| (table.bits(index)[i / 64] >> (i % 64)) & 1 == 1)
            .collect()
    }

    fn add(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
        [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
    }

    fn assert_relative(got: f32, want: f32, what: &str) {
        assert!(
            (got - want).abs() <= 1e-4 * want.abs(),
            "{what}: closed form {got}, direct {want}"
        );
    }

    /// The cell sizes and shapes the property tests draw from: 8 by 16, 16 by 16 with padding,
    /// and an odd 7 by 9 whose quarters differ in size.
    const SHAPES: [(u32, u32, CellShape); 3] = [
        (8, 16, CellShape::Native),
        (8, 16, CellShape::Square),
        (7, 9, CellShape::Native),
    ];

    #[test]
    fn the_closed_form_cost_is_the_direct_cost() {
        let mut rng = Lcg::new(31);
        for draw in 0..200 {
            let (glyph_w, glyph_h, shape) = SHAPES[draw % 3];
            let texture = [0, 50, 100][draw / 3 % 3];
            let font = font_of(
                glyph_w,
                glyph_h,
                vec![random_mask(glyph_w, glyph_h, &mut rng)],
            );
            let table = GlyphTable::new(&font, shape);
            let (cell_w, cell_h) = table.cell_size();
            let cell = random_cell(cell_w, cell_h, &mut rng);
            let palette: Vec<Rgb> = (0..4).map(|_| random_rgb(&mut rng)).collect();
            let colours = Colours::drawing(&palette);
            let mask = mask_of(&table, 0);
            let what = format!("draw {draw}, {cell_w}x{cell_h}, texture {texture}");

            // The cost of the glyph in two colours, as the ranking computes it.
            let costs = Costs::new(&cell, texture);
            let fit = costs.fit(&table, 0);
            let (fg, bg) = (colours.lab()[0], colours.lab()[1]);
            let closed = fit.cost(&costs, relative(fg, cell.mean()), relative(bg, cell.mean()));
            assert_relative(closed, direct_cost(&cell, &mask, fg, bg, texture), &what);

            // And every candidate the ranking keeps costs what it says.
            let rank = rank_cell_shape(&cell, &table, &[0], &[], &colours, texture);
            assert!(
                !rank.candidates.is_empty(),
                "{what}: the flat is always there"
            );
            for candidate in &rank.candidates {
                let drawn = match candidate.glyph {
                    Some(_) => mask.clone(),
                    None => vec![false; mask.len()],
                };
                let (fg, bg) = (
                    colours.lab()[usize::from(candidate.fg)],
                    colours.lab()[usize::from(candidate.bg)],
                );
                let direct = direct_cost(&cell, &drawn, fg, bg, texture);
                assert_relative(candidate.cost, direct, &format!("{what}, {candidate:?}"));
            }
        }
    }

    #[test]
    fn the_free_colours_are_the_best_ones() {
        let mut rng = Lcg::new(7);
        // A checkerboard lights every quarter alike: texture alone cannot tell ink from
        // background, the degenerate system whose answer is the mean.
        let checkers: Vec<bool> = (0..8 * 16).map(|i| (i % 8 + i / 8) % 2 == 0).collect();
        for draw in 0..200 {
            let (glyph_w, glyph_h, shape) = SHAPES[draw % 3];
            let texture = [0, 50, 100][draw / 3 % 3];
            let mask = if draw == 0 {
                checkers.clone()
            } else {
                random_mask(glyph_w, glyph_h, &mut rng)
            };
            let (glyph_w, glyph_h, shape, texture) = if draw == 0 {
                (8, 16, CellShape::Native, 100)
            } else {
                (glyph_w, glyph_h, shape, texture)
            };
            let table = GlyphTable::new(&font_of(glyph_w, glyph_h, vec![mask]), shape);
            let (cell_w, cell_h) = table.cell_size();
            let cell = random_cell(cell_w, cell_h, &mut rng);
            let mask = mask_of(&table, 0);
            let costs = Costs::new(&cell, texture);
            let (free_fg, free_bg) = costs.fit(&table, 0).free();
            let (free_fg, free_bg) = (add(free_fg, cell.mean()), add(free_bg, cell.mean()));
            if draw == 0 {
                assert_eq!((free_fg, free_bg), (cell.mean(), cell.mean()), "degenerate");
            }
            let best = direct_cost(&cell, &mask, free_fg, free_bg, texture);
            for which in 0..2 {
                for axis in 0..3 {
                    for step in [-0.01, 0.01] {
                        let (mut fg, mut bg) = (free_fg, free_bg);
                        if which == 0 {
                            fg[axis] += step;
                        } else {
                            bg[axis] += step;
                        }
                        let moved = direct_cost(&cell, &mask, fg, bg, texture);
                        assert!(
                            moved >= best * (1.0 - 1e-6),
                            "draw {draw}, texture {texture}: moving {} on axis {axis} by \
                             {step} lowers the cost from {best} to {moved}",
                            ["fg", "bg"][which]
                        );
                    }
                }
            }
        }
    }

    /// A picture `width` by `height` whose pixel (`x`, `y`) is `pixel(x, y)`, opaque.
    fn picture(width: u32, height: u32, pixel: impl Fn(u32, u32) -> Rgb) -> crate::Source {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let colour = pixel(x, y);
                rgba.extend_from_slice(&[colour.r, colour.g, colour.b, 255]);
            }
        }
        crate::Source {
            width,
            height,
            rgba: rgba.into(),
        }
    }

    fn vga_8x16() -> Font {
        asciitect_io::builtin_fonts()
            .iter()
            .find(|font| font.name == "VGA 8×16")
            .expect("the library has VGA 8×16")
            .font
            .clone()
    }

    #[test]
    fn a_gradient_is_drawn_with_letters_not_flats() {
        // Black to white across 40 cells of 8 by 16.
        let gradient = picture(320, 64, |x, _| {
            let level = (x * 255 / 319) as u8;
            Rgb::new(level, level, level)
        });
        let font = vga_8x16();
        let palette = [Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)];
        let flats_in_the_middle = |texture: u8| {
            let grid = shape_grid(&gradient, &font, CellShape::Native, &palette, texture);
            assert_eq!((grid.cols(), grid.rows()), (40, 4));
            let mut flats = 0;
            for y in 0..4 {
                for x in 10..30 {
                    let cell = grid.get(x, y).unwrap();
                    assert!(cell.bg.is_some(), "every cell has a background");
                    flats += usize::from(cell.ink.is_none());
                }
            }
            flats
        };
        // 80 cells in the 20 middle columns.
        let with_texture = flats_in_the_middle(50);
        assert!(
            with_texture < 16,
            "at texture 50, {with_texture} of 80 cells are flats"
        );
        let detail_only = flats_in_the_middle(0);
        assert!(
            detail_only > 64,
            "at texture 0, only {detail_only} of 80 cells are flats"
        );
    }

    /// A picture of noise over two tones, 4 by 2 cells of `cell_w` by `cell_h`.
    fn noise(cell_w: u32, cell_h: u32) -> crate::Source {
        let mut rng = Lcg::new(5);
        let levels: Vec<Rgb> = (0..4 * cell_w * 2 * cell_h)
            .map(|_| random_rgb(&mut rng))
            .collect();
        picture(4 * cell_w, 2 * cell_h, |x, y| {
            levels[(y * 4 * cell_w + x) as usize]
        })
    }

    #[test]
    fn a_one_colour_palette_gives_flats_only() {
        let font = vga_8x16();
        let colours = Colours::drawing(&[Rgb::new(40, 90, 200)]);
        let ranking = rank_picture(&noise(8, 16), &font, CellShape::Native, &colours, 50);
        assert_eq!(ranking.len(), 8);
        for rank in ranking {
            let rank = rank.expect("the picture covers every cell");
            assert_eq!(rank.flat, 0);
            assert_eq!(rank.candidates.len(), 1, "{:?}", rank.candidates);
            let flat = rank.candidates[0];
            assert_eq!((flat.glyph, flat.fg, flat.bg), (None, 0, 0));
        }
    }

    #[test]
    fn a_font_without_usable_glyph_gives_flats_only() {
        let colours = Colours::drawing(&[Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]);
        // An empty and a full glyph, natively and in a square cell that is the glyph itself.
        for (cell_w, cell_h, shape) in [(8, 16, CellShape::Native), (8, 8, CellShape::Square)] {
            let pixels = (cell_w * cell_h) as usize;
            let font = font_of(
                cell_w,
                cell_h,
                vec![vec![false; pixels], vec![true; pixels]],
            );
            let ranking = rank_picture(&noise(cell_w, cell_h), &font, shape, &colours, 50);
            for rank in ranking.into_iter().map(Option::unwrap) {
                assert!(
                    rank.candidates.iter().all(|c| c.glyph.is_none()),
                    "{cell_w}x{cell_h} {shape:?}: {:?}",
                    rank.candidates
                );
                assert_eq!(rank.candidates[0].fg, rank.flat);
            }
        }
        // A full glyph of 8 by 16 in a square cell of 16 is a band with padding on both sides:
        // no longer full, so a candidate.
        let font = font_of(8, 16, vec![vec![false; 128], vec![true; 128]]);
        let ranking = rank_picture(&noise(16, 16), &font, CellShape::Square, &colours, 50);
        let band = font.glyphs()[1].id();
        assert!(
            ranking
                .iter()
                .flatten()
                .any(|rank| rank.candidates.iter().any(|c| c.glyph == Some(band))),
            "the band is a candidate somewhere"
        );
    }

    #[test]
    fn a_cell_mostly_bare_is_empty_and_a_partly_covered_pixel_counts_at_its_alpha() {
        let (red, blue, green) = (
            oklab(Rgb::new(220, 20, 20)),
            oklab(Rgb::new(20, 20, 220)),
            oklab(Rgb::new(20, 220, 20)),
        );
        let black = [0.0; 3];
        assert!(
            CellPixels::new(2, 2, vec![red, black, black, blue], &[1.0, 0.0, 0.0, 0.4]).is_none()
        );
        assert!(
            CellPixels::new(0, 0, Vec::new(), &[]).is_none(),
            "no pixel, no cell"
        );
        // Half covered on average is not under half: the cell is drawn.
        assert!(
            CellPixels::new(2, 2, vec![red, blue, black, black], &[1.0, 1.0, 0.0, 0.0]).is_some()
        );

        // The bare pixel takes the coverage-weighted mean; the half-covered one goes halfway
        // to it. The mean of the cell is that weighted mean.
        let alpha = [1.0, 1.0, 0.5, 0.0];
        let cell = CellPixels::new(2, 2, vec![red, blue, green, black], &alpha).unwrap();
        let weighted: [f32; 3] = std::array::from_fn(|c| (red[c] + blue[c] + 0.5 * green[c]) / 2.5);
        let close = |a: [f32; 3], b: [f32; 3]| (0..3).all(|c| (a[c] - b[c]).abs() <= 1e-6);
        assert_eq!(cell.lab()[0], red);
        assert_eq!(cell.lab()[1], blue);
        assert!(close(
            cell.lab()[2],
            std::array::from_fn(|c| 0.5 * green[c] + 0.5 * weighted[c])
        ));
        assert!(
            close(cell.lab()[3], weighted),
            "{:?} {weighted:?}",
            cell.lab()[3]
        );
        assert!(close(cell.mean(), weighted));
    }

    #[test]
    fn candidates_are_the_best_first_and_favourites_are_kept() {
        let mut rng = Lcg::new(11);
        let masks: Vec<Vec<bool>> = (0..40).map(|_| random_mask(8, 16, &mut rng)).collect();
        let mut masks = masks;
        // Glyphs that are never candidates, even as favourites: an empty and a full one.
        masks.push(vec![false; 128]);
        masks.push(vec![true; 128]);
        let font = font_of(8, 16, masks);
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..42).collect();
        for texture in [0, 50, 100] {
            // The two tones of the cell are in the palette, so that glyphs can draw it.
            let (one, two) = (random_rgb(&mut rng), random_rgb(&mut rng));
            let mut palette: Vec<Rgb> = (0..4).map(|_| random_rgb(&mut rng)).collect();
            palette.extend([one, two]);
            let colours = Colours::drawing(&palette);
            let cell = cell_around(8, 16, one, two, &mut rng);
            let plain = rank_cell_shape(&cell, &table, &all, &[], &colours, texture);
            assert_eq!(plain.candidates.len(), TOP);
            assert_eq!(plain.flat, colours.nearest(cell.mean(), 1)[0]);
            let place = |glyph: Option<GlyphId>| glyph.map(|id| font.glyph_index(id).unwrap());
            for pair in plain.candidates.windows(2) {
                let key = |c: &Candidate| (c.cost, place(c.glyph), c.fg, c.bg);
                assert!(
                    key(&pair[0]).partial_cmp(&key(&pair[1])) == Some(Ordering::Less),
                    "{pair:?}"
                );
            }
            // The flat of the colour nearest to the mean is kept, or all the kept are better.
            let flat_cost = Costs::new(&cell, texture).flat(relative(
                colours.lab()[usize::from(plain.flat)],
                cell.mean(),
            ));
            let has_flat = plain
                .candidates
                .iter()
                .any(|c| (c.glyph, c.fg, c.bg) == (None, plain.flat, plain.flat));
            assert!(has_flat || plain.candidates[TOP - 1].cost <= flat_cost);

            // A favourite outside the best: kept among them in order, in its best two different
            // colours. The empty and full glyphs are not, and a favourite counts once.
            let kept: Vec<Option<usize>> =
                plain.candidates.iter().map(|c| place(c.glyph)).collect();
            let outside = (0..40).rev().find(|&i| !kept.contains(&Some(i))).unwrap();
            let id = table.infos()[outside].id;
            let favourites = [outside, 40, 41, outside];
            let with = rank_cell_shape(&cell, &table, &all, &favourites, &colours, texture);
            let key = |c: &Candidate| (c.cost, place(c.glyph), c.fg, c.bg);
            for pair in with.candidates.windows(2) {
                assert!(
                    key(&pair[0]).partial_cmp(&key(&pair[1])) == Some(Ordering::Less),
                    "{pair:?}"
                );
            }
            let without: Vec<Candidate> = with
                .candidates
                .iter()
                .copied()
                .filter(|c| c.glyph != Some(id))
                .collect();
            assert_eq!(without, plain.candidates, "the best stay");
            let entries: Vec<&Candidate> = with
                .candidates
                .iter()
                .filter(|c| c.glyph == Some(id))
                .collect();
            assert_eq!(entries.len(), 1, "a favourite is kept once");
            let alone = rank_cell_shape(&cell, &table, &[outside], &[], &colours, texture);
            let own = alone.candidates.iter().find(|c| c.glyph.is_some());
            match own {
                Some(own) => assert_eq!(entries[0], own),
                None => assert_ne!(entries[0].fg, entries[0].bg, "its best is a flat"),
            }

            // A favourite left out of `glyphs` is ranked all the same.
            let few: Vec<usize> = (0..40).filter(|&i| i != outside).take(3).collect();
            let narrow = rank_cell_shape(&cell, &table, &few, &[outside], &colours, texture);
            assert!(narrow.candidates.contains(entries[0]));
        }
    }

    #[test]
    fn quarters_lit_alike_cannot_tell_ink_from_background_at_texture_only() {
        // An 8 by 14 cell has four quarters of 4 by 7 pixels. A glyph lighting the same number
        // of pixels in each of them lights every quarter alike: at texture 100 the system is
        // degenerate, whatever that number, and the free colours are the mean.
        let (cell_w, cell_h) = (8_u32, 14_u32);
        let mut rng = Lcg::new(3);
        for lit in 1..28_u32 {
            let mask: Vec<bool> = (0..cell_w * cell_h)
                .map(|i| ((i / cell_w) % 7) * 4 + (i % cell_w) % 4 < lit)
                .collect();
            let table = GlyphTable::new(&font_of(cell_w, cell_h, vec![mask]), CellShape::Native);
            assert_eq!(table.quarter_cover(0), [lit as f32 / 28.0; 4]);
            let cell = random_cell(cell_w, cell_h, &mut rng);
            let costs = Costs::new(&cell, 100);
            assert_eq!(
                costs.fit(&table, 0).free(),
                ([0.0; 3], [0.0; 3]),
                "{lit} lit pixels in each quarter"
            );
        }
    }

    #[test]
    fn a_favourite_never_vanishes_into_the_flat() {
        let mut rng = Lcg::new(17);
        let masks: Vec<Vec<bool>> = (0..6).map(|_| random_mask(8, 16, &mut rng)).collect();
        let font = font_of(8, 16, masks);
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..6).collect();
        let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
        let colours = Colours::drawing(&[black, white]);
        // Black but for one pixel a hair lighter: every glyph is best in the flat of black, at
        // every texture.
        let mut lab = vec![oklab(black); 128];
        lab[5] = oklab(Rgb::new(2, 2, 2));
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        for texture in [0, 50, 100] {
            let plain = rank_cell_shape(&cell, &table, &all, &[], &colours, texture);
            assert_eq!(plain.candidates.len(), 1, "texture {texture}");
            assert_eq!(plain.candidates[0].glyph, None);

            // A favourite is there all the same, in its best two different colours.
            let favourite = 3;
            let with = rank_cell_shape(&cell, &table, &all, &[favourite], &colours, texture);
            assert_eq!(with.candidates.len(), 2, "texture {texture}");
            assert_eq!(with.candidates[0], plain.candidates[0]);
            let own = with.candidates[1];
            assert_eq!(own.glyph, Some(table.infos()[favourite].id));
            assert_ne!(own.fg, own.bg);
            let mask = mask_of(&table, favourite);
            let cost_in = |fg: u16, bg: u16| {
                let (fg, bg) = (
                    colours.lab()[usize::from(fg)],
                    colours.lab()[usize::from(bg)],
                );
                direct_cost(&cell, &mask, fg, bg, texture)
            };
            assert_relative(own.cost, cost_in(own.fg, own.bg), "its cost");
            assert!(
                own.cost <= cost_in(own.bg, own.fg) * (1.0 + 1e-4),
                "the other way round costs less: {own:?}"
            );
            assert!(own.cost >= with.candidates[0].cost, "the flat is the best");
        }

        // With one colour there is no pair of different colours: the flat only.
        let single = Colours::drawing(&[black]);
        let alone = rank_cell_shape(&cell, &table, &all, &[3], &single, 50);
        assert_eq!(alone.candidates.len(), 1);
        assert_eq!(alone.candidates[0].glyph, None);
    }

    #[test]
    fn a_colour_held_twice_never_inks_a_glyph_on_itself() {
        // Black at places 1 and 2 of the palette of a drawing: a glyph inked in the one on the
        // other draws a black cell, nothing of the glyph, and would stand for a favourite it
        // does not show.
        let mut rng = Lcg::new(17);
        let masks: Vec<Vec<bool>> = (0..6).map(|_| random_mask(8, 16, &mut rng)).collect();
        let font = font_of(8, 16, masks);
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..6).collect();
        let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
        let colours = Colours::drawing(&[white, black, black]);
        let mut lab = vec![oklab(black); 128];
        lab[5] = oklab(Rgb::new(2, 2, 2));
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        for texture in [0, 50, 100] {
            for favourites in [&[][..], &[3], &[0, 1, 2, 3, 4, 5]] {
                let ranked = rank_cell_shape(&cell, &table, &all, favourites, &colours, texture);
                for candidate in &ranked.candidates {
                    let (fg, bg) = (
                        colours.rgb()[usize::from(candidate.fg)],
                        colours.rgb()[usize::from(candidate.bg)],
                    );
                    assert!(
                        candidate.glyph.is_none() || fg != bg,
                        "texture {texture}, favourites {favourites:?}: {candidate:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn cell_units_grow_with_the_work() {
        // A cell is never free, so that every step of the engine moves forward.
        assert!(cell_units(1, 0, 0, 1) >= 1);
        assert!(cell_units(0, 0, 0, 0) >= 1);
        // With a preselection (`exact < glyphs`) and without (`exact >= glyphs`).
        for (glyphs, exact) in [(754, 8), (754, 64), (925, 32), (754, 754), (100, 100)] {
            let base = cell_units(128, glyphs, exact, 16);
            let what = format!("{glyphs} glyphs, {exact} exact");
            assert!(cell_units(256, glyphs, exact, 16) > base, "pixels: {what}");
            assert!(
                cell_units(64, glyphs, exact, 16) < base,
                "fewer pixels: {what}"
            );
            assert!(
                cell_units(128, glyphs + 100, exact, 16) >= base,
                "glyphs: {what}"
            );
            assert!(
                cell_units(128, glyphs, exact, 116) > base,
                "colours: {what}"
            );
            assert!(
                cell_units(128, glyphs, exact, 0) < base,
                "fewer colours: {what}"
            );
        }
        assert!(
            cell_units(128, 854, 8, 16) > cell_units(128, 754, 8, 16),
            "more to score"
        );
        for exact in 0..753 {
            assert!(
                cell_units(128, 754, exact + 1, 16) > cell_units(128, 754, exact, 16),
                "exact glyphs: {exact}"
            );
        }
        // Every glyph ranked is the work without the preselection: no glyph is scored, so it
        // costs less than all but one ranked after a preselection; and no more than `glyphs`
        // can be ranked.
        assert!(cell_units(128, 754, 754, 16) < cell_units(128, 754, 753, 16));
        assert_eq!(
            cell_units(128, 754, 754, 16),
            cell_units(128, 754, 5000, 16)
        );
        assert_eq!(cell_units(128, 0, 8, 16), cell_units(128, 0, 0, 16));
        // The ranking of a whole picture is the sum of its cells: 120 by 60 cells of 8 by 16
        // ranked among 754 glyphs, 8 of them exactly, with 16 colours, stay in the order of ten
        // million units.
        let picture = 7200 * cell_units(128, 754, 8, 16);
        assert!((5_000_000..20_000_000).contains(&picture), "{picture}");
    }

    #[test]
    fn cell_units_count_the_palette_the_cell_searches() {
        // The shortlist of colours scans the whole palette, so a cell costs in proportion to
        // it: the same added units for each colour, from a thousand to the most a palette
        // holds, in every kind of ranking.
        for (glyphs, exact) in [(754, 8), (754, 754), (100, 100)] {
            let at = |colours: usize| cell_units(128, glyphs, exact, colours);
            let per_thousand = at(2000) - at(1000);
            assert!(per_thousand > 0, "{glyphs} glyphs, {exact} exact");
            assert_eq!(at(11_000) - at(1000), 10 * per_thousand);
            let most = crate::colours::MAX_COLOURS;
            assert!(
                at(most) > 60 * per_thousand,
                "{glyphs} glyphs, {exact} exact"
            );
        }
        // With the whole palette in play the search outweighs the rest of a cell many times: the
        // engine has to count it.
        let most = crate::colours::MAX_COLOURS;
        assert!(cell_units(128, 754, 8, most) > 10 * cell_units(128, 754, 8, 16));
    }

    #[test]
    fn the_nearest_colours_of_a_cell_are_those_of_a_scan_and_follow_the_palette() {
        let mut rng = Lcg::new(23);
        let cell = random_cell(8, 16, &mut rng);
        let palette = |count: usize, rng: &mut Lcg| -> Colours {
            Colours::drawing(&(0..count).map(|_| random_rgb(rng)).collect::<Vec<_>>())
        };
        let (first, second) = (palette(40, &mut rng), palette(7, &mut rng));
        let groups = cell.groups().means;
        let check = |colours: &Colours| {
            let nearest = cell.nearest_colours(colours);
            assert_eq!(nearest.around, colours.nearest(cell.mean(), 4));
            for (found, group) in nearest.tones.iter().zip(groups) {
                assert_eq!(found, &group.map(|mean| colours.nearest(mean, 2)));
            }
        };
        // The first palette asked is kept; another is answered for itself, and the first again.
        check(&first);
        check(&first);
        check(&second);
        check(&first);
        check(&first.clone());
        // Two palettes that differ in one entry are two palettes.
        let mut altered = first.rgb().to_vec();
        altered[3] = Rgb::new(altered[3].r ^ 1, altered[3].g, altered[3].b);
        let altered = Colours::drawing(&altered);
        assert_ne!(first.fingerprint(), altered.fingerprint());
        check(&altered);
        check(&first);
    }

    #[test]
    fn a_cell_can_be_shared_between_threads() {
        fn shareable<T: Send + Sync>() {}
        shareable::<CellPixels>();
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "colour")]
    fn ranking_with_no_colour_is_refused() {
        let mut rng = Lcg::new(1);
        let font = font_of(8, 16, vec![random_mask(8, 16, &mut rng)]);
        let table = GlyphTable::new(&font, CellShape::Native);
        let cell = random_cell(8, 16, &mut rng);
        let _ = rank_cell_shape(&cell, &table, &[0], &[], &Colours::drawing(&[]), 50);
    }
}
