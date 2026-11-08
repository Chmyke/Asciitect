//! The animation clip: the koi pond of `koi-pond.asciitect`, two koi circling under the lily
//! pads, each thing that moves on a layer of its own. The clip walks the frames, shows the
//! onion skin, hides the lily pads and puts a koi in solo, draws a bubble with the pencil on the
//! layer of a koi, then plays the loop once. At the end the document differs from the file by
//! that bubble alone.

use super::*;
use asciitect_app::colors::swatch_name;
use asciitect_app::glyphs::glyph_name;
use asciitect_app::layout::TimelineHeight;
use asciitect_core::{Rgb, Tool};
use eframe::egui::Vec2;

const POND: &str = "../../packaging/site/art/koi-pond.asciitect";

/// Taller than the 800 of the showcase: the line of the tool options above the canvas and the
/// four rows of layers take the difference, and the pond keeps its 2x.
const SIZE: Vec2 = Vec2::new(1280.0, 880.0);

/// The layers, bottom first, as the timeline numbers them.
const WATER: usize = 0;
const KOI_1: usize = 2;
const PADS: usize = 3;

/// Glides to the widget called `label` and clicks it.
fn press(reel: &mut Reel, window: &mut Window, label: &str) {
    let to = window.get_by_label(label).rect().center();
    reel.glide(window, to, 4, &format!("to {label}"));
    reel.click(window, &format!("pick {label}"));
}

/// Two cells of open water ahead of the mouth of the first koi in `frame`: where its eyes are,
/// pushed away from the middle of its body.
fn ahead_of_koi(window: &Window, frame: usize) -> [(i32, i32); 2] {
    let doc = window.state().editor.session.doc();
    let eye = doc.font.by_char('·').expect("the font has a middle dot");
    let koi = doc.cel(KOI_1, frame).expect("the koi has a cel");
    let pads = doc.cel(PADS, frame).expect("the pads have a cel");
    let (mut body, mut eyes) = ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0));
    for y in 0..doc.rows() as i32 {
        for x in 0..doc.cols() as i32 {
            let cell = koi.get(x, y).unwrap();
            if cell.ink.is_some_and(|ink| ink.glyph == eye) {
                eyes = (eyes.0 + x as f32, eyes.1 + y as f32, eyes.2 + 1.0);
            }
            if cell.bg.is_some() {
                body = (body.0 + x as f32, body.1 + y as f32, body.2 + 1.0);
            }
        }
    }
    assert!(eyes.2 > 0.0, "the koi looks out of frame {frame}");
    let (ex, ey) = (eyes.0 / eyes.2, eyes.1 / eyes.2);
    let (dx, dy) = (ex - body.0 / body.2, ey - body.1 / body.2);
    let norm = dx.hypot(dy);
    let at = |d: f32| {
        let (x, y) = (
            (ex + dx / norm * d).round() as i32,
            (ey + dy / norm * d).round() as i32,
        );
        let free = |grid: &asciitect_core::Grid| {
            grid.get(x, y)
                .is_some_and(|c| c == asciitect_core::Cell::EMPTY)
        };
        assert!(free(koi) && free(pads), "open water at {x}, {y}");
        (x, y)
    };
    [at(3.0), at(5.0)]
}

/// Films the animation work on the koi pond, rendering at most `limit` images (0 replays it
/// without a picture).
pub(super) fn koi_clip(limit: usize) -> Reel {
    let mut app = App::new();
    app.editor = Editor::open(&repo(POND)).expect("the project opens");
    app.panels.timeline_height = TimelineHeight(215.0);
    let mut window = window_sized(app, SIZE);
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    assert_eq!(window.state().window_title(), "koi-pond - Asciitect");
    window.get_by_label("Animation").click();
    window.run();
    window.state_mut().editor.view.zoom_centered(2.0);
    window.run();
    assert_eq!(window.state().editor.view.zoom, 2.0);
    let original = window.state().editor.session.doc().clone();
    let names: Vec<&str> = original.layers().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["Water", "Koi 2", "Koi 1", "Lily pads"]);

    let mut reel = Reel::limited(center_of(&window, Role::Button, "Play"), limit);
    reel.frame(&mut window, "start (settled)");
    reel.frame(&mut window, "hold");

    // The frames one by one: the koi swim on.
    for number in 2..=4 {
        press(&mut reel, &mut window, &format!("Frame {number}"));
        assert_eq!(window.state().editor.session.frame(), number - 1);
    }

    // The onion skin: where the koi were a frame earlier, and where they go next.
    press(&mut reel, &mut window, "Onion skin");
    reel.frame(&mut window, "hold @800");
    press_button(&mut reel, &mut window, "Next frame");
    reel.frame(&mut window, "hold @600");
    press(&mut reel, &mut window, "Onion skin");

    // The lily pads float on the top layer: hidden, the koi show under them.
    let pads = format!("Layer {} visible", PADS + 1);
    press(&mut reel, &mut window, &pads);
    assert!(!window.state().editor.session.doc().layers()[PADS].visible);
    reel.frame(&mut window, "hold @1200");
    press(&mut reel, &mut window, &pads);
    assert!(window.state().editor.session.doc().layers()[PADS].visible);

    // One koi alone, then all of them again.
    let solo = format!("Layer {} solo", KOI_1 + 1);
    press(&mut reel, &mut window, &solo);
    assert_eq!(window.state().editor.session.solo(), Some(KOI_1));
    reel.frame(&mut window, "hold @1200");
    press(&mut reel, &mut window, &solo);
    assert_eq!(window.state().editor.session.solo(), None);

    // A tool: on the layer of the first koi, the pencil draws two bubbles (°) ahead of its mouth.
    let frame = window.state().editor.session.frame();
    press(
        &mut reel,
        &mut window,
        &format!("Layer {}, frame {}", KOI_1 + 1, frame + 1),
    );
    assert_eq!(window.state().editor.session.layer(), KOI_1);
    assert_eq!(window.state().editor.session.frame(), frame);
    press_button(&mut reel, &mut window, "Pencil");
    assert_eq!(window.state().editor.session.tool, Tool::Pencil);
    let doc = window.state().editor.session.doc();
    let bubble = doc.font.by_char('°').expect("the font has a degree sign");
    let glint = doc
        .palette
        .find(Rgb::from_hex("8fe3cf").unwrap())
        .expect("the pond has its glint color");
    let glyph = glyph_name(doc.font.get(bubble).unwrap());
    // The glyph sheet lives in the Typographer, behind the Animation tab.
    press(&mut reel, &mut window, "Typographer");
    press(&mut reel, &mut window, &glyph);
    assert_eq!(window.state().editor.session.brush.glyph, Some(bubble));
    press(&mut reel, &mut window, &swatch_name(glint));
    let spots = ahead_of_koi(&window, frame);
    for (x, y) in spots {
        let to = cell_center(&window, x, y);
        reel.glide(&mut window, to, 5, "to the water");
        reel.click(&mut window, "draw a bubble");
        let doc = window.state().editor.session.doc();
        let ink = doc.cel(KOI_1, frame).unwrap().get(x, y).unwrap().ink;
        assert_eq!(
            ink.map(|ink| ink.glyph),
            Some(bubble),
            "a bubble at {x}, {y}"
        );
    }
    reel.frame(&mut window, "hold @900");

    // The loop, once: an image each time the frame changes, kept as long as the frame lasts.
    let to = center_of(&window, Role::Button, "Play");
    reel.glide(&mut window, to, 5, "to Play");
    reel.click_unsettled(&mut window, "press Play");
    let length = window.state().editor.session.doc().frames().len();
    let mut shown = window.state().editor.session.frame();
    let mut since = 0.0;
    let mut changes = 0;
    while changes < length {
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
            reel.frame(&mut window, "play");
        }
        assert!(since < 5000.0, "the animation keeps playing");
    }
    let to = center_of(&window, Role::Button, "Pause");
    reel.glide(&mut window, to, 3, "to Pause");
    reel.click(&mut window, "pick Pause");
    reel.frame(&mut window, "poster hold @1200");

    // Nothing but the two bubbles has changed.
    let doc = window.state().editor.session.doc();
    for layer in [WATER, 1, KOI_1, PADS] {
        for f in 0..length {
            let (now, was) = (doc.cel(layer, f).unwrap(), original.cel(layer, f).unwrap());
            for y in 0..doc.rows() as i32 {
                for x in 0..doc.cols() as i32 {
                    let drawn = layer == KOI_1 && f == frame && spots.contains(&(x, y));
                    assert_eq!(
                        now.get(x, y) != was.get(x, y),
                        drawn,
                        "layer {layer} frame {f} at {x}, {y}"
                    );
                }
            }
        }
    }
    reel
}

#[test]
#[ignore = "films the koi pond: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_koi() {
    // It takes the place of the timeline clip of the page, `frames.gif`.
    koi_clip(usize::MAX).save(&out_dir().join("frames"));
}

#[test]
fn the_koi_clip_walks_the_frames_and_layers_and_draws_two_bubbles() {
    let reel = koi_clip(0);
    assert!(reel.images.is_empty());
}
