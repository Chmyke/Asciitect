//! Apply (R5b): a live effect written into the cells of its layer, or of every layer of its
//! group, frame by frame, then taken off the stack, in one step, the look unchanged.

use asciitect_core::effects::{Effect, ParamValue};
use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Frame, GlyphId, Grid, Group, Ink, Layer,
    LiveEffect, Mirror, Palette, Refused, Rgb, Session,
};

const HASH: GlyphId = GlyphId(1);
const AT: GlyphId = GlyphId(2);

fn font() -> asciitect_core::Font {
    let mut font = asciitect_core::Font::new(1, 1).unwrap();
    font.insert(HASH, Some('#'), vec![true]).unwrap();
    font.insert(AT, Some('@'), vec![true]).unwrap();
    font
}

fn palette() -> Palette {
    Palette::from_colors(
        (0..12u32)
            .map(|i| Rgb::new((i * 21) as u8, (250 - i * 20) as u8, ((i * 70) % 256) as u8))
            .collect(),
    )
}

/// A 4 x 2 grid with glyphs of every colour of `shift` on.
fn grid(shift: u32) -> Grid {
    let mut grid = Grid::new(4, 2);
    for i in 0..8 {
        let ink = Some(Ink {
            glyph: if i % 3 == 0 { AT } else { HASH },
            fg: ColorId((i + shift) % 12),
        });
        let bg = (i % 2 == 0).then_some(ColorId((i * 5 + shift) % 12));
        grid.set((i % 4) as i32, (i / 4) as i32, Cell { ink, bg });
    }
    grid
}

/// A drawing of `frames` frames whose layers each show their `blocks` (lengths, covering every
/// frame), from bottom to top, each block its own drawing.
fn drawing(frames: usize, layers: Vec<(Layer, Vec<usize>)>) -> Document {
    let count = layers.len();
    let mut cels = Vec::new();
    let mut slots = vec![0u32; frames * count];
    for (l, (_, blocks)) in layers.iter().enumerate() {
        assert_eq!(blocks.iter().sum::<usize>(), frames);
        let mut frame = 0;
        for &len in blocks {
            let index = cels.len() as u32;
            cels.push(grid(index * 3 + l as u32));
            for f in frame..frame + len {
                slots[f * count + l] = index;
            }
            frame += len;
        }
    }
    Document::from_parts(DocumentParts {
        cols: 4,
        rows: 2,
        palette: palette(),
        font: font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::default(),
        layers: layers.into_iter().map(|(layer, _)| layer).collect(),
        frames: vec![Frame { duration_ms: 100 }; frames],
        cels,
        slots: Some(slots),
        tags: Vec::new(),
    })
    .unwrap()
}

fn layer(effects: Vec<LiveEffect>) -> Layer {
    let mut layer = Layer::new("layer");
    layer.motion.effects = effects;
    layer
}

fn group(depth: u8, effects: Vec<LiveEffect>) -> Layer {
    let mut group = layer(effects);
    group.group = Some(Group { open: true });
    group.depth = depth;
    group
}

fn deep(depth: u8, effects: Vec<LiveEffect>) -> Layer {
    let mut layer = layer(effects);
    layer.depth = depth;
    layer
}

/// Hue turned from -150 at frame 0 to 150 at the last frame.
fn turning(frames: usize) -> LiveEffect {
    let mut hue = LiveEffect::new(Effect::Hue);
    assert!(hue.set(0, Some(0), ParamValue::Number(-150)));
    assert!(hue.set(0, Some(frames - 1), ParamValue::Number(150)));
    hue
}

/// Replace color 1 by 5, then by 7 from frame `at` on.
fn stepping(at: usize) -> LiveEffect {
    let mut replace = LiveEffect::new(Effect::ReplaceColor);
    assert!(replace.set(0, None, ParamValue::Color(ColorId(1))));
    assert!(replace.set(1, Some(0), ParamValue::Color(ColorId(5))));
    assert!(replace.set(1, Some(at), ParamValue::Color(ColorId(7))));
    replace
}

fn looks(doc: &Document) -> Vec<Grid> {
    (0..doc.frames().len())
        .map(|frame| doc.flatten(frame).unwrap())
        .collect()
}

/// The lengths of the blocks of `layer`.
fn blocks(doc: &Document, layer: usize) -> Vec<usize> {
    let mut out = Vec::new();
    let mut frame = 0;
    while let Some(block) = doc.block(layer, frame) {
        out.push(block.len);
        frame += block.len;
    }
    out
}

#[test]
fn applying_keeps_the_look_cell_for_cell() {
    let doc = drawing(6, vec![(layer(vec![turning(6)]), vec![3, 1, 1, 1])]);
    let before = looks(&doc);
    let mut s = Session::new(doc);
    assert_eq!(s.apply_effect_refusal(0), None);
    s.apply_effect(0).unwrap();
    assert_eq!(looks(s.doc()), before);
    assert!(s.doc().layers()[0].motion.effects.is_empty());
    s.doc().validate().unwrap();
}

#[test]
fn applying_is_one_step() {
    let doc = drawing(6, vec![(layer(vec![turning(6)]), vec![3, 1, 1, 1])]);
    let mut s = Session::new(doc.clone());
    s.apply_effect(0).unwrap();
    assert_ne!(*s.doc(), doc);
    s.undo();
    assert_eq!(*s.doc(), doc);
    assert!(!s.can_undo());
}

#[test]
fn a_block_where_the_effect_varies_is_cut_where_it_changes() {
    let doc = drawing(10, vec![(layer(vec![stepping(4)]), vec![10])]);
    let before = looks(&doc);
    let mut s = Session::new(doc);
    s.apply_effect(0).unwrap();
    assert_eq!(blocks(s.doc(), 0), [4, 6]);
    assert_eq!(looks(s.doc()), before);
}

#[test]
fn a_block_where_the_effect_holds_stays_whole() {
    // The change at frame 7 falls in the second block: the first stays whole.
    let doc = drawing(10, vec![(layer(vec![stepping(7)]), vec![5, 5])]);
    let before = looks(&doc);
    let mut s = Session::new(doc);
    s.apply_effect(0).unwrap();
    assert_eq!(blocks(s.doc(), 0), [5, 2, 3]);
    assert_eq!(looks(s.doc()), before);
}

#[test]
fn applying_on_a_group_writes_every_layer_inside() {
    // Layer 0 in group 1, layer 2 beside it, all in group 3, which holds the effect.
    let off = {
        let mut off = stepping(1);
        off.on = false;
        off
    };
    let doc = drawing(
        3,
        vec![
            (deep(2, vec![off.clone()]), vec![3]),
            (group(1, Vec::new()), vec![3]),
            (deep(1, Vec::new()), vec![1, 2]),
            (group(0, vec![turning(3), stepping(2)]), vec![3]),
        ],
    );
    doc.validate().unwrap();
    let before = looks(&doc);
    let mut s = Session::new(doc);
    s.set_layer(3);
    assert_eq!(s.apply_effect_refusal(0), None);
    s.apply_effect(0).unwrap();
    assert_eq!(looks(s.doc()), before);
    let effects = |l: usize| s.doc().layers()[l].motion.effects.clone();
    assert_eq!(effects(3).len(), 1, "the group keeps its second effect");
    assert_eq!(effects(0), [off], "the layers keep their own");
}

#[test]
fn an_effect_turned_off_is_not_applied() {
    let mut off = turning(2);
    off.on = false;
    let doc = drawing(2, vec![(layer(vec![off]), vec![2])]);
    let mut s = Session::new(doc.clone());
    assert_eq!(s.apply_effect_refusal(0), Some(Refused::ApplyEffectOff));
    assert_eq!(s.apply_effect(0), Err(Refused::ApplyEffectOff));
    assert_eq!(*s.doc(), doc);
    assert!(!s.can_undo());
}

#[test]
fn only_the_first_effect_is_applied() {
    let doc = drawing(2, vec![(layer(vec![turning(2), stepping(1)]), vec![2])]);
    let mut s = Session::new(doc.clone());
    assert_eq!(
        s.apply_effect_refusal(1),
        Some(Refused::ApplyEffectNotFirst)
    );
    assert_eq!(s.apply_effect(1), Err(Refused::ApplyEffectNotFirst));
    assert_eq!(*s.doc(), doc);
    assert!(!s.can_undo());
}

#[test]
fn a_group_with_an_effect_on_inside_refuses() {
    for inner in [0, 1] {
        // Layer 0 in group 1, in group 2; an effect on in the layer, or in the middle group.
        let mut layers = vec![
            (deep(2, Vec::new()), vec![2]),
            (group(1, Vec::new()), vec![2]),
            (group(0, vec![turning(2)]), vec![2]),
        ];
        layers[inner].0.motion.effects.push(stepping(1));
        let doc = drawing(2, layers);
        let mut s = Session::new(doc.clone());
        s.set_layer(2);
        assert_eq!(
            s.apply_effect_refusal(0),
            Some(Refused::ApplyGroupHasEffects),
            "{inner}"
        );
        assert_eq!(s.apply_effect(0), Err(Refused::ApplyGroupHasEffects));
        assert_eq!(*s.doc(), doc);
    }
}

#[test]
fn apply_waits_for_a_font_trial_to_end() {
    // The screen shows the tried font, Apply would write with the drawing's own: not the same
    // look, so it waits.
    let doc = drawing(2, vec![(layer(vec![turning(2)]), vec![2])]);
    let mut s = Session::new(doc.clone());
    s.begin_font_trial();
    assert_eq!(s.apply_effect_refusal(0), Some(Refused::ApplyFontTrial));
    assert_eq!(s.apply_effect(0), Err(Refused::ApplyFontTrial));
    s.cancel_font_trial();
    assert_eq!(*s.doc(), doc);
    assert!(!s.can_undo());
    assert_eq!(s.apply_effect_refusal(0), None);
}

#[test]
fn a_locked_layer_in_the_group_refuses() {
    let mut locked = deep(1, Vec::new());
    locked.locked = true;
    let doc = drawing(
        2,
        vec![
            (locked, vec![2]),
            (deep(1, Vec::new()), vec![2]),
            (group(0, vec![turning(2)]), vec![2]),
        ],
    );
    let mut s = Session::new(doc.clone());
    s.set_layer(2);
    assert_eq!(s.apply_effect_refusal(0), Some(Refused::ApplyLayerLocked));
    assert_eq!(s.apply_effect(0), Err(Refused::ApplyLayerLocked));
    assert_eq!(*s.doc(), doc);
    assert!(!s.can_undo());
}
