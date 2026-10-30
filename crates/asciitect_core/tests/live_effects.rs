//! The live effects (R5b): one chain of a layer's effects and its groups', read by every
//! composition before the pose.

use asciitect_core::effects::{Chain, Effect, EffectContext, ParamValue, apply_cell};
use asciitect_core::{
    Cell, CellRect, ColorId, Document, Font, GlyphId, Group, Ink, LiveEffect, Palette, Property,
    Rgb, Value,
};

const HASH: GlyphId = GlyphId(1);
const AT: GlyphId = GlyphId(2);
const DASH: GlyphId = GlyphId(3);
const BAR: GlyphId = GlyphId(4);

const RED: u32 = 0;
const YELLOW: u32 = 1;
const GREEN: u32 = 2;
const BLUE: u32 = 4;

fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    for (id, ch) in [(HASH, '#'), (AT, '@'), (DASH, '-'), (BAR, '|')] {
        font.insert(id, Some(ch), vec![true]).unwrap();
    }
    font
}

fn palette() -> Palette {
    Palette::from_colors(vec![
        Rgb::new(255, 0, 0),
        Rgb::new(255, 255, 0),
        Rgb::new(0, 255, 0),
        Rgb::new(0, 255, 255),
        Rgb::new(0, 0, 255),
        Rgb::new(255, 0, 255),
    ])
}

fn cell(glyph: GlyphId, fg: u32, bg: Option<u32>) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph,
            fg: ColorId(fg),
        }),
        bg: bg.map(ColorId),
    }
}

/// A document of `cols` by 1 cells and `frames` frames, the six colours, the four glyphs.
fn doc(cols: u32, frames: usize) -> Document {
    let mut doc = Document::new(cols, 1, font()).unwrap();
    doc.palette = palette();
    for _ in 1..frames {
        doc.add_frame(100);
    }
    doc
}

fn hue(turn: i32) -> LiveEffect {
    let mut hue = LiveEffect::new(Effect::Hue);
    assert!(hue.set(0, None, ParamValue::Number(turn)));
    hue
}

fn levels() -> LiveEffect {
    let mut levels = LiveEffect::new(Effect::Levels);
    assert!(levels.set(0, None, ParamValue::Number(60)));
    assert!(levels.set(2, None, ParamValue::Number(180)));
    levels
}

fn replace_color(from: u32, to: u32) -> LiveEffect {
    let mut replace = LiveEffect::new(Effect::ReplaceColor);
    assert!(replace.set(0, None, ParamValue::Color(ColorId(from))));
    assert!(replace.set(1, None, ParamValue::Color(ColorId(to))));
    replace
}

fn replace_glyph(from: GlyphId, to: GlyphId) -> LiveEffect {
    let mut replace = LiveEffect::new(Effect::ReplaceGlyph);
    assert!(replace.set(0, None, ParamValue::Glyph(Some(from))));
    assert!(replace.set(1, None, ParamValue::Glyph(Some(to))));
    replace
}

fn put(doc: &mut Document, layer: usize, effects: Vec<LiveEffect>) {
    doc.layer_mut(layer).unwrap().motion.effects = effects;
}

/// Makes layer `group` a group at `depth`.
fn group(doc: &mut Document, group: usize, depth: u8) {
    let layer = doc.layer_mut(group).unwrap();
    layer.group = Some(Group { open: true });
    layer.depth = depth;
}

fn deepen(doc: &mut Document, layer: usize, depth: u8) {
    doc.layer_mut(layer).unwrap().depth = depth;
}

/// Every cell the test palette and font can make, with and without a background.
fn every_cell() -> Vec<Cell> {
    let mut cells = vec![Cell::EMPTY];
    for glyph in [HASH, AT, DASH, BAR] {
        for fg in 0..6 {
            cells.push(cell(glyph, fg, None));
            cells.push(cell(glyph, fg, Some((fg + 2) % 6)));
        }
    }
    for bg in 0..6 {
        cells.push(Cell {
            ink: None,
            bg: Some(ColorId(bg)),
        });
    }
    cells
}

#[test]
fn a_chain_equals_the_effects_one_after_another() {
    let stack = vec![
        hue(120),
        levels(),
        replace_color(GREEN, BLUE),
        replace_glyph(HASH, AT),
    ];
    let mut d = doc(1, 1);
    put(&mut d, 0, stack.clone());
    let chain = d.effects_at(0, 0).expect("a chain");
    let ctx = EffectContext {
        palette: &d.palette,
        font: &d.font,
        x: 0,
        y: 0,
        frame: 0,
    };
    for cell in every_cell() {
        let expected = stack.iter().fold(cell, |cell, live| {
            apply_cell(live.effect, &live.settings_at(0), cell, &ctx)
        });
        assert_eq!(chain.apply(cell), expected, "{cell:?}");
    }
    assert_eq!(
        *chain,
        Chain::of(&stack, 0, &d.palette, &d.font),
        "the same chain from the stack itself"
    );
}

#[test]
fn an_effect_turned_off_is_skipped() {
    let mut d = doc(1, 1);
    let mut off = replace_color(RED, GREEN);
    off.on = false;
    put(&mut d, 0, vec![off.clone()]);
    assert_eq!(d.effects_at(0, 0), None, "nothing on");
    put(&mut d, 0, vec![off, replace_color(RED, BLUE)]);
    let chain = d.effects_at(0, 0).unwrap();
    assert_eq!(chain.apply(cell(HASH, RED, None)), cell(HASH, BLUE, None));
}

#[test]
fn an_empty_cell_and_an_absent_channel_stay() {
    let mut d = doc(1, 1);
    put(&mut d, 0, vec![hue(90), replace_glyph(HASH, AT)]);
    let chain = d.effects_at(0, 0).unwrap();
    assert_eq!(chain.apply(Cell::EMPTY), Cell::EMPTY);
    let ink_only = chain.apply(cell(HASH, RED, None));
    assert!(ink_only.bg.is_none() && ink_only.ink.unwrap().glyph == AT);
    let bg_only = chain.apply(Cell {
        ink: None,
        bg: Some(ColorId(RED)),
    });
    assert!(bg_only.ink.is_none() && bg_only.bg.is_some());
}

#[test]
fn a_removed_colour_or_absent_glyph_changes_nothing() {
    let mut d = doc(1, 1);
    // A colour past the palette of 6, a glyph the font does not hold.
    put(
        &mut d,
        0,
        vec![replace_color(RED, 9), replace_glyph(HASH, GlyphId(99))],
    );
    assert_eq!(d.effects_at(0, 0), None);
    // An id past the palette in a cell is left alone by a chain that does something.
    put(&mut d, 0, vec![hue(90)]);
    let chain = d.effects_at(0, 0).unwrap();
    assert_eq!(chain.apply(cell(HASH, 40, None)), cell(HASH, 40, None));
}

#[test]
fn the_layer_comes_before_its_groups() {
    // Layer 0 in group 1, in group 2.
    let mut d = doc(1, 1);
    d.add_layer("inner");
    d.add_layer("outer");
    deepen(&mut d, 0, 2);
    group(&mut d, 1, 1);
    group(&mut d, 2, 0);
    d.validate().unwrap();
    d.cel_mut(0, 0).unwrap().set(0, 0, cell(HASH, RED, None));
    put(&mut d, 0, vec![replace_color(RED, GREEN)]);
    put(&mut d, 1, vec![replace_color(GREEN, BLUE)]);
    put(&mut d, 2, vec![replace_color(BLUE, YELLOW)]);
    assert_eq!(
        d.flatten(0).unwrap().get(0, 0),
        Some(cell(HASH, YELLOW, None))
    );
    // The stacks the other way round: the layer and the inner group find no blue and no green,
    // the outer group's red to green comes last.
    put(&mut d, 0, vec![replace_color(BLUE, YELLOW)]);
    put(&mut d, 1, vec![replace_color(GREEN, BLUE)]);
    put(&mut d, 2, vec![replace_color(RED, GREEN)]);
    assert_eq!(
        d.flatten(0).unwrap().get(0, 0),
        Some(cell(HASH, GREEN, None))
    );
}

#[test]
fn a_solo_layer_leaves_out_the_groups_that_hold_it() {
    // Layer 0 in group 1, in group 2.
    let mut d = doc(1, 1);
    d.add_layer("inner");
    d.add_layer("outer");
    deepen(&mut d, 0, 2);
    group(&mut d, 1, 1);
    group(&mut d, 2, 0);
    d.cel_mut(0, 0).unwrap().set(0, 0, cell(HASH, RED, None));
    put(&mut d, 0, vec![replace_glyph(HASH, AT)]);
    put(&mut d, 1, vec![replace_color(RED, GREEN)]);
    put(&mut d, 2, vec![replace_color(GREEN, BLUE)]);
    let rect = CellRect {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
    };
    let solo = |only| d.flatten_rect_only(0, rect, Some(only)).unwrap().get(0, 0);
    // The layer alone: its own effect only.
    assert_eq!(solo(0), Some(cell(AT, RED, None)));
    // The inner group in solo: its own effects and the layer's, not the outer group's.
    assert_eq!(solo(1), Some(cell(AT, GREEN, None)));
    assert_eq!(solo(2), Some(cell(AT, BLUE, None)));
    assert_eq!(d.flatten(0).unwrap().get(0, 0), Some(cell(AT, BLUE, None)));
}

#[test]
fn effects_come_before_the_turn() {
    // An odd canvas: a quarter turn keeps its middle cell in place.
    let mut d = Document::new(3, 3, font()).unwrap();
    d.palette = palette();
    d.cel_mut(0, 0).unwrap().set(1, 1, cell(DASH, RED, None));
    put(&mut d, 0, vec![replace_glyph(DASH, BAR)]);
    assert!(
        d.layer_mut(0)
            .unwrap()
            .motion
            .set(Property::Rotation, None, Value::Number(90))
    );
    // `-` becomes `|`, which the quarter turn lays down: `-`.
    assert_eq!(d.flatten(0).unwrap().get(1, 1), Some(cell(DASH, RED, None)));
    assert_eq!(d.flatten_cell(0, 1, 1), Some(cell(DASH, RED, None)));
}

/// Two layers, the top one in a group with a Hue keyed from -180 to 180 over four frames, the
/// bottom one with Replace glyph.
fn animated() -> Document {
    let mut d = doc(6, 4);
    d.add_layer("top");
    d.add_layer("group");
    deepen(&mut d, 1, 1);
    group(&mut d, 2, 0);
    for frame in 0..4 {
        for x in 0..6 {
            d.cel_mut(0, frame)
                .unwrap()
                .set(x, 0, cell(HASH, x as u32 % 6, Some(5)));
        }
        d.cel_mut(1, frame)
            .unwrap()
            .set(frame as i32, 0, cell(AT, frame as u32, None));
    }
    let mut turn = LiveEffect::new(Effect::Hue);
    assert!(turn.set(0, Some(0), ParamValue::Number(-180)));
    assert!(turn.set(0, Some(3), ParamValue::Number(180)));
    put(&mut d, 2, vec![turn]);
    put(&mut d, 0, vec![replace_glyph(HASH, DASH)]);
    d.validate().unwrap();
    d
}

#[test]
fn flatten_cell_equals_flatten() {
    let d = animated();
    for frame in 0..4 {
        let grid = d.flatten(frame).unwrap();
        for x in 0..6 {
            assert_eq!(d.flatten_cell(frame, x, 0), grid.get(x, 0), "{frame} {x}");
        }
    }
    // The effects show: no `#` is left, the top layer's colours turn from frame to frame.
    let first = d.flatten(1).unwrap();
    assert!(
        first
            .cells()
            .iter()
            .all(|c| c.ink.is_none_or(|ink| ink.glyph != HASH))
    );
}

#[test]
fn strata_rect_with_a_faded_layer_carries_its_effects() {
    let mut d = animated();
    // The group at half: the strata split, each with its effects.
    assert!(
        d.layer_mut(2)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(50))
    );
    let rect = CellRect {
        x: 0,
        y: 0,
        w: 6,
        h: 1,
    };
    for frame in 0..4 {
        let strata = d.strata_rect(frame, rect, None).unwrap();
        assert_eq!(strata.len(), 2);
        let bottom = &strata[0].grid;
        assert_eq!(bottom.get(0, 0).unwrap().ink.unwrap().glyph, DASH);
        let top = &strata[1].grid;
        let chain = d.effects_at(1, frame);
        let raw = d.cel(1, frame).unwrap().get(frame as i32, 0).unwrap();
        let shown = chain.map_or(raw, |chain| chain.apply(raw));
        assert_eq!(top.get(frame as i32, 0), Some(shown), "{frame}");
    }
}

#[test]
fn painting_under_effects_dirties_the_cell_only() {
    use asciitect_core::{
        CellChange, CellShape, Dirty, DocumentParts, Frame, Grid, Layer, Mirror, Op, apply,
    };
    // One drawing serving two frames, under a Replace glyph keyed from frame 1 on.
    let mut layer = Layer::new("keyed");
    let mut replace = LiveEffect::new(Effect::ReplaceGlyph);
    assert!(replace.set(0, Some(1), ParamValue::Glyph(Some(HASH))));
    assert!(replace.set(1, Some(1), ParamValue::Glyph(Some(AT))));
    layer.motion.effects.push(replace);
    let mut d = Document::from_parts(DocumentParts {
        cols: 4,
        rows: 2,
        palette: palette(),
        font: font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::default(),
        layers: vec![layer],
        frames: vec![Frame { duration_ms: 100 }; 2],
        cels: vec![Grid::new(4, 2)],
        slots: Some(vec![0, 0]),
        tags: Vec::new(),
    })
    .unwrap();
    assert_eq!(d.block(0, 0).unwrap().len, 2);
    let op = Op::SetCells {
        layer: 0,
        frame: 0,
        changes: vec![CellChange {
            x: 2,
            y: 1,
            cell: cell(HASH, RED, None),
        }],
    };
    let dirty = apply(&mut d, &op).unwrap().dirty;
    assert_eq!(
        dirty,
        Dirty::Cells(CellRect {
            x: 2,
            y: 1,
            w: 1,
            h: 1
        })
    );
    assert_eq!(d.flatten(1).unwrap().get(2, 1), Some(cell(AT, RED, None)));
}
