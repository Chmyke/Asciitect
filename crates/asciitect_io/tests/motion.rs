//! The `value` and `key` lines of formats 5 and 6: a motion reads back as written, a neutral one
//! costs nothing, a damaged one is refused on its line, an opacity needs format 6.

use asciitect_core::{Ease, Property, Value};
use asciitect_io::{read_project, write_project};

#[allow(dead_code)]
mod support;

/// The sliding block of the reference files, as text with its motion lines.
fn text() -> String {
    write_project(&support::motion::sliding_block())
}

/// The line of the refusal of `text()` with `from` replaced by `to`, or none if it is read.
fn refused_at(from: &str, to: &str) -> Option<usize> {
    let text = text();
    assert!(text.contains(from), "{from:?} not in {text}");
    read_project(&text.replacen(from, to, 1))
        .err()
        .map(|e| e.line)
}

#[test]
fn motion_round_trips_in_format_5() {
    let doc = support::motion::sliding_block();
    let text = write_project(&doc);
    assert!(text.starts_with("asciitect 5\n"));
    assert!(text.contains(
        "layer visible unlocked Block\n\
         key position 0 0 0 ease-in-out\n\
         key position 11 6 0 linear\n\
         key rotation 0 0 linear\n\
         key rotation 11 90 linear\n\
         frames 12\n"
    ));
    assert_eq!(read_project(&text), Ok(doc.clone()));
    assert_eq!(write_project(&read_project(&text).unwrap()), text);

    // A base value under keys, a value alone, every curve, both ends of the bounds.
    let mut doc = doc;
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    motion.set(Property::Position, None, Value::Point((-3, 2)));
    motion.set(Property::Anchor, None, Value::Point((1, -1)));
    motion.set(Property::Scale, None, Value::Number(250));
    motion.set(Property::Scale, Some(4), Value::Number(1600));
    motion.scale.keys[0].ease = Ease::Hold;
    motion.set(Property::Rotation, Some(5), Value::Number(-36_000));
    motion.rotation.keys[0].ease = Ease::EASE_IN;
    motion.rotation.keys[1].ease = Ease::EASE_OUT;
    let text = write_project(&doc);
    assert!(text.contains("value position -3 2\nkey position 0 0 0 ease-in-out\n"));
    assert!(text.contains("value anchor 1 -1\nvalue scale 250\nkey scale 4 1600 hold\n"));
    assert_eq!(read_project(&text), Ok(doc));
}

#[test]
fn a_neutral_motion_keeps_the_lowest_format() {
    let (block, dense) = support::blocks::block_and_dense();
    assert!(write_project(&block).starts_with("asciitect 5\n"));
    let text = write_project(&dense);
    assert!(text.starts_with("asciitect 1\n"));
    assert!(!text.contains("\nkey ") && !text.contains("\nvalue "));
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/block.asciitect");
    let blocks = std::fs::read_to_string(path).unwrap();
    assert_eq!(write_project(&read_project(&blocks).unwrap()), blocks);

    // A motion that is back to neutral drops its lines and the format with them.
    let mut moved = dense.clone();
    let set = |doc: &mut asciitect_core::Document, degrees| {
        doc.layer_mut(0)
            .unwrap()
            .motion
            .set(Property::Rotation, None, Value::Number(degrees));
    };
    set(&mut moved, 45);
    let text = write_project(&moved);
    assert!(text.starts_with("asciitect 5\n") && text.contains("\nvalue rotation 45\n"));
    set(&mut moved, 0);
    assert_eq!(write_project(&moved), write_project(&dense));
}

#[test]
fn bad_motion_lines_are_refused_with_their_line() {
    let layer = text()
        .lines()
        .position(|line| line.starts_with("layer "))
        .unwrap();
    // The lines, from 1, of the four keys.
    let [pos0, pos1, rot0, rot1] = [2, 3, 4, 5].map(|n| layer + n);
    // Unknown property, unknown curve.
    assert_eq!(refused_at("key position 0 ", "key tilt 0 "), Some(pos0));
    assert_eq!(refused_at("0 0 ease-in-out", "0 0 wavy"), Some(pos0));
    // A key past the last image (12 images, 0 to 11), refused on the key's own line.
    assert_eq!(
        refused_at("key rotation 11 90", "key rotation 12 90"),
        Some(rot1)
    );
    // Two keys on one image, keys out of order.
    assert_eq!(
        refused_at("key position 11 6 0", "key position 0 6 0"),
        Some(pos1)
    );
    assert_eq!(
        refused_at("key position 0 0 0", "key position 20 0 0"),
        Some(pos1)
    );
    // Values out of bounds, not numbers, the wrong count.
    assert_eq!(
        refused_at("key rotation 0 0", "key rotation 0 36001"),
        Some(rot0)
    );
    assert_eq!(
        refused_at("key position 0 0 0", "key position 0 5000 0"),
        Some(pos0)
    );
    assert_eq!(
        refused_at("key rotation 0 0", "key rotation 0 x"),
        Some(rot0)
    );
    assert_eq!(
        refused_at("key rotation 0 0 l", "key rotation 0 0 0 l"),
        Some(rot0)
    );
    assert_eq!(
        refused_at("key rotation 0 0", "key rotation 0 0 0"),
        Some(rot0)
    );
    // Properties out of order: rotation, then position.
    let swapped = text()
        .replacen("key position 0 0 0 ease-in-out\n", "", 1)
        .replacen(
            "key rotation 0 0 linear\n",
            "key rotation 0 0 linear\nkey position 0 0 0 linear\n",
            1,
        );
    assert!(read_project(&swapped).is_err());
    // A second value for one property.
    let twice = text().replacen(
        "key position 0",
        "value position 1 1\nvalue position 2 2\nkey position 0",
        1,
    );
    assert_eq!(read_project(&twice).err().map(|e| e.line), Some(pos0 + 1));
}

#[test]
fn motion_lines_need_format_5_and_a_layer() {
    let (_, dense) = support::blocks::block_and_dense();
    let old = write_project(&dense);
    assert!(old.starts_with("asciitect 1\n"));
    let with_key = old.replacen(
        "layer visible unlocked Back\n",
        "layer visible unlocked Back\nkey rotation 0 90 linear\n",
        1,
    );
    assert!(read_project(&with_key).is_err());
    // The same lines in a format 4 header are not read either.
    let four = text().replacen("asciitect 5", "asciitect 4", 1);
    assert!(read_project(&four).is_err());
    // A key before any layer line.
    let early = text().replacen("layers 1\n", "layers 1\nkey rotation 0 90 linear\n", 1);
    assert!(read_project(&early).is_err());
}

#[test]
fn an_opacity_is_written_in_format_6_and_only_there() {
    let mut doc = support::motion::sliding_block();
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    motion.set(Property::Opacity, None, Value::Number(40));
    motion.set(Property::Opacity, Some(3), Value::Number(0));
    motion.opacity.keys[0].ease = Ease::EASE_OUT;
    let faded = write_project(&doc);
    assert!(
        faded.starts_with(
            "asciitect 6
"
        ),
        "{faded}"
    );
    assert!(faded.contains(
        "key rotation 11 90 linear
value opacity 40
key opacity 3 0 ease-out
"
    ));
    assert_eq!(read_project(&faded), Ok(doc.clone()));

    // Back to full, the drawing goes back to format 5, byte for byte.
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    motion.remove_key(Property::Opacity, 3);
    motion.set(Property::Opacity, None, Value::Number(100));
    assert_eq!(write_project(&doc), text());

    // An opacity line in a format 5 file is refused on its line; out of bounds too.
    let five = faded.replacen("asciitect 6", "asciitect 5", 1);
    let line = five
        .lines()
        .position(|l| l.starts_with("value opacity"))
        .unwrap()
        + 1;
    assert_eq!(read_project(&five).err().map(|e| e.line), Some(line));
    let over = faded.replacen("value opacity 40", "value opacity 101", 1);
    assert_eq!(read_project(&over).err().map(|e| e.line), Some(line));
}

#[test]
fn groups_are_written_in_format_6_and_read_back() {
    let mut doc = support::motion::sliding_block();
    let mut group = asciitect_core::Layer::new("Box");
    group.group = Some(asciitect_core::Group { open: false });
    doc.add_layer("Box");
    *doc.layer_mut(1).unwrap() = group;
    doc.layer_mut(0).unwrap().depth = 1;
    doc.validate().unwrap();
    let text = write_project(&doc);
    assert!(text.starts_with("asciitect 6\n"), "{text}");
    assert!(text.contains("layer visible unlocked Block\ndepth 1\nkey position 0"));
    assert!(text.contains("layer visible unlocked Box\ngroup closed\nframes"));
    assert_eq!(read_project(&text), Ok(doc));

    // A bad state, a depth the group above does not allow, a depth past the top: refused on
    // their line.
    let line_of =
        |text: &str, start: &str| text.lines().position(|l| l.starts_with(start)).unwrap() + 1;
    let ajar = text.replacen("group closed", "group ajar", 1);
    assert_eq!(
        read_project(&ajar).err().map(|e| e.line),
        Some(line_of(&ajar, "group"))
    );
    let lone = text.replacen("group closed\n", "", 1);
    let refused = read_project(&lone).unwrap_err();
    assert!(refused.message.to_string().contains("deeper"), "{refused}");
    let five = text.replacen("asciitect 6", "asciitect 5", 1);
    assert!(read_project(&five).is_err());
}
