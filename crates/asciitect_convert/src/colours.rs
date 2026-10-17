//! ROLE: The colours a conversion may use, in sRGB for the drawing and in OKLab for the
//! comparisons, and the searches for the nearest of them.
//! INVARIANTS: An entry is known by its place, a `u16`. The OKLab of an entry goes through the
//! same sRGB table and the same `to_oklab` as the samples, so a pixel of a rendering read back
//! 1:1 has exactly the OKLab of the entry it was drawn with. A search breaks a tie of distance by
//! the lower place, so its answer depends on nothing but its inputs. The k-means reads the covered
//! pixels in one fixed order, starts from fixed ranks, sums in `f64` in that order and sends a
//! pixel equally far from two centres to the lower one, so the colours drawn from a picture
//! depend on nothing but the picture.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the selection and the engine that read the colours come in the next tasks of the plan"
    )
)]

use asciitect_core::Rgb;

use crate::adjust::Adjusted;
use crate::math::{from_oklab, linear_to_srgb, srgb_to_linear, to_oklab};

/// The most entries a `Colours` holds: a place is a `u16`.
pub(crate) const MAX_COLOURS: usize = 1 << 16;

/// How near a lightness is to the lightness of a colour to count as being on it.
///
/// WHY: a cell that is exactly a colour of the palette reaches that colour's OKLab through the
/// sums of the sampling, not through the colour's own conversion, and can read a few millionths
/// off it, on either side. Between two colours the step of a cell is the gap that holds it, and
/// the gaps on the two sides of a colour differ, so noise alone would give such a cell the
/// larger gap and swing it far enough to read as the next colour. 1e-4 is a hundred times that
/// noise, and a tenth of the finest step between two 8-bit greys.
pub(crate) const ON_A_TONE: f32 = 1e-4;

/// The colours of a conversion. The candidates name a colour by its place here.
#[derive(Clone, Debug, PartialEq)]
pub struct Colours {
    /// The colours as the drawing stores them.
    rgb: Vec<Rgb>,
    /// The OKLab of each, in the same order.
    lab: Vec<[f32; 3]>,
    /// A hash of `rgb`, in order: the same colours give the same number.
    fingerprint: u64,
    /// The place of the darkest colour, the lowest place of them on a tie; `None` with no colour.
    darkest: Option<u16>,
    /// The lightnesses of the colours in OKLab, each once, from the darkest to the lightest.
    tones: Vec<f32>,
}

impl Colours {
    /// The palette of a drawing, entry for entry, so that place `i` is `ColorId(i)`. Only the
    /// first `MAX_COLOURS` entries can be named by a place; the rest are left out.
    pub fn drawing(palette: &[Rgb]) -> Self {
        Self::from_rgb(palette.iter().take(MAX_COLOURS).copied().collect())
    }

    /// The colours `rgb` (at most `MAX_COLOURS`), in that order.
    ///
    /// WHY: the one way to make a `Colours`, so that no constructor can forget a field that is
    /// computed from the colours.
    fn from_rgb(rgb: Vec<Rgb>) -> Self {
        debug_assert!(rgb.len() <= MAX_COLOURS, "a place is a u16");
        let lab: Vec<[f32; 3]> = rgb.iter().map(|&colour| oklab_of(colour)).collect();
        let fingerprint = fingerprint_of(&rgb);
        // A strict comparison: an entry as dark as the darkest so far leaves it where it is.
        let darkest = lab
            .iter()
            .enumerate()
            .reduce(|best, entry| {
                if entry.1[0].total_cmp(&best.1[0]).is_lt() {
                    entry
                } else {
                    best
                }
            })
            .map(|(place, _)| place as u16);
        let mut tones: Vec<f32> = lab.iter().map(|colour| colour[0]).collect();
        tones.sort_by(f32::total_cmp);
        tones.dedup();
        Self {
            rgb,
            lab,
            fingerprint,
            darkest,
            tones,
        }
    }

    /// The colours, in the order of their places.
    pub fn rgb(&self) -> &[Rgb] {
        &self.rgb
    }

    /// The number of colours.
    pub fn len(&self) -> usize {
        self.rgb.len()
    }

    /// Whether there is no colour at all.
    pub fn is_empty(&self) -> bool {
        self.rgb.is_empty()
    }

    /// At most `n` colours drawn from the covered pixels of every frame, sorted by OKLab
    /// lightness (then a, then b), no two equal once in sRGB.
    ///
    /// WHY: one call for a caller that has no use for the steps; the engine, which must not hold
    /// its thread for the whole clustering, drives `KMeans` itself.
    pub(crate) fn from_image(frames: &[&Adjusted], n: u8) -> Self {
        let mut kmeans = KMeans::new(frames, n);
        while !kmeans.is_done() {
            kmeans.iterate();
        }
        kmeans.colours()
    }

    /// The place of the darkest colour, the lowest place of them on a tie; `None` with no colour.
    pub(crate) fn darkest(&self) -> Option<u16> {
        self.darkest
    }

    /// The OKLab of each colour, in the order of their places.
    pub(crate) fn lab(&self) -> &[[f32; 3]] {
        &self.lab
    }

    /// The size of one step of tone around a cell of this OKLab `lightness`: the gap between the
    /// lightnesses of the colours just below it and just above it. A cell on a colour's
    /// lightness (within `ON_A_TONE`), or outside the lightnesses of all the colours, has no
    /// such pair: its step is the gap from that colour to its nearest neighbour in lightness. 0
    /// when the colours have fewer than two different lightnesses (the same colour twice, or
    /// two colours as light as each other, count once).
    ///
    /// WHY: how far a dither may move a cell without making it another colour is the distance to
    /// the next colour, not a fixed amount: two colours are 0.5 or more apart, thirty are
    /// 0.03. The lightnesses are sorted once, when the colours are made, so a cell asks in
    /// logarithmic time.
    pub(crate) fn tone_step(&self, lightness: f32) -> f32 {
        let tones = &self.tones;
        // `tones[..at_or_below]` are at or below the lightness, `tones[above_from..]` at or above.
        let at_or_below = tones.partition_point(|&tone| tone <= lightness);
        let above_from = tones.partition_point(|&tone| tone < lightness);
        // The lowest tone the cell is on, if any (see `ON_A_TONE`).
        let on = tones.partition_point(|&tone| tone < lightness - ON_A_TONE);
        if tones
            .get(on)
            .is_some_and(|&tone| tone <= lightness + ON_A_TONE)
        {
            return self.gap_beside(on);
        }
        let below = at_or_below.checked_sub(1);
        let above = (above_from < tones.len()).then_some(above_from);
        match (below, above) {
            // Both sides: the cell lies between two tones, since it is on none.
            (Some(below), Some(above)) => tones[above] - tones[below],
            (Some(only), None) | (None, Some(only)) => self.gap_beside(only),
            (None, None) => 0.0,
        }
    }

    /// The gap from tone `at` to its nearest neighbour; 0 when it has none.
    fn gap_beside(&self, at: usize) -> f32 {
        let tones = &self.tones;
        let down = at.checked_sub(1).map(|lower| tones[at] - tones[lower]);
        let up = tones.get(at + 1).map(|&upper| upper - tones[at]);
        match (down, up) {
            (Some(down), Some(up)) => down.min(up),
            (Some(gap), None) | (None, Some(gap)) => gap,
            (None, None) => 0.0,
        }
    }

    /// A number that tells these colours, in this order, from other colours: what a cell keeps
    /// of the searches it made, to know whether they were made in these colours.
    pub(crate) fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// The `count` entries nearest to entry `of` in OKLab, `of` first; nothing when `of` is not
    /// an entry. An entry of the very colour of `of` comes right after it.
    pub fn nearest_to(&self, of: u16, count: usize) -> Vec<u16> {
        let Some(&centre) = self.lab.get(usize::from(of)) else {
            return Vec::new();
        };
        if count == 0 {
            return Vec::new();
        }
        let mut nearest = vec![of];
        nearest.extend(self.nearest_except(centre, count - 1, Some(of)));
        nearest
    }

    /// The `count` entries nearest to `lab`, nearest first.
    pub(crate) fn nearest(&self, lab: [f32; 3], count: usize) -> Vec<u16> {
        self.nearest_except(lab, count, None)
    }

    /// The `count` entries nearest to `lab`, nearest first, leaving out `except`.
    ///
    /// WHY: one pass that keeps the best few in order, rather than a sort of the whole palette:
    /// a cell asks for two or four of them, and a palette may hold thousands.
    fn nearest_except(&self, lab: [f32; 3], count: usize, except: Option<u16>) -> Vec<u16> {
        let mut best: Vec<(f32, u16)> = Vec::with_capacity(count.min(self.lab.len()) + 1);
        for (place, &entry) in self.lab.iter().enumerate() {
            // `drawing` keeps at most `MAX_COLOURS` entries, so a place fits a `u16`.
            let place = place as u16;
            if Some(place) == except {
                continue;
            }
            let gap = distance(lab, entry);
            // Places come in rising order, so an entry as far as one already kept goes after
            // it: a tie goes to the lower place.
            if best.len() == count
                && best
                    .last()
                    .is_none_or(|&(worst, _)| gap.total_cmp(&worst).is_ge())
            {
                continue;
            }
            let at = best.partition_point(|&(kept, _)| kept.total_cmp(&gap).is_le());
            best.insert(at, (gap, place));
            best.truncate(count);
        }
        best.into_iter().map(|(_, place)| place).collect()
    }
}

/// A pixel that the picture covers at least this much has a colour to draw from.
const COVERED: f32 = 0.5;
/// The most pixels the clustering reads: more are read one in so many.
const KMEANS_SAMPLES: usize = 65_536;
/// The most iterations of Lloyd the clustering makes.
const KMEANS_ITERATIONS: usize = 12;

/// The k-means in OKLab of the colours of some pictures, one iteration of Lloyd at a time.
///
/// The samples are the covered pixels of every frame, in the order frame, row, column, one in
/// `ceil(covered / 65 536)`. The centres start at the samples of ranks `floor((j + 1/2) * len /
/// n)` once the samples are sorted by lightness, a stable sort. A centre that no sample joins
/// keeps its place.
///
/// WHY: the first centres are spread over the lightness of the picture by a fixed rule, so there
/// is no random start to seed; and a clustering that takes steps lets the engine give the thread
/// back between two of them.
pub(crate) struct KMeans {
    samples: Vec<[f32; 3]>,
    centres: Vec<[f32; 3]>,
    /// The centre each sample joined at the last iteration; meaningless before the first.
    groups: Vec<u8>,
    iterations: usize,
    /// Whether the last iteration moved no sample from one centre to another.
    settled: bool,
}

impl KMeans {
    /// The clustering of the covered pixels of `frames` into at most `n` groups, before any
    /// iteration.
    pub fn new(frames: &[&Adjusted], n: u8) -> Self {
        let covered = |alpha: f32| alpha >= COVERED;
        let total: usize = frames
            .iter()
            .map(|frame| frame.alpha.iter().filter(|&&alpha| covered(alpha)).count())
            .sum();
        let stride = total.div_ceil(KMEANS_SAMPLES).max(1);
        let mut samples = Vec::with_capacity(total.div_ceil(stride));
        let mut seen = 0_usize;
        for frame in frames {
            for (&lab, &alpha) in frame.lab.iter().zip(&frame.alpha) {
                if covered(alpha) {
                    if seen.is_multiple_of(stride) {
                        samples.push(lab);
                    }
                    seen += 1;
                }
            }
        }

        let wanted = if samples.is_empty() {
            0
        } else {
            usize::from(n)
        };
        let mut by_lightness: Vec<usize> = (0..samples.len()).collect();
        by_lightness.sort_by(|&a, &b| samples[a][0].total_cmp(&samples[b][0]));
        // Integer arithmetic for `floor((j + 1/2) * len / wanted)`, below `len` for every `j`.
        let centres = (0..wanted)
            .map(|j| samples[by_lightness[(2 * j + 1) * samples.len() / (2 * wanted)]])
            .collect();
        Self {
            groups: vec![0; samples.len()],
            samples,
            centres,
            iterations: 0,
            settled: false,
        }
    }

    /// Whether another iteration would change nothing: there is nothing to cluster, the last
    /// one moved no sample, or the most iterations have been made.
    pub fn is_done(&self) -> bool {
        self.settled || self.iterations >= KMEANS_ITERATIONS || self.centres.is_empty()
    }

    /// One iteration of Lloyd: every sample joins the nearest centre (the lowest on a tie), and
    /// every centre that gained samples becomes their mean, summed in `f64` in sample order.
    pub fn iterate(&mut self) {
        if self.is_done() {
            return;
        }
        let mut sums = vec![[0.0_f64; 3]; self.centres.len()];
        let mut counts = vec![0_u32; self.centres.len()];
        // Every sample is placed at the first iteration.
        let mut moved = self.iterations == 0;
        for (&sample, group) in self.samples.iter().zip(&mut self.groups) {
            let mut best = (0, distance(sample, self.centres[0]));
            for (index, &centre) in self.centres.iter().enumerate().skip(1) {
                let gap = distance(sample, centre);
                if gap < best.1 {
                    best = (index, gap);
                }
            }
            // At most 255 centres, since `n` is a byte.
            let best = best.0 as u8;
            moved |= *group != best;
            *group = best;
            let sum = &mut sums[usize::from(best)];
            for (total, channel) in sum.iter_mut().zip(sample) {
                *total += f64::from(channel);
            }
            counts[usize::from(best)] += 1;
        }
        self.iterations += 1;
        if !moved {
            // The centres are already the means of these very groups.
            self.settled = true;
            return;
        }
        for ((centre, sum), count) in self.centres.iter_mut().zip(sums).zip(counts) {
            if count > 0 {
                *centre = sum.map(|total| (total / f64::from(count)) as f32);
            }
        }
    }

    /// The colours the centres stand for, as they are now: each in sRGB, the first of two equal
    /// ones kept, sorted by the OKLab of the sRGB colour (lightness, a, b, then the bytes).
    pub fn colours(&self) -> Colours {
        let mut rgb: Vec<Rgb> = Vec::with_capacity(self.centres.len());
        for &centre in &self.centres {
            let [r, g, b] = from_oklab(centre).map(linear_to_srgb);
            let colour = Rgb::new(r, g, b);
            if !rgb.contains(&colour) {
                rgb.push(colour);
            }
        }
        let mut keyed: Vec<([f32; 3], Rgb)> = rgb
            .into_iter()
            .map(|colour| (oklab_of(colour), colour))
            .collect();
        keyed.sort_by(|(a, rgb_a), (b, rgb_b)| {
            a[0].total_cmp(&b[0])
                .then(a[1].total_cmp(&b[1]))
                .then(a[2].total_cmp(&b[2]))
                .then((rgb_a.r, rgb_a.g, rgb_a.b).cmp(&(rgb_b.r, rgb_b.g, rgb_b.b)))
        });
        Colours::from_rgb(keyed.into_iter().map(|(_, colour)| colour).collect())
    }
}

/// The 64-bit FNV-1a hash of the colours, bytes in order, then their number.
fn fingerprint_of(rgb: &[Rgb]) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for colour in rgb {
        for byte in [colour.r, colour.g, colour.b] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(PRIME);
        }
    }
    (hash ^ rgb.len() as u64).wrapping_mul(PRIME)
}

/// The squared OKLab distance between two colours.
pub(crate) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

/// The OKLab of an sRGB colour, through the sRGB table.
fn oklab_of(colour: Rgb) -> [f32; 3] {
    to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;
    use crate::testing::Lcg;

    const BLACK: Rgb = Rgb::new(0, 0, 0);
    const WHITE: Rgb = Rgb::new(255, 255, 255);
    const GREY: Rgb = Rgb::new(128, 128, 128);

    #[test]
    fn the_oklab_of_an_entry_is_that_of_its_pixels_read_back() {
        let palette = [
            BLACK,
            WHITE,
            GREY,
            Rgb::new(200, 30, 90),
            Rgb::new(3, 250, 17),
        ];
        let colours = Colours::drawing(&palette);
        assert_eq!(colours.rgb(), &palette);
        assert_eq!(colours.len(), 5);
        assert!(!colours.is_empty());
        for (place, &colour) in palette.iter().enumerate() {
            assert_eq!(colours.lab()[place], oklab_of(colour));
            // A one-pixel picture of the colour, sampled 1:1 and adjusted with neutral settings:
            // the very OKLab of the entry, bit for bit.
            let source = Source {
                width: 1,
                height: 1,
                rgba: vec![colour.r, colour.g, colour.b, 255].into(),
            };
            let area = Area {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            };
            let adjusted = adjust(&sample(&source, area, 1, 1, 1, 1), &Settings::default());
            assert_eq!(adjusted.lab[0], colours.lab()[place], "{colour:?}");
        }
        assert!(Colours::drawing(&[]).is_empty());
    }

    #[test]
    fn a_tone_step_is_the_gap_between_the_lightnesses_that_hold_a_cell() {
        // Out of order, with the same grey twice: three tones.
        let colours = Colours::drawing(&[GREY, WHITE, BLACK, GREY]);
        let (black, grey, white) = (
            colours.lab()[2][0],
            colours.lab()[0][0],
            colours.lab()[1][0],
        );
        // Between two tones: the gap between them, wherever the cell lies between.
        for share in [0.01, 0.25, 0.5, 0.99] {
            assert_eq!(
                colours.tone_step(black + share * (grey - black)),
                grey - black
            );
            assert_eq!(
                colours.tone_step(grey + share * (white - grey)),
                white - grey
            );
        }
        // On a tone: the gap to its nearest neighbour; the grey is nearer white than black.
        assert_eq!(colours.tone_step(black), grey - black);
        assert_eq!(colours.tone_step(grey), white - grey);
        assert_eq!(colours.tone_step(white), white - grey);
        // Outside the tones: the gap between the tone nearest to the cell and its neighbour.
        assert_eq!(colours.tone_step(black - 0.3), grey - black);
        assert_eq!(colours.tone_step(white + 0.3), white - grey);
    }

    #[test]
    fn a_cell_a_rounding_off_a_tone_is_on_it() {
        // The gaps on the two sides of the grey differ: a cell on it that reads a millionth too
        // low or too high must not be swung by the wider gap.
        let colours = Colours::drawing(&[BLACK, GREY, WHITE]);
        let (black, grey, white) = (
            colours.lab()[0][0],
            colours.lab()[1][0],
            colours.lab()[2][0],
        );
        assert!(grey - black > white - grey + 0.1, "the gaps differ");
        for off in [-5e-5, -1e-6, 0.0, 1e-6, 5e-5] {
            assert_eq!(colours.tone_step(grey + off), white - grey, "{off}");
            assert_eq!(colours.tone_step(black + off.abs()), grey - black, "{off}");
            assert_eq!(colours.tone_step(white - off.abs()), white - grey, "{off}");
        }
        // A tenth of a thousandth further, it is a shade between two tones.
        assert_eq!(colours.tone_step(grey - 1e-3), grey - black);
        assert_eq!(colours.tone_step(grey + 1e-3), white - grey);
    }

    #[test]
    fn a_tone_step_needs_two_tones() {
        assert_eq!(Colours::drawing(&[]).tone_step(0.5), 0.0);
        for lightness in [-1.0, 0.0, 0.6, 5.0] {
            assert_eq!(Colours::drawing(&[GREY]).tone_step(lightness), 0.0);
            // The same colour twice is one tone.
            assert_eq!(Colours::drawing(&[GREY, GREY]).tone_step(lightness), 0.0);
        }
        // A tone twice does not make a gap of 0 in the others.
        let pair = Colours::drawing(&[BLACK, WHITE, WHITE]);
        assert_eq!(pair.tone_step(0.5), pair.lab()[1][0] - pair.lab()[0][0]);
    }

    /// The step of `lightness` among `lightnesses`, written the plain way: the gap between the
    /// nearest tone at or below and the nearest at or above if the cell lies between two tones
    /// and is on neither; else, on a tone or outside them all, the gap from the tone nearest to
    /// the cell to the tone nearest to that one.
    fn plain_tone_step(lightnesses: &[f32], lightness: f32) -> f32 {
        let mut tones = lightnesses.to_vec();
        tones.sort_by(f32::total_cmp);
        tones.dedup();
        let gap = |t: f32| (t - lightness).abs();
        let on_one = tones.iter().any(|&t| gap(t) <= ON_A_TONE);
        let below = tones.iter().copied().rev().find(|&t| t <= lightness);
        let above = tones.iter().copied().find(|&t| t >= lightness);
        match (below, above) {
            (Some(below), Some(above)) if !on_one && below < above => above - below,
            _ => {
                // The nearest tone; the lowest of those on the cell when several are.
                let Some(nearest) = tones
                    .iter()
                    .copied()
                    .min_by(|&a, &b| gap(a).total_cmp(&gap(b)))
                else {
                    return 0.0;
                };
                let nearest = tones
                    .iter()
                    .copied()
                    .find(|&t| gap(t) <= ON_A_TONE)
                    .unwrap_or(nearest);
                tones
                    .iter()
                    .filter(|&&t| t != nearest)
                    .map(|&t| (t - nearest).abs())
                    .reduce(f32::min)
                    .unwrap_or(0.0)
            }
        }
    }

    #[test]
    fn a_tone_step_is_the_plain_one_for_any_colours_and_lightness() {
        // Colours of every hue: only the lightness counts, and two colours as light as each
        // other are one tone.
        let mut rng = Lcg::new(77);
        for draw in 0..300 {
            let count = 1 + rng.below(12) as usize;
            let palette: Vec<Rgb> = (0..count)
                .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                .collect();
            let colours = Colours::drawing(&palette);
            let lightnesses: Vec<f32> = colours.lab().iter().map(|colour| colour[0]).collect();
            // Cells between, on and outside the tones.
            let mut asked: Vec<f32> = (0..8)
                .map(|_| rng.below(1400) as f32 / 1000.0 - 0.2)
                .collect();
            asked.extend(lightnesses.iter().copied());
            for lightness in asked {
                assert_eq!(
                    colours.tone_step(lightness),
                    plain_tone_step(&lightnesses, lightness),
                    "draw {draw}, {palette:?}, lightness {lightness}"
                );
            }
        }
    }

    #[test]
    fn nearest_is_by_distance_then_by_place() {
        // Two blacks: the tie goes to the lower place.
        let colours = Colours::drawing(&[WHITE, BLACK, GREY, BLACK, Rgb::new(120, 120, 120)]);
        let black = colours.lab()[1];
        assert_eq!(colours.nearest(black, 1), vec![1]);
        assert_eq!(colours.nearest(black, 2), vec![1, 3]);
        assert_eq!(colours.nearest(black, 4), vec![1, 3, 4, 2]);
        assert_eq!(colours.nearest(black, 99), vec![1, 3, 4, 2, 0]);
        assert_eq!(colours.nearest(black, 0), Vec::<u16>::new());
        assert_eq!(Colours::drawing(&[]).nearest(black, 3), Vec::<u16>::new());
    }

    #[test]
    fn nearest_to_puts_the_entry_first() {
        let colours = Colours::drawing(&[WHITE, BLACK, GREY, BLACK, Rgb::new(120, 120, 120)]);
        // Entry 3 first, though entry 1 is the same colour at a lower place.
        assert_eq!(colours.nearest_to(3, 1), vec![3]);
        assert_eq!(colours.nearest_to(3, 3), vec![3, 1, 4]);
        assert_eq!(colours.nearest_to(1, 3), vec![1, 3, 4]);
        assert_eq!(colours.nearest_to(2, 2), vec![2, 4]);
        assert_eq!(colours.nearest_to(0, 99), vec![0, 2, 4, 1, 3]);
        assert_eq!(colours.nearest_to(0, 0), Vec::<u16>::new());
        assert_eq!(colours.nearest_to(5, 2), Vec::<u16>::new(), "not an entry");
    }

    #[test]
    fn the_fingerprint_tells_colours_from_other_colours_in_order() {
        let palette = [BLACK, WHITE, GREY];
        let colours = Colours::drawing(&palette);
        assert_eq!(
            colours.fingerprint(),
            Colours::drawing(&palette).fingerprint()
        );
        assert_eq!(colours.fingerprint(), colours.clone().fingerprint());
        for other in [
            vec![WHITE, BLACK, GREY],
            vec![BLACK, WHITE],
            vec![BLACK, WHITE, GREY, GREY],
            vec![BLACK, WHITE, Rgb::new(128, 128, 129)],
            Vec::new(),
        ] {
            assert_ne!(
                colours.fingerprint(),
                Colours::drawing(&other).fingerprint(),
                "{other:?}"
            );
        }
    }

    #[test]
    fn a_palette_too_long_keeps_what_a_place_can_name() {
        let palette: Vec<Rgb> = (0..MAX_COLOURS + 3)
            .map(|i| Rgb::new(i as u8, (i >> 8) as u8, 7))
            .collect();
        let colours = Colours::drawing(&palette);
        assert_eq!(colours.len(), MAX_COLOURS);
        assert_eq!(colours.rgb(), &palette[..MAX_COLOURS]);
        assert_eq!(colours.lab().len(), MAX_COLOURS);
    }

    /// A frame of pixels, each a colour and a coverage.
    fn frame(pixels: &[(Rgb, f32)]) -> Adjusted {
        Adjusted {
            lab: pixels.iter().map(|&(colour, _)| oklab_of(colour)).collect(),
            alpha: pixels.iter().map(|&(_, alpha)| alpha).collect(),
        }
    }

    /// A frame of fully covered pixels of these colours.
    fn opaque(colours: &[Rgb]) -> Adjusted {
        frame(
            &colours
                .iter()
                .map(|&colour| (colour, 1.0))
                .collect::<Vec<_>>(),
        )
    }

    /// `count` pixels of `colour`.
    fn repeat(colour: Rgb, count: usize) -> Vec<Rgb> {
        vec![colour; count]
    }

    /// A frame of `count` pixels of random colours.
    fn noise(count: usize, seed: u64) -> Adjusted {
        let mut rng = Lcg::new(seed);
        opaque(
            &(0..count)
                .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                .collect::<Vec<_>>(),
        )
    }

    const RED: Rgb = Rgb::new(220, 20, 20);
    const GREEN: Rgb = Rgb::new(20, 200, 20);
    const BLUE: Rgb = Rgb::new(20, 20, 220);
    const YELLOW: Rgb = Rgb::new(255, 255, 0);

    /// The colours `rgb`, in a fixed order whatever their lightness.
    fn by_green(rgb: &[Rgb]) -> Vec<Rgb> {
        let mut sorted = rgb.to_vec();
        sorted.sort_by_key(|colour| (colour.g, colour.r, colour.b));
        sorted
    }

    #[test]
    fn from_image_never_gives_more_than_n_colours() {
        let noise = noise(5000, 42);
        for n in [2_u8, 16, 64] {
            let colours = Colours::from_image(&[&noise], n);
            assert!(
                colours.len() <= usize::from(n),
                "n = {n}: {}",
                colours.len()
            );
            assert!(
                colours.len() >= 2,
                "n = {n}: noise holds more than one colour"
            );
            assert_eq!(colours.lab().len(), colours.len());
        }
        // A picture of three colours has three, however many are allowed, and no more than
        // allowed when fewer are.
        let mut pixels = repeat(RED, 40);
        pixels.extend(repeat(GREEN, 40));
        pixels.extend(repeat(BLUE, 40));
        let three = opaque(&pixels);
        let wanted = by_green(&[RED, GREEN, BLUE]);
        assert_eq!(by_green(Colours::from_image(&[&three], 16).rgb()), wanted);
        assert_eq!(by_green(Colours::from_image(&[&three], 64).rgb()), wanted);
        assert!(Colours::from_image(&[&three], 2).len() <= 2);
    }

    #[test]
    fn from_image_is_sorted_by_lightness() {
        let noise = noise(3000, 7);
        for n in [3_u8, 16, 64] {
            let colours = Colours::from_image(&[&noise], n);
            for place in 1..colours.len() {
                let (before, after) = (colours.lab()[place - 1], colours.lab()[place]);
                let order = before[0]
                    .total_cmp(&after[0])
                    .then(before[1].total_cmp(&after[1]))
                    .then(before[2].total_cmp(&after[2]));
                assert!(order.is_lt(), "n = {n}: {before:?} then {after:?}");
            }
            // Each entry is known by the sRGB it stands for, and no two are the same.
            for (place, &colour) in colours.rgb().iter().enumerate() {
                assert_eq!(colours.lab()[place], oklab_of(colour));
                assert!(
                    !colours.rgb()[..place].contains(&colour),
                    "{colour:?} twice"
                );
            }
            assert_eq!(
                colours.fingerprint(),
                Colours::drawing(colours.rgb()).fingerprint()
            );
        }
    }

    #[test]
    fn a_transparent_image_gives_no_colour() {
        let bare = frame(&[(RED, 0.0), (GREEN, 0.0), (BLUE, 0.0)]);
        assert!(Colours::from_image(&[&bare], 16).is_empty());
        // Under half covered is not drawn; half covered is.
        let faint = frame(&[(RED, 0.49), (GREEN, 0.25)]);
        assert!(Colours::from_image(&[&faint], 16).is_empty());
        let half = frame(&[(RED, 0.5), (GREEN, 0.49)]);
        assert_eq!(Colours::from_image(&[&half], 16).rgb(), &[RED]);
        // No frame, no pixel and no colour wanted.
        assert!(Colours::from_image(&[], 16).is_empty());
        assert!(Colours::from_image(&[&frame(&[])], 16).is_empty());
        assert!(Colours::from_image(&[&opaque(&[RED, BLUE])], 0).is_empty());
        // The bare pixels of a picture do not count among its colours.
        let mixed = frame(&[(RED, 1.0), (BLUE, 0.0), (RED, 1.0), (GREEN, 0.0)]);
        assert_eq!(Colours::from_image(&[&mixed], 16).rgb(), &[RED]);
    }

    #[test]
    fn the_colours_of_an_animation_come_from_all_its_frames() {
        let (red, blue) = (opaque(&repeat(RED, 64)), opaque(&repeat(BLUE, 64)));
        let colours = Colours::from_image(&[&red, &blue], 2);
        // Blue is the darker of the two.
        assert_eq!(colours.rgb(), &[BLUE, RED]);
        assert_eq!(Colours::from_image(&[&blue, &red], 2).rgb(), &[BLUE, RED]);
        assert_eq!(Colours::from_image(&[&red], 2).rgb(), &[RED]);
        // The same two frames, again and again, give the same colours.
        assert_eq!(Colours::from_image(&[&red, &blue, &red, &blue], 2), colours);
    }

    #[test]
    fn a_big_picture_is_sampled_and_still_gives_its_colours() {
        // 300 000 covered pixels: more than the 65 536 a clustering reads, so one in five.
        let mut pixels = repeat(RED, 100_000);
        pixels.extend(repeat(GREEN, 100_000));
        pixels.extend(repeat(BLUE, 100_000));
        let big = opaque(&pixels);
        assert_eq!(
            by_green(Colours::from_image(&[&big], 3).rgb()),
            by_green(&[RED, GREEN, BLUE])
        );
        assert_eq!(Colours::from_image(&[&big], 16).len(), 3);
    }

    #[test]
    fn clusters_settle_on_the_means_of_their_pixels() {
        let mut rng = Lcg::new(11);
        let (dark, bright) = (Rgb::new(30, 40, 60), Rgb::new(200, 180, 60));
        let pixels: Vec<Rgb> = (0..2000)
            .map(|i| {
                let base = if i % 2 == 0 { dark } else { bright };
                // Each channel gets 0 to 15 more: 7.5 on average.
                let shifted = |v: u8, rng: &mut Lcg| v + rng.byte() / 16;
                Rgb::new(
                    shifted(base.r, &mut rng),
                    shifted(base.g, &mut rng),
                    shifted(base.b, &mut rng),
                )
            })
            .collect();
        let colours = Colours::from_image(&[&opaque(&pixels)], 2);
        assert_eq!(colours.len(), 2);
        for (found, base) in colours.rgb().iter().zip([dark, bright]) {
            for (got, want) in [(found.r, base.r), (found.g, base.g), (found.b, base.b)] {
                assert!(
                    got.abs_diff(want + 7) <= 4,
                    "{found:?} is far from the mean of {base:?}"
                );
            }
        }
    }

    #[test]
    fn each_pixel_keeps_its_colour_when_there_are_fewer_pixels_than_colours() {
        let nearly_black = Rgb::new(9, 9, 9);
        let few = opaque(&[RED, GREEN, BLUE, YELLOW, nearly_black]);
        let colours = Colours::from_image(&[&few], 16);
        assert_eq!(
            by_green(colours.rgb()),
            by_green(&[RED, GREEN, BLUE, YELLOW, nearly_black])
        );
    }

    #[test]
    fn the_darkest_colour_is_the_lowest_place_of_the_least_light() {
        let colours = Colours::drawing(&[GREY, BLACK, WHITE, BLACK]);
        assert_eq!(colours.darkest(), Some(1));
        assert_eq!(Colours::drawing(&[WHITE]).darkest(), Some(0));
        assert_eq!(Colours::drawing(&[]).darkest(), None);
        assert_eq!(Colours::drawing(&[RED, BLUE, GREEN]).darkest(), Some(1));
        // From the image too: the first entry is the darkest, for they come in lightness order.
        let drawn = Colours::from_image(&[&noise(500, 3)], 8);
        assert_eq!(drawn.darkest(), Some(0));
    }

    #[test]
    fn the_clustering_goes_on_one_iteration_at_a_time() {
        let noise = noise(4000, 99);
        let mut kmeans = KMeans::new(&[&noise], 16);
        let mut iterations = 0;
        while !kmeans.is_done() {
            kmeans.iterate();
            iterations += 1;
            assert!(iterations <= 12, "no more than 12 iterations");
        }
        assert!(iterations >= 1);
        assert_eq!(kmeans.colours(), Colours::from_image(&[&noise], 16));
        // Done is done: another call changes nothing.
        let done = kmeans.colours();
        kmeans.iterate();
        assert_eq!(kmeans.colours(), done);
        // Nothing to cluster is done at once.
        assert!(KMeans::new(&[], 16).is_done());
        assert!(KMeans::new(&[&noise], 0).is_done());
    }
}
