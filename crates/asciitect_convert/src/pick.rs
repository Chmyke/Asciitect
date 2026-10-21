//! ROLE: The pixels the colours of the image are drawn from: one covered pixel in so many over
//! every frame, read one frame at a time, each kept with what the image settings need to adjust
//! it later, so that the frames can be let go and a slider never reads them again.
//! INVARIANTS: The pixels kept are those the k-means read when it held every frame: the covered
//! pixels of every frame, in the order frame, row, column, one in `ceil(covered / 65 536)`, the
//! count running on from one frame to the next. A frame is read twice, in frame order: once to
//! count its covered pixels, once to take its share. What is kept depends on the frames alone,
//! never on the image settings, nor on how many pixels a step reads.

use crate::adjust::{ImageSettings, OKLAB_CENTI, mean_around, raw_lab};
use crate::budget::Budget;
use crate::sample::Samples;

/// A pixel that the picture covers at least this much has a colour to draw from.
pub(crate) const COVERED: f32 = 0.5;
/// The most pixels the clustering reads: more are read one in so many.
pub(crate) const KMEANS_SAMPLES: usize = 65_536;

// The prices of the reading, in hundredths of a work unit.
/// A pixel of a frame read to count the covered ones, or to take one in so many: fitted by the
/// probe (`examples/probe.rs`; the plan of the engine, "État", has the measures).
pub(crate) const READ_CENTI: u64 = 15;
/// Keeping a pixel of a sampled frame: its OKLab and that of the eight around it, and the sums
/// of the mean. An estimate, not measured: the conversion into OKLab is most of it.
const SAMPLED_PICK_CENTI: u64 = 9 * OKLAB_CENTI + 50;

/// A covered pixel kept for the colours: its OKLab as sampled, before any image setting, and the
/// mean lightness around it, which the sharpening reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pick {
    pub lab: [f32; 3],
    pub mean: f32,
}

impl Pick {
    /// The OKLab of the pixel after the image settings `image`: what it would be in its picture
    /// adjusted whole.
    pub fn adjusted(&self, image: &ImageSettings) -> [f32; 3] {
        [
            image.lightness(self.lab[0], self.mean),
            self.lab[1],
            self.lab[2],
        ]
    }
}

/// A frame the colours can be read from.
pub(crate) trait Pickable {
    /// What `pick` costs, in centi.
    const PICK_CENTI: u64;
    /// The coverage of each pixel, row by row.
    fn alpha(&self) -> &[f32];
    /// Covered pixel `pixel`, as the colours keep it.
    fn pick(&self, pixel: usize) -> Pick;
}

impl Pickable for Samples {
    const PICK_CENTI: u64 = SAMPLED_PICK_CENTI;

    fn alpha(&self) -> &[f32] {
        &self.alpha
    }

    /// WHY: the very functions `Adjuster` reads a pixel and its surroundings with, so that the
    /// pixel adjusted apart is the pixel of the picture adjusted whole, to the bit.
    fn pick(&self, pixel: usize) -> Pick {
        let width = self.cols as usize * self.cell_w as usize;
        let height = self.rows as usize * self.cell_h as usize;
        let lab = raw_lab(self.linear[pixel], self.alpha[pixel]);
        let (x, y) = (pixel % width, pixel / width);
        let mean = mean_around(width, height, x, y, |row, column| {
            let j = row * width + column;
            let lightness = if j == pixel {
                lab[0]
            } else {
                raw_lab(self.linear[j], self.alpha[j])[0]
            };
            (self.alpha[j], lightness)
        });
        Pick { lab, mean }
    }
}

/// A picture already adjusted, read as it is: what the tests and the probe draw colours from.
/// Its pixels are only ever adjusted with neutral settings, which do not read the mean.
#[cfg(any(test, feature = "testing"))]
impl Pickable for crate::adjust::Adjusted {
    const PICK_CENTI: u64 = 0;

    fn alpha(&self) -> &[f32] {
        &self.alpha
    }

    fn pick(&self, pixel: usize) -> Pick {
        let lab = self.lab[pixel];
        Pick { lab, mean: lab[0] }
    }
}

/// How far the reading has gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pass {
    /// Counting the covered pixels: the frame and the pixel to read next, and the count so far.
    Count {
        frame: usize,
        pixel: usize,
        total: usize,
    },
    /// Taking one covered pixel in `stride` of the `total`: the frame and the pixel to read
    /// next, and the covered pixels seen so far.
    Take {
        stride: usize,
        total: usize,
        frame: usize,
        pixel: usize,
        seen: usize,
    },
    /// Every pixel to keep is kept.
    Done,
}

/// The reading of the frames, a few pixels at a time, one frame at a time.
///
/// WHY: the number of pixels kept is fixed (at most `KMEANS_SAMPLES`), so the stride is known
/// only once every frame is counted; then every frame is read again for its share. Holding the
/// frames between the two passes would cost a whole picture per frame; reading each again costs
/// its sampling. The pixels are kept before any image setting, with the mean around each, so
/// that a slider adjusts them alone and reads no frame again.
pub(crate) struct Picker {
    frames: usize,
    pass: Pass,
    picks: Vec<Pick>,
}

impl Picker {
    /// The reading of `frames` frames, before any pixel is read.
    pub fn new(frames: usize) -> Self {
        let mut picker = Self {
            frames,
            pass: Pass::Count {
                frame: 0,
                pixel: 0,
                total: 0,
            },
            picks: Vec::new(),
        };
        picker.settle();
        picker
    }

    /// The frame to read next; `None` once every pixel to keep is kept.
    pub fn frame(&self) -> Option<usize> {
        match self.pass {
            Pass::Count { frame, .. } | Pass::Take { frame, .. } => Some(frame),
            Pass::Done => None,
        }
    }

    /// Whether the covered pixels are still being counted: every frame is to be read again.
    pub fn is_counting(&self) -> bool {
        matches!(self.pass, Pass::Count { .. })
    }

    /// Reads `frame`, the frame `frame()` names, while `budget` allows; `true` once it is read
    /// to its end and the reading has moved on to the next frame, or is done.
    pub fn run<P: Pickable>(&mut self, frame: &P, budget: &mut Budget) -> bool {
        let Self { pass, picks, .. } = self;
        let alpha = frame.alpha();
        match pass {
            Pass::Count { pixel, total, .. } => {
                while let Some(&coverage) = alpha.get(*pixel) {
                    if !budget.take(READ_CENTI) {
                        return false;
                    }
                    *total += usize::from(coverage >= COVERED);
                    *pixel += 1;
                }
            }
            Pass::Take {
                stride,
                pixel,
                seen,
                ..
            } => {
                while let Some(&coverage) = alpha.get(*pixel) {
                    let covered = coverage >= COVERED;
                    let kept = covered && seen.is_multiple_of(*stride);
                    let price = if kept {
                        READ_CENTI + P::PICK_CENTI
                    } else {
                        READ_CENTI
                    };
                    if !budget.take(price) {
                        return false;
                    }
                    if kept {
                        picks.push(frame.pick(*pixel));
                    }
                    *seen += usize::from(covered);
                    *pixel += 1;
                }
            }
            Pass::Done => return true,
        }
        match &mut self.pass {
            Pass::Count { frame, pixel, .. } | Pass::Take { frame, pixel, .. } => {
                *frame += 1;
                *pixel = 0;
            }
            Pass::Done => {}
        }
        self.settle();
        true
    }

    /// Moves past the last frame of a pass: from counting to taking, from taking to done.
    fn settle(&mut self) {
        if let Pass::Count { frame, total, .. } = self.pass
            && frame >= self.frames
        {
            let stride = total.div_ceil(KMEANS_SAMPLES).max(1);
            self.picks = Vec::with_capacity(total.div_ceil(stride));
            self.pass = Pass::Take {
                stride,
                total,
                frame: 0,
                pixel: 0,
                seen: 0,
            };
        }
        if let Pass::Take { frame, .. } = self.pass
            && frame >= self.frames
        {
            self.pass = Pass::Done;
        }
    }

    /// The pixels kept so far, in the order frame, row, column.
    #[cfg(any(test, feature = "testing"))]
    pub fn picks(&self) -> &[Pick] {
        &self.picks
    }

    /// The pixels kept, once every frame is read.
    pub fn finish(self) -> Vec<Pick> {
        debug_assert_eq!(self.pass, Pass::Done, "every frame is read");
        self.picks
    }

    /// How many pixels the reading keeps in all: an estimate while it counts, the most there
    /// can be for frames of `frame_pixels` pixels.
    pub fn picks_estimate(&self, frame_pixels: usize) -> usize {
        match self.pass {
            Pass::Count { .. } => (frame_pixels * self.frames).min(KMEANS_SAMPLES),
            Pass::Take { stride, total, .. } => total.div_ceil(stride),
            Pass::Done => self.picks.len(),
        }
    }

    /// What is left of the reading of frames of `frame_pixels` pixels each, in centi, a pixel
    /// kept costing `pick_centi`, counting every pixel as covered while it counts: an estimate,
    /// for the progress of the engine. The frames themselves are not counted.
    pub fn left_centi(&self, frame_pixels: usize, pick_centi: u64) -> u64 {
        let pixels = (frame_pixels * self.frames) as u64;
        let read = |frame: usize, pixel: usize| (frame * frame_pixels + pixel) as u64;
        let (reading, picks) = match self.pass {
            Pass::Count { frame, pixel, .. } => (
                2 * pixels - read(frame, pixel).min(pixels),
                self.picks_estimate(frame_pixels),
            ),
            Pass::Take { frame, pixel, .. } => (
                pixels - read(frame, pixel).min(pixels),
                self.picks_estimate(frame_pixels) - self.picks.len(),
            ),
            Pass::Done => (0, 0),
        };
        reading * READ_CENTI + picks as u64 * pick_centi
    }
}

/// The pixels kept from `frames`, read to the end in one go.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn pick_all<P: Pickable>(frames: &[&P], budget: &mut Budget) -> Vec<Pick> {
    let mut picker = Picker::new(frames.len());
    while let Some(frame) = picker.frame() {
        picker.run(frames[frame], budget);
    }
    picker.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;
    use crate::testing::Lcg;

    /// Samples of a noisy picture with bare, faint and half-covered pixels, stretched over a
    /// drawing of 3 by 2 cells of 8 by 16 pixels that it leaves bare on its left and its right.
    fn patchy(seed: u64) -> Samples {
        let mut rng = Lcg::new(seed);
        let rgba: Vec<u8> = (0..23 * 17)
            .flat_map(|i| {
                let alpha = match i % 6 {
                    0 => 0,
                    1 => 100,
                    2 => 140,
                    _ => 255,
                };
                [rng.byte(), rng.byte(), rng.byte(), alpha]
            })
            .collect();
        let source = Source {
            width: 23,
            height: 17,
            rgba: rgba.into(),
        };
        let area = Area {
            x: 2,
            y: -1,
            width: 19,
            height: 30,
        };
        sample(&source, area, 3, 2, 8, 16)
    }

    #[test]
    fn a_pixel_kept_apart_is_adjusted_as_in_its_picture() {
        let samples = patchy(31);
        let neutral = Settings::default();
        for settings in [
            neutral,
            Settings {
                sharpen: 100,
                ..neutral
            },
            Settings {
                sharpen: 35,
                brightness: -20,
                contrast: 40,
                gamma: 14,
                ..neutral
            },
            Settings {
                gamma: 6,
                brightness: 70,
                ..neutral
            },
        ] {
            let whole = adjust(&samples, &settings);
            let image = ImageSettings::new(&settings);
            let (mut covered, mut partly) = (0, 0);
            for (pixel, &alpha) in samples.alpha.iter().enumerate() {
                if alpha == 0.0 {
                    continue;
                }
                let apart = samples.pick(pixel).adjusted(&image);
                assert_eq!(
                    apart.map(f32::to_bits),
                    whole.lab[pixel].map(f32::to_bits),
                    "{settings:?}, pixel {pixel}"
                );
                covered += 1;
                partly += usize::from(alpha < 1.0);
            }
            assert!(
                covered > 300 && partly > 100,
                "{covered} covered, {partly} partly"
            );
        }
    }

    #[test]
    fn the_pixels_kept_do_not_depend_on_how_the_reading_is_cut() {
        let frames = [patchy(1), patchy(2), patchy(3)];
        let refs: Vec<&Samples> = frames.iter().collect();
        let whole = pick_all(&refs, &mut Budget::unlimited());
        let covered = frames
            .iter()
            .flat_map(|frame| &frame.alpha)
            .filter(|&&alpha| alpha >= COVERED)
            .count();
        assert_eq!(whole.len(), covered, "fewer than the most kept: every one");
        let mut picker = Picker::new(refs.len());
        let mut cut = 0;
        while let Some(frame) = picker.frame() {
            if !picker.run(refs[frame], &mut Budget::of_units(1)) {
                cut += 1;
            }
        }
        assert!(cut > covered / 10, "the pixels came a few at a time");
        assert_eq!(picker.finish(), whole);
    }
}
