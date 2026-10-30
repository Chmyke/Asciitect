//! The drawings the Edge bench opens (`packaging/web-bench/*.asciitect`): each must be exactly
//! what the program writes, or the bench's byte for byte comparison would test the file, not the
//! program.

use asciitect_core::effects::{Effect, ParamValue};
use asciitect_core::{
    Cell, CellShape, ColorId, Document, Font, GlyphId, Group, Ink, LiveEffect, Palette, Rgb,
};
use asciitect_io::{read_project, write_project};

#[test]
fn square_fixture_is_a_square_drawing_written_as_the_program_writes_it() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packaging/web-bench/square.asciitect"
    );
    let text = std::fs::read_to_string(path).expect("the square fixture can be read");
    let doc = read_project(&text).expect("the square fixture is a valid project");
    assert_eq!(doc.cell_shape(), CellShape::Square);
    assert_eq!((doc.font.cell_w(), doc.font.cell_h()), (8, 16));
    // Not assert_eq!: a failure would print both 24 KB files.
    assert!(
        write_project(&doc) == text,
        "the fixture is not what the program writes: fix the file, not the test"
    );
}

/// The moving drawing the Edge bench opens (`packaging/web-bench/motion.asciitect`): a copy of the
/// golden file, which the golden test already holds to what the program writes.
#[test]
fn motion_fixture_is_the_golden_motion_file_and_what_the_program_writes() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let fixture =
        std::fs::read_to_string(format!("{dir}/../../packaging/web-bench/motion.asciitect"))
            .expect("the motion fixture can be read");
    let golden = std::fs::read_to_string(format!("{dir}/tests/golden/motion.asciitect"))
        .expect("the golden motion file can be read");
    assert!(
        fixture == golden,
        "the fixture is not a copy of the golden file"
    );
    let doc = read_project(&fixture).expect("the motion fixture is a valid project");
    assert!(
        write_project(&doc) == fixture,
        "the fixture is not what the program writes: fix the file, not the test"
    );
}

/// Two layers, the top one in a group, over four frames: Hue keyed on the bottom layer from -180
/// to 180, Replace glyph (`#` to `@`) on the group.
fn with_live_effects() -> Document {
    const HASH: GlyphId = GlyphId(1);
    const AT: GlyphId = GlyphId(2);
    let mut font = Font::new(2, 2).unwrap();
    font.insert(HASH, Some('#'), vec![true, false, false, true])
        .unwrap();
    font.insert(AT, Some('@'), vec![false, true, true, true])
        .unwrap();
    let mut doc = Document::new(8, 3, font).unwrap();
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
    doc.layer_mut(2).unwrap().group = Some(Group { open: true });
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
                    ink: ink(HASH, x as u32 + 3),
                    bg: Some(ColorId((x as u32 + 5) % 12)),
                },
            );
        }
    }
    let mut hue = LiveEffect::new(Effect::Hue);
    assert!(hue.set(0, Some(0), ParamValue::Number(-180)));
    assert!(hue.set(0, Some(3), ParamValue::Number(180)));
    doc.layer_mut(0).unwrap().motion.effects.push(hue);
    let mut replace = LiveEffect::new(Effect::ReplaceGlyph);
    assert!(replace.set(0, None, ParamValue::Glyph(Some(HASH))));
    assert!(replace.set(1, None, ParamValue::Glyph(Some(AT))));
    doc.layer_mut(2).unwrap().motion.effects.push(replace);
    doc.validate().unwrap();
    doc
}

/// The drawing with live effects the Edge bench opens (`packaging/web-bench/effects.asciitect`):
/// exactly what the program writes of `with_live_effects`. Regenerate with ASCIITECT_BLESS=1
/// (exactly "1") after an intended change of the format.
#[test]
fn effects_fixture_is_a_drawing_with_live_effects_written_as_the_program_writes_it() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packaging/web-bench/effects.asciitect"
    );
    let doc = with_live_effects();
    if std::env::var("ASCIITECT_BLESS").is_ok_and(|value| value == "1") {
        std::fs::write(path, write_project(&doc)).unwrap();
    }
    let text =
        std::fs::read_to_string(path).expect("no effects fixture: run once with ASCIITECT_BLESS=1");
    assert!(text.starts_with("asciitect 7\n"));
    assert_eq!(read_project(&text).expect("a valid project"), doc);
    assert!(
        write_project(&doc) == text,
        "the fixture is not what the program writes: fix the file, not the test"
    );
}
