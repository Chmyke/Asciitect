//! Wave, Jitter and Scatter: the pure functions that move the cells of a grid (R5c).

use asciitect_core::density::bayer;
use asciitect_core::effects::{Effect, Param, ParamValue, Settings, at, moved, stays, trailed};
use asciitect_core::noise::{draw, scaled};
use asciitect_core::{Cell, ColorId, GlyphId, Grid, Ink, LiveEffect};

/// A grid from rows of one character per cell, `.` for an empty cell.
fn grid(rows: &[&str]) -> Grid {
    let cols = rows[0].chars().count() as u32;
    let mut g = Grid::new(cols, rows.len() as u32);
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch != '.' {
                g.set(x as i32, y as i32, letter(ch));
            }
        }
    }
    g
}

fn letter(ch: char) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId(ch as u32),
            fg: ColorId(1),
        }),
        bg: None,
    }
}

fn rows(g: &Grid) -> Vec<String> {
    (0..g.rows() as i32)
        .map(|y| {
            (0..g.cols() as i32)
                .map(|x| match g.get(x, y).unwrap().ink {
                    Some(ink) => char::from_u32(ink.glyph.0).unwrap(),
                    None => '.',
                })
                .collect()
        })
        .collect()
}

fn settings(effect: Effect, values: &[(usize, i32)]) -> Settings {
    let mut s = LiveEffect::new(effect).settings_at(0);
    for &(index, value) in values {
        let value = match effect.decl().params[index] {
            Param::Choice { .. } => ParamValue::Choice(value as u8),
            _ => ParamValue::Number(value),
        };
        assert!(s.set(index, value), "setting {index} = {value:?}");
    }
    s
}

fn wave(amplitude: i32, wavelength: i32, columns: bool, travel: i64, g: &Grid) -> Grid {
    let s = settings(
        Effect::Wave,
        &[
            (at::wave::AMPLITUDE, amplitude),
            (at::wave::WAVELENGTH, wavelength),
            (at::wave::DIRECTION, i32::from(columns)),
        ],
    );
    moved(Effect::Wave, &s, 0, travel, g)
}

/// The position of the only cell of `g`.
fn lone(g: &Grid) -> (i32, i32) {
    let found: Vec<_> = (0..g.rows() as i32)
        .flat_map(|y| (0..g.cols() as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| !g.get(x, y).unwrap().is_empty())
        .collect();
    assert_eq!(found.len(), 1, "one cell expected");
    found[0]
}

fn single(cols: u32, rows: u32, at: (i32, i32)) -> Grid {
    let mut g = Grid::new(cols, rows);
    g.set(at.0, at.1, letter('x'));
    g
}

fn shift(from: (i32, i32), g: &Grid) -> (i32, i32) {
    let to = lone(g);
    (to.0 - from.0, to.1 - from.1)
}

#[test]
fn a_wave_slides_each_row_by_its_sine() {
    let g = grid(&["..ab..", "..ab..", "..ab..", "..ab.."]);
    assert_eq!(
        rows(&wave(2, 4, false, 0, &g)),
        ["..ab..", "....ab", "..ab..", "ab...."]
    );
}

#[test]
fn a_wave_travels_towards_growing_rows() {
    let g = grid(&["..ab..", "..ab..", "..ab..", "..ab.."]);
    assert_eq!(
        rows(&wave(2, 4, false, 100, &g)),
        ["ab....", "..ab..", "....ab", "..ab.."]
    );
}

#[test]
fn a_wave_by_columns_slides_columns() {
    let g = grid(&["....", "....", "aaaa", "bbbb", "....", "...."]);
    assert_eq!(
        rows(&wave(2, 4, true, 0, &g)),
        ["...a", "...b", "a.a.", "b.b.", ".a..", ".b.."]
    );
}

#[test]
fn a_cell_pushed_out_of_the_grid_is_gone_and_nothing_wraps() {
    let g = grid(&["....ab", "....ab", "....ab", "....ab"]);
    // Row 1 is pushed by +2: both cells leave on the right and none comes back on the left.
    assert_eq!(
        rows(&wave(2, 4, false, 0, &g)),
        ["....ab", "......", "....ab", "..ab.."]
    );
}

#[test]
fn zero_amplitude_or_amount_leaves_the_grid_as_it_is() {
    let g = grid(&["a.b", ".c.", "d.e"]);
    let cases = [
        (
            Effect::Wave,
            settings(Effect::Wave, &[(at::wave::AMPLITUDE, 0)]),
        ),
        (
            Effect::Jitter,
            settings(Effect::Jitter, &[(at::jitter::AMOUNT, 0)]),
        ),
        (
            Effect::Scatter,
            settings(Effect::Scatter, &[(at::scatter::AMOUNT, 0)]),
        ),
    ];
    for (effect, s) in cases {
        assert!(stays(effect, &s), "{effect:?}");
        assert_eq!(moved(effect, &s, 7, 123, &g), g, "{effect:?}");
    }
    assert!(!stays(Effect::Wave, &settings(Effect::Wave, &[])));
    assert!(!stays(Effect::Trails, &settings(Effect::Trails, &[])));
    // Any other effect is a copy.
    let hue = settings(Effect::Hue, &[]);
    assert_eq!(moved(Effect::Hue, &hue, 0, 0, &g), g);
}

fn jitter(unit: i32, amount: i32, hold: i32, frame: usize, g: &Grid) -> Grid {
    let s = settings(
        Effect::Jitter,
        &[
            (at::jitter::UNIT, unit),
            (at::jitter::AMOUNT, amount),
            (at::jitter::HOLD, hold),
        ],
    );
    moved(Effect::Jitter, &s, frame, 0, g)
}

#[test]
fn a_jitter_holds_its_draw_for_hold_frames_and_stays_within_amount() {
    let origin = (8, 8);
    let g = single(17, 17, origin);
    let shifts: Vec<_> = (0..40)
        .map(|f| shift(origin, &jitter(0, 3, 4, f, &g)))
        .collect();
    for block in shifts.chunks(4) {
        assert!(block.iter().all(|s| *s == block[0]), "{block:?}");
    }
    assert!(
        shifts
            .iter()
            .all(|&(dx, dy)| dx.abs() <= 3 && dy.abs() <= 3)
    );
    let mut distinct = shifts.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert!(distinct.len() >= 2, "{distinct:?}");
}

#[test]
fn a_jitter_by_rows_never_moves_a_cell_up_or_down() {
    let origin = (8, 8);
    let g = single(17, 17, origin);
    let mut moved_sideways = false;
    for f in 0..60 {
        let (dx, dy) = shift(origin, &jitter(1, 6, 1, f, &g));
        assert_eq!(dy, 0);
        moved_sideways |= dx != 0;
    }
    assert!(moved_sideways);
}

#[test]
fn a_jitter_scales_a_held_draw_with_the_amount() {
    let origin = (20, 20);
    let g = single(41, 41, origin);
    for f in 0..30 {
        let (a2x, a2y) = shift(origin, &jitter(0, 2, 1, f, &g));
        let (a4x, a4y) = shift(origin, &jitter(0, 4, 1, f, &g));
        assert!(
            (a4x - 2 * a2x).abs() <= 1 && (a4y - 2 * a2y).abs() <= 1,
            "{f}"
        );
    }
}

fn scatter(amount: i32, distance: i32, direction: i32, seed: i32, g: &Grid) -> Grid {
    let s = settings(
        Effect::Scatter,
        &[
            (at::scatter::AMOUNT, amount),
            (at::scatter::DISTANCE, distance),
            (at::scatter::DIRECTION, direction),
            (at::scatter::SEED, seed),
        ],
    );
    moved(Effect::Scatter, &s, 0, 0, g)
}

/// The draw channels of Scatter, apart from Jitter's 0 and 1 (spec, "Tirage").
const SCATTER_X: u8 = 2;
const SCATTER_Y: u8 = 3;

#[test]
fn jitter_and_scatter_with_one_seed_do_not_push_cells_the_same_way() {
    // WHY: Jitter Cells at step 0 and Scatter All draw at the same positions; on the same
    // channels, Amount 3 and Distance 3 at 100 % would give the very same shifts.
    let n = 8;
    let mut full = Grid::new(n, n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            full.set(x, y, letter(char::from(b'a' + ((y * 8 + x) % 26) as u8)));
        }
    }
    for seed in [0, 7, 999] {
        let jittered = jitter_seeded(2, 3, 1, seed, 0, &full);
        let scattered = scatter(100, 3, 0, seed, &full);
        assert_ne!(rows(&jittered), rows(&scattered), "seed {seed}");
    }
}

#[test]
fn a_scatter_moves_each_cell_along_a_straight_line() {
    let origin = (30, 30);
    let g = single(61, 61, origin);
    let fx = i64::from(draw(0, origin.0, origin.1, 0, SCATTER_X));
    let fy = i64::from(draw(0, origin.0, origin.1, 0, SCATTER_Y));
    let mut previous: (i32, i32) = (0, 0);
    for amount in [0, 25, 50, 75, 100] {
        let a = i64::from(amount);
        let expected = (scaled(fx * 20 * a, 100_000), scaled(fy * 20 * a, 100_000));
        let got = shift(origin, &scatter(amount, 20, 0, 0, &g));
        assert_eq!(got, expected, "amount {amount}");
        // Never steps back: each axis keeps its sign and only grows in size.
        assert!(got.0.abs() >= previous.0.abs() && got.1.abs() >= previous.1.abs());
        assert!(got.0 * previous.0 >= 0 && got.1 * previous.1 >= 0);
        previous = got;
    }
    assert_ne!(previous, (0, 0));
}

#[test]
fn a_scatter_up_keeps_the_column_and_never_goes_down() {
    let mut g = Grid::new(20, 20);
    for x in 0..20 {
        g.set(x, 19, letter('x'));
    }
    let out = scatter(100, 12, 1, 5, &g);
    let mut found = 0;
    for x in 0..20 {
        let ys: Vec<_> = (0..20)
            .filter(|&y| !out.get(x, y).unwrap().is_empty())
            .collect();
        assert!(ys.len() <= 1);
        if let Some(&y) = ys.first() {
            found += 1;
            // From about 0 to 12 cells up (the thousandths 1 to 1000 of 12, rounded).
            assert!((7..=19).contains(&y), "column {x} row {y}");
        }
    }
    assert_eq!(found, 20);
}

#[test]
fn of_two_cells_landing_on_one_the_lower_then_righter_origin_wins() {
    let n = 8;
    let mut full = Grid::new(n, n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let glyph = GlyphId((y * n as i32 + x + 1) as u32);
            full.set(
                x,
                y,
                Cell {
                    ink: Some(Ink {
                        glyph,
                        fg: ColorId(0),
                    }),
                    bg: None,
                },
            );
        }
    }
    let (amount, distance) = (100, 3);
    let mut collisions = 0;
    for seed in 0..1000 {
        let out = scatter(amount, distance, 0, seed, &full);
        // Destinations recomputed from the draws, in scan order.
        let mut winner = std::collections::HashMap::new();
        let mut landed = std::collections::HashMap::new();
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                let fx = i64::from(draw(seed as u32, x, y, 0, SCATTER_X));
                let fy = i64::from(draw(seed as u32, x, y, 0, SCATTER_Y));
                let dest = (
                    x + scaled(fx * i64::from(distance) * i64::from(amount), 100_000),
                    y + scaled(fy * i64::from(distance) * i64::from(amount), 100_000),
                );
                *landed.entry(dest).or_insert(0) += 1;
                winner.insert(dest, (x, y));
            }
        }
        for (dest, count) in &landed {
            if !full.in_bounds(dest.0, dest.1) {
                continue;
            }
            let (wx, wy) = winner[dest];
            assert_eq!(
                out.get(dest.0, dest.1),
                full.get(wx, wy),
                "seed {seed} destination {dest:?}"
            );
            if *count > 1 {
                collisions += 1;
            }
        }
        // Every in-bounds cell no origin reached is empty.
        for y in 0..n as i32 {
            for x in 0..n as i32 {
                if !landed.contains_key(&(x, y)) {
                    assert!(
                        out.get(x, y).unwrap().is_empty(),
                        "seed {seed} cell {x},{y}"
                    );
                }
            }
        }
        if collisions > 0 && seed > 50 {
            break;
        }
    }
    assert!(collisions > 0, "no collision found");
}

#[test]
fn a_cell_keeps_its_glyph_colour_and_background_together() {
    let cell = Cell {
        ink: Some(Ink {
            glyph: GlyphId(65),
            fg: ColorId(3),
        }),
        bg: Some(ColorId(4)),
    };
    let bg_only = Cell {
        ink: None,
        bg: Some(ColorId(2)),
    };
    let mut g = Grid::new(9, 4);
    g.set(2, 0, cell);
    g.set(2, 1, bg_only);
    let out = wave(2, 4, false, 0, &g);
    // Row 0 stays, row 1 (offset +2) carries its background-only cell.
    assert_eq!(out.get(2, 0), Some(cell));
    assert_eq!(out.get(4, 1), Some(bg_only));
    assert_eq!(out.cells().iter().filter(|c| !c.is_empty()).count(), 2);
}

#[test]
fn tiny_and_empty_grids_come_out_the_same_size() {
    for (cols, rows_) in [(1, 1), (1, 5), (5, 1), (6, 4)] {
        let mut full = Grid::new(cols, rows_);
        for y in 0..rows_ as i32 {
            for x in 0..cols as i32 {
                full.set(x, y, letter('q'));
            }
        }
        for g in [Grid::new(cols, rows_), full] {
            let outs = [
                wave(8, 2, false, 37, &g),
                wave(8, 2, true, -37, &g),
                jitter(2, 8, 1, 5, &g),
                scatter(100, 64, 0, 3, &g),
                scatter(100, 64, 4, 3, &g),
            ];
            for out in outs {
                assert_eq!((out.cols(), out.rows()), (cols, rows_));
            }
        }
    }
}

#[test]
fn far_frames_and_extreme_speeds_do_not_overflow() {
    let mut g = Grid::new(200, 100);
    for y in 0..100 {
        for x in 0..200 {
            g.set(x, y, letter('z'));
        }
    }
    for wavelength in [2, 200] {
        for travel in [400 * 999, -400 * 999] {
            for columns in [false, true] {
                let out = wave(16, wavelength, columns, travel, &g);
                assert_eq!((out.cols(), out.rows()), (200, 100));
            }
        }
    }
    for unit in 0..3 {
        let out = jitter(unit, 8, 1, 999, &g);
        assert_eq!((out.cols(), out.rows()), (200, 100));
    }
    for direction in 0..5 {
        let out = scatter(100, 64, direction, 999, &g);
        assert_eq!((out.cols(), out.rows()), (200, 100));
    }
}

#[test]
fn travel_sums_the_speed_of_the_frames_before() {
    let mut wave = LiveEffect::new(Effect::Wave);
    assert!(wave.set(at::wave::SPEED, Some(0), ParamValue::Number(0)));
    assert!(wave.set(at::wave::SPEED, Some(10), ParamValue::Number(100)));
    let value = |f| match wave.value_at(at::wave::SPEED, f) {
        ParamValue::Number(n) => i64::from(n),
        other => panic!("{other:?}"),
    };
    assert_eq!(wave.travel(0), 0);
    assert_eq!(wave.travel(3), value(0) + value(1) + value(2));
    assert_eq!(wave.travel(3), 30);
    assert_eq!(LiveEffect::new(Effect::Jitter).travel(9), 0);
}

#[test]
fn the_moved_grids_are_frozen() {
    let g = grid(&[
        "abcdefgh", "ijklmnop", "qrstuvwx", "yzABCDEF", "GHIJKLMN", "OPQRSTUV",
    ]);
    let w = settings(
        Effect::Wave,
        &[(at::wave::AMPLITUDE, 3), (at::wave::WAVELENGTH, 5)],
    );
    let j = settings(
        Effect::Jitter,
        &[
            (at::jitter::UNIT, 2),
            (at::jitter::AMOUNT, 2),
            (at::jitter::SEED, 7),
        ],
    );
    let s = settings(
        Effect::Scatter,
        &[
            (at::scatter::AMOUNT, 60),
            (at::scatter::DISTANCE, 6),
            (at::scatter::SEED, 7),
        ],
    );
    assert_eq!(rows(&moved(Effect::Wave, &w, 3, 250, &g)), GOLDEN_WAVE);
    assert_eq!(rows(&moved(Effect::Jitter, &j, 5, 0, &g)), GOLDEN_JITTER);
    assert_eq!(rows(&moved(Effect::Scatter, &s, 0, 0, &g)), GOLDEN_SCATTER);
}

const GOLDEN_WAVE: [&str; 6] = [
    "abcdefgh", "lmnop...", "stuvwx..", "..yzABCD", "...GHIJK", "OPQRSTUV",
];
const GOLDEN_JITTER: [&str; 6] = [
    "..i.kf..", "..z..gvn", "sA..tB.x", "j.IJ..mD", ".H.RLUVF", "...S....",
];
// Recaptured once at the final review, when Scatter moved to draw channels 2 and 3 (before
// any release); frozen from then on.
const GOLDEN_SCATTER: [&str; 6] = [
    "..E.jue.", ".ac.l.J.", ".sbM..p.", "....P.h.", ".OG.R..x", "........",
];

/// Expected scatter offset on the chosen axis for the draw `f`, recomputed from the rule.
fn directed(f: i64, sign: i64, distance: i64, amount: i64) -> i32 {
    let m = 1 + f.abs() * 999 / 1000;
    (sign as i32) * scaled(m * distance * amount, 100_000)
}

#[test]
fn scatter_directions_use_one_stretched_fraction_on_their_own_axis() {
    let (distance, amount) = (64_i64, 100_i64);
    // 1 Up, 2 Down, 3 Left, 4 Right.
    for dir in 1..=4 {
        let sign: i64 = if dir == 1 || dir == 3 { -1 } else { 1 };
        let vertical = dir <= 2;
        let pick = |seed: u32, origin: (i32, i32)| {
            let fx = i64::from(draw(seed, origin.0, origin.1, 0, SCATTER_X));
            let fy = i64::from(draw(seed, origin.0, origin.1, 0, SCATTER_Y));
            if vertical { (fy, fx) } else { (fx, fy) }
        };
        // A seed and a cell where a swap of the two draws would give another offset (a flipped
        // sign does since the offset is not 0). NOTE: for f != 0 the stretch m = 1 + |f| * 999 / 1000
        // is exactly |f| in integer arithmetic, so "m != |f|" cannot be told apart in the output.
        let (seed, origin) = (0..1000_u32)
            .flat_map(|seed| (60..80).map(move |x| (seed, (x, 70))))
            .find(|&(seed, origin)| {
                let (f, other) = pick(seed, origin);
                let good = directed(f, sign, distance, amount);
                good != directed(other, sign, distance, amount) && good != 0
            })
            .expect("a discriminating seed");
        let g = single(141, 141, origin);
        let (f, _) = pick(seed, origin);
        let good = directed(f, sign, distance, amount);
        let out = scatter(100, 64, dir, seed as i32, &g);
        let expected = if vertical {
            (origin.0, origin.1 + good)
        } else {
            (origin.0 + good, origin.1)
        };
        assert_eq!(lone(&out), expected, "direction {dir} seed {seed}");
    }
}

fn jitter_seeded(unit: i32, amount: i32, hold: i32, seed: i32, frame: usize, g: &Grid) -> Grid {
    let s = settings(
        Effect::Jitter,
        &[
            (at::jitter::UNIT, unit),
            (at::jitter::AMOUNT, amount),
            (at::jitter::HOLD, hold),
            (at::jitter::SEED, seed),
        ],
    );
    moved(Effect::Jitter, &s, frame, 0, g)
}

/// The cells of `g` as a sorted list of positions.
fn positions(g: &Grid) -> Vec<(i32, i32)> {
    let mut v: Vec<_> = (0..g.rows() as i32)
        .flat_map(|y| (0..g.cols() as i32).map(move |x| (x, y)))
        .filter(|&(x, y)| !g.get(x, y).unwrap().is_empty())
        .collect();
    v.sort_unstable();
    v
}

/// `(dx, dy)` of a jitter drawn at (`px`, `py`), recomputed from the rule.
fn drawn(seed: u32, px: i32, py: i32, step: u32, amount: i64, vertical: bool) -> (i32, i32) {
    let dx = scaled(i64::from(draw(seed, px, py, step, 0)) * amount, 1000);
    let dy = if vertical {
        scaled(i64::from(draw(seed, px, py, step, 1)) * amount, 1000)
    } else {
        0
    };
    (dx, dy)
}

#[test]
fn a_jitter_draws_at_the_position_of_its_unit() {
    let (amount, hold, frame) = (8_i64, 3, 7);
    let step = 2; // 7 / 3
    let a = (10, 25);
    let b = (30, 25);
    let c = (20, 29);
    let mut g = Grid::new(60, 60);
    for p in [a, b, c] {
        g.set(p.0, p.1, letter('x'));
    }
    let at = |p: (i32, i32), d: (i32, i32)| (p.0 + d.0, p.1 + d.1);
    // A seed where the draws of (0,0), (0,25) and (0,29) differ and give a real shift.
    let seed = (0..1000_u32)
        .find(|&s| {
            let l = drawn(s, 0, 0, step, amount, true);
            let r5 = drawn(s, 0, 25, step, amount, false);
            let r9 = drawn(s, 0, 29, step, amount, false);
            l != (0, 0) && l.0 != l.1 && r5.0 != 0 && r5.0 != r9.0
        })
        .unwrap();
    let s = seed as i32;

    // Layer: every cell moves by the draw at (0, 0).
    let l = drawn(seed, 0, 0, step, amount, true);
    let out = jitter_seeded(0, 8, hold, s, frame, &g);
    let mut want: Vec<_> = [a, b, c].iter().map(|&p| at(p, l)).collect();
    want.sort_unstable();
    assert_eq!(positions(&out), want, "layer");

    // Rows: a row moves together by the draw at (0, y), never vertically.
    let r5 = drawn(seed, 0, 25, step, amount, false);
    let r9 = drawn(seed, 0, 29, step, amount, false);
    let out = jitter_seeded(1, 8, hold, s, frame, &g);
    let mut want = vec![at(a, r5), at(b, r5), at(c, r9)];
    want.sort_unstable();
    assert_eq!(positions(&out), want, "rows");

    // Cells: each by its own (x, y).
    let out = jitter_seeded(2, 8, hold, s, frame, &g);
    let mut want: Vec<_> = [a, b, c]
        .iter()
        .map(|&p| at(p, drawn(seed, p.0, p.1, step, amount, true)))
        .collect();
    want.sort_unstable();
    assert_eq!(positions(&out), want, "cells");
}

#[test]
fn a_jitter_rounds_once_on_the_whole_product() {
    let origin = (20, 20);
    let g = single(41, 41, origin);
    // A seed where rounding the draw first, then multiplying, would give another dx.
    let seed = (0..1000_u32)
        .find(|&s| {
            let f = i64::from(draw(s, 0, 0, 0, 0));
            scaled(f * 8, 1000) != scaled(f, 1000) * 8 && f.abs() > 150 && f.abs() < 850
        })
        .expect("a seed where the roundings differ");
    let f0 = i64::from(draw(seed, 0, 0, 0, 0));
    let f1 = i64::from(draw(seed, 0, 0, 0, 1));
    let got = shift(origin, &jitter_seeded(0, 8, 1, seed as i32, 0, &g));
    assert_eq!(got, (scaled(f0 * 8, 1000), scaled(f1 * 8, 1000)));
    assert_ne!(got.0, scaled(f0, 1000) * 8);
}

#[test]
fn empty_cells_never_move_nor_overwrite() {
    let n = 8;
    let mut g = Grid::new(n, n);
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            if (x + y) % 2 == 0 {
                g.set(x, y, letter(char::from(b'a' + ((y * 8 + x) % 26) as u8)));
            }
        }
    }
    // Distance 3, Amount 100: reach is 3 cells.
    let dest = |seed: u32, x: i32, y: i32| {
        (
            x + scaled(i64::from(draw(seed, x, y, 0, SCATTER_X)) * 300, 100_000),
            y + scaled(i64::from(draw(seed, x, y, 0, SCATTER_Y)) * 300, 100_000),
        )
    };
    let all: Vec<(i32, i32)> = (0..n as i32)
        .flat_map(|y| (0..n as i32).map(move |x| (x, y)))
        .collect();
    let mut proved_no_clear = false;
    for seed in 0..1000_u32 {
        // The model: only filled origins write, in scan order.
        let mut model = Grid::new(n, n);
        let mut filled = Vec::new();
        for &(x, y) in &all {
            let c = g.get(x, y).unwrap();
            if !c.is_empty() {
                let d = dest(seed, x, y);
                filled.push((d, (x, y)));
                model.set(d.0, d.1, c);
            }
        }
        assert_eq!(scatter(100, 3, 0, seed as i32, &g), model, "seed {seed}");
        // An empty origin, later in scan order than a filled one, aimed at its landing.
        proved_no_clear |= filled.iter().any(|&(d, (fx, fy))| {
            all.iter().any(|&(x, y)| {
                g.get(x, y).unwrap().is_empty() && (y, x) > (fy, fx) && dest(seed, x, y) == d
            })
        });
    }
    assert!(
        proved_no_clear,
        "no seed aimed an empty origin at a filled landing"
    );
}

#[test]
fn a_wave_phase_floors_a_negative_path() {
    // Row 0, travel 10, Wavelength 4: phase = floor(-2560 / 400) = -7, i.e. 249 (a truncating
    // division would give -6, i.e. 250). Offset = round(16 * sine(249) / 1024) = round(-2.73)
    // = -3 (truncation would give -2).
    let g = single(41, 1, (20, 0));
    assert_eq!(lone(&wave(16, 4, false, 10, &g)), (17, 0));
}

// ---- Trails ----

fn trail_settings(length: i32, thin_out: bool) -> Settings {
    settings(
        Effect::Trails,
        &[
            (at::trails::LENGTH, length),
            (at::trails::FADE, i32::from(thin_out)),
        ],
    )
}

fn solid(length: i32) -> Settings {
    trail_settings(length, false)
}

fn thin(length: i32) -> Settings {
    trail_settings(length, true)
}

#[test]
fn a_trail_shows_earlier_frames_only_where_now_is_empty() {
    let now = grid(&["..c."]);
    let earlier = [grid(&["a..."]), grid(&[".b.."])];
    assert_eq!(rows(&trailed(&now, &earlier, &solid(2))), ["abc."]);
}

#[test]
fn the_nearest_earlier_frame_wins() {
    let now = grid(&["...."]);
    let earlier = [grid(&["a..."]), grid(&["bb.."])];
    assert_eq!(rows(&trailed(&now, &earlier, &solid(2))), ["ab.."]);
}

#[test]
fn a_trail_is_no_longer_than_its_length() {
    let now = grid(&["..."]);
    let earlier = [grid(&["..."]), grid(&["a.."])];
    assert_eq!(rows(&trailed(&now, &earlier, &solid(1))), ["..."]);
    assert_eq!(rows(&trailed(&now, &earlier, &solid(2))), ["a.."]);
}

#[test]
fn nothing_trails_before_the_first_frame() {
    let now = grid(&["a.b", "..."]);
    for length in [1, 8] {
        for s in [solid(length), thin(length)] {
            assert_eq!(trailed(&now, &[], &s), now, "length {length}");
        }
    }
    // Fewer earlier frames than Length: the ones there are used.
    let earlier = [grid(&["...", "c.."])];
    assert_eq!(rows(&trailed(&now, &earlier, &solid(8))), ["a.b", "c.."]);
}

#[test]
fn a_background_only_cell_is_not_empty() {
    let mut now = grid(&["..."]);
    let bg_only = Cell {
        ink: None,
        bg: Some(ColorId(2)),
    };
    now.set(0, 0, bg_only);
    let earlier = [grid(&["aaa"])];
    let out = trailed(&now, &earlier, &solid(1));
    assert_eq!(out.get(0, 0), Some(bg_only), "kept, not replaced");
    assert_eq!(rows(&out), [".aa"]);

    // A background-only cell of an earlier frame can trail.
    let earlier = [now.clone()];
    let out = trailed(&grid(&["..."]), &earlier, &solid(1));
    assert_eq!(out.get(0, 0), Some(bg_only));
}

#[test]
fn a_cell_of_now_is_never_touched() {
    let now = grid(&["ab"]);
    let earlier = [grid(&["cd"])];
    assert_eq!(trailed(&now, &earlier, &solid(1)), now);
}

/// 4 by 4 earlier frames, empty except the one of age `age` (1 is the previous frame), which is
/// full of `x`.
fn only_age(age: usize, count: usize) -> Vec<Grid> {
    (1..=count)
        .map(|k| {
            if k == age {
                grid(&["xxxx"; 4])
            } else {
                Grid::new(4, 4)
            }
        })
        .collect()
}

#[test]
fn thin_out_holes_grow_with_age() {
    assert_eq!(bayer(0, 0), 0);
    assert_eq!(bayer(1, 0), 8);
    assert_eq!(bayer(0, 3), 15);
    let now = Grid::new(4, 4);
    let shows = |age: usize, x: i32, y: i32| {
        !trailed(&now, &only_age(age, 3), &thin(3))
            .get(x, y)
            .unwrap()
            .is_empty()
    };
    for age in 1..=3 {
        assert!(!shows(age, 0, 0), "level 0, age {age}");
        assert!(shows(age, 0, 3), "level 15, age {age}");
    }
    assert!(shows(1, 1, 0) && shows(2, 1, 0), "level 8, ages 1 and 2");
    assert!(!shows(3, 1, 0), "level 8, age 3");
}

#[test]
fn thin_out_follows_the_exact_integer_rule() {
    let now = Grid::new(4, 4);
    for length in 1..=8i32 {
        for age in 1..=length as usize {
            let out = trailed(&now, &only_age(age, length as usize), &thin(length));
            for y in 0..4 {
                for x in 0..4 {
                    let want =
                        bayer(x as u32, y as u32) as u32 * (length as u32 + 1) >= 16 * age as u32;
                    assert_eq!(
                        !out.get(x, y).unwrap().is_empty(),
                        want,
                        "length {length} age {age} cell ({x}, {y})"
                    );
                }
            }
        }
    }
}

#[test]
fn solid_ignores_the_pattern() {
    let now = Grid::new(4, 4);
    let out = trailed(&now, &only_age(3, 3), &solid(3));
    assert_eq!(rows(&out), ["xxxx"; 4]);
}

#[test]
fn a_thinned_cell_does_not_let_an_older_one_through() {
    // Length 8, level 8 at (1, 0): shown up to age 4. Age 5 is the first non-empty, and thinned
    // away; the older frames (also full) must not be looked at instead.
    let now = Grid::new(4, 4);
    let mut earlier = only_age(5, 8);
    earlier[5] = grid(&["yyyy"; 4]);
    earlier[7] = grid(&["zzzz"; 4]);
    let out = trailed(&now, &earlier, &thin(8));
    assert!(out.get(1, 0).unwrap().is_empty());
    // At level 15 age 5 shows: 15 * 9 = 135 >= 80.
    assert_eq!(rows(&out)[3].chars().next(), Some('x'));
}

#[test]
fn degenerate_grids_do_not_panic() {
    for (cols, rws) in [(1, 1), (0, 0), (0, 3), (3, 0)] {
        let now = Grid::new(cols, rws);
        let earlier = [Grid::new(cols, rws), Grid::new(cols, rws)];
        for s in [solid(8), thin(8)] {
            for e in [&earlier[..], &[]] {
                let out = trailed(&now, e, &s);
                assert_eq!((out.cols(), out.rows()), (cols, rws));
            }
        }
    }
    let now = Grid::new(1, 1);
    let mut full = Grid::new(1, 1);
    full.set(0, 0, letter('q'));
    // (0, 0) is level 0: Thin out shows nothing, Solid shows the cell.
    assert!(
        trailed(&now, &[full.clone()], &thin(8))
            .get(0, 0)
            .unwrap()
            .is_empty()
    );
    assert_eq!(trailed(&now, &[full.clone()], &solid(8)), full);
}
