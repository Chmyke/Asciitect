//! Films the editor for the showcase page: the real interface, drawn off screen by the GPU
//! renderer, one PNG per image of the clip. `packaging/site/film.ps1` runs these tests, then
//! `packaging/site/make_gif.py` assembles the images into GIFs.
//!
//! The tests are ignored because they need a graphics adapter and write files. Each clip goes
//! to `$ASCIITECT_FILM_OUT/<clip>/`: `fNN.png` and `frames.log`, one line per image, whose tag
//! tells `make_gif.py` how long the image stays (`hold`, `settled`, `down`, or `@<ms>`) and
//! which image is the poster (`poster`, else the first `settled`).
//! `film_is_deterministic` proves that filming twice gives the same bytes. The third clip, the
//! creation timelapse, is in `film/timelapse.rs`; the fourth, a glyph redrawn while the drawing
//! follows, in `film/glyph.rs`.

use std::path::{Path, PathBuf};

use crate::common::*;
use asciitect_app::editor::Editor;
use asciitect_app::{App, frame};
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, PointerButton, Pos2, vec2};
use egui_kittest::kittest::Queryable;

mod glyph;
mod koi;
mod layers;
mod replace;
mod timelapse;

/// The document shown in both clips of the editor, and the animation of the second clip.
const CAMPFIRE: &str = "../../packaging/site/art/campfire.asciitect";
const ANIMATION: &str = "../../packaging/site/art/layers.asciitect";

/// Milliseconds of simulated time per frame of the window, which steps at 60 frames a second.
const STEP_MS: f64 = 1000.0 / 60.0;

/// Where the clips are written: named by the caller of the tests, never guessed.
fn out_dir() -> PathBuf {
    let dir = std::env::var_os("ASCIITECT_FILM_OUT")
        .expect("ASCIITECT_FILM_OUT names the folder the clips are written to");
    PathBuf::from(dir)
}

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// A window at the size of the showcase, with the theme the program sets at start, showing a
/// project opened the way the Open command opens it.
fn film_window(project: &str) -> Window {
    let mut app = App::new();
    app.editor = Editor::open(&repo(project)).expect("the project opens");
    window_sized(app, vec2(1280.0, 800.0))
}

/// Doubles the zoom, which fitting the whole drawing leaves at 1x, so the drawing fills the
/// canvas: the lower edge of the water is cut, the sky, the sun and the hills stay in sight.
fn zoom_on_the_sky(window: &mut Window) {
    let area = window.get_by_label("Canvas").rect();
    let editor = &window.state().editor;
    let (width, height) = frame::display(editor.session.doc(), editor.shown_shape(), u32::MAX).size;
    let image_px = vec2(width as f32, height as f32);
    let view = &mut window.state_mut().editor.view;
    view.zoom_centered(2.0);
    let size = image_px * view.zoom;
    // The top edge of the drawing on the top edge of the canvas, a little of its left edge cut.
    view.pan = (size - area.size()) * 0.5 - vec2(60.0, 0.0);
    window.run();
    assert!(window.state().editor.view.zoom >= 2.0);
}

/// The images of a clip, as PNG bytes, each with the tag that sets how long it stays.
struct Reel {
    pointer: Pos2,
    images: Vec<Vec<u8>>,
    tags: Vec<String>,
    /// Images past this count are not rendered (the scenario still runs): for the cheap test.
    limit: usize,
}

impl Reel {
    fn new(start: Pos2) -> Self {
        Self {
            pointer: start,
            images: vec![],
            tags: vec![],
            limit: usize::MAX,
        }
    }

    fn limited(start: Pos2, limit: usize) -> Self {
        Self {
            limit,
            ..Self::new(start)
        }
    }

    /// Renders the window as it is now, as one more image.
    fn frame(&mut self, window: &mut Window, tag: &str) {
        if self.images.len() >= self.limit {
            return;
        }
        let image = window.render().expect("the window renders off screen");
        let mut bytes = vec![];
        let mut encoder = png::Encoder::new(&mut bytes, image.width(), image.height());
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(image.as_raw()))
            .expect("the image encodes");
        self.images.push(bytes);
        self.tags.push(tag.to_owned());
    }

    /// One queued event, one frame of the window, one image.
    fn event(&mut self, window: &mut Window, event: Event, tag: &str) {
        if let Event::PointerMoved(pos) = &event {
            self.pointer = *pos;
        }
        window.event(event);
        window.step();
        self.frame(window, tag);
    }

    /// Moves the pointer in a straight line, easing in and out, one image per move.
    fn glide(&mut self, window: &mut Window, to: Pos2, moves: usize, tag: &str) {
        let from = self.pointer;
        for i in 1..=moves {
            let t = i as f32 / moves as f32;
            let t = t * t * (3.0 - 2.0 * t);
            self.event(window, Event::PointerMoved(from + (to - from) * t), tag);
        }
    }

    /// Press (one image), release, let the window settle (one image).
    fn click(&mut self, window: &mut Window, what: &str) {
        self.press_and_release(window, what);
        window.run();
        self.frame(window, &format!("{what} (settled)"));
    }

    /// The same, for a button after which the window never settles: a playing animation asks
    /// for another frame for ever.
    fn click_unsettled(&mut self, window: &mut Window, what: &str) {
        self.press_and_release(window, what);
        window.step();
        self.frame(window, &format!("{what} (up)"));
    }

    fn press_and_release(&mut self, window: &mut Window, what: &str) {
        let pos = self.pointer;
        self.event(
            window,
            button(pos, PointerButton::Primary, true),
            &format!("{what} (down)"),
        );
        window.event(button(pos, PointerButton::Primary, false));
        window.step();
    }

    /// Writes `<dir>/fNN.png` and `<dir>/frames.log`.
    fn save(&self, dir: &Path) {
        let _ = std::fs::remove_dir_all(dir);
        std::fs::create_dir_all(dir).expect("the clip folder is created");
        for (n, bytes) in self.images.iter().enumerate() {
            std::fs::write(dir.join(format!("f{n:03}.png")), bytes).expect("an image is written");
        }
        let log: Vec<String> = self
            .tags
            .iter()
            .enumerate()
            .map(|(n, tag)| format!("f{n:03} {tag}"))
            .collect();
        std::fs::write(dir.join("frames.log"), log.join("\n")).expect("the log is written");
    }
}

fn center_of(window: &Window, role: Role, label: &str) -> Pos2 {
    window.get_by_role_and_label(role, label).rect().center()
}

/// Glides to a button found by its label and presses it.
fn press_button(reel: &mut Reel, window: &mut Window, label: &str) {
    let to = center_of(window, Role::Button, label);
    reel.glide(window, to, 4, &format!("to {label}"));
    reel.click(window, &format!("pick {label}"));
}

/// The first clip: choose the pencil, a glyph and a color, then draw a wavy stroke in the sky.
fn editor_clip(reel_limit: usize) -> Reel {
    let mut window = film_window(CAMPFIRE);
    assert_eq!(window.state().window_title(), "campfire - Asciitect");
    zoom_on_the_sky(&mut window);
    // Not filmed: another tool is active, so the choice of the pencil shows.
    window.get_by_role_and_label(Role::Button, "Fill").click();
    window.run();

    let mut reel = Reel::limited(center_of(&window, Role::Button, "Fill"), reel_limit);
    reel.frame(&mut window, "start (settled)");
    reel.frame(&mut window, "hold");

    press_button(&mut reel, &mut window, "Pencil");
    assert_eq!(
        window.state().editor.session.tool,
        asciitect_core::Tool::Pencil
    );

    let star = window.get_by_label("Glyph *").rect().center();
    reel.glide(&mut window, star, 4, "to glyph *");
    reel.click(&mut window, "pick glyph *");

    let swatch = window.get_by_label("Color 18").rect().center();
    reel.glide(&mut window, swatch, 4, "to color 18");
    reel.click(&mut window, "pick color 18");

    // A wavy stroke in the sky, one cell at a time, an image every second cell.
    let cells: Vec<(i32, i32)> = (0..22)
        .map(|i| (6 + i, 3 + [0, 1, 2, 2, 1, 0][i as usize % 6]))
        .collect();
    let first = cell_center(&window, cells[0].0, cells[0].1);
    reel.glide(&mut window, first, 4, "to canvas");
    reel.event(
        &mut window,
        button(first, PointerButton::Primary, true),
        "stroke down",
    );
    for (n, &(x, y)) in cells.iter().enumerate().skip(1) {
        let pos = cell_center(&window, x, y);
        window.event(Event::PointerMoved(pos));
        reel.pointer = pos;
        window.step();
        if n % 2 == 1 {
            reel.frame(&mut window, "stroke");
        }
    }
    let last = reel.pointer;
    reel.event(
        &mut window,
        button(last, PointerButton::Primary, false),
        "stroke up",
    );
    window.run();
    reel.frame(&mut window, "stroke (settled)");
    reel.frame(&mut window, "hold @1500");

    for &(x, y) in &cells {
        assert_eq!(char_at(&window, x, y), Some('*'), "the stroke is drawn");
    }
    reel
}

/// The second clip: walk the timeline, show the onion skin, play the animation twice.
fn frames_clip(reel_limit: usize) -> Reel {
    let mut window = film_window(ANIMATION);
    window.get_by_label("Animation").click();
    window.run();
    // Twice the zoom that fitting leaves, so that the characters read: the drawing then just
    // fills the canvas.
    window.state_mut().editor.view.zoom_centered(2.0);
    window.run();
    assert!(window.state().editor.view.zoom >= 2.0);
    let frames = window.state().editor.session.doc().frames().len();
    assert!(frames >= 3, "the animation has frames to walk");

    let mut reel = Reel::limited(center_of(&window, Role::Button, "Play"), reel_limit);
    reel.frame(&mut window, "start (settled)");
    reel.frame(&mut window, "hold");

    // The frames one by one, by their cells of the timeline.
    for number in 2..=frames {
        let to = window
            .get_by_label(&format!("Frame {number}"))
            .rect()
            .center();
        reel.glide(&mut window, to, 4, &format!("to frame {number}"));
        reel.click(&mut window, &format!("pick frame {number}"));
        assert_eq!(window.state().editor.session.frame(), number - 1);
    }

    // The onion skin on the last frame, then on the first.
    let onion = window.get_by_label("Onion skin").rect().center();
    reel.glide(&mut window, onion, 4, "to onion skin");
    reel.click(&mut window, "toggle onion skin");
    reel.frame(&mut window, "hold");
    press_button(&mut reel, &mut window, "Previous frame");
    press_button(&mut reel, &mut window, "Previous frame");
    reel.frame(&mut window, "hold");

    // Two full turns of the animation: an image each time the frame changes, kept as long as
    // the frame lasts on screen.
    let to = center_of(&window, Role::Button, "Play");
    reel.glide(&mut window, to, 4, "to Play");
    reel.click_unsettled(&mut window, "press Play");
    let length = window.state().editor.session.doc().frames().len();
    let mut shown = window.state().editor.session.frame();
    let mut since = 0.0;
    let mut changes = 0;
    while changes < 2 * length {
        window.step();
        since += STEP_MS;
        let now = window.state().editor.session.frame();
        if now != shown {
            // The previous image stays until now.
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
    assert!(window.state().editor.session.frame() < length);
    let to = center_of(&window, Role::Button, "Pause");
    reel.glide(&mut window, to, 3, "to Pause");
    reel.click(&mut window, "pick Pause");
    reel.frame(&mut window, "hold @1000");
    reel
}

#[test]
#[ignore = "films the editor: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_editor() {
    editor_clip(usize::MAX).save(&out_dir().join("editor"));
}

#[test]
#[ignore = "films the timeline: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_frames() {
    frames_clip(usize::MAX).save(&out_dir().join("frames"));
}

#[test]
#[ignore = "renders off screen: needs a graphics adapter"]
fn film_is_deterministic() {
    for clip in [
        editor_clip,
        frames_clip,
        timelapse::timelapse_clip,
        glyph::glyph_clip,
        koi::koi_clip,
        replace::replace_clip,
        |limit| layers::layers_clip(&layers::KOI, limit),
    ] {
        let (first, second) = (clip(5), clip(5));
        assert_eq!(first.images.len(), 5);
        assert!(
            first.images == second.images,
            "two renderings of the same images give the same bytes"
        );
        assert_eq!(first.tags, second.tags);
    }
}
