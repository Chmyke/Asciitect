//! Throwaway spike: render the real interface to PNG files, off screen.
mod common;

use std::path::PathBuf;
use std::time::Instant;

use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_io::read_project;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, PointerButton, Pos2, vec2};
use egui_kittest::kittest::Queryable;

const OUT: &str = r"C:\Users\micka\AppData\Local\Temp\claude\C--Users-micka-Desktop-Asciitect\9592dd60-0fb6-4193-932b-c67ec4dd3f17\scratchpad\tournage";

fn out(name: &str) -> PathBuf {
    PathBuf::from(OUT).join(name)
}

/// Renders the last frame of the window and writes it as a PNG. Returns the render time.
fn shoot(window: &mut Window, path: &PathBuf) -> std::time::Duration {
    let start = Instant::now();
    let image = window.render().expect("render");
    let elapsed = start.elapsed();
    let encode_start = Instant::now();
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.width(),
        image.height(),
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(image.as_raw())
        .unwrap();
    eprintln!("  render {elapsed:?}, png encode+write {:?}", encode_start.elapsed());
    elapsed
}

fn campfire() -> Window {
    let text = std::fs::read_to_string(out("campfire.asciitect")).unwrap();
    let doc = read_project(&text).unwrap();
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_sized(app, vec2(1280.0, 800.0));
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    window
}

/// Writes one image per call, numbered, and keeps the timings.
struct Reel {
    dir: PathBuf,
    count: usize,
    render: Vec<std::time::Duration>,
    step: Vec<std::time::Duration>,
    pointer: Pos2,
    log: Vec<String>,
}

impl Reel {
    fn new(window: &Window, start: Pos2) -> Self {
        let dir = out("frames");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let _ = window;
        Self {
            dir,
            count: 0,
            render: vec![],
            step: vec![],
            pointer: start,
            log: vec![],
        }
    }

    fn frame(&mut self, window: &mut Window, what: &str) {
        let path = self.dir.join(format!("f{:02}.png", self.count));
        self.render.push(shoot(window, &path));
        self.log
            .push(format!("f{:02} pointer=({:.0},{:.0}) {what}", self.count, self.pointer.x, self.pointer.y));
        self.count += 1;
    }

    /// One queued event, one frame, one image.
    fn event(&mut self, window: &mut Window, event: Event, what: &str) {
        if let Event::PointerMoved(pos) = &event {
            self.pointer = *pos;
        }
        window.event(event);
        let start = Instant::now();
        window.step();
        self.step.push(start.elapsed());
        self.frame(window, what);
    }

    /// Moves the pointer in a straight line, one image per move.
    fn glide(&mut self, window: &mut Window, to: Pos2, moves: usize, what: &str) {
        let from = self.pointer;
        for i in 1..=moves {
            let t = i as f32 / moves as f32;
            let t = t * t * (3.0 - 2.0 * t); // ease in and out
            self.event(window, Event::PointerMoved(from + (to - from) * t), what);
        }
    }

    /// Press, then let the window settle, then release, then settle: one image after each.
    fn click(&mut self, window: &mut Window, what: &str) {
        let pos = self.pointer;
        self.event(window, button(pos, PointerButton::Primary, true), &format!("{what} (down)"));
        window.event(button(pos, PointerButton::Primary, false));
        window.run();
        self.frame(window, &format!("{what} (up, settled)"));
    }
}

fn center_of(window: &Window, role: Role, label: &str) -> Pos2 {
    window.get_by_role_and_label(role, label).rect().center()
}

#[test]
fn step2_scripted_scenario() {
    let mut window = campfire();
    // Not recorded: another tool is active, so choosing the pencil shows.
    window.get_by_role_and_label(Role::Button, "Fill").click();
    window.run();
    let mut reel = Reel::new(&window, center_of(&window, Role::Button, "Fill"));

    reel.event(&mut window, Event::PointerMoved(reel.pointer), "start");
    reel.frame(&mut window, "hold");

    let pencil = center_of(&window, Role::Button, "Pencil");
    reel.glide(&mut window, pencil, 4, "to pencil");
    reel.click(&mut window, "pick pencil");
    assert_eq!(window.state().editor.session.tool, asciitect_core::Tool::Pencil);

    let star = window.get_by_label("Glyph *").rect().center();
    reel.glide(&mut window, star, 4, "to glyph *");
    reel.click(&mut window, "pick glyph *");

    let swatch = window.get_by_label("Color 18").rect().center();
    reel.glide(&mut window, swatch, 4, "to color 18");
    reel.click(&mut window, "pick color 18");

    // A wavy stroke in the sky, one cell at a time.
    let mut cells = vec![];
    for i in 0..22 {
        let x = 6 + i;
        let y = 3 + [0, 1, 2, 2, 1, 0][(i as usize) % 6];
        cells.push((x, y));
    }
    let start = cell_center(&window, cells[0].0, cells[0].1);
    reel.glide(&mut window, start, 4, "to canvas");
    reel.event(
        &mut window,
        button(start, PointerButton::Primary, true),
        "stroke down",
    );
    for (n, &(x, y)) in cells.iter().enumerate().skip(1) {
        let pos = cell_center(&window, x, y);
        window.event(Event::PointerMoved(pos));
        reel.pointer = pos;
        let t = Instant::now();
        window.step();
        reel.step.push(t.elapsed());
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
    reel.frame(&mut window, "settled");
    reel.frame(&mut window, "hold");

    let doc = window.state().editor.session.doc();
    let ink = doc.cel(0, 0).unwrap().get(6, 3).unwrap().ink;
    eprintln!("cell (6,3) ink after stroke: {ink:?}");
    eprintln!("brush: {:?}", window.state().editor.session.brush);

    let avg = |v: &[std::time::Duration]| v.iter().sum::<std::time::Duration>() / v.len() as u32;
    eprintln!("frames: {}", reel.count);
    eprintln!("avg render per image: {:?}", avg(&reel.render));
    eprintln!("avg step (UI frame) : {:?}", avg(&reel.step));
    for line in &reel.log {
        eprintln!("{line}");
    }
    std::fs::write(out("frames.log"), reel.log.join("\n")).unwrap();
}

#[test]
fn step1_whole_interface_to_png() {
    let build = Instant::now();
    let mut window = campfire();
    eprintln!("build + first run: {:?}", build.elapsed());
    let first = shoot(&mut window, &out("step1_first.png"));
    eprintln!("first render (renderer init): {first:?}");
    window.step();
    let second = shoot(&mut window, &out("step1_second.png"));
    eprintln!("second render: {second:?}");
}
