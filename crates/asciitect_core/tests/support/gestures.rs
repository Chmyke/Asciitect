//! Seeded pseudo-random gestures on the timeline and the canvas, shared by the block tests of
//! `asciitect_core` and the save and reopen test of `asciitect_io`.
use asciitect_core::{Session, Span};

/// The most frames a run lets the document reach: enough for blocks to meet, small enough to
/// check every step.
const MAX_FRAMES: usize = 10;

/// A linear congruential generator: the same seed gives the same run.
pub struct Lcg(u64);

impl Lcg {
    pub fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e37_79b9_7f4a_7c15)
    }

    /// A number in `0..n`; 0 when `n` is 0.
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) as usize).checked_rem(n).unwrap_or(0)
    }

    /// A run of frames inside `frames` frames.
    fn span(&mut self, frames: usize) -> Span {
        let start = self.below(frames);
        Span {
            start,
            len: 1 + self.below(frames - start),
        }
    }
}

/// Plays one random gesture on `s`: drawing a cell, a block gesture, or a change to the frames
/// or the layers. The brush of `s` must hold a glyph of its font for drawing to ink.
pub fn gesture(s: &mut Session, rng: &mut Lcg) {
    let frames = s.doc().frames().len();
    let layers = s.doc().layers().len();
    let cols = s.doc().cols() as usize;
    let layer = rng.below(layers);
    let frame = rng.below(frames);
    let other = rng.below(frames);
    let (lo, hi) = (frame.min(other), frame.max(other));
    let room = frames + (hi - lo + 1) <= MAX_FRAMES;
    match rng.below(16) {
        0 | 1 => {
            s.set_layer(layer);
            s.set_frame(frame);
            let x = rng.below(cols) as i32;
            s.pointer_down(x, 0);
            s.pointer_up(x, 0);
        }
        2 => {
            let span = rng.span(frames);
            s.resize_block(layer, frame, span);
        }
        3 => {
            s.begin_block_edit();
            for _ in 0..3 {
                let span = rng.span(frames);
                s.resize_block(layer, frame, span);
            }
            s.finish_block_edit();
        }
        4 => {
            let copy = rng.below(2) == 0;
            s.move_block(layer, frame, other, copy);
        }
        5 => {
            s.split_block(layer, frame);
        }
        6 => {
            s.make_unique(layer, frame);
        }
        7 => {
            s.clear_block(layer, frame);
        }
        8 if frames < MAX_FRAMES => {
            s.extend_block(layer, frame).unwrap();
        }
        9 => {
            s.merge_identical(layer);
        }
        10 => {
            s.set_frame(frame);
            s.move_frame(other);
        }
        11 => {
            let to = rng.below(frames - (hi - lo));
            s.move_frames(lo..=hi, to);
        }
        12 if room => s.duplicate_frames(lo..=hi).unwrap(),
        13 => s.delete_frames(lo..=hi),
        14 if frames < MAX_FRAMES => {
            s.set_frame(frame);
            s.insert_frame(rng.below(2) == 0).unwrap();
        }
        15 if layers < 3 => {
            s.set_layer(layer);
            s.insert_layer().unwrap();
        }
        15 => {
            s.set_layer(layer);
            s.move_layer(other % layers);
        }
        _ => s.delete_frame(),
    }
}
