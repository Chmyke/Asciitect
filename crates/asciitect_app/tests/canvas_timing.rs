//! What the canvas pays on the motion reference of R5c (200 x 100 cells, 100 frames, two full
//! layers, each carrying Wave, Scatter with Amount keyed from 0 to 100 and Trails of Length 8; the
//! same drawing as `asciitect_io/tests/live_effects_timing.rs`): one frame of playback, one
//! stroke segment on a moving layer with the onion skin at span 5, one stroke segment on a still
//! layer above the moving ones. Each goes through `canvas::Surface::sync`, as the program does
//! in a frame where the drawing changed, the upload to the graphics card aside. Timed in release
//! builds only; run it with
//! `cargo test --release -p asciitect_app --test canvas_timing -- --nocapture`;
//! `verify.ps1 -Installer` runs them.
//! The budget of each is 40 ms in Edge (a frame of 25 per second); natively the thresholds sit
//! well under it, the web build being some two to three times slower.

use std::time::{Duration, Instant};

use asciitect_app::animation::OnionSpan;
use asciitect_app::canvas::Surface;
use asciitect_app::editor::Editor;
use asciitect_core::effects::{Effect, ParamValue, at};
use asciitect_core::{Cell, ColorId, Document, Ease, GlyphId, Ink, Key, LiveEffect};
use asciitect_io::default_font;
use eframe::egui;

const FRAMES: usize = 100;
const COLS: u32 = 200;
const ROWS: u32 = 100;
const SPAN: OnionSpan = OnionSpan {
    before: 5,
    after: 5,
};

/// The cell of `layer` at (`x`, `y`) on frame `frame`: one cell in three empty, for Trails.
fn reference_cell(layer: usize, frame: usize, x: i32, y: i32) -> Cell {
    let n = (x + y + frame as i32 + layer as i32) as u32;
    if n.is_multiple_of(3) {
        return Cell::EMPTY;
    }
    let ink = Some(Ink {
        glyph: GlyphId(33 + n % 60),
        fg: ColorId(n % 16),
    });
    let bg = (layer == 0 || x % 2 == 0).then_some(ColorId((n / 3) % 16));
    Cell { ink, bg }
}

/// Wave as it is laid, Scatter with Amount keyed from 0 to 100, Trails of Length 8.
fn motion_stack() -> Vec<LiveEffect> {
    let mut scatter = LiveEffect::new(Effect::Scatter);
    for (frame, amount) in [(0, 0), (FRAMES - 1, 100)] {
        let key = Key {
            frame,
            value: ParamValue::Number(amount),
            ease: Ease::LINEAR,
        };
        assert!(scatter.put_key(at::scatter::AMOUNT, key));
    }
    let mut trails = LiveEffect::new(Effect::Trails);
    assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(8)));
    vec![LiveEffect::new(Effect::Wave), scatter, trails]
}

/// The motion reference; with `still_above`, a third layer on top, empty and without effects.
fn motion_reference(still_above: bool) -> Document {
    let mut doc = Document::new(COLS, ROWS, default_font()).unwrap();
    doc.add_layer("top");
    for _ in 1..FRAMES {
        doc.add_frame(40);
    }
    for frame in 0..FRAMES {
        for layer in 0..2 {
            let grid = doc.cel_mut(layer, frame).unwrap();
            for y in 0..ROWS as i32 {
                for x in 0..COLS as i32 {
                    grid.set(x, y, reference_cell(layer, frame, x, y));
                }
            }
        }
    }
    for layer in 0..2 {
        doc.layer_mut(layer).unwrap().motion.effects = motion_stack();
    }
    if still_above {
        doc.add_layer("still");
    }
    doc.validate().unwrap();
    doc
}

/// The canvas of `editor`, its onion skin on at span 5 when `onion`, after one sync.
fn canvas(editor: &mut Editor, onion: bool) -> (Surface, egui::Context) {
    let ctx = egui::Context::default();
    let mut surface = Surface::default();
    surface.onion = onion.then_some(SPAN);
    sync(&mut surface, &ctx, editor);
    (surface, ctx)
}

/// What the canvas does in a frame where the drawing changed: `Surface::sync`, then egui's
/// uploads handed over (to the graphics card in the program, dropped here).
fn sync(surface: &mut Surface, ctx: &egui::Context, editor: &mut Editor) {
    assert!(surface.sync(ctx, editor).is_some(), "the canvas renders");
    ctx.tex_manager().write().take_delta().clear();
}

/// The mean of `runs` runs of `step`, after one to warm up.
fn mean(runs: u32, mut step: impl FnMut(u32)) -> Duration {
    step(0);
    let start = Instant::now();
    for i in 1..=runs {
        step(i);
    }
    start.elapsed() / runs
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn one_frame_of_playback_on_the_canvas_is_bounded() {
    let mut editor = Editor::new(motion_reference(false));
    let (mut surface, ctx) = canvas(&mut editor, false);
    let took = mean(40, |i| {
        editor.session.set_frame(i as usize % FRAMES);
        sync(&mut surface, &ctx, &mut editor);
    });
    println!("one frame of playback of the motion reference on the canvas: {took:?}");
    let (mut surface, ctx) = canvas(&mut editor, true);
    let onion = mean(40, |i| {
        editor.session.set_frame(i as usize % FRAMES);
        sync(&mut surface, &ctx, &mut editor);
    });
    // Playback hides the onion skin; a step to another frame with it shown redraws it whole.
    println!("a step to another frame with the onion skin at span 5: {onion:?}");
    // Measured 6 ms natively (2026-11-12), the canvas keeping a `MotionCache` from one frame to
    // the next; 13 ms without it.
    assert!(took.as_millis() < 12, "{took:?}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn a_stroke_segment_on_a_moving_layer_with_the_onion_is_bounded() {
    let mut editor = Editor::new(motion_reference(false));
    editor.session.set_layer(0);
    let (mut surface, ctx) = canvas(&mut editor, true);
    editor.session.pointer_down(10, 10);
    assert_eq!(editor.session.still_layer(), Some(0));
    sync(&mut surface, &ctx, &mut editor);
    let took = mean(20, |i| {
        editor.session.pointer_drag(10 + i as i32, 10);
        sync(&mut surface, &ctx, &mut editor);
    });
    println!("one stroke segment on a moving layer, onion skin at span 5: {took:?}");
    let start = Instant::now();
    editor.session.pointer_up(31, 10);
    sync(&mut surface, &ctx, &mut editor);
    println!(
        "its release, canvas and onion skin redrawn whole: {:?}",
        start.elapsed()
    );
    // Measured 0.2 ms natively (2026-11-12): the layer held still redraws its cells only, and
    // the onion skin waits for the release; 144 ms when each segment redrew everything.
    assert!(took.as_millis() < 5, "{took:?}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn a_stroke_segment_on_a_still_layer_above_moving_ones_is_bounded() {
    let mut editor = Editor::new(motion_reference(true));
    editor.session.set_layer(2);
    let (mut surface, ctx) = canvas(&mut editor, true);
    editor.session.pointer_down(10, 10);
    assert_eq!(editor.session.still_layer(), None);
    sync(&mut surface, &ctx, &mut editor);
    let took = mean(20, |i| {
        editor.session.pointer_drag(10 + i as i32, 10);
        sync(&mut surface, &ctx, &mut editor);
    });
    editor.session.pointer_up(31, 10);
    println!("one stroke segment on a still layer above moving ones, onion at span 5: {took:?}");
    // Measured 1.6 ms natively (2026-11-12): the canvas and the onion skin share one
    // `MotionCache`, kept while only a layer that does not move changes; 98 ms without it.
    assert!(took.as_millis() < 5, "{took:?}");
}
