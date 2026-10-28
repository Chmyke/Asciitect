//! The cost of one frame of a posed layer at the extremes: a 200 x 100 canvas, scale 1 600 %
//! and a turn, and of 1 000 still frames of 10 layers. Ignored in debug runs, where the clock
//! means nothing; run it with
//! `cargo test --release -p asciitect_io --test motion_timing -- --ignored --nocapture`.

use std::time::Instant;

use asciitect_core::{Cell, ColorId, Document, GlyphId, Ink, Property, Value};
use asciitect_io::default_font;

#[test]
#[ignore = "timing: run in release with --ignored --nocapture"]
fn one_frame_at_1600_percent_renders_in_under_fifty_milliseconds() {
    let mut doc = Document::new(200, 100, default_font()).unwrap();
    let ink = Some(Ink {
        glyph: GlyphId(65),
        fg: ColorId(14),
    });
    for y in 0..100 {
        for x in 0..200 {
            doc.cel_mut(0, 0).unwrap().set(
                x,
                y,
                Cell {
                    ink,
                    bg: Some(ColorId(1)),
                },
            );
        }
    }
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    motion.set(Property::Scale, Some(0), Value::Number(1600));
    motion.set(Property::Rotation, Some(0), Value::Number(17));
    let mut worst = std::time::Duration::ZERO;
    let mut total = std::time::Duration::ZERO;
    for _ in 0..20 {
        let start = Instant::now();
        let grid = doc.flatten(0).unwrap();
        let took = start.elapsed();
        std::hint::black_box(&grid);
        worst = worst.max(took);
        total += took;
    }
    println!(
        "200 x 100 at 1600 %: mean {:?}, worst {worst:?}",
        total / 20
    );
    assert!(worst.as_millis() < 50, "{worst:?}");
}

/// The cost of a long drawing where nothing moves: 1 000 frames of 10 layers, each frame
/// composed then rendered, five rounds. What R4b must not slow down; compare with `main` by
/// running the same function there.
#[test]
#[ignore = "timing: run in release with --ignored --nocapture"]
fn a_thousand_still_frames_of_ten_layers_compose_and_render() {
    use asciitect_render::render_frame;
    let mut doc = Document::new(24, 14, default_font()).unwrap();
    for _ in 1..1000 {
        doc.add_frame(100);
    }
    for l in 1..10 {
        doc.add_layer(&format!("Layer {}", l + 1));
    }
    for frame in 0..1000 {
        for layer in 0..10 {
            let grid = doc.cel_mut(layer, frame).unwrap();
            for i in 0..14 {
                let x = ((frame + layer * 3 + i) % 24) as i32;
                let ink = Some(Ink {
                    glyph: GlyphId(65 + layer as u32),
                    fg: ColorId(layer as u32 + 1),
                });
                grid.set(x, i as i32, Cell { ink, bg: None });
            }
        }
    }
    let mut compose = Vec::new();
    let mut render = Vec::new();
    for _ in 0..5 {
        let start = Instant::now();
        for frame in 0..1000 {
            std::hint::black_box(doc.flatten(frame).unwrap());
        }
        compose.push(start.elapsed());
        let start = Instant::now();
        for frame in 0..1000 {
            std::hint::black_box(render_frame(&doc, frame, 1).unwrap());
        }
        render.push(start.elapsed());
    }
    let best = |runs: &[std::time::Duration]| *runs.iter().min().unwrap();
    let mean = |runs: &[std::time::Duration]| runs.iter().sum::<std::time::Duration>() / 5;
    println!(
        "1 000 frames x 10 layers, still: compose best {:?} mean {:?}; render best {:?} mean {:?}",
        best(&compose),
        mean(&compose),
        best(&render),
        mean(&render)
    );
}
