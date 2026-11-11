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
    assert_eq!(
        ids,
        [
            "hue",
            "levels",
            "replace-color",
            "replace-glyph",
            "wave",
            "jitter",
            "scatter",
            "trails"
        ]
    );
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

// The filters in the session.

mod session {
    use std::time::Instant;

    use asciitect_core::effects::{Effect, ParamValue};
    use asciitect_core::{
        Cell, CellRect, CellShape, ColorId, Document, DocumentParts, Frame, GlyphId, Grid, Layer,
        Mirror, Refused, Region, Session,
    };

    use super::{HUE_120_OF_SIX, cell, font, six};

    const COLS: u32 = 4;
    const ROWS: u32 = 3;

    const WHOLE: CellRect = CellRect {
        x: 0,
        y: 0,
        w: COLS,
        h: ROWS,
    };

    fn layer(name: &str) -> Layer {
        Layer {
            name: name.into(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        }
    }

    /// A grid of `cols` by `rows` with `glyph` in the colour `fg` on the background `fg` in every
    /// cell.
    fn full(cols: u32, rows: u32, glyph: u32, fg: u32) -> Grid {
        let mut grid = Grid::new(cols, rows);
        for y in 0..rows as i32 {
            for x in 0..cols as i32 {
                grid.set(x, y, cell(glyph, fg, Some(fg)));
            }
        }
        grid
    }

    /// Two layers of four frames, glyph 1 in red on red everywhere. Layer 0 shows one drawing
    /// in frames 0 and 1 (a block), and its own in frames 2 and 3; layer 1 one per frame.
    fn drawing() -> Session {
        drawing_with(|_| {})
    }

    /// `drawing`, changed by `prepare` before the session opens it.
    fn drawing_with(prepare: impl FnOnce(&mut Document)) -> Session {
        let cels = (0..7).map(|_| full(COLS, ROWS, 1, 0)).collect();
        // `slots[frame * 2 + layer]`.
        let slots = vec![0, 1, 0, 2, 3, 4, 5, 6];
        let doc = Document::from_parts(DocumentParts {
            cols: COLS,
            rows: ROWS,
            palette: six(),
            font: font(),
            cell_shape: CellShape::Native,
            mirror: Mirror::OFF,
            layers: vec![layer("bottom"), layer("top")],
            frames: vec![Frame { duration_ms: 100 }; 4],
            cels,
            slots: Some(slots),
            tags: Vec::new(),
        })
        .unwrap();
        let mut doc = doc;
        prepare(&mut doc);
        Session::new(doc)
    }

    /// Opens Replace glyph, glyph 1 to glyph 2.
    fn open_replace_glyph(s: &mut Session) {
        s.open_filter(Effect::ReplaceGlyph);
        assert!(s.set_filter_param(0, ParamValue::Glyph(Some(GlyphId(1)))));
        assert!(s.set_filter_param(1, ParamValue::Glyph(Some(GlyphId(2)))));
    }

    fn cells(s: &Session, layer: usize, frame: usize) -> Vec<Cell> {
        s.doc().cel(layer, frame).unwrap().cells().to_vec()
    }

    fn glyphs(s: &Session, layer: usize, frame: usize) -> Vec<u32> {
        cells(s, layer, frame)
            .iter()
            .map(|c| c.ink.unwrap().glyph.0)
            .collect()
    }

    #[test]
    fn without_a_selection_the_filter_takes_the_current_frame_of_the_current_layer() {
        let mut s = drawing();
        s.set_layer(1);
        s.set_frame(2);
        open_replace_glyph(&mut s);
        assert_eq!(s.apply_filter(), Ok(()));
        assert_eq!(s.filter(), None, "Apply closes the filter");
        assert_eq!(glyphs(&s, 1, 2), vec![2; 12]);
        for (layer, frame) in [(1, 0), (1, 1), (1, 3), (0, 2)] {
            assert_eq!(glyphs(&s, layer, frame), vec![1; 12], "{layer}, {frame}");
        }
    }

    #[test]
    fn a_selection_is_the_scope_and_all_frames_widens_it_to_the_layer() {
        let mut s = drawing();
        s.set_layer(1);
        s.select_region(Region::rect(1, 1, 2, 1).unwrap());
        open_replace_glyph(&mut s);
        s.set_filter_all_frames(true);
        assert!(s.filter_all_frames());
        assert_eq!(s.apply_filter(), Ok(()));
        let mut want = vec![1; 12];
        want[5] = 2;
        want[6] = 2;
        for frame in 0..4 {
            assert_eq!(glyphs(&s, 1, frame), want, "frame {frame}");
            assert_eq!(glyphs(&s, 0, frame), vec![1; 12], "the other layer");
        }
    }

    #[test]
    fn all_frames_changes_a_shared_drawing_once_in_one_step() {
        let mut s = drawing();
        let before = s.doc().clone();
        // A turn of the hue is not idempotent: twice on the shared drawing would show.
        s.open_filter(Effect::Hue);
        assert!(s.set_filter_param(0, ParamValue::Number(120)));
        s.set_filter_all_frames(true);
        s.set_frame(3);
        assert_eq!(s.apply_filter(), Ok(()));
        let once = cell(1, HUE_120_OF_SIX[0], Some(HUE_120_OF_SIX[0]));
        for frame in 0..4 {
            assert_eq!(cells(&s, 0, frame), vec![once; 12], "frame {frame}");
        }
        assert_eq!(s.doc().block(0, 0).map(|b| b.len), Some(2), "still shared");
        assert_eq!(s.doc().cels().len(), before.cels().len());
        let after = s.doc().clone();
        s.set_frame(0);
        s.undo();
        assert_eq!(s.doc(), &before);
        assert!(!s.can_undo(), "one step");
        assert_eq!(
            (s.layer(), s.frame()),
            (0, 3),
            "the step returns to its frame"
        );
        s.redo();
        assert_eq!(s.doc(), &after);
    }

    #[test]
    fn a_small_scope_and_a_whole_one_undo_alike() {
        // A few cells are written as cells, a whole drawing as a drawing: both one step.
        for selection in [Region::rect(0, 0, 1, 1), None] {
            let mut s = drawing();
            let before = s.doc().clone();
            if let Some(region) = selection.clone() {
                s.select_region(region);
            }
            s.open_filter(Effect::ReplaceColor);
            assert!(s.set_filter_param(1, ParamValue::Color(ColorId(4))));
            assert_eq!(s.apply_filter(), Ok(()));
            let changed = cells(&s, 0, 0)
                .iter()
                .filter(|c| c.ink.unwrap().fg == ColorId(4))
                .count();
            assert_eq!(changed, if selection.is_some() { 1 } else { 12 });
            s.undo();
            assert_eq!(s.doc(), &before);
            assert!(!s.can_undo());
        }
    }

    #[test]
    fn a_step_keeps_whichever_is_lighter_the_cells_or_the_drawing() {
        // Over the whole drawing, the colour 3 becomes 5: in every cell, or in one.
        let apply = |s: &mut Session| {
            s.open_filter(Effect::ReplaceColor);
            assert!(s.set_filter_param(0, ParamValue::Color(ColorId(3))));
            assert!(s.set_filter_param(1, ParamValue::Color(ColorId(5))));
            assert_eq!(s.apply_filter(), Ok(()));
        };
        let mut every = drawing_with(|doc| {
            *doc.cel_mut(0, 0).unwrap() = full(COLS, ROWS, 1, 3);
        });
        apply(&mut every);
        assert_eq!(cells(&every, 0, 0), vec![cell(1, 5, Some(5)); 12]);
        let mut one = drawing_with(|doc| {
            doc.cel_mut(0, 0).unwrap().set(2, 1, cell(1, 3, Some(3)));
        });
        let before = one.doc().clone();
        apply(&mut one);
        assert_eq!(cells(&one, 0, 0)[6], cell(1, 5, Some(5)));
        // The same step but for what it keeps: the old drawing, or the old cell.
        assert_eq!(
            every.history_bytes() - one.history_bytes(),
            12 * size_of::<Cell>() - size_of::<asciitect_core::CellChange>()
        );
        one.undo();
        assert_eq!(one.doc(), &before);
    }

    #[test]
    fn cancel_leaves_no_trace() {
        let mut s = drawing();
        let (before, revision, state) = (s.doc().clone(), s.revision(), s.state_id());
        open_replace_glyph(&mut s);
        assert_eq!(s.filter_preview(WHOLE).len(), 12);
        s.cancel_filter();
        assert_eq!(s.filter(), None);
        assert!(s.filter_preview(WHOLE).is_empty());
        assert_eq!(s.doc(), &before);
        assert_eq!((s.revision(), s.state_id()), (revision, state));
        assert!(!s.can_undo());
        assert_eq!(s.apply_filter(), Ok(()), "nothing open: nothing to do");
        assert_eq!(s.doc(), &before);
    }

    #[test]
    fn a_locked_layer_refuses_the_filter() {
        let mut s = drawing();
        let mut locked = s.doc().layers()[0].clone();
        locked.locked = true;
        s.update_layer(locked);
        let before = s.doc().clone();
        let revision = s.revision();
        open_replace_glyph(&mut s);
        assert_eq!(s.filter_refusal(), Some(Refused::FilterLayerLocked));
        assert_eq!(s.apply_filter(), Err(Refused::FilterLayerLocked));
        assert_eq!(s.doc(), &before);
        assert_eq!(s.revision(), revision);
        assert_eq!(s.filter(), Some(Effect::ReplaceGlyph), "still open");
        s.set_layer(1);
        assert_eq!(s.filter_refusal(), None);
    }

    #[test]
    fn the_filter_follows_the_current_layer_and_frame() {
        let mut s = drawing();
        open_replace_glyph(&mut s);
        let corner = CellRect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        };
        assert_eq!(
            s.filter_preview(corner),
            vec![((0, 0), cell(2, 0, Some(0)))]
        );
        s.set_layer(1);
        s.set_frame(3);
        s.select_region(Region::rect(0, 0, 1, 1).unwrap());
        assert_eq!(s.filter_preview(WHOLE), vec![((0, 0), cell(2, 0, Some(0)))]);
        assert_eq!(s.apply_filter(), Ok(()));
        assert_eq!(glyphs(&s, 1, 3)[0], 2);
        assert_eq!(glyphs(&s, 1, 3)[1..], [1; 11]);
        for frame in 0..4 {
            assert_eq!(glyphs(&s, 0, frame), vec![1; 12], "layer 0 untouched");
        }
    }

    #[test]
    fn a_glyph_the_font_has_lost_refuses_the_filter() {
        let mut s = drawing();
        let added = s.add_glyph(Some('%')).unwrap();
        s.open_filter(Effect::ReplaceGlyph);
        assert!(s.set_filter_param(0, ParamValue::Glyph(Some(GlyphId(1)))));
        assert!(s.set_filter_param(1, ParamValue::Glyph(Some(added))));
        // The glyph goes away with the step that added it, while the filter is open.
        s.undo();
        assert!(!s.drawing_font().contains(added));
        let before = s.doc().clone();
        assert_eq!(s.filter_refusal(), Some(Refused::GlyphMissing));
        assert_eq!(s.apply_filter(), Err(Refused::GlyphMissing));
        assert_eq!(s.doc(), &before);
        assert!(s.filter_preview(WHOLE).is_empty(), "nothing to show either");
    }

    #[test]
    fn the_preview_is_what_apply_writes_on_the_cells_shown() {
        let mut s = drawing();
        s.select_region(Region::from_cells([(0, 0), (1, 0), (2, 2), (3, 2)]).unwrap());
        s.open_filter(Effect::Hue);
        assert!(s.set_filter_param(0, ParamValue::Number(120)));
        let visible = CellRect {
            x: 1,
            y: 0,
            w: 2,
            h: 3,
        };
        let before = cells(&s, 0, 0);
        let preview = s.filter_preview(visible);
        let shown: Vec<(i32, i32)> = preview.iter().map(|&(at, _)| at).collect();
        assert_eq!(
            shown,
            [(1, 0), (2, 2)],
            "inside the scope and the rectangle"
        );
        assert_eq!(s.apply_filter(), Ok(()));
        let after = cells(&s, 0, 0);
        for (at, value) in preview {
            assert_eq!(after[(at.1 as u32 * COLS + at.0 as u32) as usize], value);
        }
        let changed = (0..12).filter(|&i| after[i] != before[i]).count();
        assert_eq!(changed, 4);
    }

    #[test]
    fn opening_a_filter_starts_from_its_defaults_and_settings_are_fitted() {
        let mut s = drawing();
        s.open_filter(Effect::Levels);
        assert_eq!(s.filter(), Some(Effect::Levels));
        assert_eq!(s.filter_settings(), Some(&Effect::Levels.decl().defaults()));
        assert!(!s.set_filter_param(0, ParamValue::Number(999)));
        assert!(!s.filter_all_frames());
        let fitted = Effect::Levels.decl().fitted(&[ParamValue::Number(30)]);
        assert!(s.set_filter_settings(fitted.clone()));
        assert_eq!(s.filter_settings(), Some(&fitted));
        assert!(
            !s.set_filter_settings(Effect::Hue.decl().defaults()),
            "the settings of another filter"
        );
        // A colour the palette lacks comes back to the first one.
        s.open_filter(Effect::ReplaceColor);
        let far = Effect::ReplaceColor
            .decl()
            .fitted(&[ParamValue::Color(ColorId(99))]);
        assert!(s.set_filter_settings(far));
        assert_eq!(
            s.filter_settings().unwrap().get(0),
            Some(ParamValue::Color(ColorId(0)))
        );
        assert!(!s.set_filter_param(0, ParamValue::Color(ColorId(99))));
    }

    /// The largest drawing the desktop allows, 50 frames of 1000 by 1000 cells, each its own
    /// drawing, all turned at once.
    #[test]
    #[cfg_attr(debug_assertions, ignore = "timed in release builds only")]
    fn a_scope_of_fifty_million_cells_stays_usable() {
        let (cols, rows, frames) = (1000, 1000, 50);
        let cels = (0..frames).map(|_| full(cols, rows, 1, 0)).collect();
        let doc = Document::from_parts(DocumentParts {
            cols,
            rows,
            palette: six(),
            font: font(),
            cell_shape: CellShape::Native,
            mirror: Mirror::OFF,
            layers: vec![layer("only")],
            frames: vec![Frame { duration_ms: 100 }; frames],
            cels,
            slots: None,
            tags: Vec::new(),
        })
        .unwrap();
        let mut s = Session::new(doc);
        s.open_filter(Effect::Hue);
        assert!(s.set_filter_param(0, ParamValue::Number(120)));
        s.set_filter_all_frames(true);
        let visible = CellRect {
            x: 0,
            y: 0,
            w: 200,
            h: 100,
        };
        let started = Instant::now();
        assert_eq!(s.filter_preview(visible).len(), 20_000);
        let preview = started.elapsed();
        let started = Instant::now();
        assert_eq!(s.apply_filter(), Ok(()));
        let applied = started.elapsed();
        let started = Instant::now();
        s.undo();
        let undone = started.elapsed();
        eprintln!("50 M cells: preview {preview:?}, apply {applied:?}, undo {undone:?}");
        assert!(preview.as_millis() < 50, "preview {preview:?}");
        assert!(applied.as_secs_f64() < 2.0, "apply {applied:?}");
        assert_eq!(
            s.doc().cel(0, 49).unwrap().get(0, 0),
            Some(cell(1, 0, Some(0)))
        );
    }
}
