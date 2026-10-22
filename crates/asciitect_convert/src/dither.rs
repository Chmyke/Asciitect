//! ROLE: The dither between cells: how much lighter or darker a cell is read before it is
//! ranked, so that a smooth gradient is not drawn in bands.
//! INVARIANTS: The offset of a cell depends on the strength of the dither, the position of the
//! cell, its own mean lightness and the colours alone: never on the seed, the frame or the other
//! cells, so every image of an animation dithers alike and the same cell dithers the same way
//! twice. It is under half a tone step of the colours around the cell, so a cell exactly on a
//! colour is still nearest to that colour, and a cell between two colours is never read beyond
//! either of them.

use crate::colours::Colours;
use crate::rank::CellPixels;

/// The 4 by 4 Bayer matrix, row by row from the top: the level, from 0 to 15, of each cell of a
/// tile. Cells of near levels lie far apart, so the lightest and the darkest cells of a tile
/// alternate instead of forming a gradient of their own.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// Where cell (`x`, `y`) lies in the Bayer tile, from -15/32 to 15/32, as a share of a tone
/// step: the levels are read at their middle, `(level + 1/2) / 16 - 1/2`, so that the 16 cells
/// of a tile are symmetric about 0 and none reaches half a step.
fn swing(x: u32, y: u32) -> f32 {
    let level = f32::from(BAYER[(y & 3) as usize][(x & 3) as usize]);
    (level + 0.5) / 16.0 - 0.5
}

/// The lightness added to every pixel of cell (`x`, `y`) before it is ranked, at a strength of
/// `dither` from 0 (none) to 100 (more is the same as 100): the cell reads a little darker or
/// lighter than it is, by the Bayer pattern of its place in the tile of 4 by 4 cells, over one
/// tone step of `colours` around `lightness`, the lightness of the cell as the picture has it
/// (`CellPixels::plain_mean`). A cell between two lightnesses of the colours is never read
/// beyond either of them. No offset when `colours` has fewer than two lightnesses.
///
/// WHY: an ordered pattern, not a spread of error. A cell then depends on its position, its own
/// pixels and the colours alone, which a picture converted in slices needs, and the same cell of
/// every image of an animation reads alike, so that a still part of a film does not shimmer.
/// The size is one tone step, the gap between the two lightnesses that hold the cell, as in a
/// classic ordered dither: a fixed size would be nothing against the wide steps of two or three
/// colours and speckle the flats of thirty. The swing stays under half a step, so a cell
/// exactly on a colour is still nearest to it, and a cell between two colours is spread
/// between them. It is held at those two: a cell near one of them would otherwise swing past
/// it by most of the wide gap it lies in, and where the next gap is narrower, read nearer to a
/// colour beyond. The levels of the pattern are symmetric about 0, so the dither neither
/// lightens nor darkens on average a cell that is not held.
pub(crate) fn offset(dither: u8, colours: &Colours, lightness: f32, x: u32, y: u32) -> f32 {
    if dither == 0 {
        return 0.0;
    }
    let step = colours.tone_step(lightness);
    if step <= 0.0 {
        return 0.0;
    }
    let strength = f32::from(dither.min(100)) / 100.0;
    let swung = strength * step * swing(x, y);
    match colours.tones_around(lightness) {
        // `max` then `min` rather than `clamp`, which a NaN would make panic.
        Some((below, above)) => swung.max(below - lightness).min(above - lightness),
        None => swung,
    }
}

/// `cell` read with the dither of its place: its lightness raised by `offset` of its own mean.
///
/// WHY: the size of the offset follows the lightness the picture has, not the one the cell
/// already reads at, so dithering a cell again gives the same cell, not a doubled offset.
pub(crate) fn dithered(
    cell: CellPixels,
    colours: &Colours,
    dither: u8,
    x: u32,
    y: u32,
) -> CellPixels {
    let offset = offset(dither, colours, cell.plain_mean()[0], x, y);
    cell.with_offset(offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::glyphs::GlyphTable;
    use crate::math::{srgb_to_linear, to_oklab};
    use crate::methods::{density_ramp, rank_cell_density};
    use crate::rank::{CellRank, direct_cost, rank_cell_shape};
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;
    use crate::testing::{Lcg, vga_8x16};
    use asciitect_core::{CellShape, Rgb};

    /// The 4 by 4 Bayer matrix, written out: row by row from the top, 0 to 15.
    const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

    fn oklab(colour: Rgb) -> [f32; 3] {
        to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
    }

    fn random_rgb(rng: &mut Lcg) -> Rgb {
        Rgb::new(rng.byte(), rng.byte(), rng.byte())
    }

    /// `count` (at least 2) greys evenly spaced in sRGB, from black to white.
    fn greys(count: u32) -> Vec<Rgb> {
        (0..count)
            .map(|i| {
                let level = (i * 255 / (count - 1)) as u8;
                Rgb::new(level, level, level)
            })
            .collect()
    }

    /// The lightnesses of `colours`, in OKLab, in the order of their places.
    fn tones_of(colours: &Colours) -> Vec<f32> {
        colours.lab().iter().map(|colour| colour[0]).collect()
    }

    #[test]
    fn the_dither_offset_is_the_bayer_pattern_over_one_tone_step() {
        let colours = Colours::drawing(&greys(3));
        let tones = tones_of(&colours);
        let (low, high) = (tones[1] - tones[0], tones[2] - tones[1]);
        // The lightness of a cell, and the tone step around it: between the lower two tones,
        // between the upper two, on a tone (the gap to its nearest neighbour), outside them.
        let cells = [
            ((tones[0] + tones[1]) / 2.0, low),
            ((tones[1] + tones[2]) / 2.0, high),
            (tones[1], low.min(high)),
            (tones[0], low),
            (tones[2], high),
            (-0.2, low),
            (1.3, high),
        ];
        for (lightness, step) in cells {
            for y in 0..4_u32 {
                for x in 0..4_u32 {
                    // The levels are read at their middle: (level + 1/2) / 16, centred on 0.
                    let level = f64::from(BAYER[y as usize][x as usize]);
                    let unit = (level + 0.5) / 16.0 - 0.5;
                    for dither in [1_u8, 25, 50, 100] {
                        let want = f64::from(dither) / 100.0 * f64::from(step) * unit;
                        let got = f64::from(offset(dither, &colours, lightness, x, y));
                        assert!(
                            (got - want).abs() < 1e-7,
                            "lightness {lightness}, dither {dither} at ({x}, {y}): {got} against {want}"
                        );
                    }
                }
            }
            // Sixteen cells, sixteen different offsets, from -15/32 to 15/32 of the step.
            let mut tile: Vec<f32> = (0..16)
                .map(|i| offset(100, &colours, lightness, i % 4, i / 4))
                .collect();
            tile.sort_by(f32::total_cmp);
            assert!(tile.windows(2).all(|pair| pair[0] < pair[1]));
            assert!((tile[0] + step * 15.0 / 32.0).abs() < 1e-6);
            assert!((tile[15] - step * 15.0 / 32.0).abs() < 1e-6);
        }
    }

    #[test]
    fn the_dither_offset_averages_to_zero_over_a_tile() {
        for count in [2, 3, 16] {
            let colours = Colours::drawing(&greys(count));
            let tones = tones_of(&colours);
            // Cells the dither does not hold at a tone: halfway between two, on one, beyond
            // them all (`a_cell_between_two_tones_is_never_read_beyond_them` has the others).
            let mut cells: Vec<f32> = tones
                .windows(2)
                .map(|pair| (pair[0] + pair[1]) / 2.0)
                .collect();
            cells.extend([tones[1], -0.1, 1.1]);
            for lightness in cells {
                for dither in [1_u8, 33, 50, 100] {
                    // Any window of 4 by 4 cells holds every level once, wherever it starts.
                    for (x0, y0) in [(0, 0), (1, 0), (3, 2), (6, 5), (101, 7)] {
                        let mut sum = 0.0_f64;
                        for y in y0..y0 + 4 {
                            for x in x0..x0 + 4 {
                                sum += f64::from(offset(dither, &colours, lightness, x, y));
                            }
                        }
                        assert!(
                            sum.abs() < 1e-6,
                            "{count} greys, lightness {lightness}, dither {dither} at ({x0}, {y0}): {sum}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn no_dither_adds_nothing_and_a_dither_past_its_bound_is_the_full_one() {
        let colours = Colours::drawing(&greys(4));
        let tones = tones_of(&colours);
        // Halfway between two tones: a cell the dither does not hold at either.
        let lightness = (tones[0] + tones[1]) / 2.0;
        for y in 0..4 {
            for x in 0..4 {
                let at = |dither: u8| offset(dither, &colours, lightness, x, y);
                assert_eq!(at(0).to_bits(), 0.0_f32.to_bits(), "({x}, {y})");
                assert_eq!(at(200), at(100));
                assert_eq!(at(u8::MAX), at(100));
                // Half the strength is half the offset.
                assert!((at(50) - at(100) / 2.0).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn a_set_of_fewer_than_two_tones_is_not_dithered() {
        // No gap between tones, no step to swing over.
        let one = Colours::drawing(&[Rgb::new(90, 90, 90)]);
        let twice = Colours::drawing(&[Rgb::new(90, 90, 90), Rgb::new(90, 90, 90)]);
        let none = Colours::drawing(&[]);
        for colours in [&one, &twice, &none] {
            for y in 0..4 {
                for x in 0..4 {
                    for lightness in [0.0, 0.3, 0.9] {
                        let got = offset(100, colours, lightness, x, y);
                        assert_eq!(got.to_bits(), 0.0_f32.to_bits());
                    }
                }
            }
        }
    }

    #[test]
    fn the_swing_stays_under_half_a_tone_step_so_a_cell_on_a_colour_stays_on_it() {
        for count in [2, 3, 8, 16, 32] {
            let colours = Colours::drawing(&greys(count));
            let tones = tones_of(&colours);
            let nearest = |lightness: f32| {
                let gap = |t: &&f32| (**t - lightness).abs();
                tones
                    .iter()
                    .min_by(|a, b| gap(a).total_cmp(&gap(b)))
                    .copied()
            };
            // A sweep of cells across and past the range of the tones, and each tone itself.
            let mut asked: Vec<f32> = (-20..=120).map(|i| i as f32 / 100.0).collect();
            asked.extend(tones.iter().copied());
            for lightness in asked {
                let step = colours.tone_step(lightness);
                for y in 0..4 {
                    for x in 0..4 {
                        let swing = offset(100, &colours, lightness, x, y);
                        assert!(
                            swing.abs() < step / 2.0 || swing == 0.0,
                            "{count} greys, lightness {lightness}: {swing} against a step of {step}"
                        );
                    }
                }
            }
            for &tone in &tones {
                for y in 0..4 {
                    for x in 0..4 {
                        let read = tone + offset(100, &colours, tone, x, y);
                        assert_eq!(nearest(read), Some(tone), "{count} greys, tone {tone}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_cell_between_two_tones_is_never_read_beyond_them() {
        // Black, grey 127 and white: tones 0, 0.5965 and 1, two gaps that differ. A cell just
        // under the grey swings over the wide gap, 0.5965, and a swing of 15/32 of it would
        // read it nearer to white than to the grey, a colour beyond both of its own.
        let colours = Colours::drawing(&greys(3));
        let tones = tones_of(&colours);
        assert!((tones[1] - 0.5965).abs() < 1e-3, "{tones:?}");
        for pair in tones.windows(2) {
            let (low, high) = (pair[0], pair[1]);
            for i in 1..200 {
                let lightness = low + (high - low) * i as f32 / 200.0;
                for y in 0..4 {
                    for x in 0..4 {
                        let read = lightness + offset(100, &colours, lightness, x, y);
                        assert!(
                            (low - 1e-6..=high + 1e-6).contains(&read),
                            "a cell at {lightness}, between {low} and {high}, read at {read}"
                        );
                    }
                }
            }
        }
        // A whole cell just under the grey is read at the grey at most, by every cell of a tile.
        let near = tones[1] - 0.01;
        for y in 0..4 {
            for x in 0..4 {
                let cell = CellPixels::new(8, 16, vec![[near, 0.0, 0.0]; 128], &[1.0; 128]);
                let read = dithered(cell.unwrap(), &colours, 100, x, y).mean()[0];
                assert!(read <= tones[1] + 1e-6, "({x}, {y}) read at {read}");
            }
        }
    }

    #[test]
    fn the_dither_is_the_same_in_every_frame() {
        // The offset has the position of the cell, the strength, the colours and the lightness
        // of the cell to go by: nothing of the frame or the seed. So it repeats the same 4 by 4
        // tile, bit for bit, wherever the cell lies and however often it is asked.
        let colours = Colours::drawing(&greys(3));
        for dither in [10_u8, 100] {
            for y in 0..8 {
                for x in 0..8 {
                    let first = offset(dither, &colours, 0.37, x, y).to_bits();
                    assert_eq!(
                        offset(dither, &colours, 0.37, x, y).to_bits(),
                        first,
                        "asked twice"
                    );
                    for (dx, dy) in [(4, 0), (0, 4), (12, 8), (4000, 1_000_000)] {
                        let again = offset(dither, &colours, 0.37, x + dx, y + dy).to_bits();
                        assert_eq!(again, first, "({x}, {y}) moved by ({dx}, {dy})");
                    }
                }
            }
        }
        // A cell ranked twice at one position, as in two frames that agree there, is ranked
        // alike; the seed of the settings is not an input.
        let mut rng = Lcg::new(9);
        let table = GlyphTable::new(&vga_8x16(), CellShape::Native);
        let glyphs = table.usable_distinct(&(0..table.infos().len()).collect::<Vec<_>>());
        let lab: Vec<[f32; 3]> = (0..128).map(|_| oklab(random_rgb(&mut rng))).collect();
        let rank = |at: (u32, u32)| {
            let cell = CellPixels::new(8, 16, lab.clone(), &[1.0; 128]).unwrap();
            let cell = dithered(cell, &colours, 100, at.0, at.1);
            rank_cell_shape(&cell, &table, &glyphs, &[], &colours, 50)
        };
        assert_eq!(rank((5, 6)), rank((5, 6)));
        assert_eq!(rank((5, 6)), rank((9, 10)), "a whole tile further");
    }

    #[test]
    fn a_cell_is_dithered_by_the_lightness_the_picture_has_and_never_twice() {
        let mut rng = Lcg::new(61);
        let colours = Colours::drawing(&greys(5));
        let (lab, alpha) = random_pixels(8, 16, true, &mut rng);
        let cell = || CellPixels::new(8, 16, lab.clone(), &alpha).unwrap();
        let plain = cell().plain_mean()[0];
        let once = dithered(cell(), &colours, 100, 3, 2);
        assert_eq!(once.offset(), offset(100, &colours, plain, 3, 2));
        assert_eq!(once.plain_mean()[0], plain);
        assert!(once.offset() != 0.0);
        // Dithering the dithered cell gives the same cell, not an offset on an offset.
        let twice = dithered(cell().with_offset(0.5), &colours, 100, 3, 2);
        assert_eq!(twice.offset(), once.offset());
        assert_eq!(twice.mean(), once.mean());
        // And no dither is no offset.
        assert_eq!(dithered(once, &colours, 0, 3, 2).mean(), cell().mean());
    }

    // ----- the offset reaches the ranking -----

    /// A cell of `cell_w` by `cell_h` pixels around two random tones, each pixel a little
    /// lighter than its tone, and the coverage of its pixels: all of it, or, for a cell drawn
    /// `partly`, a pixel in three only part of it.
    fn random_pixels(
        cell_w: u32,
        cell_h: u32,
        partly: bool,
        rng: &mut Lcg,
    ) -> (Vec<[f32; 3]>, Vec<f32>) {
        let (one, two) = (random_rgb(rng), random_rgb(rng));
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
        let alpha = (0..cell_w * cell_h)
            .map(|_| {
                if partly && rng.below(3) == 0 {
                    0.5 + rng.below(50) as f32 / 100.0
                } else {
                    1.0
                }
            })
            .collect();
        (lab, alpha)
    }

    /// The cell with `offset` through `CellPixels::with_offset`, and the cell that really is
    /// that much lighter: every pixel of it lighter by `offset`. They must rank alike.
    fn both_ways(
        lab: &[[f32; 3]],
        alpha: &[f32],
        size: (u32, u32),
        offset: f32,
    ) -> (CellPixels, CellPixels) {
        let offset_cell = CellPixels::new(size.0, size.1, lab.to_vec(), alpha)
            .unwrap()
            .with_offset(offset);
        let lighter = lab.iter().map(|&[l, a, b]| [l + offset, a, b]).collect();
        let lighter_cell = CellPixels::new(size.0, size.1, lighter, alpha).unwrap();
        (offset_cell, lighter_cell)
    }

    /// Whether two rankings keep the same candidates at the same costs, within a rounding. The
    /// candidates are compared by glyph and colours, not by place: two ways to draw a cell can
    /// cost the same in theory (a glyph and its complement in swapped colours), and then
    /// rounding decides which comes first, differently for two cells of nearly equal pixels.
    fn assert_same_ranking(got: &CellRank, want: &CellRank, what: &str) {
        assert_eq!(got.flat, want.flat, "{what}: the flat");
        for rank in [got, want] {
            assert!(
                rank.candidates
                    .windows(2)
                    .all(|pair| pair[0].cost <= pair[1].cost + 1e-6),
                "{what}: not best first: {:?}",
                rank.candidates
            );
        }
        let by_way = |rank: &CellRank| {
            let mut ways = rank.candidates.clone();
            ways.sort_by_key(|c| (c.glyph.map(|id| id.0), c.fg, c.bg));
            ways
        };
        let (got, want) = (by_way(got), by_way(want));
        assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
        for (a, b) in got.iter().zip(&want) {
            assert_eq!(
                (a.glyph, a.fg, a.bg),
                (b.glyph, b.fg, b.bg),
                "{what}: {got:?} against {want:?}"
            );
            assert!(
                (a.cost - b.cost).abs() <= 1e-5,
                "{what}: {a:?} against {b:?}"
            );
        }
    }

    /// The mask of glyph `index` of `table`, one flag per pixel of the cell, row by row.
    fn mask_of(table: &GlyphTable, index: usize) -> Vec<bool> {
        let (cell_w, cell_h) = table.cell_size();
        (0..(cell_w * cell_h) as usize)
            .map(|i| (table.bits(index)[i / 64] >> (i % 64)) & 1 == 1)
            .collect()
    }

    const OFFSETS: [f32; 6] = [-0.05625, -0.02, 0.0, 0.01, 0.03, 0.05625];

    #[test]
    fn shape_and_blocks_rank_a_dithered_cell_as_the_cell_made_lighter() {
        let mut rng = Lcg::new(41);
        let font = vga_8x16();
        let mut changed = 0;
        for shape in [CellShape::Native, CellShape::Square] {
            let table = GlyphTable::new(&font, shape);
            let size = table.cell_size();
            let all: Vec<usize> = (0..table.infos().len()).collect();
            let glyphs = table.usable_distinct(&all);
            let blocks = table.block_distinct(&all);
            let favourites = [glyphs[5], glyphs[40], blocks[0]];
            for draw in 0..24_usize {
                let (lab, alpha) = random_pixels(size.0, size.1, draw % 2 == 1, &mut rng);
                let palette: Vec<Rgb> = (0..6).map(|_| random_rgb(&mut rng)).collect();
                let colours = Colours::drawing(&palette);
                let offset = OFFSETS[draw % OFFSETS.len()];
                let texture = [0, 50, 100][draw / 2 % 3];
                let (dithered, lighter) = both_ways(&lab, &alpha, size, offset);
                let what = format!("{shape:?} draw {draw}, offset {offset}, texture {texture}");

                let got =
                    rank_cell_shape(&dithered, &table, &glyphs, &favourites, &colours, texture);
                let want =
                    rank_cell_shape(&lighter, &table, &glyphs, &favourites, &colours, texture);
                assert_same_ranking(&got, &want, &format!("Shape, {what}"));
                // And what each candidate costs is what drawing it over the lighter picture
                // costs, pixel by pixel.
                for candidate in &got.candidates {
                    let mask = candidate.glyph.map_or_else(
                        || vec![false; (size.0 * size.1) as usize],
                        |id| mask_of(&table, font.glyph_index(id).unwrap()),
                    );
                    let (fg, bg) = (
                        colours.lab()[usize::from(candidate.fg)],
                        colours.lab()[usize::from(candidate.bg)],
                    );
                    let direct = direct_cost(&lighter, &mask, fg, bg, texture);
                    assert!(
                        (candidate.cost - direct).abs() <= 1e-5 + 1e-4 * direct,
                        "{what}: {candidate:?} costs {direct} drawn over the lighter cell"
                    );
                }

                let got = crate::methods::rank_cell_blocks(
                    &dithered,
                    &table,
                    &blocks,
                    &favourites,
                    &colours,
                    texture,
                );
                let want = crate::methods::rank_cell_blocks(
                    &lighter,
                    &table,
                    &blocks,
                    &favourites,
                    &colours,
                    texture,
                );
                assert_same_ranking(&got, &want, &format!("Blocks, {what}"));

                // The offset is not a no-op: it changes the best way to draw some cells.
                let plain = CellPixels::new(size.0, size.1, lab, &alpha).unwrap();
                let undithered = rank_cell_shape(&plain, &table, &glyphs, &[], &colours, texture);
                let best = |rank: &CellRank| {
                    let first = rank.candidates[0];
                    (first.glyph, first.fg, first.bg)
                };
                let with = rank_cell_shape(&dithered, &table, &glyphs, &[], &colours, texture);
                changed += usize::from(best(&undithered) != best(&with));
            }
        }
        assert!(
            changed >= 5,
            "the offset changed the best of only {changed} cells"
        );
    }

    #[test]
    fn density_ranks_a_dithered_cell_as_the_cell_made_lighter() {
        let mut rng = Lcg::new(43);
        let font = vga_8x16();
        let mut changed = 0;
        for shape in [CellShape::Native, CellShape::Square] {
            let table = GlyphTable::new(&font, shape);
            let size = table.cell_size();
            let ramp = density_ramp(&table, &(0..table.infos().len()).collect::<Vec<_>>());
            for draw in 0..30_usize {
                let (lab, alpha) = random_pixels(size.0, size.1, draw % 2 == 1, &mut rng);
                let palette: Vec<Rgb> = (0..5).map(|_| random_rgb(&mut rng)).collect();
                let colours = Colours::drawing(&palette);
                let offset = OFFSETS[draw % OFFSETS.len()];
                let (dithered, lighter) = both_ways(&lab, &alpha, size, offset);
                let got = rank_cell_density(&dithered, &ramp, &table, &colours);
                let want = rank_cell_density(&lighter, &ramp, &table, &colours);
                assert_same_ranking(
                    &got,
                    &want,
                    &format!("Density, {shape:?} draw {draw}, offset {offset}"),
                );
                let plain = CellPixels::new(size.0, size.1, lab, &alpha).unwrap();
                let undithered = rank_cell_density(&plain, &ramp, &table, &colours);
                changed += usize::from(got.candidates[0] != undithered.candidates[0]);
            }
        }
        assert!(
            changed >= 5,
            "the offset changed the best of only {changed} cells"
        );
    }

    #[test]
    fn an_offset_moves_the_mean_and_nothing_around_it() {
        let mut rng = Lcg::new(53);
        let (lab, alpha) = random_pixels(8, 16, true, &mut rng);
        let plain = CellPixels::new(8, 16, lab.clone(), &alpha).unwrap();
        let moved = CellPixels::new(8, 16, lab, &alpha)
            .unwrap()
            .with_offset(0.04);
        let (mean, shifted) = (plain.mean(), moved.mean());
        assert_eq!(shifted[1..], mean[1..], "only the lightness moves");
        assert!((shifted[0] - mean[0] - 0.04).abs() < 1e-6);
        // The tones of the cell move with it, and what is taken around the mean does not.
        let (before, after) = (plain.groups(), moved.groups());
        assert_eq!(before.bits, after.bits);
        for (a, b) in before.means.iter().zip(&after.means) {
            match (a, b) {
                (Some(a), Some(b)) => assert!((b[0] - a[0] - 0.04).abs() < 1e-6),
                (None, None) => {}
                _ => panic!("a tone appeared or vanished"),
            }
        }
        // It replaces an earlier offset, it does not add to it, and 0 gives the plain cell.
        let back = moved.with_offset(0.0);
        assert_eq!(back.mean(), mean);
        assert_eq!(back.groups().means, plain.groups().means);
        let twice = back.with_offset(0.03).with_offset(0.05);
        assert!((twice.mean()[0] - mean[0] - 0.05).abs() < 1e-6);
    }

    // ----- the bands of a gradient -----

    /// How a cell of a row is drawn: the glyph (none for a flat) and the places of the ink and
    /// of the background colour.
    type Shade = (Option<asciitect_core::GlyphId>, u16, u16);

    /// `rows` rows of `cols` cells of VGA 8 by 16 over a picture whose grey, from 0 to 255, is
    /// `level(x)` at column `x` of its pixels, converted with Shape at `texture` to `palette`
    /// at `dither`.
    fn convert_rows(
        cols: u32,
        rows: u32,
        level: impl Fn(u32) -> u8,
        palette: &[Rgb],
        dither: u8,
        texture: u8,
    ) -> Vec<Vec<Shade>> {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&(0..table.infos().len()).collect::<Vec<_>>());
        let colours = Colours::drawing(palette);
        let mut rgba = Vec::new();
        for _ in 0..rows * 16 {
            for x in 0..cols * 8 {
                let level = level(x);
                rgba.extend_from_slice(&[level, level, level, 255]);
            }
        }
        let source = Source {
            width: cols * 8,
            height: rows * 16,
            rgba: rgba.into(),
        };
        let area = Area {
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
        };
        let samples = sample(&source, area, cols, rows, 8, 16);
        let adjusted = adjust(&samples, &Settings::default());
        (0..rows)
            .map(|y| {
                (0..cols)
                    .map(|x| {
                        let cell = CellPixels::of(&adjusted, cols, 8, 16, x, y).unwrap();
                        let cell = dithered(cell, &colours, dither, x, y);
                        let rank = rank_cell_shape(&cell, &table, &glyphs, &[], &colours, texture);
                        let best = rank.candidates[0];
                        (best.glyph, best.fg, best.bg)
                    })
                    .collect()
            })
            .collect()
    }

    /// Black to white across 64 cells, four rows of them (the four rows are what a tile of the
    /// pattern covers), converted to `palette` at `dither`, at the default detail against
    /// texture.
    fn gradient_rows(palette: &[Rgb], dither: u8) -> Vec<Vec<Shade>> {
        convert_rows(
            64,
            4,
            |x| (x * 255 / (64 * 8 - 1)) as u8,
            palette,
            dither,
            50,
        )
    }

    /// The longest run of cells drawn alike in each row.
    fn longest_runs(rows: &[Vec<Shade>]) -> Vec<usize> {
        rows.iter()
            .map(|row| {
                let mut longest = 1;
                let mut run = 1;
                for pair in row.windows(2) {
                    run = if pair[0] == pair[1] { run + 1 } else { 1 };
                    longest = longest.max(run);
                }
                longest
            })
            .collect()
    }

    /// How many cells are not the flat of the palette colour the picture is, over pictures of
    /// each colour of `palette` in turn, 4 by 4 cells (a whole tile) each, converted at
    /// `dither` and `texture`; and how many cells that is in all.
    fn cells_off_the_flat(palette: &[Rgb], dither: u8, texture: u8) -> (usize, usize) {
        let (mut off, mut all) = (0, 0);
        for (place, colour) in palette.iter().enumerate() {
            let flat = (None, place as u16, place as u16);
            for row in convert_rows(4, 4, |_| colour.r, palette, dither, texture) {
                off += row.iter().filter(|&&shade| shade != flat).count();
                all += row.len();
            }
        }
        (off, all)
    }

    #[test]
    fn dither_never_lengthens_a_band_of_a_gradient_and_shortens_those_of_two_and_three_colours() {
        // A slow gradient from black to white, on evenly spaced greys, is drawn in bands:
        // runs of cells drawn alike. At full strength no row's longest run is longer, and with
        // two or three colours, where the bands are widest, it is shorter.
        for count in [2, 3, 8, 16] {
            let palette = greys(count);
            let plain = longest_runs(&gradient_rows(&palette, 0));
            let full = longest_runs(&gradient_rows(&palette, 100));
            for (row, (with, without)) in full.iter().zip(&plain).enumerate() {
                assert!(
                    with <= without,
                    "{count} greys, row {row}: a run of {with} with the dither, {without} without"
                );
                if count <= 3 {
                    assert!(
                        with < without,
                        "{count} greys, row {row}: a run of {with} with the dither, {without} without"
                    );
                }
            }
        }
    }

    #[test]
    fn a_stronger_dither_never_leaves_a_longer_band_for_two_and_three_colours() {
        for count in [2, 3] {
            let palette = greys(count);
            let half = longest_runs(&gradient_rows(&palette, 50));
            let full = longest_runs(&gradient_rows(&palette, 100));
            let plain = longest_runs(&gradient_rows(&palette, 0));
            for row in 0..half.len() {
                assert!(
                    full[row] <= half[row] && half[row] <= plain[row],
                    "{count} greys, row {row}: runs of {} without, {} at 50, {} at 100",
                    plain[row],
                    half[row],
                    full[row]
                );
            }
        }
    }

    #[test]
    fn a_flat_area_on_a_palette_colour_stays_flat_at_full_dither_when_only_detail_counts() {
        // The swing is under half a step, so the colour is still the nearest, and a glyph of the
        // next colour costs more at every pixel it lights than the flat does: for 2, 3, 8 and 16
        // greys, every colour of each, every cell of the tile.
        for count in [2, 3, 8, 16] {
            let (off, all) = cells_off_the_flat(&greys(count), 100, 0);
            assert_eq!(
                off, 0,
                "{count} greys: {off} of {all} cells are not the flat"
            );
        }
    }

    #[test]
    fn a_flat_area_on_a_palette_colour_stays_flat_at_the_default_texture_up_to_a_dither_of_50() {
        // With texture in the cost, a glyph that mixes the colour with the next, in the share
        // the swing calls for, costs less than the flat once the swing is large enough: at
        // texture 50, measured, from a dither of 55 on, and at the full dither a quarter to
        // nearly a half of the cells of a flat area (14 of 48 with three greys, 116 of 256 with
        // sixteen) are such a mix. Up to a dither of 50 none is, for any of the four palettes.
        for count in [2, 3, 8, 16] {
            let (off, all) = cells_off_the_flat(&greys(count), 50, 50);
            assert_eq!(
                off, 0,
                "{count} greys: {off} of {all} cells are not the flat"
            );
        }
    }
}
