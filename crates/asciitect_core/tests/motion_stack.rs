//! A mixed stack of live effects (R5c): colour effects and motion effects read top to bottom
//! into the grid of a layer, which every reader of a composition shows.

use asciitect_core::effects::{
    Effect, EffectContext, MotionCache, ParamValue, apply_cell, at, moved, shown_builds, trailed,
};
use asciitect_core::{
    Anchor, Cell, CellRect, ColorId, Document, Font, GlyphId, Grid, Group, Ink, LiveEffect,
    Palette, Property, Rgb, Session, Value,
};

const LETTERS: &str = "ABCDEFGH";

fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    for ch in LETTERS.chars() {
        font.insert(GlyphId(ch as u32), Some(ch), vec![true])
            .unwrap();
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

fn letter(ch: char, fg: u32) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId(ch as u32),
            fg: ColorId(fg % 6),
        }),
        bg: None,
    }
}

/// A document of `cols` by `rows` cells and `frames` frames, the six colours, the letters.
fn doc(cols: u32, rows: u32, frames: usize) -> Document {
    let mut doc = Document::new(cols, rows, font()).unwrap();
    doc.palette = palette();
    for _ in 1..frames {
        doc.add_frame(100);
    }
    doc
}

/// Fills layer `layer` in every frame with a pattern that changes from frame to frame.
fn pattern(doc: &mut Document, layer: usize, seed: usize) {
    let (cols, rows) = (doc.cols() as i32, doc.rows() as i32);
    for frame in 0..doc.frames().len() {
        let grid = doc.cel_mut(layer, frame).unwrap();
        for y in 0..rows {
            for x in 0..cols {
                let n = (x * 7 + y * 3 + frame as i32 * 5 + seed as i32) as usize;
                if !n.is_multiple_of(3) {
                    let ch = LETTERS.as_bytes()[n % LETTERS.len()] as char;
                    grid.set(x, y, letter(ch, (n % 6) as u32));
                }
            }
        }
    }
}

fn put(doc: &mut Document, layer: usize, effects: Vec<LiveEffect>) {
    doc.layer_mut(layer).unwrap().motion.effects = effects;
}

fn number(effect: Effect, values: &[(usize, i32)]) -> LiveEffect {
    let mut live = LiveEffect::new(effect);
    for &(index, value) in values {
        assert!(live.set(index, None, ParamValue::Number(value)), "{index}");
    }
    live
}

fn hue(turn: i32) -> LiveEffect {
    number(Effect::Hue, &[(0, turn)])
}

fn replace_glyph(from: char, to: char) -> LiveEffect {
    let mut live = LiveEffect::new(Effect::ReplaceGlyph);
    assert!(live.set(0, None, ParamValue::Glyph(Some(GlyphId(from as u32)))));
    assert!(live.set(1, None, ParamValue::Glyph(Some(GlyphId(to as u32)))));
    live
}

fn wave(amplitude: i32, wavelength: i32, speed: i32) -> LiveEffect {
    number(
        Effect::Wave,
        &[
            (at::wave::AMPLITUDE, amplitude),
            (at::wave::WAVELENGTH, wavelength),
            (at::wave::SPEED, speed),
        ],
    )
}

fn scatter(amount: i32, distance: i32) -> LiveEffect {
    number(
        Effect::Scatter,
        &[
            (at::scatter::AMOUNT, amount),
            (at::scatter::DISTANCE, distance),
        ],
    )
}

fn jitter(amount: i32) -> LiveEffect {
    // Cells: each cell draws its own move.
    let mut live = number(Effect::Jitter, &[(at::jitter::AMOUNT, amount)]);
    assert!(live.set(at::jitter::UNIT, None, ParamValue::Choice(2)));
    live
}

/// Trails of `length` frames, solid.
fn trails(length: i32) -> LiveEffect {
    let mut live = number(Effect::Trails, &[(at::trails::LENGTH, length)]);
    assert!(live.set(at::trails::FADE, None, ParamValue::Choice(0)));
    live
}

/// Makes layer `group` a group at depth 0, holding the layers given at depth 1.
fn group(doc: &mut Document, group: usize, members: &[usize]) {
    doc.layer_mut(group).unwrap().group = Some(Group { open: true });
    for &member in members {
        doc.layer_mut(member).unwrap().depth = 1;
    }
    doc.validate().unwrap();
}

/// The naive reading of `stack` at `frame` over the cels `cel_at` gives: each effect applied to
/// the whole grid in turn, colour effects cell by cell through `apply_cell`; Trails reading the
/// effects before it at the earlier frames, Trails among them skipped (`skip`).
fn naive(
    stack: &[LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Grid,
    doc: &Document,
    skip: bool,
) -> Grid {
    let mut grid = cel_at(frame);
    for (i, live) in stack.iter().enumerate() {
        if !live.on {
            continue;
        }
        let settings = live.settings_at(frame);
        match live.effect {
            Effect::Trails => {
                if skip {
                    continue;
                }
                let length = match settings.get(at::trails::LENGTH) {
                    Some(ParamValue::Number(n)) => n as usize,
                    _ => 0,
                };
                let earlier: Vec<Grid> = (1..=length.min(frame))
                    .map(|k| naive(&stack[..i], frame - k, cel_at, doc, true))
                    .collect();
                grid = trailed(&grid, &earlier, &settings);
            }
            effect if effect.moves() => {
                grid = moved(effect, &settings, frame, live.travel(frame), &grid);
            }
            effect => {
                let mut out = grid.clone();
                for y in 0..grid.rows() as i32 {
                    for x in 0..grid.cols() as i32 {
                        let ctx = EffectContext {
                            palette: &doc.palette,
                            font: &doc.font,
                            x,
                            y,
                            frame,
                        };
                        let cell = grid.get(x, y).unwrap();
                        out.set(x, y, apply_cell(effect, &settings, cell, &ctx));
                    }
                }
                grid = out;
            }
        }
    }
    grid
}

/// `naive` of layer `layer`'s own stack at `frame`, over its own cels.
fn naive_layer(doc: &Document, layer: usize, frame: usize) -> Grid {
    let stack = doc.layers()[layer].motion.effects.clone();
    naive(
        &stack,
        frame,
        &|f| doc.cel(layer, f).unwrap().clone(),
        doc,
        false,
    )
}

fn positions(grid: &Grid) -> Vec<(i32, i32)> {
    (0..grid.rows() as i32)
        .flat_map(|y| (0..grid.cols() as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| !grid.get(x, y).unwrap().is_empty())
        .collect()
}

fn whole(doc: &Document) -> CellRect {
    CellRect {
        x: 0,
        y: 0,
        w: doc.cols(),
        h: doc.rows(),
    }
}

#[test]
fn a_stack_reads_top_to_bottom_whatever_the_mix() {
    let mut d = doc(10, 6, 4);
    pattern(&mut d, 0, 0);
    put(
        &mut d,
        0,
        vec![
            hue(120),
            wave(2, 4, 100),
            replace_glyph('A', 'B'),
            scatter(60, 3),
        ],
    );
    for frame in 0..4 {
        let flat = d.flatten(frame).unwrap();
        assert_eq!(flat, naive_layer(&d, 0, frame), "frame {frame}");
        assert_ne!(&flat, d.cel(0, frame).unwrap(), "frame {frame} moves");
    }
}

#[test]
fn a_layer_without_a_motion_effect_keeps_the_cell_path() {
    let mut d = doc(6, 3, 2);
    pattern(&mut d, 0, 0);
    put(&mut d, 0, vec![hue(120), replace_glyph('A', 'B')]);
    let before = shown_builds();
    let composition = d.evaluate(1).unwrap();
    assert!(composition.layers[0].moved.is_none());
    assert!(composition.layers[0].effects.is_some());
    d.flatten(1).unwrap();
    assert_eq!(shown_builds(), before);
    assert!(!d.moves(0));
}

#[test]
fn a_motion_effect_switched_off_or_at_zero_is_skipped() {
    let mut d = doc(6, 3, 2);
    pattern(&mut d, 0, 0);
    let mut off = wave(3, 4, 100);
    off.on = false;
    for stack in [
        vec![off],
        vec![wave(0, 4, 100)],
        vec![scatter(0, 5)],
        vec![jitter(0)],
    ] {
        put(&mut d, 0, stack.clone());
        let before = shown_builds();
        for frame in 0..2 {
            let composition = d.evaluate(frame).unwrap();
            assert!(composition.layers[0].moved.is_none(), "{stack:?}");
            assert_eq!(&d.flatten(frame).unwrap(), d.cel(0, frame).unwrap());
        }
        assert_eq!(shown_builds(), before, "{stack:?}");
    }
    // Switched off, the layer does not move; switched on, it does.
    let mut off = wave(3, 4, 100);
    off.on = false;
    put(&mut d, 0, vec![off]);
    assert!(!d.moves(0));
    put(&mut d, 0, vec![wave(3, 4, 100)]);
    assert!(d.moves(0));
}

#[test]
fn a_group_effect_moves_each_of_its_layers_alike() {
    let mut d = doc(10, 4, 1);
    d.add_layer("top");
    d.add_layer("group");
    group(&mut d, 2, &[0, 1]);
    d.cel_mut(0, 0).unwrap().set(3, 1, letter('A', 0));
    d.cel_mut(1, 0).unwrap().set(3, 1, letter('B', 1));
    put(&mut d, 2, vec![wave(2, 4, 0)]);
    assert!(d.moves(0) && d.moves(1));
    let composition = d.evaluate(0).unwrap();
    let landed: Vec<Vec<(i32, i32)>> = composition
        .layers
        .iter()
        .map(|placed| positions(placed.moved.as_deref().expect("moved")))
        .collect();
    assert_eq!(landed.len(), 2);
    assert_eq!(landed[0], landed[1]);
    assert_eq!(landed[0].len(), 1);
    assert_ne!(landed[0][0], (3, 1));
    // The top layer shows there.
    let (x, y) = landed[0][0];
    assert_eq!(d.flatten(0).unwrap().get(x, y), Some(letter('B', 1)));
}

#[test]
fn a_pose_comes_after_the_motion_effects() {
    let mut d = doc(10, 5, 1);
    d.cel_mut(0, 0).unwrap().set(3, 1, letter('A', 0));
    put(&mut d, 0, vec![wave(2, 4, 0)]);
    // The wave in the layer's own grid: row 1 moves.
    let waved = naive_layer(&d, 0, 0);
    let (wx, wy) = positions(&waved)[0];
    assert_ne!((wx, wy), (3, 1));
    assert!(
        d.layer_mut(0)
            .unwrap()
            .motion
            .set(Property::Position, None, Value::Point((0, 1)))
    );
    let flat = d.flatten(0).unwrap();
    assert_eq!(positions(&flat), vec![(wx, wy + 1)]);
    // The pose first would have put the cell on row 2, which this wave does not move.
    let composition = d.evaluate(0).unwrap();
    assert_eq!(
        d.composed_cell(&composition, wx, wy + 1),
        Some(letter('A', 0))
    );
}

#[test]
fn settings_follow_their_keys() {
    let mut d = doc(10, 6, 4);
    pattern(&mut d, 0, 1);
    let mut s = scatter(0, 4);
    assert!(s.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(0)));
    assert!(s.set(at::scatter::AMOUNT, Some(3), ParamValue::Number(100)));
    put(&mut d, 0, vec![s]);
    assert!(d.evaluate(0).unwrap().layers[0].moved.is_none());
    assert_eq!(&d.flatten(0).unwrap(), d.cel(0, 0).unwrap());
    let last = d.flatten(3).unwrap();
    assert_ne!(&last, d.cel(0, 3).unwrap());
    assert_eq!(last, naive_layer(&d, 0, 3));
    assert_eq!(d.flatten(2).unwrap(), naive_layer(&d, 0, 2));
}

#[test]
fn trails_read_the_effects_before_them_at_the_earlier_frames() {
    let mut d = doc(10, 4, 4);
    for frame in 0..4 {
        for y in 0..4 {
            d.cel_mut(0, frame).unwrap().set(4, y, letter('C', 2));
        }
    }
    put(&mut d, 0, vec![wave(2, 4, 100), trails(1)]);
    for frame in 0..4 {
        let flat = d.flatten(frame).unwrap();
        assert_eq!(flat, naive_layer(&d, 0, frame), "frame {frame}");
    }
    // At frame 2 the trail is the waved grid of frame 1, where the frame's own wave left a hole.
    let waved = |frame| {
        naive(
            &[wave(2, 4, 100)],
            frame,
            &|f| d.cel(0, f).unwrap().clone(),
            &d,
            false,
        )
    };
    let (now, before) = (waved(2), waved(1));
    let flat = d.flatten(2).unwrap();
    let trail: Vec<(i32, i32)> = positions(&flat)
        .into_iter()
        .filter(|&(x, y)| now.get(x, y).unwrap().is_empty())
        .collect();
    assert!(!trail.is_empty(), "a trail shows");
    for (x, y) in trail {
        assert_eq!(flat.get(x, y), before.get(x, y));
    }
    // Frame 0 has nothing before it.
    assert_eq!(d.flatten(0).unwrap(), waved(0));
}

#[test]
fn trails_alone_leave_nothing_on_a_stretched_block() {
    let mut d = doc(6, 3, 1);
    pattern(&mut d, 0, 2);
    put(&mut d, 0, vec![trails(4)]);
    let mut session = Session::new(d);
    for _ in 0..3 {
        assert!(session.extend_block(0, 0).unwrap());
    }
    let d = session.doc();
    assert_eq!(d.frames().len(), 4);
    assert_eq!(d.block(0, 3).unwrap().len, 4);
    for frame in 0..4 {
        assert_eq!(&d.flatten(frame).unwrap(), d.cel(0, frame).unwrap());
    }
}

#[test]
fn two_trails_do_not_feed_each_other_in_the_past() {
    let mut d = doc(10, 4, 12);
    for frame in 0..12 {
        d.cel_mut(0, frame)
            .unwrap()
            .set(frame as i32 % 10, frame as i32 % 4, letter('D', 3));
    }
    let stack = vec![wave(1, 4, 100), trails(1), trails(8)];
    put(&mut d, 0, stack.clone());
    let cels = |f: usize| d.cel(0, f).unwrap().clone();
    for frame in 0..12 {
        // The second Trails reads the wave alone at the earlier frames, not the first trails.
        let first = naive(&stack[..2], frame, &cels, &d, false);
        let earlier: Vec<Grid> = (1..=8.min(frame))
            .map(|k| naive(&stack[..1], frame - k, &cels, &d, false))
            .collect();
        let expected = trailed(&first, &earlier, &stack[2].settings_at(frame));
        assert_eq!(d.flatten(frame).unwrap(), expected, "frame {frame}");
    }
    // The cost is bounded: one evaluation now, at most nine per Trails.
    let before = shown_builds();
    d.evaluate(11).unwrap();
    let built = shown_builds() - before;
    // One now, one for the first Trails (Length 1), eight for the second.
    assert_eq!(built, 1 + 1 + 8);
}

#[test]
fn trails_on_a_group_and_on_its_layer_stay_bounded() {
    let mut d = doc(8, 3, 12);
    d.add_layer("group");
    group(&mut d, 1, &[0]);
    for frame in 0..12 {
        d.cel_mut(0, frame)
            .unwrap()
            .set(frame as i32 % 8, 1, letter('E', 4));
    }
    put(&mut d, 0, vec![trails(8)]);
    put(&mut d, 1, vec![jitter(1), trails(8)]);
    let before = shown_builds();
    let flat = d.flatten(11).unwrap();
    let built = shown_builds() - before;
    // One now, eight for the layer's Trails, eight for the group's.
    assert_eq!(built, 1 + 8 + 8);
    let mut stack = d.layers()[0].motion.effects.clone();
    stack.extend(d.layers()[1].motion.effects.clone());
    let expected = naive(&stack, 11, &|f| d.cel(0, f).unwrap().clone(), &d, false);
    assert_eq!(flat, expected);
}

#[test]
fn one_composition_evaluates_a_layer_once() {
    let mut d = doc(40, 20, 3);
    d.add_layer("middle");
    d.add_layer("top");
    for layer in 0..3 {
        pattern(&mut d, layer, layer);
    }
    put(&mut d, 0, vec![wave(2, 6, 50), hue(60)]);
    put(&mut d, 1, vec![hue(90)]);
    put(&mut d, 2, vec![scatter(40, 3), replace_glyph('A', 'B')]);
    let before = shown_builds();
    let composition = d.evaluate(1).unwrap();
    assert_eq!(shown_builds() - before, 2, "one per moving layer");
    let before = shown_builds();
    for y in 0..20 {
        for x in 0..40 {
            d.composed_cell(&composition, x, y).unwrap();
        }
    }
    assert_eq!(
        shown_builds(),
        before,
        "reading the cells evaluates nothing"
    );
    let before = shown_builds();
    d.flatten(1).unwrap();
    assert_eq!(
        shown_builds() - before,
        2,
        "a full merge, once per moving layer"
    );
}

/// Three layers: a bottom one with Scatter and Hue and a background, a posed one in a group whose
/// stack holds a Wave, the group.
fn mixed() -> Document {
    let mut d = doc(12, 6, 3);
    d.add_layer("posed");
    d.add_layer("group");
    group(&mut d, 2, &[1]);
    pattern(&mut d, 0, 0);
    pattern(&mut d, 1, 4);
    for frame in 0..3 {
        d.cel_mut(0, frame).unwrap().set(
            5,
            2,
            Cell {
                ink: None,
                bg: Some(ColorId(3)),
            },
        );
    }
    put(&mut d, 0, vec![scatter(70, 2), hue(150)]);
    put(&mut d, 1, vec![replace_glyph('C', 'H'), jitter(1)]);
    put(&mut d, 2, vec![wave(1, 3, 120)]);
    assert!(
        d.layer_mut(1)
            .unwrap()
            .motion
            .set(Property::Position, None, Value::Point((1, 1)))
    );
    d
}

#[test]
fn every_reader_shows_the_same_cells() {
    let d = mixed();
    for frame in 0..3 {
        let flat = d.flatten(frame).unwrap();
        let composition = d.evaluate(frame).unwrap();
        for y in 0..6 {
            for x in 0..12 {
                assert_eq!(
                    d.composed_cell(&composition, x, y),
                    flat.get(x, y),
                    "({x}, {y}) of frame {frame}"
                );
            }
        }
        assert_eq!(d.flatten_cell(frame, 7, 3), flat.get(7, 3));
        for rect in [
            CellRect {
                x: 0,
                y: 0,
                w: 5,
                h: 4,
            },
            CellRect {
                x: 4,
                y: 2,
                w: 8,
                h: 4,
            },
        ] {
            let part = d.flatten_rect(frame, rect).unwrap();
            for y in 0..rect.h as i32 {
                for x in 0..rect.w as i32 {
                    assert_eq!(
                        part.get(x, y),
                        flat.get(rect.x as i32 + x, rect.y as i32 + y)
                    );
                }
            }
        }
        let strata = d.strata_rect(frame, whole(&d), None).unwrap();
        assert_eq!(strata.len(), 1);
        assert_eq!(strata[0].grid, flat);
        // Solo: the posed layer with its own effects, not its group's, then its pose.
        let solo = d.flatten_rect_only(frame, whole(&d), Some(1)).unwrap();
        let own = naive_layer(&d, 1, frame);
        for y in 0..6 {
            for x in 0..12 {
                let expected = own.get(x - 1, y - 1).unwrap_or(Cell::EMPTY);
                assert_eq!(solo.get(x, y), Some(expected), "solo ({x}, {y})");
            }
        }
        // The stack of the group reaches its layer: the whole drawing is not the solo one.
        let layer_alone = d.placed_still(frame, None, Some(1));
        assert!(
            layer_alone
                .iter()
                .all(|p| p.layer != 1 || p.moved.is_none())
        );
        assert!(
            layer_alone
                .iter()
                .any(|p| p.layer == 0 && p.moved.is_some())
        );
    }
}

#[test]
fn the_render_follows_resize_and_frame_edits() {
    let mut d = doc(8, 4, 4);
    pattern(&mut d, 0, 3);
    let mut s = scatter(0, 3);
    assert!(s.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(10)));
    assert!(s.set(at::scatter::AMOUNT, Some(3), ParamValue::Number(90)));
    put(&mut d, 0, vec![s, trails(3)]);
    let fresh = |d: &Document| {
        for frame in 0..d.frames().len() {
            assert_eq!(
                d.flatten(frame).unwrap(),
                naive_layer(d, 0, frame),
                "frame {frame}"
            );
        }
    };
    fresh(&d);
    let mut session = Session::new(d);
    session.resize_canvas(11, 6, Anchor::CENTER).unwrap();
    assert_eq!(session.doc().cols(), 11);
    fresh(session.doc());
    session.duplicate_frames([1]).unwrap();
    assert_eq!(session.doc().frames().len(), 5);
    fresh(session.doc());
    session.set_frame(0);
    session.delete_frame();
    assert_eq!(session.doc().frames().len(), 4);
    fresh(session.doc());
}

#[test]
fn one_frame_shows_what_the_frame_shows() {
    // An outer group (Replace glyph) holding: a colour-only layer, a layer with Wave then
    // Trails, and a group with Scatter then Hue holding two layers.
    let mut d = doc(10, 5, 4);
    for _ in 0..5 {
        d.add_layer("layer");
    }
    let depths = [1, 1, 2, 2, 1, 0];
    for (layer, depth) in depths.into_iter().enumerate() {
        d.layer_mut(layer).unwrap().depth = depth;
    }
    for g in [4, 5] {
        d.layer_mut(g).unwrap().group = Some(Group { open: true });
    }
    d.validate().unwrap();
    for layer in 0..4 {
        pattern(&mut d, layer, layer);
    }
    for frame in 0..4 {
        for y in 0..5 {
            d.cel_mut(1, frame)
                .unwrap()
                .set(frame as i32 + 2, y, letter('G', 5));
        }
    }
    put(&mut d, 0, vec![hue(90)]);
    put(&mut d, 1, vec![wave(2, 4, 100), trails(2)]);
    let mut s = scatter(0, 3);
    assert!(s.set(at::scatter::AMOUNT, Some(0), ParamValue::Number(20)));
    assert!(s.set(at::scatter::AMOUNT, Some(3), ParamValue::Number(100)));
    put(&mut d, 4, vec![s, hue(200)]);
    put(&mut d, 5, vec![replace_glyph('A', 'B')]);
    for frame in 0..4 {
        assert_eq!(
            d.one_frame(frame).flatten(0),
            d.flatten(frame),
            "frame {frame}"
        );
    }
    for frame in 0..4 {
        let one = d.one_frame(frame);
        // The colour-only stacks stay live; the moving ones are baked into the drawing.
        assert_eq!(one.layers()[0].motion.effects.len(), 1);
        assert_eq!(one.layers()[5].motion.effects.len(), 1);
        for layer in [1, 2, 3, 4] {
            assert!(one.layers()[layer].motion.effects.is_empty(), "{layer}");
        }
    }
}

/// Two layers with Trails over moving effects, as an export reads them frame after frame.
fn trailing() -> Document {
    let mut d = doc(10, 4, 12);
    d.add_layer("top");
    for layer in 0..2 {
        pattern(&mut d, layer, layer);
    }
    put(&mut d, 0, vec![wave(2, 4, 100), scatter(40, 3), trails(8)]);
    put(&mut d, 1, vec![jitter(1), hue(60), trails(3)]);
    d
}

#[test]
fn a_motion_cache_evaluates_each_layer_once_per_frame_in_order() {
    let d = trailing();
    let cache = MotionCache::default();
    let before = shown_builds();
    let cached: Vec<_> = (0..12)
        .map(|frame| {
            d.strata_rect_cached(frame, whole(&d), None, None, &cache)
                .unwrap()
        })
        .collect();
    assert_eq!(
        shown_builds() - before,
        2 * 12,
        "one per moving layer and frame"
    );
    for (frame, strata) in cached.iter().enumerate() {
        assert_eq!(
            *strata,
            d.strata_rect(frame, whole(&d), None).unwrap(),
            "frame {frame}"
        );
    }
    // Only the frames within reach of the last one asked are kept (13 back, read in order):
    // at most fourteen per stack.
    assert!(cache.len() <= 2 * 14, "{}", cache.len());
    // A frame read again (the canvas, then its onion skin) evaluates nothing.
    let before = shown_builds();
    for frame in [11, 10, 11, 4] {
        assert_eq!(
            d.strata_rect_cached(frame, whole(&d), None, None, &cache)
                .unwrap(),
            cached[frame],
            "frame {frame} again"
        );
    }
    assert_eq!(shown_builds() - before, 0, "read again from the cache");
}

#[test]
fn a_motion_cache_read_out_of_order_gives_what_no_cache_gives() {
    let d = trailing();
    let cache = MotionCache::default();
    for frame in [11, 0, 5, 6, 3, 11, 10, 2] {
        assert_eq!(
            d.strata_rect_cached(frame, whole(&d), None, None, &cache)
                .unwrap(),
            d.strata_rect(frame, whole(&d), None).unwrap(),
            "frame {frame}"
        );
    }
}

#[test]
fn a_motion_cache_never_keeps_a_grid_that_holds_a_trail() {
    // The second Trails reads the wave alone at earlier frames, never the first Trails' grid.
    let mut d = doc(10, 4, 12);
    for frame in 0..12 {
        d.cel_mut(0, frame)
            .unwrap()
            .set(frame as i32 % 10, frame as i32 % 4, letter('D', 3));
    }
    put(&mut d, 0, vec![wave(1, 4, 100), trails(1), trails(8)]);
    let cache = MotionCache::default();
    for frame in 0..12 {
        assert_eq!(
            d.strata_rect_cached(frame, whole(&d), None, None, &cache)
                .unwrap(),
            d.strata_rect(frame, whole(&d), None).unwrap(),
            "frame {frame}"
        );
    }
}

#[test]
fn a_motion_cache_reads_the_trails_of_a_group_as_no_cache_does() {
    // Trails on the group: each layer of it reads the group's earlier frames through its own
    // stack (its effects, then the group's), kept apart in the cache.
    let mut d = doc(10, 4, 12);
    d.add_layer("top");
    d.add_layer("group");
    group(&mut d, 2, &[0, 1]);
    for layer in 0..2 {
        pattern(&mut d, layer, layer);
    }
    put(&mut d, 0, vec![scatter(40, 3)]);
    put(&mut d, 2, vec![wave(2, 4, 100), trails(8)]);
    let cache = MotionCache::default();
    let before = shown_builds();
    let cached: Vec<_> = (0..12)
        .map(|frame| {
            d.strata_rect_cached(frame, whole(&d), None, None, &cache)
                .unwrap()
        })
        .collect();
    assert_eq!(
        shown_builds() - before,
        2 * 12,
        "one per layer of the group and frame"
    );
    for (frame, strata) in cached.iter().enumerate() {
        assert_eq!(
            *strata,
            d.strata_rect(frame, whole(&d), None).unwrap(),
            "frame {frame}"
        );
    }
    assert!(cache.len() <= 2 * 14, "{}", cache.len());
}
