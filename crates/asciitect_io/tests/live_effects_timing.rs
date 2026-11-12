//! The cost of the live effects on the reference animations: 200 x 100 cells, 100 frames, two
//! full layers; four animated colour effects (R5b), or Wave, Scatter with Amount keyed and
//! Trails of Length 8 on each layer (R5c); and Apply of a Scatter keyed over 1000 frames. Timed
//! in release builds only, where the clock means something; run it with
//! `cargo test --release -p asciitect_io --test live_effects_timing -- --nocapture`.

use std::time::Instant;

use asciitect_core::effects::{Effect, ParamValue, at};
use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Ease, Frame, GlyphId, Grid, Ink, Key, Layer,
    LiveEffect, Mirror, Session,
};
use asciitect_io::{GifExport, GifOptions, default_font, export_gif};
use asciitect_render::render_frame;

const FRAMES: usize = 100;
const COLS: u32 = 200;
const ROWS: u32 = 100;

/// An effect whose setting `param` is keyed to `first` at frame 0 and `last` at frame `end`.
fn keyed_to(
    effect: Effect,
    param: usize,
    first: ParamValue,
    last: ParamValue,
    end: usize,
) -> LiveEffect {
    let mut live = LiveEffect::new(effect);
    for (frame, value) in [(0, first), (end, last)] {
        let key = Key {
            frame,
            value,
            ease: Ease::LINEAR,
        };
        assert!(live.put_key(param, key));
    }
    live
}

/// An effect whose setting `param` is keyed to `first` at frame 0 and `last` at the end.
fn keyed(effect: Effect, param: usize, first: ParamValue, last: ParamValue) -> LiveEffect {
    keyed_to(effect, param, first, last, FRAMES - 1)
}

/// The cell of `layer` at (`x`, `y`) on frame `frame` of the reference animations: the top
/// layer leaves every other cell's background clear, so both show. With `holes`, one cell in
/// three is empty, for Trails to show in.
fn reference_cell(layer: usize, frame: usize, x: i32, y: i32, holes: bool) -> Cell {
    let n = (x + y + frame as i32 + layer as i32) as u32;
    if holes && n.is_multiple_of(3) {
        return Cell::EMPTY;
    }
    let ink = Some(Ink {
        glyph: GlyphId(33 + n % 60),
        fg: ColorId(n % 16),
    });
    let bg = (layer == 0 || x % 2 == 0).then_some(ColorId((n / 3) % 16));
    Cell { ink, bg }
}

/// The reference animation: two layers, a drawing of its own on each of the 100 frames.
fn reference(holes: bool) -> Document {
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
                    grid.set(x, y, reference_cell(layer, frame, x, y, holes));
                }
            }
        }
    }
    doc
}

/// Wave as it is laid, Scatter with Amount keyed from 0 to 100, Trails of Length 8.
fn motion_stack() -> Vec<LiveEffect> {
    let mut trails = LiveEffect::new(Effect::Trails);
    assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(8)));
    vec![
        LiveEffect::new(Effect::Wave),
        keyed(
            Effect::Scatter,
            at::scatter::AMOUNT,
            ParamValue::Number(0),
            ParamValue::Number(100),
        ),
        trails,
    ]
}

/// The R5c reference: the animation with holes, each layer carrying `motion_stack`.
fn motion_reference() -> Document {
    let mut doc = reference(true);
    for layer in 0..2 {
        doc.layer_mut(layer).unwrap().motion.effects = motion_stack();
    }
    doc.validate().unwrap();
    doc
}

fn gif(doc: &Document) -> GifExport {
    export_gif(
        doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap()
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn a_reference_animation_with_live_effects_exports_in_bounded_time() {
    let mut doc = reference(false);
    let glyph = |ch| ParamValue::Glyph(Some(GlyphId(ch as u32)));
    doc.layer_mut(0).unwrap().motion.effects = vec![
        keyed(
            Effect::Hue,
            0,
            ParamValue::Number(-180),
            ParamValue::Number(180),
        ),
        keyed(
            Effect::Levels,
            2,
            ParamValue::Number(50),
            ParamValue::Number(300),
        ),
    ];
    doc.layer_mut(1).unwrap().motion.effects = vec![
        keyed(
            Effect::ReplaceColor,
            1,
            ParamValue::Color(ColorId(3)),
            ParamValue::Color(ColorId(12)),
        ),
        keyed(Effect::ReplaceGlyph, 0, glyph('A'), glyph('Z')),
    ];
    {
        let replace = &mut doc.layer_mut(1).unwrap().motion.effects[1];
        assert!(replace.set(1, None, glyph('#')));
    }
    doc.validate().unwrap();
    let start = Instant::now();
    let gif = gif(&doc);
    let took = start.elapsed();
    std::hint::black_box(&gif);
    println!("200 x 100, 100 frames, four live effects: GIF in {took:?}");
    assert!(took.as_secs_f64() < 5.0, "{took:?}");
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn the_motion_reference_exports_in_bounded_time() {
    let doc = motion_reference();
    let start = Instant::now();
    let gif = gif(&doc);
    let took = start.elapsed();
    std::hint::black_box(&gif);
    println!("200 x 100, 100 frames, Wave, Scatter and Trails 8 on two layers: GIF in {took:?}");
    // What the canvas pays for one frame of playback: the whole frame composed and drawn.
    let start = Instant::now();
    for frame in 0..FRAMES {
        std::hint::black_box(render_frame(&doc, frame, 1).unwrap());
    }
    let frame = start.elapsed() / FRAMES as u32;
    println!("one frame of the motion reference composed and drawn: {frame:?}");
    // Measured 3.1 s (2026-11-12), the export reading the Trails' earlier frames from its
    // `MotionCache`; 4.7 s without it.
    assert!(took.as_secs_f64() < 6.0, "{took:?}");
}

/// A drawing of `frames` frames of 200 x 100 cells, one block holding one drawing, the layer
/// carrying Scatter with Amount keyed from 0 on the first frame to 100 on the last.
fn scattered(frames: usize) -> Document {
    let mut grid = Grid::new(COLS, ROWS);
    for y in 0..ROWS as i32 {
        for x in 0..COLS as i32 {
            grid.set(x, y, reference_cell(0, 0, x, y, true));
        }
    }
    let mut layer = Layer::new("scattered");
    layer.motion.effects = vec![keyed_to(
        Effect::Scatter,
        at::scatter::AMOUNT,
        ParamValue::Number(0),
        ParamValue::Number(100),
        frames - 1,
    )];
    Document::from_parts(DocumentParts {
        cols: COLS,
        rows: ROWS,
        palette: Document::new(1, 1, default_font()).unwrap().palette,
        font: default_font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::default(),
        layers: vec![layer],
        frames: vec![Frame { duration_ms: 40 }; frames],
        cels: vec![grid],
        slots: Some(vec![0; frames]),
        tags: Vec::new(),
    })
    .unwrap()
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn applying_a_scatter_over_1000_frames_is_bounded() {
    let mut session = Session::new(scattered(1000));
    let start = Instant::now();
    session.apply_effect(0).unwrap();
    let took = start.elapsed();
    assert!(session.doc().layers()[0].motion.effects.is_empty());
    println!("Apply of a keyed Scatter over 1000 frames of 200 x 100: {took:?}");
    // Measured 0.32 s (2026-11-12).
    assert!(took.as_secs_f64() < 1.0, "{took:?}");
}
