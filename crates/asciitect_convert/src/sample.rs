//! ROLE: Samples a decoded picture over the pixel grid of a drawing: one straight linear-light
//! colour and one coverage per drawing pixel, a few pixels at a time if need be.
//! INVARIANTS: Every drawing pixel is the exact box average of the source pixels it covers,
//! weighted by integer overlaps, so the result depends on nothing but the inputs, and not on how
//! many pixels each step samples. Colours are averaged in linear light and weighted by alpha, so
//! a transparent pixel never tints its neighbours. A pixel the picture does not cover has
//! coverage 0 and the colour black. A source whose buffer is shorter than `width * height * 4`
//! bytes is read as empty. The caller keeps the drawing to a size it can hold in memory (the
//! engine refuses one of more than `MAX_PIXELS` pixels).

use std::ops::Range;
use std::sync::Arc;

use crate::budget::Budget;
use crate::math::srgb_to_linear_table;

/// A decoded picture: `width * height` RGBA pixels, 8 bits per channel, top row first.
#[derive(Clone)]
pub struct Source {
    /// Width, in pixels.
    pub width: u32,
    /// Height, in pixels.
    pub height: u32,
    /// The pixels, four bytes each, straight (not premultiplied) alpha.
    pub rgba: Arc<[u8]>,
}

/// Where a source lies over the drawing, in drawing pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// Left edge; negative when the picture starts left of the drawing.
    pub x: i32,
    /// Top edge; negative when the picture starts above the drawing.
    pub y: i32,
    /// Width the whole picture is stretched to.
    pub width: u32,
    /// Height the whole picture is stretched to.
    pub height: u32,
}

/// A source resampled on the pixels of a drawing.
pub(crate) struct Samples {
    /// Columns of cells.
    pub cols: u32,
    /// Rows of cells.
    pub rows: u32,
    /// Width of a cell, in pixels.
    pub cell_w: u32,
    /// Height of a cell, in pixels.
    pub cell_h: u32,
    /// Straight linear RGB per drawing pixel, row-major over the whole drawing.
    pub linear: Vec<[f32; 3]>,
    /// Coverage per drawing pixel, from 0 (nothing of the picture) to 1.
    pub alpha: Vec<f32>,
}

// The prices of the sampling, in hundredths of a work unit, fitted by the probe
// (`examples/probe.rs`; the plan, "État", has the measures).
/// Setting the sampling up, for each row and each column of the drawing.
const AXIS_CENTI: u64 = 10;
/// A drawing pixel the picture does not reach.
const BARE_CENTI: u64 = 10;
/// A drawing pixel the picture reaches, besides the source pixels it reads.
const PIXEL_CENTI: u64 = 150;
/// Each source pixel a drawing pixel reads.
const TAP_CENTI: u64 = 19;

/// A source row or column that a drawing row or column covers, and by how much.
struct Tap {
    /// Index of the source row or column.
    index: u32,
    /// Overlap, in units of `1 / area_extent` of a source pixel (see `Axis::new`).
    weight: u64,
}

/// What each row (or column) of the drawing covers in the source, along one axis.
struct Axis {
    taps: Vec<Tap>,
    /// For each drawing row (or column), its range in `taps`; empty outside the area.
    spans: Vec<Range<usize>>,
}

impl Axis {
    /// The taps of `drawing_len` drawing pixels along one axis, with the picture of
    /// `source_len` pixels stretched over `extent` drawing pixels from `origin`.
    ///
    /// WHY: exact integer arithmetic. The drawing pixel at distance `d` from `origin` covers
    /// `[d * source_len, (d + 1) * source_len)` and the source pixel `i` covers
    /// `[i * extent, (i + 1) * extent)`, both in units of `1 / extent` of a source pixel; the
    /// weight of a tap is the length of the overlap. The weights of a covered pixel sum to
    /// `source_len`, and no product overflows a `u64` because `d < extent`.
    fn new(origin: i32, extent: u32, source_len: u32, drawing_len: usize) -> Self {
        let (extent, source_len) = (u64::from(extent), u64::from(source_len));
        let mut taps = Vec::new();
        let mut spans = Vec::with_capacity(drawing_len);
        for position in 0..drawing_len {
            let start = taps.len();
            let distance = position as i64 - i64::from(origin);
            if extent > 0 && source_len > 0 && (0..extent as i64).contains(&distance) {
                let low = distance as u64 * source_len;
                let high = low + source_len;
                let mut index = low / extent;
                while index * extent < high {
                    let from = low.max(index * extent);
                    let to = high.min((index + 1) * extent);
                    taps.push(Tap {
                        index: index as u32,
                        weight: to - from,
                    });
                    index += 1;
                }
            }
            spans.push(start..taps.len());
        }
        Self { taps, spans }
    }
}

/// The sampling of one source, under way: the drawing pixels are sampled in row order, as many
/// at a time as a budget allows.
///
/// The colour of a pixel is `sum(w * a * linear) / sum(w * a)` over the source pixels it
/// covers, with weights `w` along both axes multiplied and alpha `a` in `0..=255`; its coverage
/// is `sum(w * a) / (255 * sum(w))`, where `sum(w)` is the whole footprint of a pixel. The
/// colour sums are `f64`, added rows top to bottom then columns left to right: a fixed order, so
/// the result is the same on every platform.
pub(crate) struct Sampler {
    source: Source,
    across: Axis,
    down: Axis,
    /// The whole footprint of a drawing pixel: the weights of a covered pixel sum to the source
    /// size on each axis.
    footprint: u64,
    /// The bytes of a row of the source; 0 for a source that cannot be read.
    stride: usize,
    /// The drawing, in pixels.
    width: usize,
    height: usize,
    /// The source pixels the whole drawing reads, and those read so far.
    taps_total: u64,
    taps_done: u64,
    /// The pixels sampled so far, in row order.
    samples: Samples,
}

impl Sampler {
    /// What `new` costs for a drawing of `width` by `height` pixels, in centi.
    pub fn setup_centi(width: usize, height: usize) -> u64 {
        (width as u64 + height as u64 + 1) * AXIS_CENTI
    }

    /// The sampling of `source` stretched over `area` onto a drawing of `cols` by `rows` cells
    /// of `cell_w` by `cell_h` pixels, before any pixel is sampled.
    pub fn new(
        source: &Source,
        area: Area,
        cols: u32,
        rows: u32,
        cell_w: u32,
        cell_h: u32,
    ) -> Self {
        let width = cols as usize * cell_w as usize;
        let height = rows as usize * cell_h as usize;
        let pixels = u128::from(source.width) * u128::from(source.height);
        let readable = pixels > 0 && (source.rgba.len() as u128) >= pixels * 4;
        // An unreadable source covers nothing: its axes have no tap.
        let extent = |extent: u32| if readable { extent } else { 0 };
        let across = Axis::new(area.x, extent(area.width), source.width, width);
        let down = Axis::new(area.y, extent(area.height), source.height, height);
        let taps_total = across.taps.len() as u64 * down.taps.len() as u64;
        // WHY: only a readable source is measured. Its buffer holds `width * height * 4` bytes,
        // with a height of at least 1, so a row fits a `usize`; the row of an unreadable source
        // may not on wasm32 (a width of 2^30 and a height of 0), and it is never read.
        let stride = if readable {
            source.width as usize * 4
        } else {
            0
        };
        Self {
            source: source.clone(),
            across,
            down,
            footprint: u64::from(source.width) * u64::from(source.height),
            stride,
            width,
            height,
            taps_total,
            taps_done: 0,
            samples: Samples {
                cols,
                rows,
                cell_w,
                cell_h,
                linear: Vec::with_capacity(width * height),
                alpha: Vec::with_capacity(width * height),
            },
        }
    }

    /// Samples the next pixels, in row order, while `budget` allows; `true` once every pixel
    /// is sampled.
    pub fn run(&mut self, budget: &mut Budget) -> bool {
        // Fetched once: the loop reads it for every channel of every tap.
        let to_linear = srgb_to_linear_table();
        let stride = self.stride;
        let total = self.width * self.height;
        while self.samples.alpha.len() < total {
            let i = self.samples.alpha.len();
            let (x, y) = (i % self.width, i / self.width);
            let x_taps = &self.across.taps[self.across.spans[x].clone()];
            let y_taps = &self.down.taps[self.down.spans[y].clone()];
            let taps = x_taps.len() as u64 * y_taps.len() as u64;
            let price = if taps == 0 {
                BARE_CENTI
            } else {
                PIXEL_CENTI + taps * TAP_CENTI
            };
            if !budget.take(price) {
                return false;
            }
            let (linear, alpha) = if taps == 0 {
                ([0.0; 3], 0.0)
            } else {
                pixel(
                    &self.source,
                    stride,
                    self.footprint,
                    to_linear,
                    x_taps,
                    y_taps,
                )
            };
            self.samples.linear.push(linear);
            self.samples.alpha.push(alpha);
            self.taps_done += taps;
        }
        true
    }

    /// What is left to sample, in centi.
    pub fn left_centi(&self) -> u64 {
        let left = (self.width * self.height - self.samples.alpha.len()) as u64;
        left * PIXEL_CENTI + (self.taps_total - self.taps_done) * TAP_CENTI
    }

    /// The samples, once `run` has said they are all there.
    pub fn finish(self) -> Samples {
        debug_assert_eq!(
            self.samples.alpha.len(),
            self.width * self.height,
            "every pixel is sampled"
        );
        self.samples
    }
}

/// The colour and the coverage of the drawing pixel that covers the source pixels of `x_taps`
/// along a row and `y_taps` along a column: black and 0 when they are all transparent.
fn pixel(
    source: &Source,
    stride: usize,
    footprint: u64,
    to_linear: &[f32; 256],
    x_taps: &[Tap],
    y_taps: &[Tap],
) -> ([f32; 3], f32) {
    // `covered` is the exact sum of weight times alpha; `weighed` is the same sum as a float,
    // the divisor of the colour so that a 1:1 copy divides by what it multiplied.
    let mut covered = 0_u128;
    let mut weighed = 0.0_f64;
    let mut sum = [0.0_f64; 3];
    for y_tap in y_taps {
        let line = &source.rgba[y_tap.index as usize * stride..][..stride];
        for x_tap in x_taps {
            let pixel = &line[x_tap.index as usize * 4..][..4];
            let alpha = pixel[3];
            if alpha == 0 {
                continue;
            }
            let weight = x_tap.weight * y_tap.weight;
            covered += u128::from(weight) * u128::from(alpha);
            let w = weight as f64 * f64::from(alpha);
            weighed += w;
            for (total, &byte) in sum.iter_mut().zip(pixel) {
                *total += w * f64::from(to_linear[usize::from(byte)]);
            }
        }
    }
    if covered == 0 {
        return ([0.0; 3], 0.0);
    }
    (
        sum.map(|total| (total / weighed) as f32),
        (covered as f64 / (255.0 * footprint as f64)).min(1.0) as f32,
    )
}

/// What sampling `source` over `area` onto a drawing of `width` by `height` pixels costs, in
/// centi, before a `Sampler` is made: an estimate, for the progress of the engine.
pub(crate) fn sampling_estimate(source: &Source, area: Area, width: usize, height: usize) -> u64 {
    // The drawing pixels the area reaches along one axis, and the taps they read. Over the
    // whole area there are `extent + source_len - gcd` taps, a tap for each pair of a drawing
    // pixel and a source pixel that overlap; the pixels reached read their share of them.
    let along = |origin: i32, extent: u32, source_len: u32, drawing_len: usize| {
        let start = i64::from(origin).max(0);
        let end = (i64::from(origin) + i64::from(extent)).min(drawing_len as i64);
        let reached = (end - start).max(0) as u64;
        let (extent, source_len) = (u64::from(extent), u64::from(source_len));
        if extent == 0 || source_len == 0 {
            return (0, 0);
        }
        let pairs = extent + source_len - gcd(extent, source_len);
        (reached, (reached * pairs).div_ceil(extent))
    };
    let (columns, across) = along(area.x, area.width, source.width, width);
    let (lines, down) = along(area.y, area.height, source.height, height);
    let reached = columns * lines;
    let pixels = (width * height) as u64;
    Sampler::setup_centi(width, height)
        + (pixels - reached) * BARE_CENTI
        + reached * PIXEL_CENTI
        + across * down * TAP_CENTI
}

/// The greatest common divisor of `a` and `b`.
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Resamples `source` stretched over `area` onto a drawing of `cols` by `rows` cells of
/// `cell_w` by `cell_h` pixels, in one go (see `Sampler`).
#[cfg(any(test, feature = "testing"))]
pub(crate) fn sample(
    source: &Source,
    area: Area,
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> Samples {
    sample_charged(source, area, cols, rows, cell_w, cell_h).0
}

/// `sample`, and what the engine charges for it, in centi.
#[cfg(any(test, feature = "testing"))]
pub(crate) fn sample_charged(
    source: &Source,
    area: Area,
    cols: u32,
    rows: u32,
    cell_w: u32,
    cell_h: u32,
) -> (Samples, u64) {
    let mut budget = Budget::unlimited();
    let width = cols as usize * cell_w as usize;
    let height = rows as usize * cell_h as usize;
    budget.take(Sampler::setup_centi(width, height));
    let mut sampler = Sampler::new(source, area, cols, rows, cell_w, cell_h);
    sampler.run(&mut budget);
    (sampler.finish(), budget.spent())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::srgb_to_linear;

    /// A picture whose pixel (`x`, `y`) is `pixel(x, y)`.
    fn picture(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Source {
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                rgba.extend_from_slice(&pixel(x, y));
            }
        }
        Source {
            width,
            height,
            rgba: rgba.into(),
        }
    }

    fn gradient(x: u32, y: u32) -> [u8; 4] {
        [(x * 16) as u8, (y * 16) as u8, ((x + y) * 8) as u8, 255]
    }

    fn ulps_apart(a: f32, b: f32) -> u32 {
        a.to_bits().abs_diff(b.to_bits())
    }

    fn assert_pixel(samples: &Samples, x: usize, y: usize, want: [f32; 3], alpha: f32) {
        let width = (samples.cols * samples.cell_w) as usize;
        let i = y * width + x;
        for c in 0..3 {
            assert!(
                (samples.linear[i][c] - want[c]).abs() <= 1e-6,
                "pixel ({x}, {y}) channel {c}: got {:?}, want {want:?}",
                samples.linear[i]
            );
        }
        assert!(
            (samples.alpha[i] - alpha).abs() <= 1e-6,
            "pixel ({x}, {y}) alpha: got {}, want {alpha}",
            samples.alpha[i]
        );
    }

    #[test]
    fn a_one_to_one_area_copies_the_pixels() {
        let source = picture(16, 16, gradient);
        let area = Area {
            x: 0,
            y: 0,
            width: 16,
            height: 16,
        };
        let samples = sample(&source, area, 2, 1, 8, 16);
        assert_eq!((samples.cols, samples.rows), (2, 1));
        assert_eq!((samples.cell_w, samples.cell_h), (8, 16));
        assert_eq!(samples.linear.len(), 16 * 16);
        assert_eq!(samples.alpha.len(), 16 * 16);
        for y in 0..16 {
            for x in 0..16 {
                let [r, g, b, _] = gradient(x, y);
                let i = (y * 16 + x) as usize;
                for (got, byte) in samples.linear[i].into_iter().zip([r, g, b]) {
                    let want = srgb_to_linear(byte);
                    assert!(
                        ulps_apart(got, want) <= 1,
                        "pixel ({x}, {y}): got {got}, want {want}"
                    );
                }
                assert_eq!(samples.alpha[i], 1.0);
            }
        }
    }

    #[test]
    fn pixels_outside_the_picture_are_transparent() {
        let source = picture(16, 16, gradient);
        let shifted = Area {
            x: 8,
            y: 0,
            width: 16,
            height: 16,
        };
        let samples = sample(&source, shifted, 2, 1, 8, 16);
        for y in 0..16_u32 {
            for x in 0..16_u32 {
                let i = (y * 16 + x) as usize;
                if x < 8 {
                    assert_eq!(
                        samples.alpha[i], 0.0,
                        "pixel ({x}, {y}) is left of the picture"
                    );
                    assert_eq!(samples.linear[i], [0.0; 3]);
                } else {
                    let [r, g, b, _] = gradient(x - 8, y);
                    let want = [r, g, b].map(srgb_to_linear);
                    assert_pixel(&samples, x as usize, y as usize, want, 1.0);
                }
            }
        }
        let below = Area {
            x: 0,
            y: 16,
            width: 16,
            height: 16,
        };
        let samples = sample(&source, below, 2, 1, 8, 16);
        assert!(samples.alpha.iter().all(|&a| a == 0.0));
    }

    #[test]
    fn a_halved_picture_averages_four_pixels_in_linear_light() {
        let checker = |x: u32, y: u32| {
            let v = if (x + y).is_multiple_of(2) { 0 } else { 255 };
            [v, v, v, 255]
        };
        let source = picture(16, 16, checker);
        let half = Area {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        };
        let samples = sample(&source, half, 1, 1, 8, 8);
        // Half black, half white in light is 0.5; the average of the sRGB bytes (127.5) would
        // be far darker, 0.21.
        for y in 0..8 {
            for x in 0..8 {
                assert_pixel(&samples, x, y, [0.5; 3], 1.0);
            }
        }
    }

    #[test]
    fn a_ratio_that_is_not_whole_weighs_the_source_pixels_by_their_overlap() {
        let source = picture(3, 1, |x, _| {
            let v = if x == 1 { 255 } else { 0 };
            [v, v, v, 255]
        });
        let area = Area {
            x: 0,
            y: 0,
            width: 2,
            height: 1,
        };
        let samples = sample(&source, area, 1, 1, 2, 1);
        // Each drawing pixel sees 1.5 source pixels: 1 of one and 0.5 of the middle one.
        assert_pixel(&samples, 0, 0, [1.0 / 3.0; 3], 1.0);
        assert_pixel(&samples, 1, 0, [1.0 / 3.0; 3], 1.0);
    }

    #[test]
    fn a_transparent_pixel_does_not_tint_its_neighbours() {
        let one_pixel = Area {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        };
        let source = picture(2, 1, |x, _| {
            if x == 0 {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 0]
            }
        });
        let samples = sample(&source, one_pixel, 1, 1, 1, 1);
        assert_pixel(&samples, 0, 0, [1.0, 0.0, 0.0], 0.5);

        // A third-opaque blue next to an opaque red weighs a third as much in the colour.
        let source = picture(2, 1, |x, _| {
            if x == 0 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 85]
            }
        });
        let samples = sample(&source, one_pixel, 1, 1, 1, 1);
        assert_pixel(&samples, 0, 0, [0.75, 0.0, 0.25], 2.0 / 3.0);

        let clear = picture(2, 2, |_, _| [200, 100, 50, 0]);
        let samples = sample(&clear, one_pixel, 1, 1, 1, 1);
        assert_pixel(&samples, 0, 0, [0.0; 3], 0.0);
    }

    #[test]
    fn an_unreadable_source_is_never_measured() {
        // Rows of 2^30 pixels and more are 4 GiB and more: past what a `usize` counts on
        // wasm32, where the length of such a row would overflow. Without a pixel to read, the
        // sampler computes nothing of the source, row length included, and every pixel is bare.
        let area = Area {
            x: 0,
            y: 0,
            width: 16,
            height: 16,
        };
        for (width, height) in [(1 << 30, 0), (u32::MAX, 0), (0, u32::MAX), (u32::MAX, 1)] {
            let source = Source {
                width,
                height,
                rgba: Arc::from(Vec::new()),
            };
            let sampler = Sampler::new(&source, area, 2, 1, 8, 16);
            assert_eq!(sampler.stride, 0, "{width} by {height}");
            let samples = sample(&source, area, 2, 1, 8, 16);
            assert!(samples.alpha.iter().all(|&alpha| alpha == 0.0));
            assert!(samples.linear.iter().all(|&colour| colour == [0.0; 3]));
        }
        // A readable source has its rows measured once.
        let sampler = Sampler::new(&picture(5, 3, gradient), area, 2, 1, 8, 16);
        assert_eq!(sampler.stride, 20);
    }

    #[test]
    fn an_area_of_any_size_or_place_never_panics() {
        let empty = Source {
            width: 0,
            height: 0,
            rgba: Arc::from(Vec::new()),
        };
        let flat = Source {
            width: 3,
            height: 0,
            rgba: Arc::from(Vec::new()),
        };
        let short = Source {
            width: 4,
            height: 4,
            rgba: Arc::from(vec![255; 5]),
        };
        let liar = Source {
            width: u32::MAX,
            height: u32::MAX,
            rgba: Arc::from(vec![255; 8]),
        };
        let sources = [
            picture(1, 1, |_, _| [9, 99, 199, 255]),
            picture(16, 16, gradient),
            empty,
            flat,
            short,
            liar,
        ];
        let areas = [
            (0, 0, 1, 1),
            (0, 0, 0, 0),
            (0, 0, 0, 40),
            (0, 0, 1, 1000),
            (-5, -5, 1, 1000),
            (-100, -100, 50, 50),
            (3, -7, u32::MAX, 1),
            (i32::MIN, i32::MIN, u32::MAX, u32::MAX),
            (i32::MAX, i32::MAX, u32::MAX, u32::MAX),
            (i32::MIN, 0, 7, 7),
            (0, i32::MAX, 7, 7),
        ]
        .map(|(x, y, width, height)| Area {
            x,
            y,
            width,
            height,
        });
        let drawings = [
            (2, 2, 8, 16),
            (0, 3, 8, 16),
            (3, 0, 8, 16),
            (1, 1, 1, 1),
            (2, 2, 0, 0),
        ];
        for source in &sources {
            for area in areas {
                for (cols, rows, cell_w, cell_h) in drawings {
                    let samples = sample(source, area, cols, rows, cell_w, cell_h);
                    let pixels = (cols * cell_w * rows * cell_h) as usize;
                    assert_eq!(samples.linear.len(), pixels);
                    assert_eq!(samples.alpha.len(), pixels);
                    for (colour, alpha) in samples.linear.iter().zip(&samples.alpha) {
                        assert!((0.0..=1.0).contains(alpha), "alpha {alpha}");
                        assert!(
                            colour.iter().all(|c| (0.0..=1.000_001).contains(c)),
                            "colour {colour:?}"
                        );
                    }
                }
            }
        }
    }

    /// The result of a box filter computed the plain way: for every drawing pixel, the overlap
    /// in `f64` of its footprint with every source pixel, alpha-weighted. It shares no code
    /// with `sample`: no taps, no integer weights, no shortcut for pixels it does not cover.
    fn reference(source: &Source, area: Area, width: usize, height: usize) -> Vec<([f64; 3], f64)> {
        // The length, in source pixels, that the drawing pixel `position` shares with the source
        // pixel `index`, along one axis.
        let overlap = |position: usize, origin: i32, extent: u32, source_len: u32, index: u32| {
            let distance = position as f64 - f64::from(origin);
            if distance < 0.0 || distance >= f64::from(extent) {
                return 0.0;
            }
            let scale = f64::from(source_len) / f64::from(extent);
            let from = (distance * scale).max(f64::from(index));
            let to = ((distance + 1.0) * scale).min(f64::from(index) + 1.0);
            // The true overlaps are multiples of 1 / extent: anything below is rounding noise.
            if to - from > 1e-9 { to - from } else { 0.0 }
        };
        let footprint = f64::from(source.width) / f64::from(area.width)
            * (f64::from(source.height) / f64::from(area.height));
        let mut out = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                let (mut weighed, mut sum) = (0.0_f64, [0.0_f64; 3]);
                for sy in 0..source.height {
                    let down = overlap(y, area.y, area.height, source.height, sy);
                    for sx in 0..source.width {
                        let across = overlap(x, area.x, area.width, source.width, sx);
                        let first = (sy * source.width + sx) as usize * 4;
                        let pixel = &source.rgba[first..first + 4];
                        let w = across * down * f64::from(pixel[3]);
                        weighed += w;
                        for (total, &byte) in sum.iter_mut().zip(pixel) {
                            *total += w * f64::from(srgb_to_linear(byte));
                        }
                    }
                }
                out.push(if weighed == 0.0 {
                    ([0.0; 3], 0.0)
                } else {
                    (
                        sum.map(|total| total / weighed),
                        (weighed / (255.0 * footprint)).min(1.0),
                    )
                });
            }
        }
        out
    }

    #[test]
    fn sampling_matches_a_plain_box_filter_for_any_origin_and_ratio() {
        // Mostly opaque, with some clear and some half-clear pixels, so the alpha weights count.
        let source = picture(13, 9, |x, y| {
            let alpha = match (x + y) % 5 {
                0 => 0,
                _ if x % 4 == 1 => 120,
                _ => 255,
            };
            [
                (x * 19 + y * 7) as u8,
                (y * 29 + x * 3) as u8,
                (x * y * 5) as u8,
                alpha,
            ]
        });
        // Every origin is non-zero (most are negative), no ratio is a whole number, and the
        // pictures are stretched as well as shrunk.
        let areas = [
            (3, 5, 20, 11),
            (-4, -3, 29, 40),
            (-4, 2, 9, 7),
            (5, -2, 17, 5),
            (-1, -1, 11, 14),
        ];
        let (cols, rows, cell_w, cell_h) = (3, 2, 8, 16);
        let (width, height) = ((cols * cell_w) as usize, (rows * cell_h) as usize);
        for (x, y, area_width, area_height) in areas {
            let area = Area {
                x,
                y,
                width: area_width,
                height: area_height,
            };
            let samples = sample(&source, area, cols, rows, cell_w, cell_h);
            let want = reference(&source, area, width, height);
            let (mut partial, mut covered) = (0, 0);
            for (i, (colour, alpha)) in want.iter().enumerate() {
                let (px, py) = (i % width, i / width);
                assert!(
                    (f64::from(samples.alpha[i]) - alpha).abs() <= 1e-5,
                    "{area:?} pixel ({px}, {py}) alpha: got {}, want {alpha}",
                    samples.alpha[i]
                );
                for c in 0..3 {
                    assert!(
                        (f64::from(samples.linear[i][c]) - colour[c]).abs() <= 1e-5,
                        "{area:?} pixel ({px}, {py}) channel {c}: got {:?}, want {colour:?}",
                        samples.linear[i]
                    );
                }
                covered += i32::from(*alpha > 0.0);
                partial += i32::from(*alpha > 0.0 && *alpha < 1.0);
            }
            assert!(covered > 0, "{area:?} covers nothing: the check is empty");
            assert!(partial > 0, "{area:?} has no partial coverage to check");
        }
    }

    #[test]
    fn the_same_inputs_give_bit_identical_samples() {
        let source = picture(37, 23, |x, y| {
            [
                (x * 7) as u8,
                (y * 11) as u8,
                (x * y) as u8,
                (x + 200) as u8,
            ]
        });
        let area = Area {
            x: -3,
            y: 2,
            width: 41,
            height: 17,
        };
        let a = sample(&source, area, 3, 2, 8, 16);
        let b = sample(&source, area, 3, 2, 8, 16);
        let bits = |s: &Samples| -> Vec<u32> {
            s.linear
                .iter()
                .flat_map(|c| c.iter().map(|v| v.to_bits()))
                .chain(s.alpha.iter().map(|v| v.to_bits()))
                .collect()
        };
        assert_eq!(bits(&a), bits(&b));
    }

    #[test]
    fn sampling_a_few_pixels_at_a_time_gives_the_same_samples() {
        let source = picture(37, 23, |x, y| {
            [
                (x * 7) as u8,
                (y * 11) as u8,
                (x * y) as u8,
                (x + 200) as u8,
            ]
        });
        let area = Area {
            x: -3,
            y: 2,
            width: 41,
            height: 17,
        };
        let whole = sample(&source, area, 3, 2, 8, 16);
        let mut sampler = Sampler::new(&source, area, 3, 2, 8, 16);
        let mut steps = 0;
        // A budget of one unit takes a pixel or a little more at a time.
        while !sampler.run(&mut Budget::of_units(1)) {
            steps += 1;
        }
        assert!(
            steps > 3 * 2 * 8 * 16 / 2,
            "the pixels came a few at a time"
        );
        let pieces = sampler.finish();
        assert_eq!(pieces.linear, whole.linear);
        assert_eq!(pieces.alpha, whole.alpha);
    }

    #[test]
    fn the_price_of_the_sampling_follows_the_pixels_read() {
        let source = picture(16, 16, gradient);
        let at = |area| sample_charged(&source, area, 2, 1, 8, 16).1;
        let one_to_one = at(Area {
            x: 0,
            y: 0,
            width: 16,
            height: 16,
        });
        let halved = at(Area {
            x: 0,
            y: 0,
            width: 8,
            height: 8,
        });
        let outside = at(Area {
            x: 0,
            y: 16,
            width: 16,
            height: 16,
        });
        assert!(outside < halved, "bare pixels cost least");
        assert!(
            halved < one_to_one,
            "a quarter of the pixels, reading four each"
        );
        // The estimate made before the sampling starts is of the same size.
        let estimate = sampling_estimate(
            &source,
            Area {
                x: 0,
                y: 0,
                width: 16,
                height: 16,
            },
            16,
            16,
        );
        assert_eq!(estimate, one_to_one, "1:1, one tap a pixel");
    }
}
