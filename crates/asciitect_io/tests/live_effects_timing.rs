//! The cost of the live effects (R5b) on the reference animation: 200 x 100 cells, 100 frames,
//! two full layers, four animated effects. Timed in release builds only, where the clock means
//! something; run it with
//! `cargo test --release -p asciitect_io --test live_effects_timing -- --nocapture`.

use std::time::Instant;

use asciitect_core::effects::{Effect, ParamValue};
use asciitect_core::{Cell, ColorId, Document, Ease, GlyphId, Ink, Key, LiveEffect};
use asciitect_io::{GifOptions, default_font, export_gif};

const FRAMES: usize = 100;

/// An effect whose setting `param` is keyed to `first` at frame 0 and `last` at the end.
fn keyed(effect: Effect, param: usize, first: ParamValue, last: ParamValue) -> LiveEffect {
    let mut live = LiveEffect::new(effect);
    for (frame, value) in [(0, first), (FRAMES - 1, last)] {
        let key = Key {
            frame,
            value,
            ease: Ease::LINEAR,
        };
        assert!(live.put_key(param, key));
    }
    live
}

#[test]
#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
fn a_reference_animation_with_live_effects_exports_in_bounded_time() {
    let mut doc = Document::new(200, 100, default_font()).unwrap();
    doc.add_layer("top");
    for _ in 1..FRAMES {
        doc.add_frame(40);
    }
    for frame in 0..FRAMES {
        for layer in 0..2 {
            let grid = doc.cel_mut(layer, frame).unwrap();
            for y in 0..100 {
                for x in 0..200 {
                    // The top layer leaves every other cell's background clear, so both show.
                    let n = (x + y + frame as i32 + layer as i32) as u32;
                    let ink = Some(Ink {
                        glyph: GlyphId(33 + n % 60),
                        fg: ColorId(n % 16),
                    });
                    let bg = (layer == 0 || x % 2 == 0).then_some(ColorId((n / 3) % 16));
                    grid.set(x, y, Cell { ink, bg });
                }
            }
        }
    }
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
    let gif = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap();
    let took = start.elapsed();
    std::hint::black_box(&gif);
    println!("200 x 100, 100 frames, four live effects: GIF in {took:?}");
    assert!(took.as_secs_f64() < 5.0, "{took:?}");
}
