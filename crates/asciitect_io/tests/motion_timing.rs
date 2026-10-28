//! The cost of one frame of a posed layer at the extremes: a 200 x 100 canvas, scale 1 600 %
//! and a turn. Ignored in debug runs, where the clock means nothing; run it with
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
