//! The live effects (R5b) read the same way by the flattened grid, the rendered frame and the
//! exported GIF.

use std::sync::Arc;

use asciitect_core::effects::{Effect, MotionCache, ParamValue, at};
use asciitect_core::{
    Cell, CellRect, ColorId, Document, Font, GlyphId, Group, Ink, LiveEffect, Palette, Property,
    Rgb, Value,
};
use asciitect_io::{GifOptions, GifPlayback, export_gif};
use asciitect_render::{
    render_frame, render_frame_cached, render_grid, render_reduced_only, render_thumbnail,
};

const HASH: GlyphId = GlyphId(1);
const AT: GlyphId = GlyphId(2);

fn font() -> Font {
    let mut font = Font::new(2, 2).unwrap();
    font.insert(HASH, Some('#'), vec![true, false, false, true])
        .unwrap();
    font.insert(AT, Some('@'), vec![false, true, true, true])
        .unwrap();
    font
}

/// Two layers, the top one in a group; Hue keyed on the group from -180 to 180 over four frames,
/// Replace glyph on the bottom layer.
fn drawing() -> Document {
    let mut doc = Document::new(8, 3, font()).unwrap();
    doc.palette = Palette::from_colors(
        (0..12u32)
            .map(|i| Rgb::new((i * 20) as u8, (255 - i * 20) as u8, ((i * 50) % 256) as u8))
            .collect(),
    );
    for _ in 1..4 {
        doc.add_frame(100);
    }
    doc.add_layer("top");
    doc.add_layer("group");
    doc.layer_mut(1).unwrap().depth = 1;
    let group = doc.layer_mut(2).unwrap();
    group.group = Some(Group { open: true });
    for frame in 0..4 {
        for x in 0..8 {
            let ink = |glyph, fg: u32| {
                Some(Ink {
                    glyph,
                    fg: ColorId(fg % 12),
                })
            };
            doc.cel_mut(0, frame).unwrap().set(
                x,
                2,
                Cell {
                    ink: ink(HASH, x as u32),
                    bg: Some(ColorId(11)),
                },
            );
            doc.cel_mut(1, frame).unwrap().set(
                x,
                (x + frame as i32) % 2,
                Cell {
                    ink: ink(AT, x as u32 + 3),
                    bg: Some(ColorId((x as u32 + 5) % 12)),
                },
            );
        }
    }
    let mut hue = LiveEffect::new(Effect::Hue);
    assert!(hue.set(0, Some(0), ParamValue::Number(-180)));
    assert!(hue.set(0, Some(3), ParamValue::Number(180)));
    doc.layer_mut(2).unwrap().motion.effects.push(hue);
    let mut replace = LiveEffect::new(Effect::ReplaceGlyph);
    assert!(replace.set(0, None, ParamValue::Glyph(Some(HASH))));
    assert!(replace.set(1, None, ParamValue::Glyph(Some(AT))));
    doc.layer_mut(0).unwrap().motion.effects.push(replace);
    doc.validate().unwrap();
    doc
}

#[test]
fn flatten_render_frame_and_gif_agree_with_effects() {
    let doc = drawing();
    let gif = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(gif.bytes)).unwrap();
    let mut frames = Vec::new();
    for frame in 0..4 {
        let flat = doc.flatten(frame).unwrap();
        let rendered = render_frame(&doc, frame, 1).unwrap();
        assert_eq!(
            rendered,
            render_grid(&flat, &doc.font, doc.cell_shape(), &doc.palette, 1).unwrap(),
            "frame {frame}"
        );
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &rendered, "frame {frame} of the GIF");
        // The effects show: no `#` is left.
        assert!(
            flat.cells()
                .iter()
                .all(|c| c.ink.is_none_or(|ink| ink.glyph == AT))
        );
        frames.push(flat);
    }
    // The hue turns the group's layer: some of its cells show other colours than drawn.
    let raw = doc.cel(1, 1).unwrap();
    assert!((0..8).any(|x| {
        let y = (x + 1) % 2;
        frames[1].get(x, y) != raw.get(x, y)
    }));
}

/// `drawing`, with motion effects: a Wave on the group, Scatter keyed then Trails on the bottom
/// layer, a pose on the top one.
fn moving() -> Document {
    let mut doc = drawing();
    let mut wave = LiveEffect::new(Effect::Wave);
    assert!(wave.set(at::wave::AMPLITUDE, None, ParamValue::Number(1)));
    assert!(wave.set(at::wave::WAVELENGTH, None, ParamValue::Number(3)));
    assert!(wave.set(at::wave::SPEED, None, ParamValue::Number(100)));
    doc.layer_mut(2).unwrap().motion.effects.push(wave);
    let mut scatter = LiveEffect::new(Effect::Scatter);
    assert!(scatter.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(0)));
    assert!(scatter.set(at::scatter::AMOUNT, Some(3), ParamValue::Number(100)));
    assert!(scatter.set(at::scatter::DISTANCE, None, ParamValue::Number(2)));
    let effects = &mut doc.layer_mut(0).unwrap().motion.effects;
    effects.push(scatter);
    effects.push(LiveEffect::new(Effect::Trails));
    assert!(
        doc.layer_mut(1)
            .unwrap()
            .motion
            .set(Property::Position, None, Value::Point((1, 0)))
    );
    doc.validate().unwrap();
    doc
}

/// A document of one layer, without effects, whose frames hold `doc`'s flattened frames.
fn baked(doc: &Document) -> Document {
    let mut out = Document::new(doc.cols(), doc.rows(), doc.font.clone()).unwrap();
    out.palette = doc.palette.clone();
    for _ in 1..doc.frames().len() {
        out.add_frame(100);
    }
    for frame in 0..doc.frames().len() {
        *out.cel_mut(0, frame).unwrap() = doc.flatten(frame).unwrap();
    }
    out
}

#[test]
fn motion_effects_render_the_same_everywhere() {
    let doc = moving();
    let flat = baked(&doc);
    let gif = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(gif.bytes)).unwrap();
    let whole = CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    };
    let mut moved = false;
    // The export's way: the frames in order, the Trails reading earlier frames from a cache.
    let cache = MotionCache::default();
    for frame in 0..4 {
        let grid = doc.flatten(frame).unwrap();
        moved |= doc
            .evaluate(frame)
            .unwrap()
            .layers
            .iter()
            .any(|p| p.moved.is_some());
        let rendered = render_frame(&doc, frame, 1).unwrap();
        assert_eq!(
            rendered,
            render_grid(&grid, &doc.font, doc.cell_shape(), &doc.palette, 1).unwrap(),
            "frame {frame}"
        );
        assert_eq!(rendered, render_frame(&flat, frame, 1).unwrap());
        assert_eq!(
            render_frame_cached(&doc, frame, 1, &cache).unwrap(),
            rendered,
            "frame {frame} read through a motion cache"
        );
        assert_eq!(
            render_thumbnail(&doc, frame, (320, 200)).unwrap(),
            rendered,
            "thumbnail of frame {frame}"
        );
        assert_eq!(
            render_thumbnail(&doc, frame, (5, 4)).unwrap(),
            render_thumbnail(&flat, frame, (5, 4)).unwrap(),
            "small thumbnail of frame {frame}"
        );
        // The onion skin and a canvas too large to show whole read the reduced render.
        assert_eq!(
            render_reduced_only(&doc, frame, whole, doc.cell_shape(), 3, None, None).unwrap(),
            render_reduced_only(&flat, frame, whole, doc.cell_shape(), 3, None, None).unwrap(),
            "reduced frame {frame}"
        );
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &rendered, "frame {frame} of the GIF");
    }
    assert!(moved, "a motion effect moves cells");
    // The motion shows: some frame differs from its drawing stacked without effects.
    let plain = {
        let mut plain = doc.clone();
        for layer in 0..3 {
            plain.layer_mut(layer).unwrap().motion.effects.clear();
        }
        plain
    };
    assert!((0..4).any(|f| {
        let mut still = doc.clone();
        for layer in 0..3 {
            still
                .layer_mut(layer)
                .unwrap()
                .motion
                .effects
                .retain(|live| !live.effect.moves());
        }
        still.flatten(f) != doc.flatten(f) && plain.flatten(f) != doc.flatten(f)
    }));
}

#[test]
fn two_gif_exports_of_a_moving_drawing_are_the_same_bytes() {
    let doc = moving();
    let options = GifOptions {
        scale: 2,
        looping: true,
    };
    let first = export_gif(&doc, options).unwrap();
    let second = export_gif(&doc.clone(), options).unwrap();
    assert_eq!(first.bytes, second.bytes);
}
