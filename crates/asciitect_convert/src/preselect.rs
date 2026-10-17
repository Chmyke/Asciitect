//! ROLE: The cheap pass before the exact ranking of the Shape method: it scores every glyph that
//! may be used against the two tones of a cell and keeps the few that can draw it, so that the
//! live preview ranks only those exactly. Also the effort of a conversion, which says how many
//! glyphs are ranked exactly.
//! INVARIANTS: The score of a glyph is `(1 - t) * shape + t * density`, `t` being `texture /
//! 100`; both terms count pixels of the cell, from 0 (a perfect match) up. Only `+ - * /` act on
//! floats, in a fixed order. The glyphs kept are those of the lowest scores, a tie going to the
//! glyph that comes first in the table, and come back best first. A glyph whose mask is empty or
//! full in the cell is never kept, as in the exact ranking.

#![cfg_attr(
    not(any(test, feature = "testing")),
    expect(
        dead_code,
        reason = "the engine that picks an effort and runs the preselection comes in a later task of the plan"
    )
)]

use std::cmp::Ordering;

use crate::colours::{Colours, distance};
use crate::glyphs::GlyphTable;
use crate::rank::{CellPixels, TOP};

/// How much of the work a conversion does: the live preview, or the final result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    /// Each cell ranks only the best `PREVIEW_GLYPHS` glyphs of the preselection exactly.
    Preview,
    /// Each cell ranks the best `FULL_GLYPHS` glyphs of the preselection exactly, or every glyph.
    Full,
}

/// The glyphs a cell ranks exactly in the preview. The plan asks for the most of 8, 16 and 32
/// that rank a whole drawing within 15 ms; the probe measures none that does (see the plan,
/// "État"), so this is the least, the nearest to the budget.
pub const PREVIEW_GLYPHS: usize = 8;

/// The glyphs a cell ranks exactly in the final result, `None` for all of them. The plan asks
/// for `None` if ranking every glyph takes 120 ms or less, else for the most of 32, 64 and 128
/// that do; the probe measures none that does (see the plan, "État"), so this is the least, the
/// nearest to the budget.
pub const FULL_GLYPHS: Option<usize> = Some(32);

// Checked when the crate is built: the preview ranks at least as many glyphs as a cell keeps
// candidates, and the final result never fewer than the preview.
const _: () = {
    assert!(PREVIEW_GLYPHS >= TOP);
    if let Some(full) = FULL_GLYPHS {
        assert!(full >= PREVIEW_GLYPHS);
    }
};

impl Effort {
    /// How many glyphs a cell ranks exactly at this effort: `None` is every glyph, and then no
    /// preselection is needed.
    pub fn glyphs(self) -> Option<usize> {
        match self {
            Self::Preview => Some(PREVIEW_GLYPHS),
            Self::Full => FULL_GLYPHS,
        }
    }
}

/// The `keep` glyphs of `allowed` (places in `table`, each once) that best suit `cell`, best
/// first.
///
/// A glyph suits a cell when its mask follows the split of the cell into two tones, whichever
/// tone takes the ink (`shape`: the pixels where the mask and the split disagree, or agree,
/// whichever are fewer), and when its amount of ink is what mixing the palette colours of the
/// two tones into the mean of the cell would need (`density`: the gap, in pixels, to that
/// amount or to its complement). Detail only (texture 0) weighs only the shape, texture only
/// (100) only the density, as the exact cost does.
///
/// WHY: the exact ranking costs the same for the first glyph and the last, and a font may have
/// hundreds. This pass costs two popcounts and a few operations a glyph, and its mistakes only
/// cost a glyph that was nearly as good: the exact ranking decides among those it keeps.
pub(crate) fn preselect(
    cell: &CellPixels,
    table: &GlyphTable,
    allowed: &[usize],
    colours: &Colours,
    texture: u8,
    keep: usize,
) -> Vec<usize> {
    debug_assert_eq!(
        table.cell_size(),
        cell.cell_size(),
        "the table fits the cell"
    );
    if keep == 0 {
        return Vec::new();
    }
    let (cell_w, cell_h) = cell.cell_size();
    let pixels = cell_w * cell_h;
    let texture = f32::from(texture.min(100)) / 100.0;
    let detail = 1.0 - texture;
    let tones = &cell.groups().bits;
    // The ink a glyph needs to mix the two nearest colours into the mean, or the colours the
    // other way round, in pixels.
    let mix = mix_position(cell, colours);
    let ink_low = mix * pixels as f32;
    let ink_high = (1.0 - mix) * pixels as f32;

    // Scores wait in `pool` until it holds twice `keep` of them; then the `keep` best are
    // picked out, and the worst of those becomes the bar a score must pass to join.
    let room = keep.saturating_mul(2);
    let mut pool: Vec<(f32, usize)> = Vec::with_capacity(room.min(allowed.len()));
    let mut bar: Option<(f32, usize)> = None;
    for &index in allowed {
        if !table.is_usable(index) {
            continue;
        }
        let apart: u32 = tones
            .iter()
            .zip(table.bits(index))
            .map(|(&tone, &mask)| (tone ^ mask).count_ones())
            .sum();
        let shape = apart.min(pixels - apart) as f32;
        let ink = table.infos()[index].ink as f32;
        let density = (ink - ink_low).abs().min((ink - ink_high).abs());
        let entry = (detail * shape + texture * density, index);
        if bar.is_some_and(|bar| !comes_before(entry, bar)) {
            continue;
        }
        pool.push(entry);
        if pool.len() == room {
            pool.select_nth_unstable_by(keep - 1, |a, b| order(*a, *b));
            pool.truncate(keep);
            bar = Some(pool[keep - 1]);
        }
    }
    pool.sort_unstable_by(|a, b| order(*a, *b));
    pool.truncate(keep);
    pool.into_iter().map(|(_, index)| index).collect()
}

/// The order of two scores: lower first, then the glyph that comes first.
fn order(a: (f32, usize), b: (f32, usize)) -> Ordering {
    a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))
}

/// Whether score `a` ranks before score `b`.
fn comes_before(a: (f32, usize), b: (f32, usize)) -> bool {
    order(a, b).is_lt()
}

/// Where the mean of `cell` falls between the two palette colours that stand for its two tones:
/// 0 at the first, 1 at the second, projected on the line between them and held to `[0, 1]`.
/// The colours of the tones are the nearest to the mean of each group of pixels; when the tones
/// share their nearest colour (a cell of one tone), the two colours nearest to the mean of the
/// cell stand in. 0 when no two different colours are to be had.
///
/// WHY: mixing two colours in that proportion is the plainest way to draw the mean of the cell,
/// so the ink share a glyph needs follows from it, or from its complement when the colours swap
/// roles. A cell really drawn in two palette colours gives exactly its own ink share, whatever
/// other colours the palette holds; taking the two colours nearest to the mean instead would
/// aim at an arbitrary share whenever a third colour lies between the tones.
fn mix_position(cell: &CellPixels, colours: &Colours) -> f32 {
    let mean = cell.mean();
    let lab = |place: u16| colours.lab()[usize::from(place)];
    let nearest = cell.nearest_colours(colours);
    let tones = match &nearest.tones {
        [Some(one), Some(other)] => one.first().zip(other.first()),
        _ => None,
    };
    if let Some(position) =
        tones.and_then(|(&first, &second)| position_between(mean, lab(first), lab(second)))
    {
        return position;
    }
    nearest
        .around
        .first()
        .zip(nearest.around.get(1))
        .and_then(|(&first, &second)| position_between(mean, lab(first), lab(second)))
        .unwrap_or(0.0)
}

/// Where `mean` projects on the line from `first` to `second`, 0 at the first and 1 at the
/// second, held to `[0, 1]`; `None` when the two colours are the same.
fn position_between(mean: [f32; 3], first: [f32; 3], second: [f32; 3]) -> Option<f32> {
    let span = distance(second, first);
    if span <= 0.0 {
        return None;
    }
    let toward = (mean[0] - first[0]) * (second[0] - first[0])
        + (mean[1] - first[1]) * (second[1] - first[1])
        + (mean[2] - first[2]) * (second[2] - first[2]);
    Some((toward / span).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::math::{srgb_to_linear, to_oklab};
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;
    use crate::testing::{Lcg, invented_font, random_drawing};
    use asciitect_core::{CellGeometry, CellShape, Font, Grid, Palette, Rgb};
    use asciitect_render::render_grid;

    fn oklab(colour: Rgb) -> [f32; 3] {
        to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
    }

    fn vga_8x16() -> Font {
        asciitect_io::builtin_fonts()
            .iter()
            .find(|font| font.name == "VGA 8×16")
            .expect("the library has VGA 8×16")
            .font
            .clone()
    }

    /// The mask of glyph `index` of `table`, one flag per pixel of the cell, row by row.
    fn mask_of(table: &GlyphTable, index: usize) -> Vec<bool> {
        let (cell_w, cell_h) = table.cell_size();
        (0..(cell_w * cell_h) as usize)
            .map(|i| (table.bits(index)[i / 64] >> (i % 64)) & 1 == 1)
            .collect()
    }

    /// Whether glyphs `a` and `b` of `table` draw the same cell: the same mask, or each other's
    /// complement (then the colours swap, and the pixels are the same).
    fn same_drawing(table: &GlyphTable, a: usize, b: usize) -> bool {
        let (mask_a, mask_b) = (mask_of(table, a), mask_of(table, b));
        mask_a == mask_b || mask_a.iter().zip(&mask_b).all(|(p, q)| p != q)
    }

    /// The cells of a rendering of `drawing`, read back 1:1.
    fn cells_of(
        drawing: &Grid,
        font: &Font,
        shape: CellShape,
        palette: &Palette,
    ) -> (GlyphTable, Vec<Option<CellPixels>>) {
        let image = render_grid(drawing, font, shape, palette, 1).expect("the drawing renders");
        let source = Source {
            width: image.width,
            height: image.height,
            rgba: image.rgba.into(),
        };
        let geometry = CellGeometry::of(font, shape);
        let (cols, rows) = (drawing.cols(), drawing.rows());
        let area = Area {
            x: 0,
            y: 0,
            width: source.width,
            height: source.height,
        };
        let samples = sample(&source, area, cols, rows, geometry.cell_w, geometry.cell_h);
        let adjusted = adjust(&samples, &Settings::default());
        let cells = (0..rows)
            .flat_map(|y| (0..cols).map(move |x| (x, y)))
            .map(|(x, y)| CellPixels::of(&adjusted, cols, geometry.cell_w, geometry.cell_h, x, y))
            .collect();
        (GlyphTable::new(font, shape), cells)
    }

    /// For every cell of `drawing` that draws two colours with a glyph, whether the
    /// preselection of `keep` glyphs keeps one that draws the same cell; the count of cells
    /// where it does not, and the count of cells examined.
    fn misses(
        drawing: &Grid,
        font: &Font,
        shape: CellShape,
        palette: &Palette,
        keep: usize,
    ) -> (u32, u32) {
        let (table, cells) = cells_of(drawing, font, shape, palette);
        let colours = Colours::drawing(palette.colors());
        let all: Vec<usize> = (0..table.infos().len()).collect();
        let (mut missed, mut examined) = (0, 0);
        for y in 0..drawing.rows() {
            for x in 0..drawing.cols() {
                let cell = drawing.get(x as i32, y as i32).unwrap();
                let Some(ink) = cell.ink else { continue };
                let original = font.glyph_index(ink.glyph).unwrap();
                let (bg, fg) = (cell.bg.unwrap(), ink.fg);
                if palette.colors()[fg.0 as usize] == palette.colors()[bg.0 as usize]
                    || !table.is_usable(original)
                {
                    // A cell of one colour: a flat draws it, and no glyph is wanted.
                    continue;
                }
                let cell = cells[(y * drawing.cols() + x) as usize].as_ref().unwrap();
                let kept = preselect(cell, &table, &all, &colours, 50, keep);
                examined += 1;
                missed += u32::from(!kept.iter().any(|&j| same_drawing(&table, original, j)));
            }
        }
        (missed, examined)
    }

    fn random_palette(rng: &mut Lcg) -> Palette {
        Palette::from_colors(
            (0..6)
                .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                .collect(),
        )
    }

    #[test]
    fn preselection_keeps_the_glyph_of_a_rendered_cell() {
        let mut rng = Lcg::new(2026);
        let mut examined = 0;
        for (cell_w, cell_h) in [(8, 16), (7, 9)] {
            for _ in 0..3 {
                let font = invented_font(cell_w, cell_h, &mut rng);
                let palette = random_palette(&mut rng);
                let drawing = random_drawing(12, 6, &font, 6, &mut rng);
                for shape in [CellShape::Native, CellShape::Square] {
                    let (missed, seen) = misses(&drawing, &font, shape, &palette, PREVIEW_GLYPHS);
                    assert_eq!(missed, 0, "{cell_w}x{cell_h} {shape:?}");
                    examined += seen;
                }
            }
        }
        assert!(
            examined > 100,
            "only {examined} cells were drawn with a glyph"
        );
    }

    #[test]
    fn preselection_keeps_the_glyph_of_a_rendered_cell_in_a_real_font() {
        // 754 glyphs, many alike: the glyph drawn must be among the few kept, or a glyph
        // that draws the same cell.
        let font = vga_8x16();
        let mut rng = Lcg::new(77);
        let mut missed = 0;
        let mut examined = 0;
        for _ in 0..6 {
            let palette = random_palette(&mut rng);
            let drawing = random_drawing(12, 6, &font, 6, &mut rng);
            for shape in [CellShape::Native, CellShape::Square] {
                let (lost, seen) = misses(&drawing, &font, shape, &palette, PREVIEW_GLYPHS);
                missed += lost;
                examined += seen;
            }
        }
        assert!(examined > 100);
        assert!(missed * 100 <= examined, "{missed} of {examined}");
    }

    /// The score the preselection gives glyph `index`, pixel by pixel instead of by popcount.
    fn reference_score(
        cell: &CellPixels,
        table: &GlyphTable,
        index: usize,
        colours: &Colours,
        texture: u8,
    ) -> (f32, usize) {
        let tones = &cell.groups().bits;
        let mask = mask_of(table, index);
        let pixels = mask.len();
        let apart = (0..pixels)
            .filter(|&i| ((tones[i / 64] >> (i % 64)) & 1 == 1) != mask[i])
            .count();
        let shape = apart.min(pixels - apart) as f32;
        let mix = mix_position(cell, colours);
        let ink = table.infos()[index].ink as f32;
        let density = (ink - mix * pixels as f32)
            .abs()
            .min((ink - (1.0 - mix) * pixels as f32).abs());
        let texture = f32::from(texture) / 100.0;
        ((1.0 - texture) * shape + texture * density, index)
    }

    #[test]
    fn the_kept_glyphs_are_the_best_scores_in_order_each_once() {
        let mut rng = Lcg::new(5);
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        // A subset out of order, with the empty and full glyphs among it.
        let mut allowed: Vec<usize> = (0..table.infos().len()).step_by(3).collect();
        let (empty, full) = (
            (0..table.infos().len())
                .find(|&i| table.infos()[i].ink == 0)
                .unwrap(),
            (0..table.infos().len())
                .find(|&i| table.infos()[i].ink == 128)
                .unwrap(),
        );
        allowed.extend([full, empty]);
        allowed.reverse();
        let colours = Colours::drawing(&[
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(200, 40, 40),
            Rgb::new(40, 200, 90),
        ]);
        for draw in 0..30 {
            let lab: Vec<[f32; 3]> = (0..128)
                .map(|_| oklab(Rgb::new(rng.byte(), rng.byte(), rng.byte())))
                .collect();
            let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
            let texture = [0, 25, 50, 100][draw % 4];
            let mut scores: Vec<(f32, usize)> = allowed
                .iter()
                .filter(|&&i| table.is_usable(i))
                .map(|&i| reference_score(&cell, &table, i, &colours, texture))
                .collect();
            scores.sort_by(|a, b| order(*a, *b));
            for keep in [0, 1, 7, 8, 9, 40, 1000] {
                let kept = preselect(&cell, &table, &allowed, &colours, texture, keep);
                let want: Vec<usize> = scores.iter().take(keep).map(|&(_, i)| i).collect();
                assert_eq!(kept, want, "draw {draw}, texture {texture}, keep {keep}");
            }
        }
    }

    #[test]
    fn a_tie_goes_to_the_glyph_that_comes_first() {
        // Three copies of one glyph and a different one: the copies score alike.
        let mut font = Font::new(8, 16).unwrap();
        let slash: Vec<bool> = (0..128).map(|i| (i % 8 + i / 8) % 3 == 0).collect();
        let dots: Vec<bool> = (0..128).map(|i| i % 5 == 0).collect();
        for mask in [&dots, &slash, &slash, &slash] {
            font.push(None, mask.clone()).unwrap();
        }
        let table = GlyphTable::new(&font, CellShape::Native);
        let colours = Colours::drawing(&[Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]);
        let lab: Vec<[f32; 3]> = (0..128)
            .map(|i| {
                oklab(if slash[i] {
                    Rgb::new(255, 255, 255)
                } else {
                    Rgb::new(0, 0, 0)
                })
            })
            .collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        let kept = preselect(&cell, &table, &[3, 2, 1, 0], &colours, 50, 3);
        assert_eq!(
            kept,
            vec![1, 2, 3],
            "the copies, lowest place first, before the dots"
        );
        let kept = preselect(&cell, &table, &[3, 2, 1, 0], &colours, 50, 2);
        assert_eq!(kept, vec![1, 2]);
    }

    #[test]
    fn texture_zero_follows_the_split_and_texture_full_follows_the_ink() {
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..table.infos().len()).collect();
        let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
        let colours = Colours::drawing(&[black, white]);

        // Left half black, right half white: the two half blocks draw it, in either colours.
        let lab: Vec<[f32; 3]> = (0..128)
            .map(|i| oklab(if i % 8 < 4 { black } else { white }))
            .collect();
        let split = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        let halves: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&i| matches!(table.infos()[i].ch, Some('▌' | '▐')))
            .collect();
        assert_eq!(halves.len(), 2, "the font has both half blocks");
        let mut kept = preselect(&split, &table, &all, &colours, 0, 2);
        kept.sort_unstable();
        assert_eq!(kept, halves);

        // A mid grey: texture only wants the ink a mix of black and white would have, or its
        // complement, and does not care where it lies.
        let grey = Rgb::new(128, 128, 128);
        let level = oklab(grey)[0];
        let cell = CellPixels::new(8, 16, vec![oklab(grey); 128], &[1.0; 128]).unwrap();
        let kept = preselect(&cell, &table, &all, &colours, 100, 20);
        let want = |ink: u32| {
            let ink = ink as f32;
            (ink - level * 128.0)
                .abs()
                .min((ink - (1.0 - level) * 128.0).abs())
        };
        let furthest_kept = kept
            .iter()
            .map(|&i| want(table.infos()[i].ink))
            .fold(0.0_f32, f32::max);
        for &i in all
            .iter()
            .filter(|&&i| table.is_usable(i) && !kept.contains(&i))
        {
            assert!(
                want(table.infos()[i].ink) >= furthest_kept,
                "glyph {i} with ink {} is better than a glyph kept",
                table.infos()[i].ink
            );
        }
    }

    #[test]
    fn a_cell_of_one_tone_is_placed_between_its_two_nearest_colours() {
        let (black, white) = (Rgb::new(0, 0, 0), Rgb::new(255, 255, 255));
        let cell_at = |lightness: f32| {
            CellPixels::new(2, 2, vec![[lightness, 0.0, 0.0]; 4], &[1.0; 4]).unwrap()
        };
        let both = Colours::drawing(&[black, white]);
        let close = |got: f32, want: f32| (got - want).abs() < 1e-5;
        assert!(close(mix_position(&cell_at(0.25), &both), 0.25));
        // Nearer the second colour of the list: the same proportion from the other end.
        assert!(close(mix_position(&cell_at(0.75), &both), 0.25));
        // Out of the segment: held at its end.
        assert_eq!(mix_position(&cell_at(1.5), &both), 0.0);
        // Fewer than two colours, or two of one colour: nothing to mix.
        assert_eq!(
            mix_position(&cell_at(0.4), &Colours::drawing(&[white])),
            0.0
        );
        assert_eq!(
            mix_position(&cell_at(0.4), &Colours::drawing(&[white, white])),
            0.0
        );
        assert_eq!(mix_position(&cell_at(0.4), &Colours::drawing(&[])), 0.0);
    }

    #[test]
    fn a_cell_of_two_tones_aims_at_its_own_ink_share() {
        // A quarter white, three quarters black, in a palette where a grey lies nearer the mean
        // than white does. The two colours nearest the mean would be the grey and black, and
        // would aim at another share; the tones are black and white.
        let (black, white, grey) = (
            Rgb::new(0, 0, 0),
            Rgb::new(255, 255, 255),
            Rgb::new(80, 80, 80),
        );
        let colours = Colours::drawing(&[black, grey, white]);
        let lab: Vec<[f32; 3]> = (0..128)
            .map(|i| oklab(if i % 8 < 2 { white } else { black }))
            .collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        assert_eq!(
            colours.nearest(cell.mean(), 2),
            vec![1, 0],
            "the grey and black are nearest the mean"
        );
        let share = mix_position(&cell, &colours);
        assert!(
            (share.min(1.0 - share) - 0.25).abs() < 1e-4,
            "aims at {share}"
        );
    }

    #[test]
    fn a_dithered_cell_is_scored_like_the_cell_made_lighter() {
        // The dither moves the mean of the cell among the colours: the tones it splits into,
        // the place its mean has between them, and so the ink every glyph is scored against.
        let mut rng = Lcg::new(47);
        let font = vga_8x16();
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..table.infos().len()).collect();
        let offsets = [-0.05625_f32, -0.02, 0.01, 0.03, 0.05625];
        let mut moved = 0;
        for draw in 0..25_usize {
            let palette: Vec<Rgb> = (0..5)
                .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                .collect();
            let colours = Colours::drawing(&palette);
            let (one, two) = (palette[0], palette[1]);
            let lab: Vec<[f32; 3]> = (0..128)
                .map(|_| oklab(if rng.below(3) == 0 { one } else { two }))
                .collect();
            let offset = offsets[draw % offsets.len()];
            let dithered = CellPixels::new(8, 16, lab.clone(), &[1.0; 128])
                .unwrap()
                .with_offset(offset);
            let lighter = CellPixels::new(
                8,
                16,
                lab.iter().map(|&[l, a, b]| [l + offset, a, b]).collect(),
                &[1.0; 128],
            )
            .unwrap();
            let plain = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
            assert_eq!(dithered.groups().bits, lighter.groups().bits, "draw {draw}");
            let (at, as_if) = (
                mix_position(&dithered, &colours),
                mix_position(&lighter, &colours),
            );
            assert!(
                (at - as_if).abs() < 1e-4,
                "draw {draw}: {at} against {as_if}"
            );
            moved += usize::from((mix_position(&plain, &colours) - at).abs() > 1e-3);
            for texture in [0, 50, 100] {
                // The score of a spread of glyphs: the scores, not the order they make, which a
                // tie that rounding can break either way would make differ.
                for &index in all.iter().step_by(7) {
                    let got = reference_score(&dithered, &table, index, &colours, texture).0;
                    let want = reference_score(&lighter, &table, index, &colours, texture).0;
                    assert!(
                        (got - want).abs() < 1e-3,
                        "draw {draw}, glyph {index}, texture {texture}: {got} against {want}"
                    );
                }
            }
        }
        assert!(moved >= 5, "the dither moved the aim of only {moved} cells");
    }

    #[test]
    fn edge_cases_do_not_panic() {
        let mut rng = Lcg::new(9);
        let font = invented_font(8, 16, &mut rng);
        let table = GlyphTable::new(&font, CellShape::Native);
        let colours = Colours::drawing(&[Rgb::new(10, 20, 30)]);
        let lab: Vec<[f32; 3]> = (0..128).map(|_| oklab(Rgb::new(10, 20, 30))).collect();
        let cell = CellPixels::new(8, 16, lab, &[1.0; 128]).unwrap();
        let all: Vec<usize> = (0..table.infos().len()).collect();
        assert!(preselect(&cell, &table, &all, &colours, 50, 0).is_empty());
        assert!(preselect(&cell, &table, &[], &colours, 50, 5).is_empty());
        // Every usable glyph, none of the empty or full ones, with a keep of any size.
        let usable = all.iter().filter(|&&i| table.is_usable(i)).count();
        assert_eq!(usable, 22);
        let kept = preselect(&cell, &table, &all, &colours, 50, usize::MAX);
        assert_eq!(kept.len(), usable);
        assert!(kept.iter().all(|&i| table.is_usable(i)));
        // Texture past its bound counts as 100.
        assert_eq!(
            preselect(&cell, &table, &all, &colours, 200, 5),
            preselect(&cell, &table, &all, &colours, 100, 5)
        );
    }

    #[test]
    fn the_efforts_rank_a_known_number_of_glyphs_exactly() {
        assert_eq!(Effort::Preview.glyphs(), Some(PREVIEW_GLYPHS));
        assert_eq!(Effort::Full.glyphs(), FULL_GLYPHS);
    }
}
