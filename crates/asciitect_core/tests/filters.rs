//! The filters: their declarations, what each does to a cell, and (in the session) the cells
//! they reach, their preview and the one step they write.

use asciitect_core::effects::{
    Effect, EffectContext, Param, ParamValue, Settings, apply_cell, registry,
};
use asciitect_core::nearest::{from_oklch, oklch};
use asciitect_core::{Cell, ColorId, Font, GlyphId, Ink, Palette, Rgb};

const RED: Rgb = Rgb::new(255, 0, 0);
const YELLOW: Rgb = Rgb::new(255, 255, 0);
const GREEN: Rgb = Rgb::new(0, 255, 0);
const CYAN: Rgb = Rgb::new(0, 255, 255);
const BLUE: Rgb = Rgb::new(0, 0, 255);
const MAGENTA: Rgb = Rgb::new(255, 0, 255);

/// Where a colour filter writes, by the place of its options.
const COLOR: u8 = 0;
const BACKGROUND: u8 = 1;
const BOTH: u8 = 2;

fn font() -> Font {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    font.insert(GlyphId(2), Some('@'), vec![true]).unwrap();
    font
}

fn cell(glyph: u32, fg: u32, bg: Option<u32>) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: GlyphId(glyph),
            fg: ColorId(fg),
        }),
        bg: bg.map(ColorId),
    }
}

fn settings(effect: Effect, values: &[(usize, ParamValue)]) -> Settings {
    let mut settings = effect.decl().defaults();
    for &(index, value) in values {
        assert!(settings.set(index, value), "setting {index} of {effect:?}");
    }
    assert!(effect.decl().validate(&settings));
    settings
}

fn run(effect: Effect, settings: &Settings, palette: &Palette, cell: Cell) -> Cell {
    let font = font();
    let ctx = EffectContext {
        palette,
        font: &font,
        x: 0,
        y: 0,
        frame: 0,
    };
    apply_cell(effect, settings, cell, &ctx)
}

fn six() -> Palette {
    Palette::from_colors(vec![RED, YELLOW, GREEN, CYAN, BLUE, MAGENTA])
}

#[test]
fn every_filter_declares_valid_settings_under_a_unique_id() {
    let decls = registry();
    let ids: Vec<&str> = decls.iter().map(|decl| decl.id).collect();
    assert_eq!(ids, ["hue", "levels", "replace-color", "replace-glyph"]);
    for (decl, effect) in decls.iter().zip(Effect::ALL) {
        assert_eq!(decl.effect, effect);
        assert_eq!(effect.decl().id, decl.id);
        assert_eq!(Effect::from_id(decl.id), Some(effect));
        assert!(!decl.name.to_string().is_empty());
        assert!(!decl.params.is_empty());
        let defaults = decl.defaults();
        assert!(decl.validate(&defaults), "{} defaults", decl.id);
        assert_eq!(defaults.values().len(), decl.params.len());
        for param in decl.params {
            assert!(!param.key().to_string().is_empty(), "{}", decl.id);
            match *param {
                Param::Number {
                    min,
                    max,
                    step,
                    default,
                    ..
                } => {
                    assert!(min < max && step > 0, "{}", decl.id);
                    assert!((min..=max).contains(&default), "{}", decl.id);
                }
                Param::Choice {
                    options, default, ..
                } => {
                    assert!(usize::from(default) < options.len(), "{}", decl.id);
                    assert!(options.iter().all(|o| !o.to_string().is_empty()));
                }
                Param::Color { .. } | Param::Glyph { .. } | Param::Toggle { .. } => {}
            }
        }
    }
    assert_eq!(Effect::from_id("blur"), None);
}

#[test]
fn settings_out_of_their_bounds_are_refused_or_brought_back() {
    let decl = Effect::Hue.decl();
    let mut settings = decl.defaults();
    assert!(!settings.set(0, ParamValue::Number(181)), "past the bound");
    assert!(!settings.set(0, ParamValue::Toggle(true)), "not a number");
    assert!(!settings.set(9, ParamValue::Number(0)), "no such setting");
    assert_eq!(settings, decl.defaults());
    let fitted = decl.fitted(&[
        ParamValue::Number(500),
        ParamValue::Color(ColorId(3)),
        ParamValue::Number(-40),
    ]);
    assert!(decl.validate(&fitted));
    assert_eq!(
        fitted.values(),
        [
            ParamValue::Number(180),
            ParamValue::Number(0),
            ParamValue::Number(-40),
            ParamValue::Choice(BOTH),
        ]
    );
    assert!(!decl.validate(&Effect::Levels.decl().defaults()));
}

#[test]
fn a_hue_of_120_turns_each_colour_of_six_to_another_of_them() {
    let palette = six();
    let turned = settings(Effect::Hue, &[(0, ParamValue::Number(120))]);
    let got: Vec<u32> = (0..6)
        .map(|id| {
            let out = run(Effect::Hue, &turned, &palette, cell(1, id, Some(id)));
            let (fg, bg) = (out.ink.unwrap().fg, out.bg.unwrap());
            assert_eq!(fg, bg, "both channels turn alike");
            fg.0
        })
        .collect();
    // Red to green, blue and magenta to red. The lightness weighs in OKLab: a light colour
    // turned stays nearest to a light one (yellow, green and cyan to cyan).
    assert_eq!(got, HUE_120_OF_SIX);
}

/// Pinned: what a hue of 120 makes of each colour of `six()`.
const HUE_120_OF_SIX: [u32; 6] = [2, 3, 3, 3, 0, 0];

#[test]
fn no_saturation_gives_the_nearest_grey() {
    let greys: Vec<Rgb> = [0, 60, 120, 180, 255]
        .iter()
        .map(|&v| Rgb::new(v, v, v))
        .collect();
    let mut colours = greys.clone();
    colours.push(Rgb::new(200, 40, 40));
    let palette = Palette::from_colors(colours);
    let grey = settings(Effect::Hue, &[(1, ParamValue::Number(-100))]);
    let out = run(Effect::Hue, &grey, &palette, cell(1, 5, None));
    let l = oklch(Rgb::new(200, 40, 40))[0];
    let want = (0..5)
        .min_by(|&a, &b| {
            let da = (oklch(greys[a])[0] - l).abs();
            let db = (oklch(greys[b])[0] - l).abs();
            da.total_cmp(&db)
        })
        .unwrap();
    assert_eq!(out.ink.unwrap().fg, ColorId(want as u32));
    assert_eq!(out.bg, None, "no background stays none");
}

#[test]
fn levels_move_the_black_the_white_and_the_middle() {
    let greys: Vec<Rgb> = (0..=255_u8).map(|v| Rgb::new(v, v, v)).collect();
    let palette = Palette::from_colors(greys);
    let level = |black: i32, white: i32, gamma: i32, v: u32| {
        let s = settings(
            Effect::Levels,
            &[
                (0, ParamValue::Number(black)),
                (1, ParamValue::Number(white)),
                (2, ParamValue::Number(gamma)),
            ],
        );
        run(Effect::Levels, &s, &palette, cell(1, v, None))
            .ink
            .unwrap()
            .fg
            .0
    };
    assert_eq!(level(0, 255, 100, 77), 77, "the defaults change nothing");
    assert_eq!(level(50, 255, 100, 40), 0, "under the black is black");
    assert_eq!(level(0, 200, 100, 210), 255, "over the white is white");
    assert_eq!(level(50, 150, 100, 100), 128, "halfway is the middle grey");
    assert_eq!(
        level(0, 255, 200, 64),
        128,
        "a gamma of 2 lifts a quarter to the middle"
    );
    assert_eq!(level(0, 255, 50, 128), 64, "a gamma of 0.5 sinks it");
    assert_eq!(
        level(100, 100, 100, 99),
        0,
        "no gap between black and white: a threshold"
    );
    assert_eq!(level(100, 100, 100, 100), 255);
}

#[test]
fn replace_color_follows_where_it_writes() {
    let palette = six();
    let replace = |writes: u8| {
        settings(
            Effect::ReplaceColor,
            &[
                (0, ParamValue::Color(ColorId(0))),
                (1, ParamValue::Color(ColorId(4))),
                (2, ParamValue::Choice(writes)),
            ],
        )
    };
    let red_on_red = cell(1, 0, Some(0));
    let ran = |writes| run(Effect::ReplaceColor, &replace(writes), &palette, red_on_red);
    assert_eq!(ran(COLOR), cell(1, 4, Some(0)));
    assert_eq!(ran(BACKGROUND), cell(1, 0, Some(4)));
    assert_eq!(ran(BOTH), cell(1, 4, Some(4)));
    let other = cell(1, 2, Some(3));
    assert_eq!(
        run(Effect::ReplaceColor, &replace(BOTH), &palette, other),
        other
    );
    // A colour the palette lacks is never written.
    let missing = settings(
        Effect::ReplaceColor,
        &[
            (0, ParamValue::Color(ColorId(0))),
            (1, ParamValue::Color(ColorId(40))),
        ],
    );
    assert_eq!(
        run(Effect::ReplaceColor, &missing, &palette, red_on_red),
        red_on_red
    );
}

#[test]
fn replace_glyph_changes_the_glyph_alone() {
    let palette = six();
    let replace = settings(
        Effect::ReplaceGlyph,
        &[
            (0, ParamValue::Glyph(Some(GlyphId(1)))),
            (1, ParamValue::Glyph(Some(GlyphId(2)))),
        ],
    );
    assert_eq!(
        run(
            Effect::ReplaceGlyph,
            &replace,
            &palette,
            cell(1, 3, Some(5))
        ),
        cell(2, 3, Some(5))
    );
    assert_eq!(
        run(Effect::ReplaceGlyph, &replace, &palette, cell(2, 3, None)),
        cell(2, 3, None)
    );
    // Nothing chosen yet: nothing changes.
    let unset = Effect::ReplaceGlyph.decl().defaults();
    assert_eq!(
        run(Effect::ReplaceGlyph, &unset, &palette, cell(1, 3, None)),
        cell(1, 3, None)
    );
}

#[test]
fn an_empty_cell_and_an_absent_background_stay_as_they_are() {
    let palette = six();
    let every = [
        settings(Effect::Hue, &[(0, ParamValue::Number(90))]),
        settings(Effect::Levels, &[(0, ParamValue::Number(200))]),
        settings(
            Effect::ReplaceColor,
            &[
                (0, ParamValue::Color(ColorId(0))),
                (1, ParamValue::Color(ColorId(1))),
            ],
        ),
        settings(
            Effect::ReplaceGlyph,
            &[
                (0, ParamValue::Glyph(Some(GlyphId(1)))),
                (1, ParamValue::Glyph(Some(GlyphId(2)))),
            ],
        ),
    ];
    for (effect, settings) in Effect::ALL.into_iter().zip(&every) {
        assert_eq!(run(effect, settings, &palette, Cell::EMPTY), Cell::EMPTY);
        let out = run(effect, settings, &palette, cell(1, 0, None));
        assert_eq!(out.bg, None, "{effect:?}");
        let background_only = Cell {
            ink: None,
            bg: Some(ColorId(0)),
        };
        assert_eq!(run(effect, settings, &palette, background_only).ink, None);
    }
}

#[test]
fn a_palette_of_one_colour_keeps_it() {
    let palette = Palette::from_colors(vec![Rgb::new(90, 30, 200)]);
    for (effect, values) in [
        (
            Effect::Hue,
            vec![(0, ParamValue::Number(-150)), (2, ParamValue::Number(100))],
        ),
        (Effect::Levels, vec![(2, ParamValue::Number(990))]),
        (Effect::ReplaceColor, vec![]),
    ] {
        let s = settings(effect, &values);
        let one = cell(1, 0, Some(0));
        assert_eq!(run(effect, &s, &palette, one), one, "{effect:?}");
    }
    let empty = Palette::new();
    let s = settings(Effect::Hue, &[(0, ParamValue::Number(40))]);
    assert_eq!(
        run(Effect::Hue, &s, &empty, cell(1, 0, None)),
        cell(1, 0, None)
    );
}

#[test]
fn a_hue_of_180_then_minus_180_comes_back() {
    let start = [
        Rgb::new(200, 40, 40),
        Rgb::new(40, 160, 60),
        Rgb::new(50, 70, 210),
        Rgb::new(220, 200, 60),
    ];
    // The palette holds the colours and what a half turn makes of them.
    let mut colours = start.to_vec();
    for rgb in start {
        let [l, c, h] = oklch(rgb);
        colours.push(from_oklch([l, c, h + 180.0]));
    }
    let palette = Palette::from_colors(colours);
    let there = settings(Effect::Hue, &[(0, ParamValue::Number(180))]);
    let back = settings(Effect::Hue, &[(0, ParamValue::Number(-180))]);
    for id in 0..start.len() as u32 {
        let turned = run(Effect::Hue, &there, &palette, cell(1, id, Some(id)));
        assert_ne!(turned, cell(1, id, Some(id)));
        assert_eq!(
            run(Effect::Hue, &back, &palette, turned),
            cell(1, id, Some(id))
        );
    }
}

#[test]
fn no_filter_makes_a_colour_out_of_the_palette() {
    let palette = Palette::resurrect_64();
    for hue in [-180, -77, 0, 33, 120, 180] {
        for saturation in [-100, -30, 0, 50, 100] {
            let s = settings(
                Effect::Hue,
                &[
                    (0, ParamValue::Number(hue)),
                    (1, ParamValue::Number(saturation)),
                    (2, ParamValue::Number(hue / 3)),
                ],
            );
            for id in 0..palette.len() as u32 {
                let out = run(Effect::Hue, &s, &palette, cell(1, id, Some(id)));
                assert!(palette.contains(out.ink.unwrap().fg));
                assert!(palette.contains(out.bg.unwrap()));
            }
        }
    }
    let identity = Effect::Hue.decl().defaults();
    for id in 0..palette.len() as u32 {
        let one = cell(1, id, Some(id));
        assert_eq!(run(Effect::Hue, &identity, &palette, one), one);
    }
}
