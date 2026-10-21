//! ROLE: Stage E2 of the engine: the picture the drawing sees, in OKLab, after the image
//! settings (sharpen, brightness, contrast, gamma) have been applied to its lightness, a few
//! pixels at a time if need be; and the same settings applied to a pixel kept apart from its
//! picture, with the mean lightness around it.
//! INVARIANTS: Only the lightness L moves; a and b stay as they were sampled. The steps run in
//! a fixed order, sharpen then brightness then contrast then gamma, and L is brought back into
//! `[0, 1]` after each step that runs. A step set to its neutral value does not run, so neutral
//! settings give exactly `to_oklab` of the samples. A pixel the picture does not cover stays
//! black and uncovered, and lends nothing to its neighbours. The result does not depend on how
//! many pixels each step adjusts. A pixel kept apart goes through the very functions a whole
//! picture goes through (`raw_lab`, `mean_around`, `ImageSettings::lightness`), so it comes out
//! as it would in its picture, to the bit.

use crate::budget::Budget;
use crate::math::{pow, to_oklab};
use crate::sample::Samples;
use crate::settings::Settings;

/// The sampled picture after the image settings, in OKLab, split like the `Samples` it comes
/// from: one entry per drawing pixel, row-major over the whole drawing.
pub(crate) struct Adjusted {
    /// OKLab `[L, a, b]`; `[0, 0, 0]` where the picture is not.
    pub lab: Vec<[f32; 3]>,
    /// Coverage, as sampled.
    pub alpha: Vec<f32>,
}

/// The strength of the sharpening at 100: how many times the gap between a pixel and the mean
/// of its surroundings is added back to it.
const SHARPEN_AT_FULL: f32 = 1.5;

// The prices of the adjustment, in hundredths of a work unit, fitted by the probe
// (`examples/probe.rs`; the plan, "État", has the measures).
/// A pixel the picture does not cover.
const BARE_CENTI: u64 = 10;
/// A covered pixel brought into OKLab.
pub(crate) const OKLAB_CENTI: u64 = 230;
/// A covered pixel sharpened: the mean of the nine around it.
const SHARPEN_CENTI: u64 = 90;
/// A covered pixel moved by brightness or contrast.
const TONE_CENTI: u64 = 10;
/// A covered pixel raised to the power of the gamma.
const GAMMA_CENTI: u64 = 320;

/// `v` brought into `[0, 1]`.
fn unit(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// The image settings of a picture, ready to apply to a lightness.
#[derive(Clone, Copy)]
struct Tones {
    settings: Settings,
    brightness: f32,
    contrast: f32,
    exponent: f32,
    /// What brightness, contrast and gamma cost a covered pixel, in centi.
    price: u64,
}

impl Tones {
    fn new(settings: &Settings) -> Self {
        let settings = settings.clamped();
        let mut price = 0;
        if settings.brightness != 0 || settings.contrast != 0 {
            price += TONE_CENTI;
        }
        if settings.gamma != 10 {
            price += GAMMA_CENTI;
        }
        Self {
            settings,
            brightness: f32::from(settings.brightness) / 200.0,
            contrast: 1.0 + f32::from(settings.contrast) / 100.0,
            // Gamma is at least 2 once clamped, so this never divides by zero.
            exponent: 10.0 / f32::from(settings.gamma),
            price,
        }
    }

    /// `lightness` after brightness, contrast and gamma, in that order.
    fn apply(&self, mut lightness: f32) -> f32 {
        if self.settings.brightness != 0 {
            lightness = unit(lightness + self.brightness);
        }
        if self.settings.contrast != 0 {
            lightness = unit(0.5 + (lightness - 0.5) * self.contrast);
        }
        if self.settings.gamma != 10 {
            // The lightness of a colour can fall a hair under 0, where a power is not defined.
            lightness = unit(pow(lightness.max(0.0), self.exponent));
        }
        lightness
    }
}

/// Every image setting of a picture, ready to apply to the lightness of a covered pixel.
#[derive(Clone, Copy)]
pub(crate) struct ImageSettings {
    tones: Tones,
    /// The sharpening strength; 0 when the picture is not sharpened.
    strength: f32,
}

impl ImageSettings {
    /// The image settings of `settings`, clamped to their bounds.
    pub fn new(settings: &Settings) -> Self {
        let tones = Tones::new(settings);
        Self {
            strength: f32::from(tones.settings.sharpen) / 100.0 * SHARPEN_AT_FULL,
            tones,
        }
    }

    /// The neutral settings: they leave every pixel as it is.
    #[cfg(any(test, feature = "testing"))]
    pub fn neutral() -> Self {
        Self::new(&Settings::default())
    }

    /// Whether the picture is sharpened.
    fn sharpens(&self) -> bool {
        self.tones.settings.sharpen > 0
    }

    /// The lightness of a covered pixel after every setting, from its lightness `before` any,
    /// and `mean`, the mean lightness around it (`mean_around`), which only the sharpening reads.
    pub fn lightness(&self, before: f32, mean: f32) -> f32 {
        let sharpened = if self.sharpens() {
            unit(before + self.strength * (before - mean))
        } else {
            before
        };
        self.tones.apply(sharpened)
    }

    /// What `lightness` costs, in centi.
    pub fn lightness_centi(&self) -> u64 {
        let sharpening = if self.sharpens() { TONE_CENTI } else { 0 };
        BARE_CENTI + sharpening + self.tones.price
    }
}

/// The OKLab of a sampled pixel of straight linear colour `linear` and coverage `alpha`, before
/// any image setting: black where the picture is not.
pub(crate) fn raw_lab(linear: [f32; 3], alpha: f32) -> [f32; 3] {
    if alpha > 0.0 {
        to_oklab(linear)
    } else {
        [0.0; 3]
    }
}

/// The mean lightness of the 3 by 3 pixels around covered pixel (`x`, `y`) of a picture `width`
/// by `height`, the edges repeated, each weighed by its coverage: what the sharpening sets a
/// pixel against. `at(row, column)` is the coverage of that pixel and its lightness before any
/// image setting (0 where the picture is not).
///
/// WHY: a bare pixel weighs nothing, as `sample` weighs it, so that the bare border of a picture
/// that does not fill the drawing (black, with no coverage) does not read as a dark neighbour.
/// With every pixel covered it is the plain mean. The nine pixels are summed in the same order
/// every time, by every caller.
pub(crate) fn mean_around(
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    at: impl Fn(usize, usize) -> (f32, f32),
) -> f32 {
    let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
    let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
    let (mut total, mut weight) = (0.0_f32, 0.0_f32);
    for row in rows {
        for column in columns {
            let (alpha, lightness) = at(row, column);
            total += alpha * lightness;
            weight += alpha;
        }
    }
    // The pixel is one of the nine and is covered, so `weight` is above 0.
    total / weight
}

/// The adjustment of one sampled picture, under way: every pixel is brought into OKLab in row
/// order, then, when there is sharpening, sharpened in row order; the tones follow each pixel's
/// last pass.
///
/// The order is the one of the spec: sharpen `L' = L + (sharpen / 100) * 1.5 * (L - mean)`,
/// where `mean` is the mean of `L` over the 3 by 3 pixels around, edges repeated and bare pixels
/// left out; then brightness `L += brightness / 200`; then contrast
/// `L = 0.5 + (L - 0.5) * (1 + contrast / 100)`; then gamma `L = L ^ (10 / gamma)`.
///
/// WHY: the settings act on the OKLab lightness because that is the scale on which the engine
/// compares cells; a and b are left alone so that a tone slider never shifts a hue. The
/// sharpening reads every pixel as it was before any was sharpened, yet works in place: the row
/// below is still untouched when a row is sharpened, and the row above and the row itself are
/// kept, as they were, in two rows of lightness (`above`, `here`), whatever the size of the
/// picture.
pub(crate) struct Adjuster {
    image: ImageSettings,
    /// The drawing, in pixels.
    width: usize,
    height: usize,
    /// The pixels brought into OKLab so far, in row order, and their coverage.
    lab: Vec<[f32; 3]>,
    alpha: Vec<f32>,
    /// The pixels sharpened so far, in row order.
    sharpened: usize,
    /// The lightness, before sharpening, of the row above the one being sharpened, and of that
    /// row.
    above: Vec<f32>,
    here: Vec<f32>,
}

impl Adjuster {
    /// The adjustment of `samples` with the image settings of `settings` (clamped to their
    /// bounds), before any pixel is adjusted.
    pub fn new(samples: &Samples, settings: &Settings) -> Self {
        let width = samples.cols as usize * samples.cell_w as usize;
        let height = samples.rows as usize * samples.cell_h as usize;
        debug_assert_eq!(samples.linear.len(), width * height, "one colour a pixel");
        let total = width * height;
        Self {
            image: ImageSettings::new(settings),
            width,
            height,
            lab: Vec::with_capacity(total),
            alpha: Vec::with_capacity(total),
            sharpened: 0,
            above: Vec::new(),
            here: Vec::new(),
        }
    }

    /// Adjusts the next pixels of `samples` (those `new` was given) while `budget` allows;
    /// `true` once every pixel is adjusted.
    pub fn run(&mut self, samples: &Samples, budget: &mut Budget) -> bool {
        let total = self.width * self.height;
        let sharpens = self.image.sharpens();
        let tones_price = self.image.tones.price;
        while self.lab.len() < total {
            let i = self.lab.len();
            let alpha = samples.alpha[i];
            let covered = alpha > 0.0;
            // Without sharpening the tones come right after the conversion.
            let price = match (covered, sharpens) {
                (false, _) => BARE_CENTI,
                (true, true) => OKLAB_CENTI,
                (true, false) => OKLAB_CENTI + tones_price,
            };
            if !budget.take(price) {
                return false;
            }
            let mut colour = raw_lab(samples.linear[i], alpha);
            if covered && !sharpens {
                // Without sharpening the mean around the pixel is not read.
                colour[0] = self.image.lightness(colour[0], colour[0]);
            }
            self.lab.push(colour);
            self.alpha.push(alpha);
        }
        if !sharpens {
            return true;
        }
        while self.sharpened < total {
            let i = self.sharpened;
            let price = if self.alpha[i] > 0.0 {
                SHARPEN_CENTI + tones_price
            } else {
                BARE_CENTI
            };
            if !budget.take(price) {
                return false;
            }
            self.sharpen(i);
            self.sharpened += 1;
        }
        true
    }

    /// Sharpens pixel `i`, the next in row order, then applies the tones to it.
    fn sharpen(&mut self, i: usize) {
        let (width, height) = (self.width, self.height);
        let (x, y) = (i % width, i / width);
        if x == 0 {
            // A new row: the one that was being sharpened becomes the row above, and this one
            // is kept as it is before any of its pixels changes.
            std::mem::swap(&mut self.above, &mut self.here);
            self.here.clear();
            self.here.extend(
                self.lab[y * width..][..width]
                    .iter()
                    .map(|colour| colour[0]),
            );
            if y == 0 {
                // The first row repeats itself above.
                self.above.clone_from(&self.here);
            }
        }
        if self.alpha[i] == 0.0 {
            return;
        }
        let mean = mean_around(width, height, x, y, |row, column| {
            let j = row * width + column;
            // The lightness of pixel `j` before any pixel was sharpened.
            let before = if row < y {
                self.above[column]
            } else if row == y {
                self.here[column]
            } else {
                self.lab[j][0]
            };
            (self.alpha[j], before)
        });
        self.lab[i][0] = self.image.lightness(self.here[x], mean);
    }

    /// What is left to adjust, in centi, counting every pixel left as covered.
    pub fn left_centi(&self) -> u64 {
        let total = (self.width * self.height) as u64;
        let converted = self.lab.len() as u64;
        let tones_price = self.image.tones.price;
        if self.image.sharpens() {
            (total - converted) * OKLAB_CENTI
                + (total - self.sharpened as u64) * (SHARPEN_CENTI + tones_price)
        } else {
            (total - converted) * (OKLAB_CENTI + tones_price)
        }
    }

    /// The adjusted picture, once `run` has said every pixel is there.
    pub fn finish(self) -> Adjusted {
        debug_assert_eq!(
            self.lab.len(),
            self.width * self.height,
            "every pixel is adjusted"
        );
        Adjusted {
            lab: self.lab,
            alpha: self.alpha,
        }
    }
}

/// What adjusting `pixels` pixels with `settings` costs, in centi, counting every pixel as
/// covered: an estimate, for the progress of the engine.
pub(crate) fn adjusting_estimate(pixels: usize, settings: &Settings) -> u64 {
    let tones = Tones::new(settings);
    let mut per_pixel = OKLAB_CENTI + tones.price;
    if tones.settings.sharpen > 0 {
        per_pixel += SHARPEN_CENTI;
    }
    pixels as u64 * per_pixel
}

/// The samples in OKLab with the image settings of `settings` applied, in one go (see
/// `Adjuster`).
#[cfg(any(test, feature = "testing"))]
pub(crate) fn adjust(samples: &Samples, settings: &Settings) -> Adjusted {
    adjust_charged(samples, settings).0
}

/// `adjust`, and what the engine charges for it, in centi.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn adjust_charged(samples: &Samples, settings: &Settings) -> (Adjusted, u64) {
    let mut budget = Budget::unlimited();
    let mut adjuster = Adjuster::new(samples, settings);
    adjuster.run(samples, &mut budget);
    (adjuster.finish(), budget.spent())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::srgb_to_linear;
    use crate::sample::{Area, Source, sample};

    /// Samples of a drawing of `width` by `height` one-pixel cells whose pixel (`x`, `y`) is the
    /// sRGB colour and the coverage `pixel(x, y)`.
    fn drawing(width: u32, height: u32, pixel: impl Fn(u32, u32) -> ([u8; 3], f32)) -> Samples {
        let mut linear = Vec::new();
        let mut alpha = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let (rgb, coverage) = pixel(x, y);
                linear.push(rgb.map(srgb_to_linear));
                alpha.push(coverage);
            }
        }
        Samples {
            cols: width,
            rows: height,
            cell_w: 1,
            cell_h: 1,
            linear,
            alpha,
        }
    }

    /// Opaque grey pixels in a row.
    fn greys(levels: &[u8]) -> Samples {
        drawing(levels.len() as u32, 1, |x, _| {
            ([levels[x as usize]; 3], 1.0)
        })
    }

    fn neutral() -> Settings {
        Settings::default()
    }

    /// The OKLab lightness of an sRGB grey.
    fn lightness(level: u8) -> f32 {
        to_oklab([level; 3].map(srgb_to_linear))[0]
    }

    fn assert_close(got: f32, want: f32, what: &str) {
        assert!((got - want).abs() <= 1e-6, "{what}: got {got}, want {want}");
    }

    #[test]
    fn neutral_settings_change_nothing() {
        // A picture of every colour of a gradient, shifted so that part of the drawing is bare
        // and the edge pixels are half covered.
        let source = Source {
            width: 16,
            height: 16,
            rgba: (0..16_u32)
                .flat_map(|y| {
                    (0..16_u32).flat_map(move |x| {
                        [
                            (x * 16) as u8,
                            (y * 16) as u8,
                            ((x + y) * 8) as u8,
                            255 - (x * 9) as u8,
                        ]
                    })
                })
                .collect::<Vec<u8>>()
                .into(),
        };
        let area = Area {
            x: 5,
            y: -3,
            width: 21,
            height: 29,
        };
        let samples = sample(&source, area, 2, 2, 8, 16);
        let adjusted = adjust(&samples, &neutral());
        assert_eq!(adjusted.alpha, samples.alpha);
        assert_eq!(adjusted.lab.len(), samples.linear.len());
        let mut bare = 0;
        for ((got, &linear), &alpha) in adjusted.lab.iter().zip(&samples.linear).zip(&samples.alpha)
        {
            if alpha == 0.0 {
                assert_eq!(*got, [0.0; 3]);
                bare += 1;
            } else {
                assert_eq!(*got, to_oklab(linear), "bit for bit");
            }
        }
        assert!(
            bare > 0 && bare < adjusted.lab.len(),
            "the picture is partly there"
        );
    }

    #[test]
    fn brightness_moves_lightness() {
        let levels = [30, 120, 230];
        let samples = {
            let mut samples = greys(&levels);
            // A coloured pixel, to see that a and b stay.
            samples.linear.push([0.6, 0.05, 0.1]);
            samples.alpha.push(1.0);
            samples.cols += 1;
            samples
        };
        let base: Vec<[f32; 3]> = samples.linear.iter().map(|&c| to_oklab(c)).collect();
        for (brightness, shift) in [(100, 0.5), (-100, -0.5), (20, 0.1), (-20, -0.1)] {
            let settings = Settings {
                brightness,
                ..neutral()
            };
            let adjusted = adjust(&samples, &settings);
            for (got, was) in adjusted.lab.iter().zip(&base) {
                assert_close(
                    got[0],
                    (was[0] + shift).clamp(0.0, 1.0),
                    &format!("{brightness}"),
                );
                assert_eq!(got[1..], was[1..], "a and b do not move");
            }
        }
        // +100 raises a dark pixel by exactly 0.5, and stops a light one at 1.
        let up = adjust(
            &samples,
            &Settings {
                brightness: 100,
                ..neutral()
            },
        );
        assert_close(up.lab[0][0], lightness(30) + 0.5, "dark");
        assert_eq!(up.lab[2][0], 1.0);
    }

    #[test]
    fn contrast_spreads_around_the_middle() {
        let levels = [30, 120, 160, 230];
        let samples = greys(&levels);
        let lightnesses = levels.map(lightness);
        assert!(lightnesses[0] < 0.5 && lightnesses[3] > 0.5);
        for (contrast, factor) in [(100, 2.0), (50, 1.5), (-50, 0.5), (-100, 0.0)] {
            let adjusted = adjust(
                &samples,
                &Settings {
                    contrast,
                    ..neutral()
                },
            );
            for (got, &was) in adjusted.lab.iter().zip(&lightnesses) {
                let want = (0.5 + (was - 0.5) * factor).clamp(0.0, 1.0);
                assert_close(got[0], want, &format!("contrast {contrast}"));
            }
        }
        // Full contrast pushes a dark pixel to black and a light one to white; none leaves the
        // range.
        let high = adjust(
            &samples,
            &Settings {
                contrast: 100,
                ..neutral()
            },
        );
        assert_eq!(high.lab[0][0], 0.0);
        assert_eq!(high.lab[3][0], 1.0);
        // No contrast is a flat grey in the middle.
        let flat = adjust(
            &samples,
            &Settings {
                contrast: -100,
                ..neutral()
            },
        );
        assert!(flat.lab.iter().all(|c| c[0] == 0.5));
    }

    #[test]
    fn gamma_brightens_above_one() {
        let levels = [0, 30, 120, 230, 255];
        let samples = greys(&levels);
        let lightnesses = levels.map(lightness);
        // Gamma 2.0 (20 tenths) takes the square root.
        let bright = adjust(
            &samples,
            &Settings {
                gamma: 20,
                ..neutral()
            },
        );
        for (index, (got, &was)) in bright.lab.iter().zip(&lightnesses).enumerate() {
            assert_eq!(
                got[0],
                pow(was.clamp(0.0, 1.0), 0.5),
                "level {}",
                levels[index]
            );
            if (0.01..0.99).contains(&was) {
                assert!(got[0] > was, "level {} gets lighter", levels[index]);
            }
        }
        // Gamma 0.5 (5 tenths) squares: darker.
        let dark = adjust(
            &samples,
            &Settings {
                gamma: 5,
                ..neutral()
            },
        );
        for (got, &was) in dark.lab.iter().zip(&lightnesses) {
            assert_close(got[0], (was * was).clamp(0.0, 1.0), "gamma 5");
        }
        assert!(dark.lab[2][0] < lightnesses[2]);
        // Black and white stay where they are.
        assert_eq!(bright.lab[0][0], 0.0);
        assert_close(bright.lab[4][0], 1.0, "white");
    }

    #[test]
    fn sharpen_raises_an_edge() {
        // A step from a darker grey to a lighter one, four pixels each.
        let samples = greys(&[100, 100, 100, 100, 180, 180, 180, 180]);
        let (dark, light) = (lightness(100), lightness(180));
        let gap = light - dark;
        let before = adjust(&samples, &neutral());
        let after = adjust(
            &samples,
            &Settings {
                sharpen: 100,
                ..neutral()
            },
        );
        let gap_after = after.lab[4][0] - after.lab[3][0];
        assert!(
            gap_after > before.lab[4][0] - before.lab[3][0] + 0.5 * gap,
            "the step grows from {gap} to {gap_after}"
        );
        // The pixel next to the edge goes by 1.5 times the gap to the 3 by 3 mean, which for a
        // one-row picture is a third of the gap: half a gap away from the step at full strength.
        assert_close(after.lab[3][0], dark - 0.5 * gap, "dark side");
        assert_close(after.lab[4][0], light + 0.5 * gap, "light side");
        // Half the strength, half the effect; the flat parts do not move.
        let half = adjust(
            &samples,
            &Settings {
                sharpen: 50,
                ..neutral()
            },
        );
        assert_close(half.lab[3][0], dark - 0.25 * gap, "half strength");
        for x in [0, 1, 2, 5, 6, 7] {
            assert_close(
                after.lab[x][0],
                before.lab[x][0],
                &format!("flat pixel {x}"),
            );
        }
        // a and b do not sharpen.
        assert!(
            after
                .lab
                .iter()
                .zip(&before.lab)
                .all(|(a, b)| a[1..] == b[1..])
        );
    }

    #[test]
    fn sharpen_looks_in_both_directions_and_never_leaves_the_range() {
        // The same step down a column, and the plainest one: black against white.
        let column = drawing(1, 8, |_, y| ([if y < 4 { 100 } else { 180 }; 3], 1.0));
        let row = greys(&[100, 100, 100, 100, 180, 180, 180, 180]);
        let settings = Settings {
            sharpen: 100,
            ..neutral()
        };
        let (across, down) = (adjust(&row, &settings), adjust(&column, &settings));
        for y in 0..8 {
            // The nine taps are summed in another order, so the last bit may differ.
            assert_close(down.lab[y][0], across.lab[y][0], &format!("pixel {y}"));
        }
        let extreme = greys(&[0, 0, 0, 0, 255, 255, 255, 255]);
        let adjusted = adjust(&extreme, &settings);
        assert!(adjusted.lab.iter().all(|c| (0.0..=1.0).contains(&c[0])));
        assert_eq!(adjusted.lab[3][0], 0.0);
        assert_eq!(adjusted.lab[4][0], 1.0);
    }

    #[test]
    fn a_pixel_the_picture_does_not_cover_stays_black_and_lends_nothing() {
        // One bare pixel, then grey: the grey beside it must not see a black neighbour.
        let samples = drawing(4, 1, |x, _| {
            if x == 0 {
                ([0; 3], 0.0)
            } else {
                ([140; 3], 1.0)
            }
        });
        let settings = Settings {
            sharpen: 100,
            ..neutral()
        };
        let adjusted = adjust(&samples, &settings);
        let grey = lightness(140);
        for x in 1..4 {
            assert_close(adjusted.lab[x][0], grey, &format!("pixel {x}"));
        }
        // And whatever the settings, the bare pixel is black and still bare.
        let everything = Settings {
            sharpen: 100,
            brightness: 100,
            contrast: 100,
            gamma: 20,
            ..neutral()
        };
        let adjusted = adjust(&samples, &everything);
        assert_eq!(adjusted.lab[0], [0.0; 3]);
        assert_eq!(adjusted.alpha, samples.alpha);
    }

    #[test]
    fn settings_apply_in_the_order_of_the_spec() {
        // A light grey, then: brightness +100 stops at 1 (not 1.4), contrast -50 brings that to
        // 0.75, gamma 2.0 takes the square root. Any other order or no clamp between the steps
        // gives another number.
        let samples = greys(&[230]);
        let was = lightness(230);
        assert!(was > 0.9 && was < 1.0);
        let settings = Settings {
            brightness: 100,
            contrast: -50,
            gamma: 20,
            ..neutral()
        };
        let adjusted = adjust(&samples, &settings);
        assert_close(
            adjusted.lab[0][0],
            pow(0.75, 0.5),
            "brightness, contrast, gamma",
        );

        // Sharpen runs first. Were brightness first, it would lift both sides of this edge to 1
        // and sharpen would find no edge: here the dark side is pushed down by the sharpening,
        // then up by the brightness, and lands below 1.
        let edge = greys(&[100, 100, 100, 100, 180, 180, 180, 180]);
        let settings = Settings {
            sharpen: 100,
            brightness: 100,
            ..neutral()
        };
        let adjusted = adjust(&edge, &settings);
        let gap = lightness(180) - lightness(100);
        let want = lightness(100) - 0.5 * gap + 0.5;
        assert!(want < 1.0);
        assert_close(adjusted.lab[3][0], want, "sharpen first, brightness after");
    }

    #[test]
    fn settings_out_of_bounds_are_clamped_and_empty_drawings_are_fine() {
        let samples = greys(&[10, 90, 200]);
        let wild = Settings {
            brightness: i8::MIN,
            contrast: i8::MAX,
            gamma: 0,
            sharpen: u8::MAX,
            ..neutral()
        };
        let adjusted = adjust(&samples, &wild);
        let clamped = adjust(&samples, &wild.clamped());
        assert_eq!(adjusted.lab, clamped.lab);
        assert!(adjusted.lab.iter().flatten().all(|c| c.is_finite()));

        let all = Settings {
            sharpen: 100,
            brightness: 10,
            contrast: 10,
            gamma: 20,
            ..neutral()
        };
        for (width, height) in [(0, 0), (0, 5), (5, 0), (1, 1)] {
            let samples = drawing(width, height, |_, _| ([77; 3], 1.0));
            let adjusted = adjust(&samples, &all);
            assert_eq!(adjusted.lab.len(), (width * height) as usize);
            assert_eq!(adjusted.alpha.len(), (width * height) as usize);
        }
        // A lone pixel is its own mean: sharpening cannot move it.
        let lone = drawing(1, 1, |_, _| ([77; 3], 1.0));
        let sharpened = adjust(
            &lone,
            &Settings {
                sharpen: 100,
                ..neutral()
            },
        );
        assert_close(sharpened.lab[0][0], lightness(77), "a lone pixel");
    }

    /// The adjustment as it was written before it went a few pixels at a time: the whole
    /// picture converted, then sharpened from a copy of every lightness, then toned.
    fn reference(samples: &Samples, settings: &Settings) -> Vec<[f32; 3]> {
        let settings = settings.clamped();
        let mut lab: Vec<[f32; 3]> = samples
            .linear
            .iter()
            .zip(&samples.alpha)
            .map(|(&linear, &alpha)| {
                if alpha > 0.0 {
                    to_oklab(linear)
                } else {
                    [0.0; 3]
                }
            })
            .collect();
        let width = samples.cols as usize * samples.cell_w as usize;
        if settings.sharpen > 0 && width > 0 {
            let strength = f32::from(settings.sharpen) / 100.0 * SHARPEN_AT_FULL;
            let height = lab.len() / width;
            let before: Vec<f32> = lab.iter().map(|colour| colour[0]).collect();
            for y in 0..height {
                let rows = [y.saturating_sub(1), y, (y + 1).min(height - 1)];
                for x in 0..width {
                    let i = y * width + x;
                    if samples.alpha[i] == 0.0 {
                        continue;
                    }
                    let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
                    let (mut total, mut weight) = (0.0_f32, 0.0_f32);
                    for row in rows {
                        for column in columns {
                            let j = row * width + column;
                            total += samples.alpha[j] * before[j];
                            weight += samples.alpha[j];
                        }
                    }
                    let mean = total / weight;
                    lab[i][0] = unit(before[i] + strength * (before[i] - mean));
                }
            }
        }
        let tones = Tones::new(&settings);
        for (colour, &alpha) in lab.iter_mut().zip(&samples.alpha) {
            if alpha > 0.0 {
                colour[0] = tones.apply(colour[0]);
            }
        }
        lab
    }

    #[test]
    fn adjusting_a_few_pixels_at_a_time_matches_the_whole_picture_at_once() {
        // Partly covered, with a bare border, so that the sharpening weighs coverage.
        let samples = drawing(13, 7, |x, y| {
            let coverage = match (x + 2 * y) % 5 {
                0 => 0.0,
                1 => 0.4,
                _ => 1.0,
            };
            (
                [(x * 19) as u8, (y * 37) as u8, ((x * y) % 256) as u8],
                coverage,
            )
        });
        for settings in [
            neutral(),
            Settings {
                sharpen: 70,
                ..neutral()
            },
            Settings {
                sharpen: 100,
                brightness: -20,
                contrast: 35,
                gamma: 14,
                ..neutral()
            },
            Settings {
                brightness: 40,
                gamma: 6,
                ..neutral()
            },
        ] {
            let want = reference(&samples, &settings);
            assert_eq!(
                adjust(&samples, &settings).lab,
                want,
                "{settings:?} at once"
            );
            let mut adjuster = Adjuster::new(&samples, &settings);
            let mut steps = 0;
            while !adjuster.run(&samples, &mut Budget::of_units(1)) {
                steps += 1;
            }
            assert!(
                steps > 13 * 7 / 2,
                "{settings:?}: the pixels came a few at a time"
            );
            let pieces = adjuster.finish();
            assert_eq!(pieces.lab, want, "{settings:?} a few pixels at a time");
            assert_eq!(pieces.alpha, samples.alpha);
        }
    }

    #[test]
    fn the_price_of_the_adjustment_follows_the_settings() {
        let samples = drawing(8, 4, |x, _| ([(x * 30) as u8; 3], 1.0));
        let price = |settings: Settings| adjust_charged(&samples, &settings).1;
        let neutral_price = price(neutral());
        assert!(
            price(Settings {
                brightness: 5,
                ..neutral()
            }) > neutral_price
        );
        assert!(
            price(Settings {
                gamma: 12,
                ..neutral()
            }) > neutral_price
        );
        assert!(
            price(Settings {
                sharpen: 5,
                ..neutral()
            }) > neutral_price
        );
        let all = Settings {
            sharpen: 5,
            brightness: 5,
            gamma: 12,
            ..neutral()
        };
        assert_eq!(
            adjusting_estimate(32, &all),
            price(all),
            "every pixel covered"
        );
    }
}
