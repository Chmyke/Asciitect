//! The layers clips: an animation plays while the eyes of its layers are clicked, one layer
//! hidden after another from the top, then shown again in the reverse order. Three drawings are
//! filmed so that the best can be chosen: the koi pond (lily pads, then each koi), the cabin
//! under the rain (rain, cabin, pines) and the slime (face, slime, floor). At the end every
//! layer shows again and the drawing is the file's.

use super::*;
use asciitect_app::layout::TimelineHeight;
use eframe::egui::Vec2;

const SIZE: Vec2 = Vec2::new(1280.0, 880.0);

/// A drawing to film, the names of its layers bottom first, and how many of the top layers are
/// hidden in turn.
pub(super) struct Show {
    clip: &'static str,
    project: &'static str,
    layers: &'static [&'static str],
    hidden: usize,
}

pub(super) const KOI: Show = Show {
    clip: "layers-koi",
    project: "../../packaging/site/art/koi-pond.asciitect",
    layers: &["Water", "Koi 2", "Koi 1", "Lily pads"],
    hidden: 3,
};

pub(super) const CABIN: Show = Show {
    clip: "layers-cabin",
    project: "../../packaging/site/art/rain.asciitect",
    layers: &["Night", "Pines", "Cabin", "Rain"],
    hidden: 3,
};

pub(super) const SLIME: Show = Show {
    clip: "layers-slime",
    project: "../../packaging/site/art/layers.asciitect",
    layers: &["Floor", "Slime", "Face"],
    hidden: 2,
};

/// The images of a clip filmed while the animation plays: each image stays until the next one,
/// for the time the window spent between them.
struct Live {
    reel: Reel,
    window: Window,
    since: f64,
    shown: usize,
}

impl Live {
    /// One more image of the window as it is now; the previous one lasted until now.
    fn image(&mut self) {
        if let Some(last) = self.reel.tags.last_mut() {
            *last = format!("live @{}", self.since.round());
        }
        self.since = 0.0;
        self.reel.frame(&mut self.window, "live @0");
    }

    /// One frame of the window: an image when the animation shows another frame.
    fn step(&mut self) {
        self.window.step();
        self.since += STEP_MS;
        let now = self.window.state().editor.session.frame();
        if now != self.shown {
            self.shown = now;
            self.image();
        }
    }

    /// Lets `ms` pass.
    fn wait(&mut self, ms: f64) {
        for _ in 0..(ms / STEP_MS).round() as usize {
            self.step();
        }
    }

    /// One event, one frame of the window, one image.
    fn event(&mut self, event: Event) {
        if let Event::PointerMoved(pos) = &event {
            self.reel.pointer = *pos;
        }
        self.window.event(event);
        self.window.step();
        self.since += STEP_MS;
        self.shown = self.window.state().editor.session.frame();
        self.image();
    }

    /// Moves the pointer to `to`, easing in and out, a move every 100 ms.
    fn glide(&mut self, to: Pos2, moves: usize) {
        let from = self.reel.pointer;
        for i in 1..=moves {
            let t = i as f32 / moves as f32;
            let t = t * t * (3.0 - 2.0 * t);
            self.event(Event::PointerMoved(from + (to - from) * t));
            self.wait(100.0 - STEP_MS);
        }
    }

    /// Glides to the widget called `label` and clicks it.
    fn click(&mut self, label: &str) {
        let to = self.window.get_by_label(label).rect().center();
        self.glide(to, 5);
        let at = self.reel.pointer;
        self.event(button(at, PointerButton::Primary, true));
        self.wait(100.0);
        self.event(button(at, PointerButton::Primary, false));
    }

    fn visible(&self, layer: usize) -> bool {
        self.window.state().editor.session.doc().layers()[layer].visible
    }
}

/// Films `show`, rendering at most `limit` images (0 replays it without a picture).
pub(super) fn layers_clip(show: &Show, limit: usize) -> Reel {
    let mut app = App::new();
    app.editor = Editor::open(&repo(show.project)).expect("the project opens");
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
    assert_eq!(names, show.layers);

    let mut reel = Reel::limited(center_of(&window, Role::Button, "Play"), limit);
    reel.frame(&mut window, "start (settled)");
    let to = center_of(&window, Role::Button, "Play");
    reel.glide(&mut window, to, 4, "to Play");
    reel.click_unsettled(&mut window, "press Play");
    let shown = window.state().editor.session.frame();
    let mut live = Live {
        reel,
        window,
        since: 0.0,
        shown,
    };
    live.wait(1500.0);

    let top = show.layers.len() - 1;
    let order: Vec<usize> = (0..show.hidden).map(|n| top - n).collect();
    for &layer in &order {
        live.click(&format!("Layer {} visible", layer + 1));
        assert!(!live.visible(layer), "{} hidden", show.layers[layer]);
        live.wait(1600.0);
    }
    for &layer in order.iter().rev() {
        live.click(&format!("Layer {} visible", layer + 1));
        assert!(live.visible(layer), "{} shown", show.layers[layer]);
        live.wait(900.0);
    }
    live.wait(800.0);
    if let Some(last) = live.reel.tags.last_mut() {
        *last = format!("poster live @{}", live.since.round().max(100.0));
    }
    assert!(
        live.window.state().editor.session.doc() == &original,
        "the drawing is the file's"
    );
    live.reel
}

#[test]
#[ignore = "films the layers: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_layers() {
    for show in [KOI, CABIN, SLIME] {
        layers_clip(&show, usize::MAX).save(&out_dir().join(show.clip));
    }
}

#[test]
fn the_layers_clips_hide_the_top_layers_and_show_them_again() {
    for show in [KOI, CABIN, SLIME] {
        assert!(layers_clip(&show, 0).images.is_empty());
    }
}
