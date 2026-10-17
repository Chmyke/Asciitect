//! ROLE: The dither between cells: how much lighter or darker a cell is read before it is
//! ranked, so that a smooth gradient is not drawn in bands.
//! INVARIANTS: The offset of a cell depends on the strength of the dither and on the position of
//! the cell alone: never on the seed, the frame, the picture or the other cells, so every image
//! of an animation dithers alike and the same cell dithers the same way twice.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the engine that reads the offset of every cell comes in a later task of the plan"
    )
)]

/// The 4 by 4 Bayer matrix, row by row from the top: the level, from 0 to 15, of each cell of a
/// tile. Cells of near levels lie far apart, so the lightest and the darkest cells of a tile
/// alternate instead of forming a gradient of their own.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The width of the range of offsets at full strength, in OKLab lightness (black 0, white 1):
/// the lightest cell of a tile reads 0.05625 lighter than it is and the darkest 0.05625
/// darker, the levels being read at their middle.
const SPAN: f32 = 0.12;

/// The lightness added to every pixel of cell (`x`, `y`) before it is ranked, at a strength of
/// `dither`, from 0 (none) to 100 (more is the same as 100): the cell reads a little darker or
/// lighter than it is, by the Bayer pattern of its place in the tile of 4 by 4 cells.
///
/// WHY: an ordered pattern, not a spread of error. A cell then depends on its position and on
/// its own pixels alone, which a picture converted in slices needs, and the same cell of every
/// image of an animation reads alike, so that a still part of a film does not shimmer. The
/// levels are read at their middle, `(level + 1/2) / 16`, so that the offsets of a tile are
/// symmetric about 0 and the dither neither lightens nor darkens the picture on average.
pub(crate) fn offset(dither: u8, x: u32, y: u32) -> f32 {
    if dither == 0 {
        return 0.0;
    }
    let strength = f32::from(dither.min(100)) / 100.0;
    let level = f32::from(BAYER[(y & 3) as usize][(x & 3) as usize]);
    strength * SPAN * ((level + 0.5) / 16.0 - 0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::colours::Colours;
    use crate::glyphs::GlyphTable;
    use crate::math::{srgb_to_linear, to_oklab};
    use crate::methods::{density_ramp, rank_cell_density};
    use crate::rank::{CellPixels, CellRank, direct_cost, rank_cell_shape};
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

    #[test]
    fn the_dither_offset_is_the_bayer_pattern_scaled_by_the_strength() {
        for y in 0..4_u32 {
            for x in 0..4_u32 {
                // The levels are read at their middle: (level + 1/2) / 16, centred on 0.
                let level = f64::from(BAYER[y as usize][x as usize]);
                let unit = (level + 0.5) / 16.0 - 0.5;
                for dither in [1_u8, 25, 50, 100] {
                    let want = f64::from(dither) / 100.0 * 0.12 * unit;
                    let got = f64::from(offset(dither, x, y));
                    assert!(
                        (got - want).abs() < 1e-7,
                        "dither {dither} at ({x}, {y}): {got} against {want}"
                    );
                }
            }
        }
        // Sixteen cells, sixteen different offsets, from -0.05625 to 0.05625: 0.12 * (15.5/16 -
        // 1/2) at the lightest.
        let mut tile: Vec<f32> = (0..16).map(|i| offset(100, i % 4, i / 4)).collect();
        tile.sort_by(f32::total_cmp);
        assert!(tile.windows(2).all(|pair| pair[0] < pair[1]));
        assert!((tile[0] + 0.05625).abs() < 1e-6 && (tile[15] - 0.05625).abs() < 1e-6);
    }

    #[test]
    fn the_dither_offset_averages_to_zero_over_a_tile() {
        for dither in [1_u8, 33, 50, 100] {
            // Any window of 4 by 4 cells holds every level once, wherever it starts.
            for (x0, y0) in [(0, 0), (1, 0), (3, 2), (6, 5), (101, 7)] {
                let mut sum = 0.0_f64;
                for y in y0..y0 + 4 {
                    for x in x0..x0 + 4 {
                        sum += f64::from(offset(dither, x, y));
                    }
                }
                assert!(sum.abs() < 1e-6, "dither {dither} at ({x0}, {y0}): {sum}");
            }
        }
    }

    #[test]
    fn no_dither_adds_nothing_and_a_dither_past_its_bound_is_the_full_one() {
        for y in 0..4 {
            for x in 0..4 {
                assert_eq!(offset(0, x, y).to_bits(), 0.0_f32.to_bits(), "({x}, {y})");
                assert_eq!(offset(200, x, y), offset(100, x, y));
                assert_eq!(offset(u8::MAX, x, y), offset(100, x, y));
                // Half the strength is half the offset.
                assert!((offset(50, x, y) - offset(100, x, y) / 2.0).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn the_dither_is_the_same_in_every_frame() {
        // The offset has the position of the cell and the strength to go by: nothing of the
        // frame, the seed or the picture. So it repeats the same 4 by 4 tile, bit for bit,
        // wherever the cell lies and however often it is asked.
        for dither in [10_u8, 100] {
            for y in 0..8 {
                for x in 0..8 {
                    let first = offset(dither, x, y).to_bits();
                    assert_eq!(offset(dither, x, y).to_bits(), first, "asked twice");
                    for (dx, dy) in [(4, 0), (0, 4), (12, 8), (4000, 1_000_000)] {
                        let again = offset(dither, x + dx, y + dy).to_bits();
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
        let colours = Colours::drawing(&[Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]);
        let lab: Vec<[f32; 3]> = (0..128).map(|_| oklab(random_rgb(&mut rng))).collect();
        let rank = |at: (u32, u32)| {
            let cell = CellPixels::new(8, 16, lab.clone(), &[1.0; 128]).unwrap();
            let cell = cell.with_offset(offset(100, at.0, at.1));
            rank_cell_shape(&cell, &table, &glyphs, &[], &colours, 50)
        };
        assert_eq!(rank((5, 6)), rank((5, 6)));
        assert_eq!(rank((5, 6)), rank((9, 10)), "a whole tile further");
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

    /// How a cell of a row is drawn: the glyph and the two colours, the lightness the drawing
    /// has on average (the ink share between the lightness of the two colours), and the
    /// lightness the picture has there.
    #[derive(Clone, Copy, PartialEq, Debug)]
    struct Drawn {
        shade: (Option<asciitect_core::GlyphId>, u16, u16),
        lightness: f32,
        wanted: f32,
    }

    /// `rows` rows of `cols` cells of VGA 8 by 16 over a picture whose grey, from 0 to 255, is
    /// `level(x)` at column `x` of its pixels, converted with Shape to the palette black,
    /// grey, white at `dither`.
    fn convert_rows(
        cols: u32,
        rows: u32,
        level: impl Fn(u32) -> u8,
        dither: u8,
    ) -> Vec<Vec<Drawn>> {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let glyphs = table.usable_distinct(&(0..table.infos().len()).collect::<Vec<_>>());
        let palette = [
            Rgb::new(0, 0, 0),
            Rgb::new(128, 128, 128),
            Rgb::new(255, 255, 255),
        ];
        let colours = Colours::drawing(&palette);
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
                        let wanted = cell.mean()[0];
                        let cell = cell.with_offset(offset(dither, x, y));
                        let rank = rank_cell_shape(&cell, &table, &glyphs, &[], &colours, 50);
                        let best = rank.candidates[0];
                        let share = best.glyph.map_or(0.0, |id| {
                            let index = font.glyph_index(id).unwrap();
                            table.infos()[index].ink as f32 / 128.0
                        });
                        let (fg, bg) = (
                            colours.lab()[usize::from(best.fg)][0],
                            colours.lab()[usize::from(best.bg)][0],
                        );
                        Drawn {
                            shade: (best.glyph, best.fg, best.bg),
                            lightness: share * fg + (1.0 - share) * bg,
                            wanted,
                        }
                    })
                    .collect()
            })
            .collect()
    }

    /// Black to white across 64 cells, four rows of them: the four rows are what a tile of the
    /// pattern covers, so that the dither averages to nothing over them.
    fn gradient_rows(dither: u8) -> Vec<Vec<Drawn>> {
        convert_rows(64, 4, |x| (x * 255 / (64 * 8 - 1)) as u8, dither)
    }

    /// The longest run of cells drawn alike in a row.
    fn longest_run(row: &[Drawn]) -> usize {
        let mut longest = 1;
        let mut run = 1;
        for pair in row.windows(2) {
            run = if pair[0].shade == pair[1].shade {
                run + 1
            } else {
                1
            };
            longest = longest.max(run);
        }
        longest
    }

    /// How far the groups of 8 cells of a row stray from the gradient: the gap between the mean
    /// lightness drawn and the mean lightness the picture has, added up over the groups.
    fn group_error(row: &[Drawn]) -> f32 {
        row.chunks(8)
            .map(|group| {
                let drawn: f32 = group.iter().map(|cell| cell.lightness).sum();
                let wanted: f32 = group.iter().map(|cell| cell.wanted).sum();
                (drawn - wanted).abs() / group.len() as f32
            })
            .sum()
    }

    #[test]
    fn dither_breaks_the_bands_of_a_gradient() {
        let plain = gradient_rows(0);
        let dithered = gradient_rows(100);
        // A slow gradient on three colours is drawn in bands: long runs of the same shade, the
        // flat of the grey above all. The dither cuts every row's longest run short.
        for (row, (with, without)) in dithered.iter().zip(&plain).enumerate() {
            let (with, without) = (longest_run(with), longest_run(without));
            assert!(
                with < without,
                "row {row}: a run of {with} against {without}"
            );
        }
        // And the cells it mixes at the edges of the bands average to the gradient better: the
        // mean lightness of each group of 8 cells strays less from the picture's.
        let error = |rows: &[Vec<Drawn>]| rows.iter().map(|row| group_error(row)).sum::<f32>();
        let (with, without) = (error(&dithered), error(&plain));
        assert!(
            with < without,
            "the groups stray by {with} with the dither, {without} without"
        );
        // Without the dither the four rows are one row four times: the pattern is what tells
        // them apart.
        assert!(plain.windows(2).all(|pair| pair[0] == pair[1]));
        assert!(dithered.windows(2).any(|pair| pair[0] != pair[1]));
    }

    #[test]
    fn a_flat_area_the_palette_has_stays_flat_under_the_full_dither() {
        // The dither adds up to 0.06 of lightness; the grey is 0.4 from the next colour. A
        // cell that is exactly a palette colour is not worth a glyph, however it is offset.
        let rows = convert_rows(16, 4, |_| 128, 100);
        for (y, row) in rows.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                assert_eq!(cell.shade, (None, 1, 1), "cell ({x}, {y})");
            }
        }
    }
}
