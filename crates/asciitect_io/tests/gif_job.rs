//! The step-by-step export: same bytes as the one-shot export it replaced, whatever the pace.

mod support;

use std::sync::Arc;

use asciitect_core::{Cell, ColorId, Document, Font, Palette, Rgb};
use asciitect_io::{GifJob, GifOptions, Job, Progress, Step, advance, export_gif};
use support::{Lcg, animated, fnv1a, gif_cases};

/// A case name with the length and hash of its file, or the message of its error.
type Pinned = (&'static str, Result<(usize, u64), &'static str>);

/// Length and FNV-1a of the files the one-shot export produced before the job existed
/// (read off the old implementation). Two were pinned again when identical frames merged began
/// to add their milliseconds before rounding (decision P1 of the health report), and five when
/// no delay went under 20 ms and rounding began to carry over to the next image (decision P11):
/// each time, only the delay fields of their images differ from the old files.
const PINNED: [Pinned; 7] = [
    ("ordinary", Ok((1_132_899, 0x1524af41410cbe6f))),
    ("transparent", Ok((28_914, 0x885ed1e66ed8207d))),
    ("local-palettes", Ok((31_586, 0x2b6f4911678c798e))),
    ("single-image", Ok((646, 0xc77f117508c05735))),
    ("one-cell", Ok((252, 0x387a7dc400ae3406))),
    ("repeats-and-delays", Ok((50_398, 0x7694e26d8c19fdff))),
    (
        "too-many-colors",
        Err("GIF: too many colors for exact export: at most 256 colors per image"),
    ),
];

/// An animation of 64 x 32 cells of one pixel in which each image differs from the one before
/// by a block of cells, `(x, y, width, height)`: one cell, a few, exactly half of the image, a
/// little over half, all of it, and a few again. With `clear`, an image holds only its block and
/// is transparent elsewhere, so the block is also the area an image draws.
fn block_changes(clear: bool) -> Document {
    const BLOCKS: [(i32, i32, i32, i32); 6] = [
        (10, 5, 1, 1),
        (20, 10, 8, 4),
        (0, 0, 32, 32),
        (0, 0, 43, 32),
        (0, 0, 64, 32),
        (30, 8, 2, 2),
    ];
    const COLORS: u32 = 8;
    let mut doc = Document::new(64, 32, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(
        (0..COLORS as u8)
            .map(|n| Rgb::new(n * 30, 255 - n * 20, n * n * 3))
            .collect(),
    );
    let mut rng = Lcg(7);
    // The color of each cell; every cell of a block takes another color than it had, so the
    // block is exactly the area that changes.
    let mut grid: Vec<Option<u32>> = (0..64 * 32)
        .map(|_| (!clear).then(|| rng.below(COLORS)))
        .collect();
    for frame in 0..=BLOCKS.len() {
        if frame > 0 {
            doc.add_frame(100);
            let (left, top, width, height) = BLOCKS[frame - 1];
            if clear {
                grid.iter_mut().for_each(|color| *color = None);
            }
            for y in top..top + height {
                for x in left..left + width {
                    let slot = &mut grid[(y * 64 + x) as usize];
                    *slot = Some(match *slot {
                        Some(old) => (old + 1 + rng.below(COLORS - 1)) % COLORS,
                        None => rng.below(COLORS),
                    });
                }
            }
        } else if clear {
            grid[20 * 64 + 40] = Some(rng.below(COLORS));
        }
        for (index, color) in grid.iter().enumerate() {
            let (x, y) = ((index % 64) as i32, (index / 64) as i32);
            let bg = color.map(ColorId);
            doc.cel_mut(0, frame)
                .unwrap()
                .set(x, y, Cell { ink: None, bg });
        }
    }
    doc
}

/// Length and FNV-1a of the files `block_changes` gives, opaque then transparent, read off the
/// export when it still encoded the whole image beside every changed area, however small.
/// Skipping that second encoding for a small area must leave these files as they are.
const PINNED_BLOCKS: [(usize, u64); 2] = [(8_050, 0xa48c61c381cc3c71), (5_665, 0x7bdbe3602bfee802)];

#[test]
fn images_changing_a_block_make_the_files_they_always_made() {
    let options = GifOptions {
        scale: 2,
        looping: true,
    };
    for (clear, (len, hash)) in [false, true].into_iter().zip(PINNED_BLOCKS) {
        let done = export_gif(&block_changes(clear), options).unwrap();
        assert_eq!(
            (done.bytes.len(), fnv1a(&done.bytes)),
            (len, hash),
            "clear: {clear}"
        );
    }
}

/// Runs a job to its end with `budget` units per call; returns the bytes and the call count.
fn run(doc: &Document, options: GifOptions, budget: u64) -> (Result<Vec<u8>, String>, usize) {
    let mut job = match GifJob::new(Arc::new(doc.clone()), options) {
        Ok(job) => job,
        Err(error) => return (Err(error.to_string()), 0),
    };
    let mut calls = 0;
    loop {
        calls += 1;
        match advance(&mut job, budget) {
            Ok(Step::Pending { .. }) => {}
            Ok(Step::Done { output, .. }) => return (Ok(output.bytes), calls),
            Err(error) => return (Err(error.to_string()), calls),
        }
    }
}

#[test]
fn the_files_are_the_ones_the_one_shot_export_used_to_write() {
    let cases = gif_cases();
    assert_eq!(cases.len(), PINNED.len());
    for ((name, doc, options), (pinned, expected)) in cases.into_iter().zip(PINNED) {
        assert_eq!(name, pinned);
        match (export_gif(&doc, options), expected) {
            (Ok(done), Ok((len, hash))) => {
                assert_eq!(
                    (done.bytes.len(), fnv1a(&done.bytes)),
                    (len, hash),
                    "{name}"
                );
            }
            (Err(error), Err(message)) => assert_eq!(error.to_string(), message, "{name}"),
            (other, expected) => panic!("{name}: {other:?} against {expected:?}"),
        }
    }
}

#[test]
fn the_pace_of_the_steps_never_changes_the_file() {
    for (name, doc, options) in gif_cases() {
        let (whole, _) = run(&doc, options, u64::MAX);
        let (one_step_at_a_time, many) = run(&doc, options, 0);
        let (ordinary_budget, some) = run(&doc, options, 1_000_000);
        assert_eq!(whole, one_step_at_a_time, "{name}");
        assert_eq!(whole, ordinary_budget, "{name}");
        if whole.is_ok() {
            assert!(
                many >= some,
                "{name}: a bigger budget cannot need more calls"
            );
        }
    }
}

#[test]
fn a_job_takes_two_steps_per_image_plus_one_and_prices_them_in_pixels() {
    let doc = animated(11, (6, 4), Font::new(3, 2).unwrap(), 5, 8, 0);
    let options = GifOptions {
        scale: 2,
        looping: true,
    };
    let image = 6 * 3 * 4 * 2;
    let canvas = image * 4;
    let write = 3 * image + canvas;
    let mut job = GifJob::new(Arc::new(doc.clone()), options).unwrap();
    let mut costs = Vec::new();
    let output = loop {
        match job.step().unwrap() {
            Step::Pending { cost } => costs.push(cost),
            Step::Done { cost, output } => {
                costs.push(cost);
                break output;
            }
        }
    };
    assert_eq!(costs.len(), 2 * 5 + 1);
    assert!(
        costs[..5].iter().all(|&cost| cost == image),
        "scan: one image each"
    );
    assert!(
        costs[5..10]
            .iter()
            .all(|&cost| cost == image || cost == image + write),
        "encode: an image, plus a write when one is made: {costs:?}"
    );
    assert!(costs[10] == 0 || costs[10] == write);
    assert_eq!(output.bytes, export_gif(&doc, options).unwrap().bytes);
    // Cost is a count, not a clock: a second run prices the same.
    let mut again = GifJob::new(Arc::new(doc), options).unwrap();
    let mut second = Vec::new();
    while let Step::Pending { cost } = again.step().unwrap() {
        second.push(cost);
    }
    assert_eq!(second, costs[..costs.len() - 1]);
}

#[test]
fn a_finished_job_and_a_failed_job_refuse_more_steps() {
    let (_, doc, options) = gif_cases().remove(3);
    let mut job = GifJob::new(Arc::new(doc), options).unwrap();
    while let Step::Pending { .. } = job.step().unwrap() {}
    assert!(job.step().is_err());
    let (_, doc, options) = gif_cases().remove(6);
    let mut job = GifJob::new(Arc::new(doc), options).unwrap();
    let error = loop {
        match job.step() {
            Ok(Step::Pending { .. }) => {}
            Ok(Step::Done { .. }) => panic!("the colors cannot be represented"),
            Err(error) => break error,
        }
    };
    assert!(error.to_string().contains("too many colors"));
    assert!(job.step().is_err());
}

#[test]
fn an_unfinished_job_can_simply_be_dropped_and_a_doomed_one_never_starts() {
    let (_, doc, options) = gif_cases().remove(0);
    let doc = Arc::new(doc);
    let mut job = GifJob::new(doc.clone(), options).unwrap();
    for _ in 0..5 {
        assert!(matches!(job.step().unwrap(), Step::Pending { .. }));
    }
    drop(job);
    assert_eq!(
        Arc::strong_count(&doc),
        1,
        "the job lets go of the document"
    );
    let big = Document::new(1024, 1, Font::new(64, 1).unwrap()).unwrap();
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    assert!(
        GifJob::new(Arc::new(big), options)
            .err()
            .is_some_and(|error| error.to_string().contains("large"))
    );
}

#[test]
fn progress_is_known_at_the_start_and_grows_by_one_per_step_to_the_total() {
    for (name, doc, options) in gif_cases() {
        let frames = doc.frames().len() as u32;
        let mut job = GifJob::new(Arc::new(doc), options).unwrap();
        let total = 2 * frames + 1;
        assert_eq!(job.progress(), Progress { done: 0, total }, "{name}");
        let mut done = 0;
        loop {
            match job.step() {
                Ok(Step::Pending { .. }) => {
                    done += 1;
                    assert_eq!(job.progress(), Progress { done, total }, "{name}");
                    assert!(done < total, "{name}: the last step hands the result over");
                }
                Ok(Step::Done { .. }) => {
                    assert_eq!(job.progress(), Progress { done: total, total }, "{name}");
                    break;
                }
                Err(_) => {
                    // A failure counts no step: the job stays where it stood.
                    assert_eq!(job.progress(), Progress { done, total }, "{name}");
                    break;
                }
            }
        }
    }
}

#[test]
fn the_pace_never_changes_the_progress_of_the_steps_taken() {
    let (_, doc, options) = gif_cases().remove(0);
    let doc = Arc::new(doc);
    let mut one = GifJob::new(doc.clone(), options).unwrap();
    let mut many = GifJob::new(doc, options).unwrap();
    // A call that spends enough for several steps counts each of them.
    advance(&mut many, u64::MAX / 2).unwrap();
    for _ in 0..many.progress().done {
        one.step().unwrap();
    }
    assert_eq!(one.progress(), many.progress());
    assert!(many.progress().done > 1);
}
