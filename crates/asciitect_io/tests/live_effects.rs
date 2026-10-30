//! The live effects (R5b) read the same way by the flattened grid, the rendered frame and the
//! exported GIF.

use std::sync::Arc;

use asciitect_core::effects::{Effect, ParamValue};
use asciitect_core::{
    Cell, ColorId, Document, Font, GlyphId, Group, Ink, LiveEffect, Palette, Rgb,
};
use asciitect_io::{GifOptions, GifPlayback, export_gif};
use asciitect_render::{render_frame, render_grid};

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
