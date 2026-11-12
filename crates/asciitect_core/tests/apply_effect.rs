//! Apply (R5b): a live effect written into the cells of its layer, or of every layer of its
//! group, frame by frame, then taken off the stack, in one step, the look unchanged.

use asciitect_core::effects::{Effect, ParamValue, at};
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

/// A `cols` x `rows` grid with glyphs of every colour of `shift` on; a wide grid keeps one cell
/// in three empty, for Trails to show in.
fn grid_sized(cols: u32, rows: u32, shift: u32) -> Grid {
    let mut grid = Grid::new(cols, rows);
    for i in (0..cols * rows).filter(|i| cols <= 4 || (i + shift / 3) % 3 != 1) {
        let ink = Some(Ink {
            glyph: if i % 3 == 0 { AT } else { HASH },
            fg: ColorId((i + shift) % 12),
        });
        let bg = (i % 2 == 0).then_some(ColorId((i * 5 + shift) % 12));
        grid.set((i % cols) as i32, (i / cols) as i32, Cell { ink, bg });
    }
    grid
}

/// A drawing of `frames` frames whose layers each show their `blocks` (lengths, covering every
/// frame), from bottom to top, each block its own drawing.
fn drawing(frames: usize, layers: Vec<(Layer, Vec<usize>)>) -> Document {
    drawing_sized(4, 2, frames, layers)
}

fn drawing_sized(
    cols: u32,
    rows: u32,
    frames: usize,
    layers: Vec<(Layer, Vec<usize>)>,
) -> Document {
    let count = layers.len();
    let mut cels = Vec::new();
    let mut slots = vec![0u32; frames * count];
    for (l, (_, blocks)) in layers.iter().enumerate() {
        assert_eq!(blocks.iter().sum::<usize>(), frames);
        let mut frame = 0;
        for &len in blocks {
            let index = cels.len() as u32;
            cels.push(grid_sized(cols, rows, index * 3 + l as u32));
            for f in frame..frame + len {
                slots[f * count + l] = index;
            }
            frame += len;
        }
    }
    Document::from_parts(DocumentParts {
        cols,
        rows,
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

// ---- Motion effects (R5c) ----

fn number(effect: Effect, values: &[(usize, i32)]) -> LiveEffect {
    let mut live = LiveEffect::new(effect);
    for &(index, value) in values {
        assert!(live.set(index, None, ParamValue::Number(value)), "{index}");
    }
    live
}

fn wave() -> LiveEffect {
    number(
        Effect::Wave,
        &[
            (at::wave::AMPLITUDE, 2),
            (at::wave::WAVELENGTH, 4),
            (at::wave::SPEED, 100),
        ],
    )
}

fn wave_still() -> LiveEffect {
    number(
        Effect::Wave,
        &[
            (at::wave::AMPLITUDE, 0),
            (at::wave::WAVELENGTH, 4),
            (at::wave::SPEED, 100),
        ],
    )
}

fn jitter(hold: i32) -> LiveEffect {
    let mut live = number(
        Effect::Jitter,
        &[(at::jitter::AMOUNT, 3), (at::jitter::HOLD, hold)],
    );
    assert!(live.set(at::jitter::UNIT, None, ParamValue::Choice(2)));
    live
}

/// Scatter whose Amount is keyed from 0 at frame 0 to 100 at frame `last`.
fn scatter_keyed(last: usize) -> LiveEffect {
    let mut live = number(Effect::Scatter, &[(at::scatter::DISTANCE, 4)]);
    assert!(live.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(0)));
    assert!(live.set(at::scatter::AMOUNT, Some(last), ParamValue::Number(100)));
    live
}

fn scatter_fixed() -> LiveEffect {
    number(
        Effect::Scatter,
        &[(at::scatter::AMOUNT, 80), (at::scatter::DISTANCE, 4)],
    )
}

fn trails(length: i32) -> LiveEffect {
    let mut live = number(Effect::Trails, &[(at::trails::LENGTH, length)]);
    assert!(live.set(at::trails::FADE, None, ParamValue::Choice(0)));
    live
}

fn big(frames: usize, layers: Vec<(Layer, Vec<usize>)>) -> Document {
    drawing_sized(12, 6, frames, layers)
}

/// The four motion effects, the keys of the one that has them held to a drawing of `frames`.
fn motion_effects(frames: usize) -> Vec<(&'static str, LiveEffect)> {
    vec![
        ("wave", wave()),
        ("jitter", jitter(1)),
        ("scatter", scatter_keyed(frames - 1)),
        ("trails", trails(3)),
    ]
}

/// The drawings of `layer` on every frame.
fn cels_of(doc: &Document, layer: usize) -> Vec<Option<Grid>> {
    (0..doc.frames().len())
        .map(|f| doc.cel(layer, f).cloned())
        .collect()
}

#[test]
fn applying_each_motion_effect_keeps_every_frame_as_it_looked() {
    for (name, effect) in motion_effects(6) {
        let doc = big(6, vec![(layer(vec![effect]), vec![2, 1, 1, 1, 1])]);
        let before = looks(&doc);
        let mut s = Session::new(doc.clone());
        assert_eq!(s.apply_effect_refusal(0), None, "{name}");
        s.apply_effect(0).unwrap();
        assert_eq!(looks(s.doc()), before, "{name}");
        assert!(s.doc().layers()[0].motion.effects.is_empty(), "{name}");
        s.doc().validate().unwrap();
        assert_ne!(
            cels_of(s.doc(), 0),
            cels_of(&doc, 0),
            "{name}: cells written"
        );
        s.undo();
        assert_eq!(*s.doc(), doc, "{name}");
        assert!(!s.can_undo(), "{name}: one step");
    }
}

#[test]
fn applying_on_a_group_writes_each_layer_of_the_group() {
    for (name, effect) in motion_effects(4) {
        let doc = big(
            4,
            vec![
                (deep(1, Vec::new()), vec![1, 1, 1, 1]),
                (deep(1, Vec::new()), vec![2, 2]),
                (group(0, vec![effect.clone()]), vec![4]),
            ],
        );
        let before = looks(&doc);
        let mut s = Session::new(doc.clone());
        s.set_layer(2);
        assert_eq!(s.apply_effect_refusal(0), None, "{name}");
        s.apply_effect(0).unwrap();
        assert_eq!(looks(s.doc()), before, "{name}");
        assert!(s.doc().layers()[2].motion.effects.is_empty(), "{name}");
        for l in [0, 1] {
            assert_ne!(
                cels_of(s.doc(), l),
                cels_of(&doc, l),
                "{name}: layer {l} written"
            );
        }
        s.undo();
        assert_eq!(*s.doc(), doc, "{name}");
    }
}

#[test]
fn a_block_is_cut_only_where_the_result_changes() {
    // Jitter held 4 frames: a block of 8 frames gives two runs of 4.
    let doc = big(8, vec![(layer(vec![jitter(4)]), vec![8])]);
    let before = looks(&doc);
    let mut s = Session::new(doc);
    s.apply_effect(0).unwrap();
    assert_eq!(blocks(s.doc(), 0), [4, 4]);
    assert_eq!(looks(s.doc()), before);
    // Scatter at a fixed Amount shows the same grid on every frame: the block stays whole.
    let doc = big(8, vec![(layer(vec![scatter_fixed()]), vec![8])]);
    let before = looks(&doc);
    let mut s = Session::new(doc.clone());
    s.apply_effect(0).unwrap();
    assert_eq!(blocks(s.doc(), 0), [8]);
    assert_ne!(s.doc().cel(0, 0), doc.cel(0, 0));
    assert_eq!(looks(s.doc()), before);
}

#[test]
fn a_motion_that_moves_nothing_writes_nothing() {
    let doc = big(4, vec![(layer(vec![wave_still()]), vec![4])]);
    let mut s = Session::new(doc.clone());
    s.apply_effect(0).unwrap();
    assert_eq!(cels_of(s.doc(), 0), cels_of(&doc, 0));
    assert!(s.doc().layers()[0].motion.effects.is_empty());
}

#[test]
fn a_cell_gone_from_the_grid_is_gone_after_apply_and_back_after_undo() {
    // A scatter far enough to throw cells out of the 12 x 6 grid.
    let far = number(
        Effect::Scatter,
        &[(at::scatter::AMOUNT, 100), (at::scatter::DISTANCE, 40)],
    );
    let doc = big(3, vec![(layer(vec![far]), vec![3])]);
    let before = looks(&doc);
    let count = |g: &Grid| g.cells().iter().filter(|c| c.ink.is_some()).count();
    let drawn = count(doc.cel(0, 0).unwrap());
    let mut s = Session::new(doc.clone());
    s.apply_effect(0).unwrap();
    let kept = count(s.doc().cel(0, 0).unwrap());
    assert!(kept < drawn, "{kept} of {drawn}: some cells left the grid");
    assert_eq!(looks(s.doc()), before);
    s.undo();
    assert_eq!(count(s.doc().cel(0, 0).unwrap()), drawn);
}

#[test]
fn undo_and_redo_of_an_apply_leave_no_stale_render() {
    for (name, effect) in motion_effects(6) {
        let doc = big(6, vec![(layer(vec![effect]), vec![3, 3])]);
        let before = looks(&doc);
        let mut s = Session::new(doc);
        s.apply_effect(0).unwrap();
        let after = looks(s.doc());
        assert_eq!(after, before, "{name}");
        s.undo();
        assert_eq!(looks(s.doc()), before, "{name}: after undo");
        s.redo();
        assert_eq!(looks(s.doc()), after, "{name}: after redo");
        assert!(s.doc().layers()[0].motion.effects.is_empty(), "{name}");
    }
}

#[test]
fn the_refusals_of_r5b_hold_for_motion_effects() {
    let mut off = wave();
    off.on = false;
    let s = Session::new(big(2, vec![(layer(vec![off]), vec![2])]));
    assert_eq!(s.apply_effect_refusal(0), Some(Refused::ApplyEffectOff));

    let s = Session::new(big(2, vec![(layer(vec![wave(), jitter(1)]), vec![2])]));
    assert_eq!(
        s.apply_effect_refusal(1),
        Some(Refused::ApplyEffectNotFirst)
    );

    let mut locked = layer(vec![wave()]);
    locked.locked = true;
    let s = Session::new(big(2, vec![(locked, vec![2])]));
    assert_eq!(s.apply_effect_refusal(0), Some(Refused::ApplyLayerLocked));

    let doc = big(
        2,
        vec![
            (deep(1, vec![jitter(1)]), vec![2]),
            (group(0, vec![wave()]), vec![2]),
        ],
    );
    let mut s = Session::new(doc);
    s.set_layer(1);
    assert_eq!(
        s.apply_effect_refusal(0),
        Some(Refused::ApplyGroupHasEffects)
    );
}
