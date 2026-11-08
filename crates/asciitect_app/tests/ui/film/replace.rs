//! The Replace glyph clip: on `rain.asciitect`, a cabin under the rain, the rain is the glyph
//! `|` on a layer of its own. The clip plays the rain, opens the Replace glyph filter on that
//! layer, picks `|` then `*`, and the drawing shows the snow at once; on every frame, Apply,
//! and the snow falls. At the end every `|` of the rain is a `*`, and nothing else changed.

use super::*;
use asciitect_app::glyphs::glyph_name;
use asciitect_app::layout::TimelineHeight;
use asciitect_core::Cell;
use asciitect_core::effects::ParamValue;
use asciitect_text::{EffectText, Phrase, ToolText};
use eframe::egui::{self, Rect, Vec2};
use egui_kittest::kittest::NodeT;

const RAIN: &str = "../../packaging/site/art/rain.asciitect";
/// As the koi clips: the four rows of layers show under a canvas that keeps its 2x.
const SIZE: Vec2 = Vec2::new(1280.0, 880.0);
const RAIN_LAYER: usize = 3;

/// Where the filter panel lies, once drawn.
fn panel(window: &Window) -> Rect {
    window
        .ctx
        .memory(|memory| memory.area_rect(egui::Id::new("filters")))
        .expect("the filter panel is drawn")
}

/// The widget of the filter panel called `label` (not its label text).
fn in_panel(window: &Window, label: &str) -> Pos2 {
    let area = panel(window).expand(0.5);
    let found: Vec<_> = window
        .query_all_by_label(label)
        .filter(|node| area.contains_rect(node.rect()))
        .filter(|node| node.accesskit_node().role() != Role::Label)
        .collect();
    assert_eq!(found.len(), 1, "{} widgets called {label}", found.len());
    found[0].rect().center()
}

/// Glides to `to` and clicks there.
fn click_at(reel: &mut Reel, window: &mut Window, to: Pos2, what: &str) {
    reel.glide(window, to, 5, &format!("to {what}"));
    reel.click(window, &format!("pick {what}"));
}

/// Opens the glyph picker of the setting `setting`, scrolls it with the wheel until the glyph
/// `ch` shows, and clicks it.
fn pick_glyph(reel: &mut Reel, window: &mut Window, setting: &str, ch: char) {
    let button = in_panel(window, setting);
    click_at(reel, window, button, setting);
    let doc = window.state().editor.session.doc();
    let name = glyph_name(doc.font.get(doc.font.by_char(ch).unwrap()).unwrap());
    let shown = |window: &Window| window.query_all_by_label(&name).next().is_some();
    if !shown(window) {
        reel.glide(window, button + vec2(0.0, 90.0), 4, "into the picker");
        for _ in 0..60 {
            if shown(window) {
                break;
            }
            reel.event(
                window,
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -36.0),
                    modifiers: egui::Modifiers::NONE,
                    phase: egui::TouchPhase::Move,
                },
                "scroll @60",
            );
        }
        window.run();
        // One more row, so that the glyph is not on the edge.
        reel.event(
            window,
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -36.0),
                modifiers: egui::Modifiers::NONE,
                phase: egui::TouchPhase::Move,
            },
            "scroll @60",
        );
        window.run();
    }
    let found: Vec<Pos2> = window
        .query_all_by_label(&name)
        .map(|node| node.rect().center())
        .collect();
    assert_eq!(found.len(), 1, "{} entries {name}", found.len());
    click_at(reel, window, found[0], &name);
}

/// Plays `turns` loops of the animation, an image each time the frame changes.
fn play(reel: &mut Reel, window: &mut Window, turns: usize) {
    let to = center_of(window, Role::Button, "Play");
    reel.glide(window, to, 5, "to Play");
    reel.click_unsettled(window, "press Play");
    let length = window.state().editor.session.doc().frames().len();
    let mut shown = window.state().editor.session.frame();
    let (mut since, mut changes) = (0.0, 0);
    while changes < turns * length {
        window.step();
        since += STEP_MS;
        let now = window.state().editor.session.frame();
        if now != shown {
            if let Some(last) = reel.tags.last_mut() {
                *last = format!("play @{}", since.round());
            }
            shown = now;
            changes += 1;
            since = 0.0;
            reel.frame(window, "play");
        }
        assert!(since < 5000.0, "the animation keeps playing");
    }
    let to = center_of(window, Role::Button, "Pause");
    reel.glide(window, to, 3, "to Pause");
    reel.click(window, "pick Pause");
}

/// Films the rain turned into snow, rendering at most `limit` images (0 replays it without a
/// picture).
pub(super) fn replace_clip(limit: usize) -> Reel {
    let mut app = App::new();
    app.editor = Editor::open(&repo(RAIN)).expect("the project opens");
    app.editor.mark_saved(PathBuf::from("cabin.asciitect"));
    app.panels.timeline_height = TimelineHeight(215.0);
    let mut window = window_sized(app, SIZE);
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    window.get_by_label("Animation").click();
    window.run();
    window.state_mut().editor.view.zoom_centered(2.0);
    window.run();
    assert_eq!(window.state().editor.view.zoom, 2.0);
    let original = window.state().editor.session.doc().clone();
    let names: Vec<&str> = original.layers().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Night", "Pines", "Cabin", "Rain"]);

    let mut reel = Reel::limited(center_of(&window, Role::Button, "Play"), limit);
    reel.frame(&mut window, "start (settled)");
    play(&mut reel, &mut window, 2);

    // The rain layer, then the filter.
    let cel = format!("Layer {}, frame 1", RAIN_LAYER + 1);
    let to = window.get_by_label(&cel).rect().center();
    click_at(&mut reel, &mut window, to, &cel);
    assert_eq!(window.state().editor.session.layer(), RAIN_LAYER);
    let filters = EffectText::Filters.show();
    let to = center_of(&window, Role::Button, &filters);
    click_at(&mut reel, &mut window, to, &filters);
    let to = center_of(&window, Role::Button, "Replace glyph");
    click_at(&mut reel, &mut window, to, "Replace glyph");
    reel.frame(&mut window, "hold @600");

    pick_glyph(&mut reel, &mut window, "From", '|');
    reel.frame(&mut window, "hold @500");
    pick_glyph(&mut reel, &mut window, "To", '*');
    let doc = window.state().editor.session.doc();
    let (bar, star) = (doc.font.by_char('|'), doc.font.by_char('*'));
    let settings = window
        .state()
        .editor
        .session
        .filter_settings()
        .expect("a filter is open")
        .values()
        .to_vec();
    assert_eq!(settings, [ParamValue::Glyph(bar), ParamValue::Glyph(star)]);
    reel.frame(&mut window, "hold @1400");

    let all_frames = ToolText::FillAllFrames.show();
    let to = in_panel(&window, &all_frames);
    click_at(&mut reel, &mut window, to, &all_frames);
    assert!(window.state().editor.session.filter_all_frames());
    let to = in_panel(&window, "Apply");
    click_at(&mut reel, &mut window, to, "Apply");
    reel.frame(&mut window, "hold @700");

    play(&mut reel, &mut window, 3);
    reel.frame(&mut window, "poster hold @1500");

    // Every drop of every frame is a snowflake, in the same place and color; nothing else moved.
    let doc = window.state().editor.session.doc();
    let (bar, star) = (
        doc.font.by_char('|').unwrap(),
        doc.font.by_char('*').unwrap(),
    );
    for f in 0..doc.frames().len() {
        for layer in 0..RAIN_LAYER {
            assert_eq!(
                doc.cel(layer, f),
                original.cel(layer, f),
                "layer {layer} of frame {f}"
            );
        }
        let (now, was) = (
            doc.cel(RAIN_LAYER, f).unwrap(),
            original.cel(RAIN_LAYER, f).unwrap(),
        );
        for y in 0..doc.rows() as i32 {
            for x in 0..doc.cols() as i32 {
                let (now, was) = (now.get(x, y).unwrap(), was.get(x, y).unwrap());
                let want = match was.ink {
                    Some(ink) if ink.glyph == bar => Cell {
                        ink: Some(asciitect_core::Ink { glyph: star, ..ink }),
                        ..was
                    },
                    _ => was,
                };
                assert_eq!(now, want, "frame {f} at {x}, {y}");
            }
        }
    }
    reel
}

#[test]
#[ignore = "films the Replace glyph filter: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_replace() {
    replace_clip(usize::MAX).save(&out_dir().join("replace"));
}

#[test]
fn the_replace_clip_turns_the_rain_into_snow_through_the_filter() {
    let reel = replace_clip(0);
    assert!(reel.images.is_empty());
}
