//! ROLE: The measurement probe of the conversion engine: it times, in release, each stage of the
//! Shape pipeline on a synthetic picture, and prints the numbers that decide `PREVIEW_GLYPHS`,
//! `FULL_GLYPHS` and the cost units of `cell_units`.
//! INVARIANTS: The picture is the same on every run (a fixed seed, integer arithmetic only), and
//! each figure is the median of five passes, in milliseconds, after one pass that is not counted.
//! Run it in release: `cargo run --release -p asciitect_convert --example probe`. On a machine
//! shared with other programs a figure moves by a tenth or more from one launch to the next: take
//! the median of several launches before writing a constant from it.
//! WHY: the budgets of the plan (15 ms for the preview, 120 ms for the final result, 8.5 ms for a
//! million units) are about the machine of a user, not about a guess; the constants of the crate
//! are written from what this prints.

use std::hint::black_box;
use std::time::Instant;

use asciitect_convert::testing::{Colours, Lcg, Stages, cell_units, colours_from_image};
use asciitect_convert::{FULL_GLYPHS, PREVIEW_GLYPHS, Source};
use asciitect_core::{CellShape, Font, Rgb};

/// Passes of each measure; the median is printed.
const PASSES: usize = 5;
/// The picture is this many pixels on a side: 120 by 60 cells of 8 by 16.
const SIDE: u32 = 960;
/// The texture the measures use: the default.
const TEXTURE: u8 = 50;
/// Milliseconds in a million units, the calibration the plan asks for.
const MS_PER_MILLION_UNITS: f64 = 8.5;

/// A deterministic picture: a diagonal gradient, forty discs, and noise that grows from left to
/// right, so that smooth and rough cells are both there.
fn synthetic_picture() -> Source {
    let mut rng = Lcg::new(2026);
    let side = SIDE as i32;
    let discs: Vec<(i32, i32, i32, [u8; 3])> = (0..40)
        .map(|_| {
            (
                rng.below(SIDE) as i32,
                rng.below(SIDE) as i32,
                20 + rng.below(120) as i32,
                [rng.byte(), rng.byte(), rng.byte()],
            )
        })
        .collect();
    let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let along = (x + y) * 255 / (2 * (side - 1));
            let mut colour = [along, 255 - along, x * 255 / (side - 1)];
            for &(cx, cy, radius, disc) in &discs {
                let (dx, dy) = (x - cx, y - cy);
                let squared = dx * dx + dy * dy;
                if squared <= radius * radius {
                    // Darker toward the rim.
                    let lit = 256 - squared * 128 / (radius * radius);
                    colour = disc.map(|c| i32::from(c) * lit / 256);
                    break;
                }
            }
            let amount = 4 + x * 28 / (side - 1);
            for channel in colour {
                let noise = rng.below(2 * amount as u32 + 1) as i32 - amount;
                rgba.push((channel + noise).clamp(0, 255) as u8);
            }
            rgba.push(255);
        }
    }
    Source {
        width: SIDE,
        height: SIDE,
        rgba: rgba.into(),
    }
}

/// The 16 colours of the EGA palette: a small palette of a drawing.
fn small_palette() -> Vec<Rgb> {
    [
        (0, 0, 0),
        (0, 0, 170),
        (0, 170, 0),
        (0, 170, 170),
        (170, 0, 0),
        (170, 0, 170),
        (170, 85, 0),
        (170, 170, 170),
        (85, 85, 85),
        (85, 85, 255),
        (85, 255, 85),
        (85, 255, 255),
        (255, 85, 85),
        (255, 85, 255),
        (255, 255, 85),
        (255, 255, 255),
    ]
    .map(|(r, g, b)| Rgb::new(r, g, b))
    .to_vec()
}

/// A palette of `count` random colours: the extremes of a drawing.
fn large_palette(count: usize) -> Vec<Rgb> {
    let mut rng = Lcg::new(7);
    (0..count)
        .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
        .collect()
}

fn font_named(name: &str) -> Font {
    asciitect_io::builtin_fonts()
        .iter()
        .find(|entry| entry.name == name)
        .unwrap_or_else(|| panic!("the library has {name}"))
        .font
        .clone()
}

/// The median, in milliseconds, of `PASSES` runs of `run`, after one run that is not counted
/// (the first finds the caches cold and the processor at rest).
fn median_ms<T>(mut run: impl FnMut() -> T) -> f64 {
    black_box(run());
    let mut times: Vec<f64> = (0..PASSES)
        .map(|_| {
            let start = Instant::now();
            black_box(run());
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    times[PASSES / 2]
}

/// What `cell_units` predicts for `cells` cells ranked in a palette of `colours` colours, in
/// milliseconds at the calibrated rate.
fn predicted_ms(stages: &Stages, glyphs: usize, exact: usize, colours: usize) -> f64 {
    let units = cell_units(stages.cell_pixels(), glyphs, exact, colours) * stages.cells() as u64;
    units as f64 / 1_000_000.0 * MS_PER_MILLION_UNITS
}

/// The measures that calibrate the units, as `(measured ms, predicted ms)`.
struct Calibration(Vec<(String, f64, f64)>);

impl Calibration {
    fn add(&mut self, label: String, measured: f64, predicted: f64) {
        self.0.push((label, measured, predicted));
    }

    /// Prints the ratios of predicted to measured time, and whether all are within 30 %.
    fn report(&self) {
        println!("units check: predicted / measured (a million units = {MS_PER_MILLION_UNITS} ms)");
        let mut worst: f64 = 1.0;
        for (label, measured, predicted) in &self.0 {
            let ratio = predicted / measured;
            if (ratio - 1.0).abs() > (worst - 1.0).abs() {
                worst = ratio;
            }
            println!("  {label:34} {measured:9.2} {predicted:9.2}   {ratio:5.2}");
        }
        let verdict = if (0.7..=1.3).contains(&worst) {
            "within"
        } else {
            "OUTSIDE"
        };
        println!("  worst ratio {worst:.2}: {verdict} 30 %");
    }
}

fn main() {
    let source = synthetic_picture();
    let small = Colours::drawing(&small_palette());
    let small_len = small.len();
    let mut calibration = Calibration(Vec::new());

    // The stages, on VGA 8 by 16.
    let font = font_named("VGA 8×16");
    let stages = Stages::new(&source, &font, CellShape::Native);
    let sampled = stages.sample(&source);
    let picture = stages.adjust(&sampled);
    let glyphs = stages.glyph_count();
    println!(
        "VGA 8x16, {} glyphs, {} cells of {} pixels, texture {TEXTURE}, median of {PASSES} passes",
        glyphs,
        stages.cells(),
        stages.cell_pixels()
    );
    println!("PREVIEW_GLYPHS {PREVIEW_GLYPHS}, FULL_GLYPHS {FULL_GLYPHS:?}");
    println!();
    println!("stage                                         ms");
    println!(
        "sampling                              {:10.2}",
        median_ms(|| stages.sample(&source))
    );
    println!(
        "image settings (neutral)              {:10.2}",
        median_ms(|| stages.adjust(&sampled))
    );
    for colours in [16, 64] {
        println!(
            "k-means {colours:2}                            {:10.2}",
            median_ms(|| colours_from_image(&[&picture], colours))
        );
    }
    println!(
        "reading the cells                     {:10.2}",
        median_ms(|| stages.read_cells(&picture))
    );
    println!(
        "reading and splitting the cells       {:10.2}",
        median_ms(|| stages.split_cells(&picture))
    );
    println!();

    // The ranking, 16-colour palette. Every glyph first: it is what the others are compared to.
    println!("ranking, 16-colour palette      pre+rank ms   preselect ms   excess cost");
    let mut all_ranking = stages.rank(&picture, &small, TEXTURE, None);
    let all_ms = median_ms(|| {
        all_ranking = stages.rank(&picture, &small, TEXTURE, None);
        all_ranking
    });
    for keep in [8, 16, 32, 64, 128] {
        let mut ranking = all_ranking;
        let total = median_ms(|| {
            ranking = stages.rank(&picture, &small, TEXTURE, Some(keep));
            ranking
        });
        let pre = median_ms(|| stages.preselect(&picture, &small, TEXTURE, keep));
        println!(
            "{keep:4} glyphs preselected         {total:12.2} {pre:14.2} {:11.2} %",
            100.0 * (ranking.best_cost / all_ranking.best_cost - 1.0),
        );
        calibration.add(
            format!("{keep} preselected, 16 colours"),
            total,
            predicted_ms(&stages, glyphs, keep, small_len),
        );
    }
    println!(
        "all {glyphs} glyphs                    {all_ms:12.2} {:>14} {:>13}",
        "-", "-"
    );
    calibration.add(
        format!("all {glyphs}, 16 colours"),
        all_ms,
        predicted_ms(&stages, glyphs, glyphs, small_len),
    );
    println!();

    // The extreme palettes: the shortlist of colours scans the whole palette for every cell. The
    // largest is the most a drawing can hold.
    println!("ranking, large palettes          pre+rank ms   preselect ms");
    for (count, keeps, all) in [
        (1_000, vec![8, 16], true),
        (10_000, vec![8, 16], false),
        (65_536, vec![8], false),
    ] {
        let palette = Colours::drawing(&large_palette(count));
        for keep in keeps {
            let total = median_ms(|| stages.rank(&picture, &palette, TEXTURE, Some(keep)));
            let pre = median_ms(|| stages.preselect(&picture, &palette, TEXTURE, keep));
            println!("{keep:4} preselected, {count:6} colours {total:11.2} {pre:14.2}");
            calibration.add(
                format!("{keep} preselected, {count} colours"),
                total,
                predicted_ms(&stages, glyphs, keep, count),
            );
        }
        if all {
            let total = median_ms(|| stages.rank(&picture, &palette, TEXTURE, None));
            println!(
                "all {glyphs}, {count:6} colours      {total:12.2} {:>14}",
                "-"
            );
            calibration.add(
                format!("all {glyphs}, {count} colours"),
                total,
                predicted_ms(&stages, glyphs, glyphs, count),
            );
        }
    }
    println!();

    // The cell size: the same measures on fonts whose cells differ, per cell.
    println!("by cell size, 16-colour palette, per cell, in microseconds");
    println!("font                pixels glyphs   16 exact   64 exact   preselect 8");
    for name in [
        "CGA Thin 8×8",
        "EGA 8×14",
        "VGA 8×16",
        "VGA 9×16",
        "Spleen 12×24",
    ] {
        let font = font_named(name);
        let stages = Stages::new(&source, &font, CellShape::Native);
        let picture = stages.adjust(&stages.sample(&source));
        let cells = stages.cells() as f64;
        let glyphs = stages.glyph_count();
        let mut at = |keep: usize| {
            let ms = median_ms(|| stages.rank(&picture, &small, TEXTURE, Some(keep)));
            calibration.add(
                format!("{name}, {keep} preselected"),
                ms,
                predicted_ms(&stages, glyphs, keep, small_len),
            );
            ms * 1000.0 / cells
        };
        let (sixteen, sixty_four) = (at(16), at(64));
        let pre = median_ms(|| stages.preselect(&picture, &small, TEXTURE, 8)) * 1000.0 / cells;
        println!(
            "{name:18} {:7} {glyphs:6} {sixteen:10.2} {sixty_four:10.2} {pre:13.2}",
            stages.cell_pixels(),
        );
    }
    println!();
    calibration.report();
}
