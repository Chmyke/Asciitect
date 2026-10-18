//! ROLE: The colours a conversion may use, in sRGB for the drawing and in OKLab for the
//! comparisons, and the searches for the nearest of them.
//! INVARIANTS: An entry is known by its place, a `u16`. The OKLab of an entry goes through the
//! same sRGB table and the same `to_oklab` as the samples, so a pixel of a rendering read back
//! 1:1 has exactly the OKLab of the entry it was drawn with. A search breaks a tie of distance by
//! the lower place, so its answer depends on nothing but its inputs. The k-means reads the covered
//! pixels in one fixed order, starts from fixed ranks, sums in `f64` in that order and sends a
//! pixel equally far from two centres to the lower one, so the colours drawn from a picture
//! depend on nothing but the picture.

use asciitect_core::Rgb;

use crate::adjust::Adjusted;
use crate::budget::Budget;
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

/// Where a lightness lies among the lightnesses of some colours, by the places of those
/// lightnesses, sorted, each once.
enum Around {
    /// On this one, within `ON_A_TONE`.
    On(usize),
    /// Between these two, on neither.
    Between(usize, usize),
    /// Below the lowest or above the highest, this one.
    Beside(usize),
    /// There is no colour.
    Nowhere,
}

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
    #[cfg(test)]
    pub(crate) fn from_image(frames: &[&Adjusted], n: u8) -> Self {
        Self::from_image_charged(frames, n).0
    }

    /// `from_image`, and what the engine charges for it, in centi.
    #[cfg(any(test, feature = "testing"))]
    pub(crate) fn from_image_charged(frames: &[&Adjusted], n: u8) -> (Self, u64) {
        let mut budget = Budget::unlimited();
        let mut kmeans = KMeans::start(n);
        kmeans.run(frames, &mut budget);
        budget.take(kmeans.colours_centi());
        (kmeans.colours(), budget.spent())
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
        match self.around(lightness) {
            Around::On(at) | Around::Beside(at) => self.gap_beside(at),
            Around::Between(below, above) => self.tones[above] - self.tones[below],
            Around::Nowhere => 0.0,
        }
    }

    /// The lightnesses of the two colours just below and just above a cell of this OKLab
    /// `lightness`, when it lies between two and on neither (within `ON_A_TONE`); `None` for a
    /// cell on a colour's lightness or outside the lightnesses of all the colours.
    ///
    /// WHY: what holds the dither of such a cell (see `dither::offset`).
    pub(crate) fn tones_around(&self, lightness: f32) -> Option<(f32, f32)> {
        match self.around(lightness) {
            Around::Between(below, above) => Some((self.tones[below], self.tones[above])),
            _ => None,
        }
    }

    /// Where a cell of this OKLab `lightness` lies among the lightnesses of the colours.
    fn around(&self, lightness: f32) -> Around {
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
            return Around::On(on);
        }
        let below = at_or_below.checked_sub(1);
        let above = (above_from < tones.len()).then_some(above_from);
        match (below, above) {
            // Both sides: the cell lies between two tones, since it is on none.
            (Some(below), Some(above)) => Around::Between(below, above),
            (Some(only), None) | (None, Some(only)) => Around::Beside(only),
            (None, None) => Around::Nowhere,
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

// The prices of the clustering, in hundredths of a work unit, fitted by the probe
// (`examples/probe.rs`; the plan, "État", has the measures).
/// A pixel of a frame read to count the covered ones, or to take one in so many.
const READ_CENTI: u64 = 15;
/// Sorting the samples by lightness, for each sample and each halving of their number.
const SORT_CENTI: u64 = 30;
/// The most samples the first sort orders in one piece; longer runs are merged.
const RUN: usize = 4_096;
/// A sample of an iteration, besides the centres it is compared to.
const SAMPLE_CENTI: u64 = 12;
/// A sample of an iteration, for each centre it is compared to.
const CENTRE_CENTI: u64 = 8;
/// Starting or ending a phase of the clustering: an iteration's means, the colours.
const PHASE_CENTI: u64 = 100;

/// How far the clustering has read the frames.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    /// Counting the covered pixels: the next pixel to read, and the count so far.
    Count { at: Place, total: usize },
    /// Taking one covered pixel in `stride`: the next pixel to read, and the covered pixels
    /// seen so far.
    Take {
        stride: usize,
        at: Place,
        seen: usize,
    },
    /// Every sample taken: they are being sorted by lightness (`KMeans::sorting`).
    Sort,
    /// The samples sorted: the first centres are to be placed.
    Place,
    /// The centres are placed: the iterations may run.
    Done,
}

/// A pixel of a set of frames: the frame, then the pixel in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Place {
    frame: usize,
    pixel: usize,
}

impl Place {
    const START: Self = Self { frame: 0, pixel: 0 };
}

/// The iteration under way: what the samples read so far added to each centre.
struct Pass {
    sums: Vec<[f64; 3]>,
    counts: Vec<u32>,
    /// Whether a sample read so far joined another centre than at the last iteration.
    moved: bool,
    /// The next sample to read.
    next: usize,
}

/// The k-means in OKLab of the colours of some pictures, a few pixels or samples at a time.
///
/// The samples are the covered pixels of every frame, in the order frame, row, column, one in
/// `ceil(covered / 65 536)`. The centres start at the samples of ranks `floor((j + 1/2) * len /
/// n)` once the samples are sorted by lightness, a stable sort. A centre that no sample joins
/// keeps its place.
///
/// WHY: the first centres are spread over the lightness of the picture by a fixed rule, so there
/// is no random start to seed; and a clustering that takes steps lets the engine give the thread
/// back between two of them. A step may stop between any two pixels or samples, or two pieces
/// of the sort (`Sorting`): the counts and the sums are kept in the order they were taken, so
/// the result does not depend on where the steps fell. The frames are not kept: every call is
/// handed them, the same each time.
pub(crate) struct KMeans {
    n: u8,
    reading: Reading,
    samples: Vec<[f32; 3]>,
    /// The sort of the samples by lightness, while it is under way or waits to place the
    /// centres.
    sorting: Option<Sorting>,
    centres: Vec<[f32; 3]>,
    /// The centre each sample joined at the last iteration; meaningless before the first.
    groups: Vec<u8>,
    iterations: usize,
    /// Whether the last iteration moved no sample from one centre to another.
    settled: bool,
    pass: Option<Pass>,
}

impl KMeans {
    /// The clustering of the covered pixels of some frames into at most `n` groups, before any
    /// pixel is read.
    pub fn start(n: u8) -> Self {
        Self {
            n,
            reading: Reading::Count {
                at: Place::START,
                total: 0,
            },
            samples: Vec::new(),
            sorting: None,
            centres: Vec::new(),
            groups: Vec::new(),
            iterations: 0,
            settled: false,
            pass: None,
        }
    }

    /// The clustering of the covered pixels of `frames` into at most `n` groups, read and
    /// placed, before any iteration.
    #[cfg(test)]
    pub fn new(frames: &[&Adjusted], n: u8) -> Self {
        let mut kmeans = Self::start(n);
        kmeans.read(frames, &mut Budget::unlimited());
        kmeans
    }

    /// Reads `frames` (the same at every call) and iterates while `budget` allows; `true` once
    /// the clustering is done.
    pub fn run(&mut self, frames: &[&Adjusted], budget: &mut Budget) -> bool {
        if !self.read(frames, budget) {
            return false;
        }
        while !self.is_done() {
            if !self.iterate_within(budget) {
                return false;
            }
        }
        true
    }

    /// Reads `frames` and places the first centres while `budget` allows; `true` once they are
    /// placed.
    fn read(&mut self, frames: &[&Adjusted], budget: &mut Budget) -> bool {
        loop {
            let reading = self.reading;
            match reading {
                Reading::Count { mut at, mut total } => {
                    while let Some(alpha) = alpha_at(frames, &mut at) {
                        if !budget.take(READ_CENTI) {
                            self.reading = Reading::Count { at, total };
                            return false;
                        }
                        total += usize::from(alpha >= COVERED);
                        at.pixel += 1;
                    }
                    self.samples = Vec::with_capacity(total.min(KMEANS_SAMPLES));
                    self.reading = Reading::Take {
                        stride: total.div_ceil(KMEANS_SAMPLES).max(1),
                        at: Place::START,
                        seen: 0,
                    };
                }
                Reading::Take {
                    stride,
                    mut at,
                    mut seen,
                } => {
                    while let Some(alpha) = alpha_at(frames, &mut at) {
                        if !budget.take(READ_CENTI) {
                            self.reading = Reading::Take { stride, at, seen };
                            return false;
                        }
                        if alpha >= COVERED {
                            if seen.is_multiple_of(stride) {
                                self.samples.push(frames[at.frame].lab[at.pixel]);
                            }
                            seen += 1;
                        }
                        at.pixel += 1;
                    }
                    self.sorting = Some(Sorting::new(self.samples.len()));
                    self.reading = Reading::Sort;
                }
                Reading::Sort => {
                    let Some(sorting) = &mut self.sorting else {
                        unreachable!("the sort starts when the samples are taken");
                    };
                    if !sorting.run(&self.samples, budget) {
                        return false;
                    }
                    self.reading = Reading::Place;
                }
                Reading::Place => {
                    if !budget.take(PHASE_CENTI) {
                        return false;
                    }
                    self.place();
                    self.reading = Reading::Done;
                }
                Reading::Done => return true,
            }
        }
    }

    /// Places the first centres among the samples, spread over their lightness, once they are
    /// sorted; the sort is then let go.
    fn place(&mut self) {
        let samples = &self.samples;
        let by_lightness = self
            .sorting
            .take()
            .map(|sorting| sorting.order)
            .unwrap_or_default();
        debug_assert_eq!(by_lightness.len(), samples.len(), "every sample is sorted");
        let wanted = if samples.is_empty() {
            0
        } else {
            usize::from(self.n)
        };
        // Integer arithmetic for `floor((j + 1/2) * len / wanted)`, below `len` for every `j`.
        self.centres = (0..wanted)
            .map(|j| samples[by_lightness[(2 * j + 1) * samples.len() / (2 * wanted)] as usize])
            .collect();
        self.groups = vec![0; samples.len()];
    }

    /// Whether another iteration would change nothing: the frames are read, and there is
    /// nothing to cluster, the last iteration moved no sample, or the most iterations have
    /// been made.
    pub fn is_done(&self) -> bool {
        self.reading == Reading::Done
            && (self.settled || self.iterations >= KMEANS_ITERATIONS || self.centres.is_empty())
    }

    /// One iteration of Lloyd in one go (see `iterate_within`). The frames must be read.
    #[cfg(test)]
    pub fn iterate(&mut self) {
        debug_assert_eq!(self.reading, Reading::Done, "the frames are read first");
        self.iterate_within(&mut Budget::unlimited());
    }

    /// Goes on with the iteration of Lloyd under way, or starts one, while `budget` allows;
    /// `true` once it is over (or when the clustering is done). In an iteration every sample
    /// joins the nearest centre (the lowest on a tie), and every centre that gained samples
    /// becomes their mean, summed in `f64` in sample order.
    fn iterate_within(&mut self, budget: &mut Budget) -> bool {
        if self.is_done() {
            return true;
        }
        let centres = self.centres.len();
        let pass = self.pass.get_or_insert_with(|| Pass {
            sums: vec![[0.0; 3]; centres],
            counts: vec![0; centres],
            // Every sample is placed at the first iteration.
            moved: self.iterations == 0,
            next: 0,
        });
        let price = SAMPLE_CENTI + centres as u64 * CENTRE_CENTI;
        while pass.next < self.samples.len() {
            if !budget.take(price) {
                return false;
            }
            let sample = self.samples[pass.next];
            let mut best = (0, distance(sample, self.centres[0]));
            for (index, &centre) in self.centres.iter().enumerate().skip(1) {
                let gap = distance(sample, centre);
                if gap < best.1 {
                    best = (index, gap);
                }
            }
            // At most 255 centres, since `n` is a byte.
            let best = best.0 as u8;
            let group = &mut self.groups[pass.next];
            pass.moved |= *group != best;
            *group = best;
            let sum = &mut pass.sums[usize::from(best)];
            for (total, channel) in sum.iter_mut().zip(sample) {
                *total += f64::from(channel);
            }
            pass.counts[usize::from(best)] += 1;
            pass.next += 1;
        }
        if !budget.take(PHASE_CENTI) {
            return false;
        }
        let Some(pass) = self.pass.take() else {
            return true;
        };
        self.iterations += 1;
        if !pass.moved {
            // The centres are already the means of these very groups.
            self.settled = true;
            return true;
        }
        for ((centre, sum), count) in self.centres.iter_mut().zip(pass.sums).zip(pass.counts) {
            if count > 0 {
                *centre = sum.map(|total| (total / f64::from(count)) as f32);
            }
        }
        true
    }

    /// What is left of the clustering of `frames` frames of `frame_pixels` pixels each, in
    /// centi, counting every iteration that may still come: an estimate, for the progress of
    /// the engine.
    pub fn left_centi(&self, frame_pixels: usize, frames: usize) -> u64 {
        let pixels = frame_pixels as u64 * frames as u64;
        let read =
            |at: Place| (at.frame as u64 * frame_pixels as u64 + at.pixel as u64).min(pixels);
        let (reading, samples) = match self.reading {
            // Every pixel may be covered, up to the most the clustering takes.
            Reading::Count { at, .. } => (2 * pixels - read(at), pixels.min(KMEANS_SAMPLES as u64)),
            Reading::Take { at, .. } => (pixels - read(at), pixels.min(KMEANS_SAMPLES as u64)),
            Reading::Sort | Reading::Place | Reading::Done => (0, self.samples.len() as u64),
        };
        let placing = match self.reading {
            Reading::Count { .. } | Reading::Take { .. } => {
                sort_left_centi(samples as usize, 0, 0) + PHASE_CENTI
            }
            Reading::Sort => self.sorting.as_ref().map_or(0, Sorting::left_centi) + PHASE_CENTI,
            Reading::Place => PHASE_CENTI,
            Reading::Done => 0,
        };
        let iterations = if self.is_done() {
            0
        } else {
            (KMEANS_ITERATIONS - self.iterations.min(KMEANS_ITERATIONS)) as u64
        };
        let centres = if self.reading == Reading::Done {
            self.centres.len()
        } else {
            usize::from(self.n)
        };
        let per_iteration = samples * (SAMPLE_CENTI + centres as u64 * CENTRE_CENTI) + PHASE_CENTI;
        reading * READ_CENTI + placing + iterations * per_iteration + self.colours_centi()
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

    /// What `colours` costs, in centi.
    pub fn colours_centi(&self) -> u64 {
        PHASE_CENTI + u64::from(self.n) * PHASE_CENTI
    }
}

/// The coverage of the pixel at `at`, moved on to the next frame first when it is past the end
/// of its frame; `None` past the last frame.
fn alpha_at(frames: &[&Adjusted], at: &mut Place) -> Option<f32> {
    loop {
        let frame = frames.get(at.frame)?;
        if let Some(&alpha) = frame.alpha.get(at.pixel) {
            return Some(alpha);
        }
        *at = Place {
            frame: at.frame + 1,
            pixel: 0,
        };
    }
}

/// The samples sorted by lightness, a stable sort, a piece at a time: runs of `RUN` samples
/// sorted one at a time, then merged two by two, a pair of runs at a time.
///
/// WHY: the first centres are taken at fixed ranks of lightness, so the whole sort comes before
/// them; in one piece it cost about 300 000 units for 65 536 samples, three steps of the engine
/// at once. Sorted runs merged in order, the left run first on a tie, give the very order of one
/// stable sort, so the colours do not depend on how the sort is cut.
struct Sorting {
    /// The places of the samples, in sorted runs of `width` (of `RUN` while they are sorted).
    order: Vec<u32>,
    /// What a pass of merges writes into, then swaps with `order`.
    spare: Vec<u32>,
    /// The length of the sorted runs; 0 while the first runs are sorted.
    width: usize,
    /// Where the next run to sort, or the next pair of runs to merge, starts.
    at: usize,
}

impl Sorting {
    /// The sort of `len` samples, before any piece of it. At most `KMEANS_SAMPLES`, so that a
    /// place fits a `u32`.
    fn new(len: usize) -> Self {
        Self {
            order: (0..len as u32).collect(),
            spare: Vec::new(),
            width: 0,
            at: 0,
        }
    }

    /// Goes on sorting `samples` (the same at every call) while `budget` allows; `true` once
    /// they are in order.
    fn run(&mut self, samples: &[[f32; 3]], budget: &mut Budget) -> bool {
        let len = self.order.len();
        let lightness = |place: u32| samples[place as usize][0];
        while self.width == 0 {
            if self.at >= len {
                self.width = RUN;
                self.at = 0;
                break;
            }
            let end = (self.at + RUN).min(len);
            if !budget.take(run_centi(end - self.at)) {
                return false;
            }
            // A stable sort of places in rising order: a tie stays in the order of the frames.
            self.order[self.at..end].sort_by(|&a, &b| lightness(a).total_cmp(&lightness(b)));
            self.at = end;
        }
        while self.width < len {
            if self.at >= len {
                std::mem::swap(&mut self.order, &mut self.spare);
                self.width *= 2;
                self.at = 0;
                continue;
            }
            let middle = (self.at + self.width).min(len);
            let end = (self.at + 2 * self.width).min(len);
            if !budget.take((end - self.at) as u64 * SORT_CENTI) {
                return false;
            }
            self.spare.resize(len, 0);
            let (left, right) = self.order[self.at..end].split_at(middle - self.at);
            let out = &mut self.spare[self.at..end];
            let (mut l, mut r) = (0, 0);
            for slot in out {
                // The left run first on a tie: its samples come first in the order of the frames.
                let from_left = r == right.len()
                    || (l < left.len()
                        && lightness(left[l]).total_cmp(&lightness(right[r])).is_le());
                if from_left {
                    *slot = left[l];
                    l += 1;
                } else {
                    *slot = right[r];
                    r += 1;
                }
            }
            self.at = end;
        }
        true
    }

    /// What is left of the sort, in centi.
    fn left_centi(&self) -> u64 {
        sort_left_centi(self.order.len(), self.width, self.at)
    }
}

/// What is left of sorting `len` samples, in centi, when the runs are `width` long (0 while the
/// first runs are sorted) and the next piece starts at `at`.
fn sort_left_centi(len: usize, width: usize, at: usize) -> u64 {
    let (runs, this_pass, next_width) = if width == 0 {
        let runs = (at..len)
            .step_by(RUN)
            .map(|start| run_centi((len - start).min(RUN)))
            .sum();
        (runs, 0, RUN)
    } else if width < len {
        (0, len.saturating_sub(at) as u64 * SORT_CENTI, 2 * width)
    } else {
        (0, 0, width)
    };
    let mut passes = 0;
    let mut merged = next_width;
    while merged < len {
        passes += 1;
        merged *= 2;
    }
    runs + this_pass + passes * len as u64 * SORT_CENTI
}

/// What sorting one run of `len` samples costs, in centi.
fn run_centi(len: usize) -> u64 {
    let halvings = u64::from(usize::BITS - len.leading_zeros());
    len as u64 * halvings * SORT_CENTI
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

    #[test]
    fn clustering_a_few_pixels_at_a_time_gives_the_same_colours() {
        let mut faint = noise(700, 8);
        for (pixel, alpha) in faint.alpha.iter_mut().enumerate() {
            *alpha = if pixel % 3 == 0 { 0.2 } else { 1.0 };
        }
        let frames = [noise(1500, 5), faint, noise(900, 6)];
        let refs: Vec<&Adjusted> = frames.iter().collect();
        for n in [2, 16] {
            let mut kmeans = KMeans::start(n);
            let mut steps = 0;
            while !kmeans.run(&refs, &mut Budget::of_units(1)) {
                steps += 1;
            }
            assert!(
                steps > 2 * 3100 / 7,
                "the pixels and samples came a few at a time"
            );
            assert_eq!(kmeans.colours(), Colours::from_image(&refs, n));
            // What is left of a clustering that is done is the making of its colours.
            assert_eq!(kmeans.left_centi(3100, 1), kmeans.colours_centi());
        }
        // Before anything is read, every pixel is to be read twice and every iteration to come.
        let fresh = KMeans::start(16);
        assert!(fresh.left_centi(1000, 3) > 2 * 3000 * READ_CENTI);
    }

    #[test]
    fn the_samples_are_sorted_a_piece_at_a_time_as_one_stable_sort_would() {
        use crate::budget::CENTI;
        use crate::engine::STEP_UNITS;
        let mut rng = Lcg::new(77);
        for len in [0, 1, 2, RUN - 1, RUN, RUN + 1, 3 * RUN + 17, KMEANS_SAMPLES] {
            // Forty lightnesses for all the samples: ties are many, and the order of the frames
            // must settle them.
            let samples: Vec<[f32; 3]> = (0..len)
                .map(|_| [rng.below(40) as f32 / 40.0, f32::from(rng.byte()), 0.0])
                .collect();
            let mut want: Vec<u32> = (0..len as u32).collect();
            want.sort_by(|&a, &b| samples[a as usize][0].total_cmp(&samples[b as usize][0]));

            let mut sorting = Sorting::new(len);
            let whole = sorting.left_centi();
            let (mut charged, mut dearest) = (0, 0);
            loop {
                // A budget of one unit: every piece is the first of its step, alone in it.
                let mut budget = Budget::of_units(1);
                let done = sorting.run(&samples, &mut budget);
                charged += budget.spent();
                dearest = dearest.max(budget.spent());
                assert_eq!(
                    sorting.left_centi(),
                    whole - charged,
                    "{len} samples: what is left is what was not charged"
                );
                if done {
                    break;
                }
            }
            assert!(sorting.order == want, "{len} samples: the stable order");
            assert!(
                dearest * 5 <= STEP_UNITS * CENTI,
                "{len} samples: a piece of {dearest} centi is more than a fifth of a step"
            );
        }
    }

    /// Frame `seed` of a small animation that never changes: 24 by 16 pixels of a gradient
    /// with a little noise, a pixel in seven left bare and a pixel in five at a coverage around
    /// one half, on either side of it.
    fn pinned_frame(seed: u64) -> Adjusted {
        let mut rng = Lcg::new(seed);
        let pixels: Vec<(Rgb, f32)> = (0..24 * 16_u32)
            .map(|i| {
                let (x, y) = (i % 24, i / 24);
                let colour = Rgb::new(
                    (x * 9) as u8 + rng.byte() / 8,
                    (y * 13) as u8 + rng.byte() / 8,
                    (seed as u8).wrapping_mul(70).wrapping_add(rng.byte() / 4),
                );
                let alpha = if i % 7 == 0 {
                    0.0
                } else if i % 5 == 0 {
                    0.4 + rng.below(3) as f32 / 10.0
                } else {
                    1.0
                };
                (colour, alpha)
            })
            .collect();
        frame(&pixels)
    }

    #[test]
    fn the_colours_of_from_image_are_pinned() {
        // WHY: the colours drawn from a picture decide every cell of a conversion. Their exact
        // values, computed once, pin the order the frames are read in, the coverage that counts,
        // the first centres, the iterations and the rounding back to sRGB.
        let frames = [pinned_frame(1), pinned_frame(2), pinned_frame(3)];
        let refs: Vec<&Adjusted> = frames.iter().collect();
        let rgb = |(r, g, b)| Rgb::new(r, g, b);
        let pinned = [
            (71, 46, 103),
            (74, 69, 207),
            (94, 102, 87),
            (178, 73, 197),
            (194, 96, 112),
            (109, 156, 206),
            (101, 177, 96),
            (176, 195, 162),
        ]
        .map(rgb);
        assert_eq!(Colours::from_image(&refs, 8).rgb(), &pinned);
    }

    #[test]
    fn a_stride_runs_on_across_the_frames_and_its_colours_are_pinned() {
        // 30 001 + 24 001 + 20 001 = 74 003 covered pixels: more than the 65 536 a clustering
        // reads, so one in two. The frames hold an odd number of covered pixels, so the second
        // frame starts on its second covered pixel and the third on its first: the count of
        // covered pixels runs on from one frame to the next.
        let mut gappy = noise(30_001, 22);
        for (pixel, alpha) in gappy.alpha.iter_mut().enumerate() {
            if pixel % 5 == 4 {
                *alpha = 0.3;
            }
        }
        let frames = [noise(30_001, 21), gappy, noise(20_001, 23)];
        let refs: Vec<&Adjusted> = frames.iter().collect();
        let covered: Vec<[f32; 3]> = frames
            .iter()
            .flat_map(|frame| {
                frame
                    .lab
                    .iter()
                    .zip(&frame.alpha)
                    .filter(|&(_, &alpha)| alpha >= COVERED)
                    .map(|(&lab, _)| lab)
            })
            .collect();
        assert_eq!(covered.len(), 74_003);
        let kmeans = KMeans::new(&refs, 8);
        let every_second: Vec<[f32; 3]> = covered.iter().copied().step_by(2).collect();
        assert_eq!(kmeans.samples.len(), 37_002);
        assert!(kmeans.samples == every_second, "one covered pixel in two");
        let rgb = |(r, g, b)| Rgb::new(r, g, b);
        let pinned = [
            (69, 53, 72),
            (76, 73, 196),
            (193, 68, 78),
            (87, 143, 91),
            (196, 83, 202),
            (217, 161, 112),
            (128, 192, 214),
            (143, 226, 108),
        ]
        .map(rgb);
        assert_eq!(Colours::from_image(&refs, 8).rgb(), &pinned);
    }
}
