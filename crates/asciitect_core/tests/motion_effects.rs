//! Wave, Jitter and Scatter: the pure functions that move the cells of a grid (R5c).

use asciitect_core::effects::{Effect, Param, ParamValue, Settings, at, moved, stays};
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

#[test]
fn a_scatter_moves_each_cell_along_a_straight_line() {
    let origin = (30, 30);
    let g = single(61, 61, origin);
    let fx = i64::from(draw(0, origin.0, origin.1, 0, 0));
    let fy = i64::from(draw(0, origin.0, origin.1, 0, 1));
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
                let fx = i64::from(draw(seed as u32, x, y, 0, 0));
                let fy = i64::from(draw(seed as u32, x, y, 0, 1));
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
const GOLDEN_SCATTER: [&str; 6] = [
    "B.uzp...", "bl.dr.Cg", ".H.E.LTw", "I.DJn...", "..GM.F..", "..y....K",
];
