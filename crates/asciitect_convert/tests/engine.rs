//! ROLE: The engine through its public interface, as the workshop of the application drives
//! it: the same inputs give the same cells (spec 7, point 3), whatever the pace of the steps;
//! no step costs more than its share (point 9); a change of plan keeps the stages it leaves
//! valid; banning a glyph and allowing it again ranks back to the same result (point 4); the
//! frames of an animation share one palette and a still cell keeps its shade; an empty or
//! transparent picture gives empty cells; a rendered drawing converts back to its own pixels
//! (point 1).
//! INVARIANTS: Every picture, font and palette here is made from fixed seeds.

use asciitect_convert::testing::{
    Lcg, Picture, Stages, cell_units, colours_from_image, invented_font, random_drawing,
    synthetic_picture,
};
use asciitect_convert::{
    Area, Choices, ColourSource, ConvertError, Effort, Engine, Frames, GlyphChoices, Input,
    MAX_ENGINE_BYTES, Method, Plan, Ranked, Rule, STEP_UNITS, Selection, Settings, Shade, Source,
    Stepped, TOP, converted, most_cells, select,
};
use asciitect_core::{Cell, CellGeometry, CellShape, Font, GlyphId, Palette, Rgb};
use asciitect_io::{Job, Progress, Step, advance};
use asciitect_render::render_grid;

/// The library font "VGA 8×16": 754 glyphs, the blocks among them.
fn vga() -> Font {
    asciitect_io::builtin_fonts()
        .iter()
        .find(|entry| entry.name == "VGA 8×16")
        .expect("the library has VGA 8×16")
        .font
        .clone()
}

/// A picture of `width` by `height` pixels whose pixel (`x`, `y`) is `pixel(x, y)`.
fn picture(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Source {
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for y in 0..height {
        for x in 0..width {
            rgba.extend_from_slice(&pixel(x, y));
        }
    }
    Source {
        width,
        height,
        rgba: rgba.into(),
    }
}

/// A smooth and textured picture: gradients, rings and a little noise.
fn scene(width: u32, height: u32, seed: u64) -> Source {
    let mut rng = Lcg::new(seed);
    let noise: Vec<u8> = (0..width * height).map(|_| rng.byte() / 8).collect();
    picture(width, height, |x, y| {
        let (dx, dy) = (x as i32 - width as i32 / 2, y as i32 - height as i32 / 3);
        let ring = ((dx * dx + dy * dy) / 40 % 64) as u8;
        let n = noise[(y * width + x) as usize];
        [
            (x * 255 / width) as u8 / 2 + ring + n,
            (y * 255 / height) as u8 / 2 + n,
            200 - ring - n,
            255,
        ]
    })
}

/// A picture of hard edges: tiles of a dark and a light colour, of uneven sizes, over a
/// gradient, so that Edges finds lines to draw.
fn tiles(width: u32, height: u32) -> Source {
    picture(width, height, |x, y| {
        let light = (x / 5 + y / 7 + x * y / 97) % 2 == 0;
        let tint = (x * 255 / width) as u8;
        if light {
            [230, 230 - tint / 4, 200, 255]
        } else {
            [20 + tint / 5, 30, 40, 255]
        }
    })
}

/// The input of `frames` laid 1:1 from the top left of a drawing of `cols` by `rows` cells of
/// `font`, natively, over `palette`.
fn input(frames: Vec<Source>, cols: u32, rows: u32, font: Font, palette: Vec<Rgb>) -> Input {
    let (width, height) = (frames[0].width, frames[0].height);
    Input {
        frames,
        area: Area {
            x: 0,
            y: 0,
            width,
            height,
        },
        cols,
        rows,
        font,
        shape: CellShape::Native,
        palette,
    }
}

/// The 16 colours of the EGA palette.
fn ega() -> Vec<Rgb> {
    [
        (0, 0, 0),
        (0, 0, 170),
        (0, 170, 0),
        (0, 170, 170),
        (170, 0, 0),
        (170, 0, 170),
        (170, 85, 0),
        (170, 170, 170),
        (85, 85, 85),
        (85, 85, 255),
        (85, 255, 85),
        (85, 255, 255),
        (255, 85, 85),
        (255, 85, 255),
        (255, 255, 85),
        (255, 255, 255),
    ]
    .map(|(r, g, b)| Rgb::new(r, g, b))
    .to_vec()
}

fn plan(settings: Settings, frames: Frames) -> Plan {
    Plan {
        settings,
        glyphs: GlyphChoices::default(),
        effort: Effort::Full,
        frames,
        ramp: None,
    }
}

/// Steps `engine` until the plan in force is done; every step it took.
fn run(engine: &mut Engine) -> Vec<Stepped> {
    let mut steps = Vec::new();
    loop {
        let stepped = engine.step();
        steps.push(stepped);
        if stepped.done {
            return steps;
        }
        assert!(steps.len() < 100_000, "the engine ends");
    }
}

/// The ranking of every frame, and its colours, as owned values to compare.
fn rankings(engine: &Engine) -> Vec<(Ranked, Vec<Rgb>)> {
    (0..engine.frame_count())
        .map(|frame| {
            let (ranked, colours) = engine.ranked(frame).expect("the frame is ranked");
            (Ranked::clone(&ranked), colours.rgb().to_vec())
        })
        .collect()
}

/// Panics at the first frame or cell where `got` differs from `want`.
fn assert_same_rankings(got: &[(Ranked, Vec<Rgb>)], want: &[(Ranked, Vec<Rgb>)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: the frames");
    for (frame, ((ranked, colours), (wanted, wanted_colours))) in got.iter().zip(want).enumerate() {
        assert_eq!(
            colours, wanted_colours,
            "{what}: the colours of frame {frame}"
        );
        for y in 0..wanted.rows() {
            for x in 0..wanted.cols() {
                assert_eq!(
                    ranked.candidates(x, y),
                    wanted.candidates(x, y),
                    "{what}: frame {frame}, cell ({x}, {y})"
                );
            }
        }
        assert!(ranked == wanted, "{what}: frame {frame}");
    }
}

fn selection(
    engine: &Engine,
    frame: usize,
    settings: &Settings,
    glyphs: &GlyphChoices,
) -> Selection {
    let (ranked, _) = engine.ranked(frame).expect("the frame is ranked");
    select(
        &ranked,
        &Choices {
            glyphs,
            rules: &[],
            variants: settings.variants,
            seed: settings.seed,
        },
    )
}

#[test]
fn the_same_inputs_and_seed_give_the_same_cells() {
    let settings = Settings {
        colours: ColourSource::FromImage(8),
        dither: 30,
        variants: 40,
        seed: 7,
        sharpen: 20,
        ..Settings::default()
    };
    let make = || {
        let mut engine = Engine::new(input(vec![scene(96, 96, 1)], 12, 6, vga(), ega())).unwrap();
        engine.set(&plan(settings, Frames::All));
        run(&mut engine);
        engine
    };
    let (first, second) = (make(), make());
    let choices = GlyphChoices::default();
    let a = selection(&first, 0, &settings, &choices);
    let b = selection(&second, 0, &settings, &choices);
    assert_eq!(a, b);
    let colours = first.ranked(0).unwrap().1;
    assert_eq!(
        converted(&[&a], &colours, &ega()),
        converted(&[&b], &second.ranked(0).unwrap().1, &ega())
    );
    // The seed does matter: another one picks other variants.
    let reseeded = Settings {
        seed: 8,
        ..settings
    };
    assert_ne!(selection(&first, 0, &reseeded, &choices), a);
}

#[test]
fn the_pace_changes_nothing() {
    let frames = vec![scene(48, 48, 2), scene(48, 48, 3)];
    for method in [
        Method::Shape,
        Method::Density,
        Method::Edges,
        Method::Blocks,
    ] {
        let settings = Settings {
            method,
            colours: ColourSource::FromImage(6),
            brightness: 10,
            sharpen: 40,
            dither: 50,
            edge_threshold: 10,
            ..Settings::default()
        };
        let plan = plan(settings, Frames::All);
        let fresh = || {
            let mut engine = Engine::new(input(frames.clone(), 6, 3, vga(), ega())).unwrap();
            engine.set(&plan);
            engine
        };

        let mut by_steps = fresh();
        run(&mut by_steps);

        let mut by_units = fresh();
        let mut tiny = 0;
        while !by_units.step_within(1).done {
            tiny += 1;
        }
        assert!(
            tiny > 10_000,
            "{method:?}: a unit at a time takes many steps ({tiny})"
        );

        let mut at_once = fresh();
        let once = at_once.step_within(u64::MAX);
        assert!(
            once.done,
            "{method:?}: an endless budget does it all in one step"
        );

        let want = rankings(&by_steps);
        assert_same_rankings(
            &rankings(&by_units),
            &want,
            &format!("{method:?}, a unit at a time"),
        );
        assert_same_rankings(
            &rankings(&at_once),
            &want,
            &format!("{method:?}, all at once"),
        );
    }
}

#[test]
fn no_step_costs_more_than_its_share() {
    let font = vga();
    let glyphs = font.glyphs().len();
    let mut engine =
        Engine::new(input(vec![synthetic_picture(960)], 120, 60, font, ega())).unwrap();
    engine.set(&plan(Settings::default(), Frames::All));
    // The costliest cell: every glyph scored, 32 ranked exactly, in 16 colours.
    let share = STEP_UNITS + cell_units(128, glyphs, 32, 16);
    let first = engine.progress();
    assert_eq!(first.0, 0);
    assert!(
        first.1 > 10,
        "a whole conversion takes many steps: {first:?}"
    );
    let mut total = 0;
    let mut taken = 0_u32;
    let progress = loop {
        let stepped = engine.step();
        assert!(
            stepped.cost <= share,
            "a step cost {} units, more than {share}",
            stepped.cost
        );
        total += stepped.cost;
        taken += 1;
        let progress = engine.progress();
        assert!(progress.0 <= progress.1, "{progress:?}");
        assert!(
            progress.1 <= 2 * first.1,
            "the estimate stays near the first one: {progress:?} after {first:?}"
        );
        if stepped.done {
            break progress;
        }
    };
    assert_eq!(
        progress,
        (taken, taken),
        "the estimate ends on the steps actually taken"
    );
    assert!(
        taken <= 2 * first.1 && first.1 <= 2 * taken,
        "the first estimate, {first:?}, was of the size of the {taken} steps taken"
    );
    // The steps were full: no more of them than the work needs, give or take the dearest piece.
    let steps = u64::from(taken);
    assert!(
        steps <= total / (STEP_UNITS / 2) + 1,
        "{steps} steps for {total} units"
    );
    let (ranked, colours) = engine.ranked(0).unwrap();
    assert_eq!((ranked.cols(), ranked.rows()), (120, 60));
    assert!(colours.len() <= 16);
    // Without a favourite, a cell keeps at most `TOP` candidates.
    let kept = ranked.candidates(60, 30).len();
    assert!((1..=TOP).contains(&kept), "{kept} candidates");
}

/// The work units a display frame of the browser spends on a job: `FRAME_BUDGET` of
/// `asciitect_app::work`, the runner the workshop hands the engine to.
const BROWSER_FRAME: u64 = 650_000;

/// The engine as a job of `asciitect_io`, as the workshop runs it.
struct Converting(Engine);

impl Job for Converting {
    type Output = ();
    type Error = std::convert::Infallible;

    fn step(&mut self) -> Result<Step<()>, Self::Error> {
        let stepped = self.0.step();
        Ok(if stepped.done {
            Step::Done {
                cost: stepped.cost,
                output: (),
            }
        } else {
            Step::Pending { cost: stepped.cost }
        })
    }

    fn progress(&self) -> Progress {
        let (done, total) = self.0.progress();
        Progress { done, total }
    }
}

#[test]
fn a_browser_frame_spends_little_more_than_its_budget() {
    // The browser has no thread to give: each display frame runs one step of the job, then
    // more while it has spent less than its budget (`asciitect_io::advance`). A frame then
    // spends its budget and at most one step more: a step must be a small share of a frame,
    // and so must every piece of work, since a step that starts with a dearer one costs it.
    let mut job = Converting(
        Engine::new(input(vec![synthetic_picture(960)], 120, 60, vga(), ega())).unwrap(),
    );
    job.0.set(&plan(Settings::default(), Frames::All));
    let mut frames = 0;
    loop {
        let (cost, done) = match advance(&mut job, BROWSER_FRAME) {
            Ok(Step::Pending { cost }) => (cost, false),
            Ok(Step::Done { cost, .. }) => (cost, true),
            Err(never) => match never {},
        };
        frames += 1;
        assert!(
            cost * 100 <= BROWSER_FRAME * 116,
            "frame {frames} spent {cost} units, more than 16 % over {BROWSER_FRAME}"
        );
        if done {
            break;
        }
    }
    assert!(
        frames > 10,
        "a whole conversion takes many frames: {frames}"
    );
}

#[test]
fn a_slider_change_keeps_the_stages_before_it() {
    let frames = vec![scene(48, 32, 4), scene(48, 32, 5)];
    let mut engine = Engine::new(input(frames, 6, 2, vga(), ega())).unwrap();
    let mut settings = Settings {
        colours: ColourSource::FromImage(8),
        ..Settings::default()
    };
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    let starts = engine.starts();
    // The colours read every frame twice, one frame at a time (to count its covered pixels,
    // then to take its share): four samplings. The frame shown is sampled once more to be
    // ranked, and it alone is adjusted.
    assert_eq!(
        (
            starts.samples,
            starts.images,
            starts.colours,
            starts.rankings
        ),
        (5, 1, 1, 1)
    );
    assert!(engine.ranked(1).is_none(), "only the frame shown is ranked");

    // The dither ranks again, and nothing before it.
    let before = engine.ranked(0).unwrap().0;
    settings.dither = 60;
    engine.set(&plan(settings, Frames::One(0)));
    assert_eq!(
        engine.ranked(0).unwrap().0,
        before,
        "the former ranking stays while the new one is computed"
    );
    run(&mut engine);
    let after = engine.starts();
    assert_eq!(
        (after.samples, after.images, after.colours, after.rankings),
        (5, 1, 1, 2)
    );

    // What the ranking of Shape does not read keeps it: the variants and the seed are the
    // selection's, the threshold is Edges'.
    settings.variants = 50;
    settings.seed = 99;
    settings.edge_threshold = 80;
    engine.set(&plan(settings, Frames::One(0)));
    let stepped = engine.step();
    assert_eq!(
        stepped,
        Stepped {
            cost: 0,
            done: true
        }
    );
    assert_eq!(engine.starts().rankings, 2);

    // The brightness makes the picture of the frame shown anew, and the colours from the pixels
    // kept for them: no frame is sampled again.
    settings.brightness = 20;
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    let after = engine.starts();
    assert_eq!(
        (after.samples, after.images, after.colours, after.rankings),
        (5, 2, 2, 3)
    );

    // With the colours of the drawing, the frame shown is adjusted again, and nothing else.
    settings.colours = ColourSource::Drawing;
    settings.brightness = -20;
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    let after = engine.starts();
    assert_eq!(
        (after.samples, after.images, after.colours, after.rankings),
        (5, 3, 2, 4)
    );

    // Edges maps the edges once; its threshold ranks again without mapping them anew.
    settings.method = Method::Edges;
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    settings.edge_threshold = 20;
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    let after = engine.starts();
    assert_eq!((after.images, after.edges, after.rankings), (3, 1, 6));
}

/// The glyph of the best candidate of the most cells of `ranked`.
fn commonest_best_glyph(ranked: &Ranked, what: &str) -> GlyphId {
    let mut counts: Vec<(GlyphId, u32)> = Vec::new();
    for y in 0..ranked.rows() {
        for x in 0..ranked.cols() {
            let Some(glyph) = ranked.candidates(x, y).first().and_then(|c| c.glyph) else {
                continue;
            };
            match counts.iter_mut().find(|(id, _)| *id == glyph) {
                Some((_, count)) => *count += 1,
                None => counts.push((glyph, 1)),
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(id, count)| (count, std::cmp::Reverse(id)))
        .unwrap_or_else(|| panic!("{what}: some cell has a glyph"))
        .0
}

#[test]
fn banning_then_allowing_ranks_back_to_the_same_result() {
    for method in [
        Method::Shape,
        Method::Density,
        Method::Edges,
        Method::Blocks,
    ] {
        let settings = Settings {
            method,
            colours: ColourSource::FromImage(8),
            edge_threshold: 5,
            ..Settings::default()
        };
        let mut engine = Engine::new(input(vec![tiles(80, 48)], 10, 3, vga(), ega())).unwrap();
        let mut plan = plan(settings, Frames::All);
        engine.set(&plan);
        run(&mut engine);
        let original = engine.ranked(0).unwrap().0;
        let banned = commonest_best_glyph(&original, &format!("{method:?}"));

        plan.glyphs.ban(banned);
        engine.set(&plan);
        run(&mut engine);
        let without = engine.ranked(0).unwrap().0;
        assert_ne!(without, original, "{method:?}: the ban ranks again");
        for y in 0..without.rows() {
            for x in 0..without.cols() {
                assert!(
                    without
                        .candidates(x, y)
                        .iter()
                        .all(|c| c.glyph != Some(banned)),
                    "{method:?}: a banned glyph is no candidate"
                );
            }
        }

        plan.glyphs.allow(banned);
        engine.set(&plan);
        run(&mut engine);
        assert_eq!(
            engine.ranked(0).unwrap().0,
            original,
            "{method:?}: allowed again"
        );

        // A favourite, for the methods that read them, then allowed again.
        plan.glyphs.favour(banned);
        engine.set(&plan);
        run(&mut engine);
        plan.glyphs.allow(banned);
        engine.set(&plan);
        run(&mut engine);
        assert_eq!(
            engine.ranked(0).unwrap().0,
            original,
            "{method:?}: unfavoured"
        );
    }
}

/// The glyphs of `engine` for the characters of `chars`, in that order.
fn glyphs_of(engine: &Engine, chars: &str) -> Vec<GlyphId> {
    chars
        .chars()
        .map(|ch| {
            engine
                .glyphs()
                .iter()
                .find(|info| info.ch == Some(ch))
                .unwrap_or_else(|| panic!("the font has {ch:?}"))
                .id
        })
        .collect()
}

/// Every glyph the candidates of `ranked` draw with, each once, in order.
fn glyphs_drawn(ranked: &Ranked) -> Vec<GlyphId> {
    let mut drawn: Vec<GlyphId> = Vec::new();
    for y in 0..ranked.rows() {
        for x in 0..ranked.cols() {
            drawn.extend(ranked.candidates(x, y).iter().filter_map(|c| c.glyph));
        }
    }
    drawn.sort();
    drawn.dedup();
    drawn
}

#[test]
fn a_ramp_of_three_glyphs_draws_with_those_alone() {
    let mut engine = Engine::new(input(vec![scene(96, 64, 14)], 12, 4, vga(), ega())).unwrap();
    let mut three = glyphs_of(&engine, ".:#");
    let settings = Settings {
        method: Method::Density,
        colours: ColourSource::FromImage(8),
        dither: 30,
        ..Settings::default()
    };
    let mut plan = plan(settings, Frames::All);
    plan.ramp = Some(three.clone());
    engine.set(&plan);
    run(&mut engine);
    let first = engine.ranked(0).unwrap().0;
    three.sort();
    assert_eq!(glyphs_drawn(&first), three, "the three, and flats");

    // In another order, with one of them twice, a glyph that draws nothing and a banned one:
    // the same three.
    let banned = glyphs_of(&engine, "X")[0];
    plan.glyphs.ban(banned);
    plan.ramp = Some(glyphs_of(&engine, "#X. :#"));
    engine.set(&plan);
    run(&mut engine);
    assert_eq!(*engine.ranked(0).unwrap().0, *first);

    // Without a ramp, every glyph the font draws: many more.
    plan.ramp = None;
    engine.set(&plan);
    run(&mut engine);
    assert!(glyphs_drawn(&engine.ranked(0).unwrap().0).len() > 20);
}

#[test]
fn the_ramp_ranks_density_again_and_never_shape() {
    let frames = vec![scene(96, 64, 15)];
    let mut engine = Engine::new(input(frames, 12, 4, vga(), ega())).unwrap();
    let ramp = |chars: &str| Some(glyphs_of(&engine, chars));
    let (light, heavy) = (ramp(".-+"), ramp("=%@"));

    // Shape draws as without a ramp, whatever the ramp, and never ranks again for it.
    let mut shape = plan(Settings::default(), Frames::All);
    engine.set(&shape);
    run(&mut engine);
    let without = engine.ranked(0).unwrap().0;
    let rankings = engine.starts().rankings;
    for ramp in [light.clone(), heavy.clone(), None] {
        shape.ramp = ramp;
        engine.set(&shape);
        assert_eq!(
            engine.step(),
            Stepped {
                cost: 0,
                done: true
            },
            "nothing to rank"
        );
        assert_eq!(engine.starts().rankings, rankings);
        assert_eq!(*engine.ranked(0).unwrap().0, *without);
    }

    // Density ranks again for each change of its ramp, and draws otherwise.
    let mut density = plan(
        Settings {
            method: Method::Density,
            ..Settings::default()
        },
        Frames::All,
    );
    density.ramp = light;
    engine.set(&density);
    run(&mut engine);
    let lightly = engine.ranked(0).unwrap().0;
    let rankings = engine.starts().rankings;
    density.ramp = heavy;
    engine.set(&density);
    run(&mut engine);
    assert_eq!(engine.starts().rankings, rankings + 1);
    assert_ne!(*engine.ranked(0).unwrap().0, *lightly);
}

#[test]
fn a_cell_that_does_not_change_between_frames_keeps_its_shade() {
    let still = scene(96, 64, 7);
    // The same picture with its top left two by two cells (16 by 32 pixels) painted over.
    let moved = {
        let mut rgba = still.rgba.to_vec();
        for y in 0..32 {
            for x in 0..16 {
                let i = ((y * 96 + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[250, 240, 10, 255]);
            }
        }
        Source {
            width: 96,
            height: 64,
            rgba: rgba.into(),
        }
    };
    let settings = Settings {
        colours: ColourSource::FromImage(8),
        dither: 40,
        variants: 30,
        seed: 3,
        ..Settings::default()
    };
    let mut engine = Engine::new(input(vec![still, moved], 12, 4, vga(), ega())).unwrap();
    engine.set(&plan(settings, Frames::All));
    run(&mut engine);
    let (first, first_colours) = engine.ranked(0).unwrap();
    let (_, second_colours) = engine.ranked(1).unwrap();
    assert_eq!(first_colours, second_colours, "one palette for every frame");
    assert!(first.cols() == 12 && first_colours.len() <= 8);
    let choices = GlyphChoices::default();
    let (a, b) = (
        selection(&engine, 0, &settings, &choices),
        selection(&engine, 1, &settings, &choices),
    );
    let mut corner_differs = false;
    for y in 0..4 {
        for x in 0..12 {
            if x < 2 && y < 2 {
                corner_differs |= a.shade(x, y) != b.shade(x, y);
            } else {
                assert_eq!(a.shade(x, y), b.shade(x, y), "cell ({x}, {y})");
            }
        }
    }
    assert!(corner_differs, "the painted corner is drawn otherwise");
}

#[test]
fn an_empty_or_transparent_input_gives_empty_cells() {
    let empty = Source {
        width: 0,
        height: 0,
        rgba: Vec::new().into(),
    };
    let transparent = picture(64, 64, |x, y| [x as u8, y as u8, 9, 0]);
    // Three by three pixels: less than half of any cell.
    let tiny = picture(3, 3, |_, _| [200, 10, 10, 255]);
    let opaque = scene(32, 32, 8);
    let cases = [
        (empty.clone(), ColourSource::FromImage(16), ega()),
        (transparent, ColourSource::FromImage(16), ega()),
        (tiny.clone(), ColourSource::FromImage(16), ega()),
        (tiny, ColourSource::Drawing, ega()),
        (empty, ColourSource::Drawing, ega()),
        // Nothing to draw with: a picture, but a palette without a colour.
        (opaque, ColourSource::Drawing, Vec::new()),
    ];
    for (index, (source, colours, palette)) in cases.into_iter().enumerate() {
        for method in [
            Method::Shape,
            Method::Density,
            Method::Edges,
            Method::Blocks,
        ] {
            let mut engine =
                Engine::new(input(vec![source.clone()], 4, 2, vga(), palette.clone())).unwrap();
            let settings = Settings {
                method,
                colours,
                ..Settings::default()
            };
            engine.set(&plan(settings, Frames::All));
            run(&mut engine);
            let (ranked, drawn) = engine.ranked(0).unwrap();
            let what = format!("case {index}, {method:?}");
            for y in 0..2 {
                for x in 0..4 {
                    assert!(ranked.candidates(x, y).is_empty(), "{what}: ({x}, {y})");
                }
            }
            if index < 2 {
                assert!(drawn.is_empty(), "{what}: no colour drawn from nothing");
            }
            let selected = selection(&engine, 0, &settings, &GlyphChoices::default());
            let result = converted(&[&selected], &drawn, &palette);
            assert!(result.colors.is_empty(), "{what}");
            for y in 0..2 {
                for x in 0..4 {
                    assert_eq!(result.grids[0].get(x, y), Some(Cell::EMPTY), "{what}");
                }
            }
        }
    }
}

#[test]
fn an_input_that_cannot_be_converted_is_refused() {
    let good = || picture(16, 16, |_, _| [1, 2, 3, 255]);
    let refused = |input: Input| Engine::new(input).err();
    assert_eq!(
        refused(input(vec![good()], 0, 2, vga(), ega())),
        Some(ConvertError::EmptyGrid)
    );
    let mut none = input(vec![good()], 2, 1, vga(), ega());
    none.frames.clear();
    assert_eq!(refused(none), Some(ConvertError::NoFrame));
    let short = Source {
        width: 16,
        height: 16,
        rgba: vec![0; 16 * 16 * 4 - 1].into(),
    };
    assert_eq!(
        refused(input(vec![good(), short], 2, 1, vga(), ega())),
        Some(ConvertError::FrameSize)
    );
    let long = Source {
        width: 2,
        height: 2,
        rgba: vec![0; 17].into(),
    };
    assert_eq!(
        refused(input(vec![long], 2, 1, vga(), ega())),
        Some(ConvertError::FrameSize)
    );
    // 1 024 by 1 024 cells of 8 by 16 pixels: twice the most pixels a drawing may have.
    assert_eq!(
        refused(input(vec![good()], 1024, 1024, vga(), ega())),
        Some(ConvertError::TooLarge)
    );
    assert_eq!(
        refused(input(vec![good()], 1025, 1, vga(), ega())),
        Some(ConvertError::TooLarge)
    );
    // 1 024 by 512 cells: the most pixels a drawing may have, but 2.4 GB of image planes.
    assert_eq!(
        refused(input(vec![good()], 1024, 512, vga(), ega())),
        Some(ConvertError::TooLarge)
    );
    // 1 024 by 64 cells: 8.4 million pixels, 302 MB of image planes.
    assert!(refused(input(vec![good()], 1024, 64, vga(), ega())).is_none());
}

#[test]
fn a_refusal_says_why_in_words() {
    let said = [
        (
            ConvertError::TooLarge,
            "This drawing is too large to convert.",
        ),
        (ConvertError::NoFrame, "The image holds no picture."),
        (ConvertError::FrameSize, "The image could not be read."),
        (ConvertError::EmptyGrid, "The drawing has no cells."),
    ];
    for (error, words) in said {
        assert_eq!(error.to_string(), words);
        let boxed: Box<dyn std::error::Error> = Box::new(error);
        assert_eq!(boxed.to_string(), words);
    }
}

#[test]
fn an_input_over_the_memory_limit_is_refused() {
    let frame = picture(16, 16, |_, _| [1, 2, 3, 255]);
    // 120 by 60 cells of 8 by 16 pixels: the image planes of one frame are 36 bytes for each of
    // 921 600 pixels, 33 MB; the selection of a frame is 12 bytes for each of its 7 200 cells.
    // The planes of one frame and the selections of 5 829 frames fit; of 5 830, they do not.
    let planes = planes_of_a_frame(120, 60);
    let selection = 120 * 60 * 12;
    let most = ((MAX_ENGINE_BYTES - planes) / selection) as usize;
    assert_eq!(most, 5_829);
    let frames = |count: usize| input(vec![frame.clone(); count], 120, 60, vga(), ega());
    assert!(Engine::new(frames(1)).is_ok(), "one frame of the drawing");
    assert!(
        Engine::new(frames(17)).is_ok(),
        "more frames than whole planes fit"
    );
    assert!(Engine::new(frames(most)).is_ok(), "as many frames as fit");
    assert_eq!(
        Engine::new(frames(most + 1)).err(),
        Some(ConvertError::TooLarge),
        "one frame more"
    );
    // A still drawing whose planes alone are past the limit: 1 024 by 256 cells, 1.2 GB.
    assert_eq!(
        Engine::new(input(vec![frame.clone()], 1024, 256, vga(), ega())).err(),
        Some(ConvertError::TooLarge)
    );
}

/// Steps `engine` by `units` a step until `reached` holds, then `more` steps further, the plan
/// never ending on the way: what leaves a stage under way.
fn step_until(engine: &mut Engine, units: u64, reached: impl Fn(&Engine) -> bool, more: usize) {
    let mut steps = 0;
    while !reached(engine) {
        assert!(
            !engine.step_within(units).done,
            "the plan ended before the point to stop at"
        );
        steps += 1;
        assert!(steps < 1_000_000, "the point to stop at comes");
    }
    for _ in 0..more {
        assert!(!engine.step_within(units).done, "the plan ended too soon");
    }
}

#[test]
fn a_plan_changed_mid_computation_ends_as_the_last_plan_alone() {
    let frames = vec![scene(64, 48, 12), tiles(64, 48)];
    let fresh = || Engine::new(input(frames.clone(), 8, 3, vga(), ega())).unwrap();
    let a = Settings {
        colours: ColourSource::FromImage(8),
        sharpen: 20,
        ..Settings::default()
    };
    // Other image settings, which change the edges of the picture, not only its lightness.
    let b = Settings {
        method: Method::Edges,
        contrast: 60,
        gamma: 15,
        edge_threshold: 20,
        ..a
    };
    // The image settings of A again, with Edges.
    let c = Settings {
        method: Method::Edges,
        edge_threshold: 35,
        ..a
    };

    let mut engine = fresh();
    // A, left in the middle of its clustering.
    engine.set(&plan(a, Frames::All));
    step_until(&mut engine, 100, |engine| engine.starts().colours == 1, 30);
    // B, left in the middle of the edge map of its frame, mapped from its own picture.
    engine.set(&plan(b, Frames::One(1)));
    step_until(&mut engine, 100, |engine| engine.starts().edges == 1, 3);
    // C, to the end: the pictures, the colours and the edge maps are made anew from the image
    // settings of A.
    engine.set(&plan(c, Frames::All));
    run(&mut engine);
    let starts = engine.starts();
    assert_eq!(
        starts.samples, 6,
        "the colours read each frame twice, once for every plan; C samples each once more"
    );
    assert_eq!((starts.colours, starts.edges), (3, 3));

    let mut alone = fresh();
    alone.set(&plan(c, Frames::All));
    run(&mut alone);
    assert_same_rankings(
        &rankings(&engine),
        &rankings(&alone),
        "A, then B, then C, against C alone",
    );
}

#[test]
fn a_plan_left_and_taken_up_again_ends_as_that_plan_alone() {
    let frames = vec![scene(64, 48, 13), tiles(64, 48)];
    let fresh = || Engine::new(input(frames.clone(), 8, 3, vga(), ega())).unwrap();
    let a = Settings {
        colours: ColourSource::FromImage(8),
        dither: 30,
        ..Settings::default()
    };
    let b = Settings {
        method: Method::Edges,
        brightness: 30,
        contrast: 40,
        ..a
    };

    let mut engine = fresh();
    // A, left in the middle of the ranking of its first frame.
    engine.set(&plan(a, Frames::All));
    step_until(
        &mut engine,
        2_000,
        |engine| engine.starts().rankings == 1,
        2,
    );
    assert_eq!(engine.starts().colours, 1);
    // B, left in the middle of its own clustering, drawn from the pixels kept while A ran: no
    // picture is adjusted for it.
    engine.set(&plan(b, Frames::One(1)));
    step_until(&mut engine, 100, |engine| engine.starts().colours == 2, 20);
    assert_eq!(engine.starts().images, 1);
    // A again, to the end.
    engine.set(&plan(a, Frames::All));
    run(&mut engine);
    let starts = engine.starts();
    assert_eq!(
        starts.samples, 6,
        "the colours read each frame twice, once for every plan; the first frame kept its \
         planes for its ranking, the second is sampled once more"
    );
    assert_eq!(
        starts.colours, 2,
        "the colours of A were kept beside the clustering of B"
    );
    assert_eq!(
        starts.rankings, 3,
        "B, a preview of the second frame, let go of the ranking of the first under way: it \
         starts again"
    );

    let mut alone = fresh();
    alone.set(&plan(a, Frames::All));
    run(&mut alone);
    assert_same_rankings(
        &rankings(&engine),
        &rankings(&alone),
        "A, then B, then A, against A alone",
    );
}

#[test]
fn a_new_engine_knows_its_font_and_waits_for_a_plan() {
    let mut engine = Engine::new(input(vec![scene(16, 16, 9)], 2, 1, vga(), ega())).unwrap();
    assert_eq!(engine.glyphs().len(), vga().glyphs().len());
    assert!(engine.has_blocks());
    assert_eq!(engine.frame_count(), 1);
    assert!(engine.ranked(0).is_none());
    assert_eq!(engine.progress(), (0, 0));
    assert_eq!(
        engine.step(),
        Stepped {
            cost: 0,
            done: true
        }
    );

    let mut rng = Lcg::new(5);
    let no_blocks = Engine::new(input(
        vec![scene(16, 16, 9)],
        2,
        1,
        invented_font(8, 16, &mut rng),
        ega(),
    ))
    .unwrap();
    assert!(!no_blocks.has_blocks());

    // A frame beyond the last ranks nothing; one frame ranks that frame alone.
    let frames = vec![scene(16, 16, 10), scene(16, 16, 11)];
    let mut engine = Engine::new(input(frames, 2, 1, vga(), ega())).unwrap();
    let drawing = Settings {
        colours: ColourSource::Drawing,
        ..Settings::default()
    };
    engine.set(&plan(drawing, Frames::One(7)));
    assert_eq!(
        engine.step(),
        Stepped {
            cost: 0,
            done: true
        }
    );
    engine.set(&plan(drawing, Frames::One(1)));
    run(&mut engine);
    assert!(engine.ranked(0).is_none());
    assert!(engine.ranked(1).is_some());
    assert_eq!(
        engine.starts().samples,
        1,
        "the other frame is not even sampled"
    );
}

/// `source` with holes in it: a pixel in seven bare, and a pixel in ten at a coverage of 40 %
/// and another at 60 %, on either side of the half that makes a pixel count among the colours.
fn faded(source: Source) -> Source {
    let mut rgba = source.rgba.to_vec();
    for (i, pixel) in rgba.chunks_mut(4).enumerate() {
        pixel[3] = match (i % 7, i % 10) {
            (0, _) => 0,
            (_, 0) => 102,
            (_, 5) => 153,
            _ => 255,
        };
    }
    Source {
        rgba: rgba.into(),
        ..source
    }
}

/// The bytes of image planes one frame of a drawing of `cols` by `rows` cells of 8 by 16 pixels
/// needs: 16 for the samples, 16 for the adjusted picture and 4 for the edge map, a pixel.
fn planes_of_a_frame(cols: u64, rows: u64) -> u64 {
    cols * 8 * rows * 16 * 36
}

/// The colours drawn from `frames` laid 1:1 over the drawing, as they were drawn before the
/// engine went one frame at a time: every frame sampled and adjusted whole with `settings`,
/// then one covered pixel in so many of all of them clustered into `n` colours.
fn colours_of_whole_frames(frames: &[Source], settings: &Settings, n: u8) -> Vec<Rgb> {
    let font = vga();
    let stages = Stages::new(&frames[0], &font, CellShape::Native);
    let pictures: Vec<Picture> = frames
        .iter()
        .map(|frame| stages.adjust_charged(&stages.sample(frame), settings).0)
        .collect();
    let pictures: Vec<&Picture> = pictures.iter().collect();
    colours_from_image(&pictures, n).rgb().to_vec()
}

#[test]
fn an_animation_keeps_the_planes_of_one_frame_at_a_time() {
    // Twenty frames of 6 by 2 cells. Edges, so that a frame has all three planes.
    let frames: Vec<Source> = (0..20).map(|k| scene(48, 32, 40 + k)).collect();
    let mut engine = Engine::new(input(frames, 6, 2, vga(), ega())).unwrap();
    let one_frame = planes_of_a_frame(6, 2);
    let mut settings = Settings {
        method: Method::Edges,
        colours: ColourSource::FromImage(8),
        sharpen: 20,
        edge_threshold: 10,
        ..Settings::default()
    };
    let held = |engine: &Engine, what: &str| {
        let peak = engine.peak_plane_bytes();
        assert!(
            peak <= 2 * one_frame,
            "{what}: {peak} bytes of planes held at once, more than two frames of {one_frame}"
        );
    };
    // Every frame ranked, the colours drawn from all of them on the way.
    engine.set(&plan(settings, Frames::All));
    run(&mut engine);
    held(&engine, "every frame");
    assert!(
        engine.peak_plane_bytes() >= one_frame,
        "the counter counts the planes of a frame"
    );
    // The preview of one frame, a slider moved, then Apply.
    engine.set(&plan(settings, Frames::One(7)));
    run(&mut engine);
    settings.brightness = 20;
    engine.set(&plan(settings, Frames::One(7)));
    run(&mut engine);
    held(&engine, "a preview");
    let glyphs = GlyphChoices::default();
    engine.start_apply(
        &plan(settings, Frames::One(7)),
        &Choices {
            glyphs: &glyphs,
            rules: &[],
            variants: 0,
            seed: 0,
        },
    );
    run(&mut engine);
    held(&engine, "Apply");
    assert_eq!(engine.selections().map(<[Selection]>::len), Some(20));
}

#[test]
fn the_colours_of_an_animation_need_no_whole_frame_kept() {
    // Twenty frames of 96 by 64 pixels with holes: about 95 000 covered pixels, more than the
    // 65 536 the colours read, so one in two, the count running on from frame to frame. The
    // image settings sharpen, so that a pixel kept for the colours needs the pixels around it.
    let frames: Vec<Source> = (0..20).map(|k| faded(scene(96, 64, 60 + k))).collect();
    let settings = Settings {
        colours: ColourSource::FromImage(8),
        sharpen: 30,
        gamma: 14,
        brightness: 10,
        contrast: -10,
        ..Settings::default()
    };
    let mut engine = Engine::new(input(frames.clone(), 12, 4, vga(), ega())).unwrap();
    engine.set(&plan(settings, Frames::One(19)));
    run(&mut engine);
    let colours = engine.ranked(19).unwrap().1.rgb().to_vec();
    assert_eq!(
        colours,
        colours_of_whole_frames(&frames, &settings, 8),
        "the colours of every frame adjusted whole"
    );
    // What the engine drew from these frames before it went one frame at a time.
    let today = [
        (104, 96, 236),
        (133, 92, 217),
        (118, 123, 219),
        (182, 99, 213),
        (134, 146, 206),
        (224, 109, 181),
        (135, 169, 184),
        (200, 161, 178),
    ]
    .map(|(r, g, b)| Rgb::new(r, g, b));
    assert_eq!(colours, today);
    let picks = engine.colour_picks();
    assert!(
        (40_000..=65_536).contains(&picks),
        "{picks} pixels kept for the colours"
    );
    assert_eq!(
        engine.starts().images,
        1,
        "no frame but the one shown is adjusted whole"
    );
    assert!(engine.peak_plane_bytes() <= 2 * planes_of_a_frame(12, 4));
}

#[test]
fn an_image_slider_does_not_adjust_whole_frames_for_the_colours() {
    let frames: Vec<Source> = (0..4).map(|k| faded(scene(96, 64, 50 + k))).collect();
    let mut engine = Engine::new(input(frames.clone(), 12, 4, vga(), ega())).unwrap();
    let mut settings = Settings {
        colours: ColourSource::FromImage(8),
        ..Settings::default()
    };
    engine.set(&plan(settings, Frames::One(1)));
    run(&mut engine);
    let first = engine.starts();
    assert_eq!(
        (first.images, first.colours),
        (1, 1),
        "the frame shown alone is adjusted whole"
    );
    let picks = engine.colour_picks();
    assert!((1..=65_536).contains(&picks), "{picks} pixels kept");
    let mut before = first;
    for moved in [
        Settings {
            brightness: 20,
            ..settings
        },
        Settings {
            sharpen: 60,
            ..settings
        },
        Settings {
            gamma: 15,
            contrast: 30,
            sharpen: 10,
            ..settings
        },
    ] {
        settings = moved;
        engine.set(&plan(settings, Frames::One(1)));
        run(&mut engine);
        let after = engine.starts();
        assert_eq!(
            after.samples, first.samples,
            "{settings:?}: no frame sampled again"
        );
        assert_eq!(
            (after.images, after.colours),
            (before.images + 1, before.colours + 1),
            "{settings:?}: the colours anew, and the frame shown alone adjusted anew"
        );
        assert_eq!(
            engine.colour_picks(),
            picks,
            "{settings:?}: the same pixels"
        );
        assert_eq!(
            engine.ranked(1).unwrap().1.rgb(),
            colours_of_whole_frames(&frames, &settings, 8),
            "{settings:?}: the colours of every frame adjusted whole"
        );
        before = after;
    }
}

#[test]
fn a_preview_keeps_the_ranking_of_the_frame_it_shows_only() {
    let frames: Vec<Source> = (0..6).map(|k| scene(32, 32, 70 + k)).collect();
    let mut engine = Engine::new(input(frames, 4, 2, vga(), ega())).unwrap();
    let settings = Settings {
        colours: ColourSource::FromImage(8),
        ..Settings::default()
    };
    for frame in 0..6 {
        engine.set(&plan(settings, Frames::One(frame)));
        assert!(
            engine.frames_ranked() <= 1,
            "frame {frame}: the others let go"
        );
        run(&mut engine);
        assert_eq!(engine.frames_ranked(), 1, "frame {frame}");
        assert!(engine.ranked(frame).is_some());
    }
    // Going back to a frame ranks it again.
    let rankings = engine.starts().rankings;
    engine.set(&plan(settings, Frames::One(0)));
    run(&mut engine);
    assert_eq!(engine.starts().rankings, rankings + 1);
    assert_eq!(engine.frames_ranked(), 1);
    // Every frame, through `set`, keeps every ranking, as documented.
    engine.set(&plan(settings, Frames::All));
    run(&mut engine);
    assert_eq!(engine.frames_ranked(), 6);
}

#[test]
fn most_cells_is_the_limit_engine_new_checks() {
    let frame = picture(16, 16, |_, _| [1, 2, 3, 255]);
    // A drawing of exactly `cells` cells, each side within `MAX_CANVAS`, when there is one.
    let shape_of = |cells: u64| {
        (cells.div_ceil(1024)..=1024)
            .find(|rows| cells.is_multiple_of(*rows) && cells / rows <= 1024)
            .map(|rows| ((cells / rows) as u32, rows as u32))
    };
    let mut checked = 0;
    for count in [1, 2, 3, 7, 40, 100, 333, 1000, 4000, 5000, 8000] {
        let most = most_cells(8, 16, count);
        let (Some((cols, rows)), Some((over_cols, over_rows))) =
            (shape_of(most), shape_of(most + 1))
        else {
            continue;
        };
        let frames =
            |cols: u32, rows: u32| input(vec![frame.clone(); count], cols, rows, vga(), ega());
        assert!(
            Engine::new(frames(cols, rows)).is_ok(),
            "{count} frames: {most} cells pass"
        );
        assert_eq!(
            Engine::new(frames(over_cols, over_rows)).err(),
            Some(ConvertError::TooLarge),
            "{count} frames: {} cells do not",
            most + 1
        );
        checked += 1;
    }
    assert!(checked >= 3, "{checked} frame counts had both sizes");
    // One frame of VGA cells natively: about 116 000 cells; squared (16 by 16), half as many.
    assert_eq!(most_cells(8, 16, 1), 536_870_912 / (128 * 36 + 12));
    assert_eq!(most_cells(16, 16, 1), 536_870_912 / (256 * 36 + 12));
    // More frames, fewer cells: 120 by 60 cells fit 5 829 frames, not 5 830.
    assert!(most_cells(8, 16, 5_829) >= 7_200 && most_cells(8, 16, 5_830) < 7_200);
}

#[test]
fn apply_gives_the_selections_the_preview_gives() {
    let frames: Vec<Source> = (0..3).map(|k| scene(64, 48, 30 + k)).collect();
    let fresh = || Engine::new(input(frames.clone(), 8, 3, vga(), ega())).unwrap();
    let mut engine = fresh();
    let settings = Settings {
        colours: ColourSource::FromImage(8),
        dither: 30,
        variants: 40,
        seed: 7,
        ..Settings::default()
    };
    let mut plan = plan(settings, Frames::One(0));
    let chosen = glyphs_of(&engine, "#@");
    plan.glyphs.ban(chosen[0]);
    plan.glyphs.favour(chosen[1]);
    engine.set(&plan);
    run(&mut engine);
    // A rule made by a click on a cell of the first frame, as the workshop makes it.
    let (ranked, _) = engine.ranked(0).unwrap();
    let plain = select(
        &ranked,
        &Choices {
            glyphs: &plan.glyphs,
            rules: &[],
            variants: settings.variants,
            seed: settings.seed,
        },
    );
    let from = plain.shade(3, 1).expect("the cell is covered");
    let rules = [Rule {
        from,
        to: Shade::flat(0),
    }];
    let choices = Choices {
        glyphs: &plan.glyphs,
        rules: &rules,
        variants: settings.variants,
        seed: settings.seed,
    };
    // What the preview shows of each frame.
    let mut previews = Vec::new();
    for frame in 0..3 {
        plan.frames = Frames::One(frame);
        engine.set(&plan);
        run(&mut engine);
        let (ranked, colours) = engine.ranked(frame).unwrap();
        previews.push((select(&ranked, &choices), colours));
    }
    assert!(previews[0].0.rule_cells()[0] > 0, "the rule replaces cells");

    // Apply, the frame of the plan whatever it is: every frame, the rankings the preview made
    // selected again.
    engine.start_apply(&plan, &choices);
    assert!(
        engine.selections().is_none(),
        "nothing before the work is done"
    );
    run(&mut engine);
    let applied = engine
        .selections()
        .expect("the apply work is done")
        .to_vec();
    assert_eq!(applied.len(), 3);
    for (frame, (preview, colours)) in previews.iter().enumerate() {
        assert_eq!(applied[frame], *preview, "frame {frame}");
        assert_eq!(engine.selection_colours().unwrap().rgb(), colours.rgb());
        assert!(
            engine.ranked(frame).is_none(),
            "frame {frame}: only its selection is kept"
        );
    }
    let refs: Vec<&Selection> = applied.iter().collect();
    let previewed: Vec<&Selection> = previews.iter().map(|(selection, _)| selection).collect();
    assert_eq!(
        converted(&refs, engine.selection_colours().unwrap(), &ega()),
        converted(&previewed, &previews[0].1, &ega())
    );

    // A fresh engine, with no preview, ranks every frame step by step to the same selections.
    let mut straight = fresh();
    straight.start_apply(&plan, &choices);
    let steps = run(&mut straight);
    // The costliest piece: a cell with every glyph scored, 32 ranked exactly and the favourite.
    let share = STEP_UNITS + cell_units(128, vga().glyphs().len(), 33, 16);
    assert!(steps.len() > 1, "step by step");
    for stepped in &steps {
        assert!(stepped.cost <= share, "a step cost {}", stepped.cost);
    }
    assert_eq!(straight.selections(), Some(applied.as_slice()));
    // A plan set afterwards ends the apply work.
    straight.set(&plan);
    assert!(straight.selections().is_none());
}

#[test]
fn a_rendered_drawing_converts_back_through_the_engine() {
    let mut rng = Lcg::new(2029);
    let fonts = [
        invented_font(8, 16, &mut rng),
        invented_font(7, 9, &mut rng),
        vga(),
    ];
    for (index, font) in fonts.into_iter().enumerate() {
        for shape in [CellShape::Native, CellShape::Square] {
            let palette = Palette::from_colors(
                (0..6)
                    .map(|_| Rgb::new(rng.byte(), rng.byte(), rng.byte()))
                    .collect(),
            );
            let drawing = random_drawing(12, 6, &font, 6, &mut rng);
            let before =
                render_grid(&drawing, &font, shape, &palette, 1).expect("the drawing renders");
            let source = Source {
                width: before.width,
                height: before.height,
                rgba: before.rgba.clone().into(),
            };
            let mut input = input(vec![source], 12, 6, font.clone(), palette.colors().to_vec());
            input.shape = shape;
            let mut engine = Engine::new(input).unwrap();
            let settings = Settings {
                colours: ColourSource::Drawing,
                ..Settings::default()
            };
            engine.set(&plan(settings, Frames::All));
            run(&mut engine);
            let choices = GlyphChoices::default();
            let selected = selection(&engine, 0, &settings, &choices);
            let result = converted(&[&selected], &engine.ranked(0).unwrap().1, palette.colors());
            assert!(result.colors.is_empty(), "the palette holds every colour");
            let after = render_grid(&result.grids[0], &font, shape, &palette, 1)
                .expect("the result renders");
            if after != before {
                let geometry = CellGeometry::of(&font, shape);
                let pixel = before
                    .rgba
                    .chunks(4)
                    .zip(after.rgba.chunks(4))
                    .position(|(p, q)| p != q)
                    .unwrap() as u32;
                let (x, y) = (
                    pixel % before.width / geometry.cell_w,
                    pixel / before.width / geometry.cell_h,
                );
                panic!("font {index}, {shape:?}: cell ({x}, {y}) differs");
            }
        }
    }
}
