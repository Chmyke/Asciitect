//! The creation timelapse: a koi pond painted from an empty canvas through the real interface.
//!
//! `packaging/site/art/koi-timelapse.asciitect` is its script, written by `make-art.mjs`:
//! frame 0 is the empty canvas, each next frame the canvas once a pass of paint is done, and a
//! frame's duration the screen time the clip gives to that pass. The scenario finds what each
//! pass changed, picks every brush in the panels (glyph sheet, wells, palette) and paints the
//! changed cells with the pencil, a row at a time; a first pass that covers an empty canvas
//! with one brush is a click of the fill tool. After each pass the canvas must equal its frame.
//!
//! Only some of the window's frames become images, spread over the pass by the work done:
//! that is what speeds the clip up. Every cell is still painted by pointer events.

use std::collections::HashMap;

use super::*;
use asciitect_app::glyphs::glyph_name;
use asciitect_app::layout::TimelineHeight;
use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Frame, GlyphId, Grid, Layer, Mirror, Tool,
    Well,
};
use asciitect_text::{FontsText, Phrase, ToolText};
use eframe::egui::{Modifiers, MouseWheelUnit, Rect, TouchPhase};
use egui_kittest::kittest::NodeT;

const SCRIPT: &str = "../../packaging/site/art/koi-timelapse.asciitect";

/// How long an image of a pass stays, in milliseconds: about fourteen images a second.
const IMAGE_MS: u32 = 70;

/// What picking a tool or a brush weighs against one painted cell, to spread the images.
const PICK_COST: f64 = 8.0;

/// Cells the pointer crosses between two frames of the window while it paints a row.
const CELLS_PER_MOVE: i32 = 2;

/// Height of a row of the glyph sheet, in points: a 30-point tile and a 2-point gap.
const SHEET_ROW: f32 = 32.0;

/// Where the pointer rests while the finished pond stays on screen: the status bar.
const REST: Pos2 = Pos2::new(640.0, 792.0);

/// What a pass paints in some cells: a glyph and its color, or none (then the glyph color does
/// not matter), over a background.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Target {
    glyph: Option<GlyphId>,
    fg: Option<ColorId>,
    bg: Option<ColorId>,
}

impl Target {
    fn of(cell: Cell) -> Self {
        assert!(!cell.is_empty(), "the script never empties a cell");
        Self {
            glyph: cell.ink.map(|ink| ink.glyph),
            fg: cell.ink.map(|ink| ink.fg),
            bg: cell.bg,
        }
    }
}

/// Cells `x0..=x1` of row `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    y: i32,
    x0: i32,
    x1: i32,
}

impl Run {
    fn cells(self) -> usize {
        (self.x1 - self.x0 + 1) as usize
    }
}

#[derive(Debug, PartialEq)]
struct Pass {
    ms: u32,
    /// The whole pass is one click of the fill tool with this brush.
    fill: Option<Target>,
    /// The brushes in the order they are picked, each with the runs it paints.
    strokes: Vec<(Target, Vec<Run>)>,
}

/// The passes of a script: what each frame changes from the one before.
fn plan(script: &Document) -> Vec<Pass> {
    let sheet: HashMap<GlyphId, usize> = script
        .font
        .glyphs()
        .iter()
        .enumerate()
        .map(|(i, glyph)| (glyph.id(), i + 1))
        .collect();
    let item = |glyph: Option<GlyphId>| glyph.map_or(0, |id| sheet[&id]);
    let (cols, rows) = (script.cols() as i32, script.rows() as i32);
    (1..script.frames().len())
        .map(|k| {
            let before = script.cel(0, k - 1).expect("one layer");
            let after = script.cel(0, k).expect("one layer");
            let changed = |x: i32, y: i32| after.get(x, y) != before.get(x, y);
            let mut strokes: Vec<(Target, Vec<Run>)> = vec![];
            for y in 0..rows {
                let mut x = 0;
                while x < cols {
                    if !changed(x, y) {
                        x += 1;
                        continue;
                    }
                    let target = Target::of(after.get(x, y).unwrap());
                    let x0 = x;
                    while x + 1 < cols
                        && changed(x + 1, y)
                        && Target::of(after.get(x + 1, y).unwrap()) == target
                    {
                        x += 1;
                    }
                    let run = Run { y, x0, x1: x };
                    match strokes.iter_mut().find(|(t, _)| *t == target) {
                        Some((_, runs)) => runs.push(run),
                        None => strokes.push((target, vec![run])),
                    }
                    x += 1;
                }
            }
            // In the order of the glyph sheet, so it scrolls one way through a pass.
            strokes.sort_by_key(|(t, _)| (item(t.glyph), t.fg.map(|c| c.0), t.bg.map(|c| c.0)));
            let empty_before = before.cells().iter().all(|c| c.is_empty());
            let fill = match strokes.as_slice() {
                [(target, runs)]
                    if empty_before
                        && runs.iter().map(|r| r.cells()).sum::<usize>()
                            == (cols * rows) as usize =>
                {
                    Some(*target)
                }
                _ => None,
            };
            Pass {
                ms: script.frames()[k].duration_ms,
                fill,
                strokes: if fill.is_some() { vec![] } else { strokes },
            }
        })
        .collect()
}

fn read_script() -> Document {
    let text = std::fs::read_to_string(repo(SCRIPT)).expect("the script is readable");
    asciitect_io::read_project(&text).expect("the script is a valid project")
}

/// The window on a document with the script's size, palette and font and an empty canvas,
/// named after the pond. The timeline is at its smallest, so the canvas shows the whole pond
/// at 2x.
fn timelapse_window(script: &Document) -> Window {
    let doc = Document::from_parts(DocumentParts {
        cols: script.cols(),
        rows: script.rows(),
        palette: script.palette.clone(),
        font: script.font.clone(),
        cell_shape: script.cell_shape(),
        mirror: Mirror::OFF,
        layers: vec![Layer {
            name: "Pond".to_owned(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        }],
        frames: vec![Frame { duration_ms: 100 }],
        cels: vec![Grid::new(script.cols(), script.rows())],
        slots: None,
        tags: vec![],
    })
    .expect("the document is valid");
    let mut app = App::new();
    app.editor = Editor::new(doc);
    app.editor.mark_saved(PathBuf::from("koi.asciitect"));
    app.panels.timeline_height = TimelineHeight(150.0);
    // 34 points taller than the showcase captures: the line of the tool options above the
    // canvas takes them, and the pond keeps its 2x.
    let mut window = window_sized(app, vec2(1280.0, 834.0));
    asciitect_app::theme::apply(&window.ctx);
    window.run();
    assert_eq!(window.state().editor.view.zoom, 2.0, "the pond fits at 2x");
    window
}

/// How many images a pass gets, and when the next one is due, by the work done.
struct Budget {
    ms: u32,
    images: u32,
    shown: u32,
    per_image: f64,
    done: f64,
}

impl Budget {
    fn new(ms: u32, work: f64) -> Self {
        let images = (ms as f64 / IMAGE_MS as f64).round().max(1.0) as u32;
        Self {
            ms,
            images,
            shown: 0,
            per_image: work.max(1.0) / images as f64,
            done: 0.0,
        }
    }

    /// The delay of the next image: an even share, the last one taking the rounding.
    fn delay(&self) -> u32 {
        let share = self.ms / self.images;
        if self.shown + 1 == self.images {
            self.ms - share * (self.images - 1)
        } else {
            share
        }
    }
}

/// The window, the images filmed so far, and what the scenario knows of the glyph sheet.
struct Painter {
    window: Window,
    reel: Reel,
    budget: Budget,
    pass: usize,
    /// Each glyph's place in the sheet (0 is "No glyph"), by the name of its button.
    items: HashMap<String, usize>,
    names: HashMap<Option<GlyphId>, (String, usize)>,
    /// Where row 0 of the unscrolled sheet starts, its columns, and the rows it shows whole.
    sheet_top: f32,
    /// A point in the middle of what the sheet shows, for the wheel.
    sheet_middle: Pos2,
    columns: usize,
    whole_rows: usize,
    last_click: Option<(Pos2, f64)>,
}

impl Painter {
    fn new(mut window: Window, reel: Reel) -> Self {
        // Every glyph, in the order of the font: the sheet is walked by its rows.
        window.get_by_role_and_label(Role::Tab, "All").click();
        window.run();
        let font = &window.state().editor.session.doc().font;
        let mut items = HashMap::from([(FontsText::NoGlyph.to_string(), 0)]);
        let mut names = HashMap::from([(None, (FontsText::NoGlyph.to_string(), 0))]);
        for (i, glyph) in font.glyphs().iter().enumerate() {
            items.insert(glyph_name(glyph), i + 1);
            names.insert(Some(glyph.id()), (glyph_name(glyph), i + 1));
        }
        let mut painter = Self {
            window,
            reel,
            budget: Budget::new(1, 1.0),
            pass: 0,
            items,
            names,
            sheet_top: 0.0,
            sheet_middle: Pos2::ZERO,
            columns: 1,
            whole_rows: 1,
            last_click: None,
        };
        let tiles = painter.tiles();
        let top = tiles
            .iter()
            .find(|(item, _)| *item == 0)
            .expect("No glyph is shown")
            .1;
        painter.sheet_top = top.top();
        painter.columns = tiles
            .iter()
            .filter(|(_, r)| (r.top() - top.top()).abs() < 1.0)
            .count();
        let last_row = tiles
            .iter()
            .map(|(item, _)| item / painter.columns)
            .max()
            .unwrap();
        // The sheet builds the rows it shows and one more, which may be partly cut off.
        painter.whole_rows = last_row.saturating_sub(1).max(1);
        let row = tiles
            .iter()
            .filter(|(_, r)| (r.top() - top.top()).abs() < 1.0);
        let middle_x = row.clone().map(|(_, r)| r.center().x).sum::<f32>() / painter.columns as f32;
        painter.sheet_middle = Pos2::new(
            middle_x,
            top.top() + painter.whole_rows as f32 * SHEET_ROW / 2.0,
        );
        painter
    }

    fn now(&self) -> f64 {
        self.window.ctx.input(|i| i.time)
    }

    /// The glyph buttons the sheet has built, with their place in the sheet.
    fn tiles(&self) -> Vec<(usize, Rect)> {
        self.window
            .query_all_by_role(Role::Button)
            .filter_map(|node| {
                let item = *self.items.get(&node.accesskit_node().label()?)?;
                Some((item, node.rect()))
            })
            .collect()
    }

    /// How far the sheet is scrolled down, in points.
    fn sheet_offset(&self) -> f32 {
        let (item, rect) = self
            .tiles()
            .into_iter()
            .min_by_key(|(item, _)| *item)
            .expect("the sheet shows glyphs");
        (item / self.columns) as f32 * SHEET_ROW - (rect.top() - self.sheet_top)
    }

    /// One frame of the window with this event.
    fn event(&mut self, event: Event) {
        if let Event::PointerMoved(pos) = &event {
            self.reel.pointer = *pos;
        }
        self.window.event(event);
        self.window.step();
    }

    fn glide(&mut self, to: Pos2, moves: usize) {
        let from = self.reel.pointer;
        for i in 1..=moves {
            let t = i as f32 / moves as f32;
            let t = t * t * (3.0 - 2.0 * t);
            self.event(Event::PointerMoved(from + (to - from) * t));
        }
    }

    /// Glides to a point and clicks it, never so soon after a click on the same spot that the
    /// two would make a double-click (which edits a swatch).
    fn click(&mut self, to: Pos2) {
        self.glide(to, 3);
        if let Some((at, when)) = self.last_click {
            while (at - to).length() < 8.0 && self.now() - when < 0.4 {
                self.window.step();
            }
        }
        self.event(button(to, PointerButton::Primary, true));
        self.event(button(to, PointerButton::Primary, false));
        self.last_click = Some((to, self.now()));
        self.window.run();
    }

    fn click_label(&mut self, role: Role, label: &str) {
        let to = center_of(&self.window, role, label);
        self.click(to);
    }

    /// Counts work toward the pass, filming each image as it falls due.
    fn spend(&mut self, work: f64) {
        self.budget.done += work;
        while self.budget.shown + 1 < self.budget.images
            && self.budget.done >= self.budget.per_image * (self.budget.shown + 1) as f64
        {
            self.image();
        }
    }

    fn image(&mut self) {
        let tag = format!("pass {} @{}", self.pass, self.budget.delay());
        self.reel.frame(&mut self.window, &tag);
        self.budget.shown += 1;
    }

    fn tool(&mut self, tool: Tool, label: &str) {
        if self.window.state().editor.session.tool != tool {
            self.click_label(Role::Button, label);
            assert_eq!(self.window.state().editor.session.tool, tool);
            self.spend(PICK_COST);
        }
    }

    fn glyph(&mut self, glyph: Option<GlyphId>) {
        let (name, item) = self.names[&glyph].clone();
        let row = item / self.columns;
        let shown = |offset: f32, whole: usize| {
            let first = (offset / SHEET_ROW).ceil() as usize;
            row >= first && row < first + whole
        };
        let offset = self.sheet_offset();
        if !shown(offset, self.whole_rows) {
            // The wheel over the sheet brings the row second from the top, or as far as it goes.
            self.glide(self.sheet_middle, 3);
            let want = row.saturating_sub(1) as f32 * SHEET_ROW;
            self.event(Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0.0, offset - want),
                modifiers: Modifiers::NONE,
                phase: TouchPhase::Move,
            });
            self.window.run();
            assert!(
                shown(self.sheet_offset(), self.whole_rows),
                "the sheet scrolled to {name}"
            );
        }
        self.click_label(Role::Button, &name);
        assert_eq!(
            self.window.state().editor.session.brush.glyph,
            glyph,
            "{name} picked"
        );
    }

    fn well(&mut self, well: Well) {
        if self.window.state().panels.colors.active != well {
            let label = if well == Well::Glyph {
                &ToolText::WellGlyph.show()
            } else {
                &ToolText::WellBackground.show()
            };
            let to = self.window.get_by_label(label).rect().center();
            self.click(to);
            assert_eq!(self.window.state().panels.colors.active, well);
        }
    }

    fn color(&mut self, well: Well, color: Option<ColorId>) {
        self.well(well);
        let label = color.map_or_else(
            || ToolText::NoBackground.to_string(),
            |c| format!("Color {}", c.0),
        );
        let to = self.window.get_by_label(&label).rect().center();
        self.click(to);
    }

    /// Puts `target` on the brush through the panels, changing only what differs.
    fn pick(&mut self, target: Target) {
        let brush = self.window.state().editor.session.brush;
        if brush.glyph != target.glyph {
            self.glyph(target.glyph);
        }
        let fg = target.fg.filter(|&c| c != brush.fg);
        let bg = (brush.bg != target.bg).then_some(target.bg);
        // The well already active first: one click on a well less.
        let background_first = self.window.state().panels.colors.active == Well::Background;
        if background_first && let Some(bg) = bg {
            self.color(Well::Background, bg);
        }
        if let Some(fg) = fg {
            self.color(Well::Glyph, Some(fg));
        }
        if !background_first && let Some(bg) = bg {
            self.color(Well::Background, bg);
        }
        let brush = self.window.state().editor.session.brush;
        assert_eq!(brush.glyph, target.glyph);
        assert_eq!(brush.bg, target.bg);
        if let Some(fg) = target.fg {
            assert_eq!(brush.fg, fg);
        }
        self.spend(PICK_COST);
    }

    /// Paints a row of cells with the pencil, in one drag.
    fn paint(&mut self, run: Run) {
        let start = cell_center(&self.window, run.x0, run.y);
        self.glide(start, 1);
        self.event(button(start, PointerButton::Primary, true));
        self.spend(1.0);
        let mut x = run.x0;
        while x < run.x1 {
            let next = (x + CELLS_PER_MOVE).min(run.x1);
            let pos = cell_center(&self.window, next, run.y);
            self.event(Event::PointerMoved(pos));
            self.spend((next - x) as f64);
            x = next;
        }
        let end = self.reel.pointer;
        self.event(button(end, PointerButton::Primary, false));
    }

    fn play(&mut self, k: usize, pass: &Pass) {
        self.pass = k;
        if pass.fill.is_none() && pass.strokes.is_empty() {
            // Nothing to paint: the pond stays on screen, the pointer out of the way.
            self.glide(REST, 6);
            self.window.run();
            self.reel
                .frame(&mut self.window, &format!("done (settled) @{}", pass.ms));
            return;
        }
        let picks = pass.strokes.len().max(1) as f64 + 1.0;
        let cells: usize = pass
            .strokes
            .iter()
            .flat_map(|(_, runs)| runs)
            .map(|r| r.cells())
            .sum();
        self.budget = Budget::new(pass.ms, picks * PICK_COST + cells as f64 + 8.0);
        if let Some(target) = pass.fill {
            self.tool(Tool::Fill, "Fill");
            self.pick(target);
            let center = cell_center(&self.window, 23, 15);
            self.click(center);
            self.spend(8.0);
        } else {
            self.tool(Tool::Pencil, "Pencil");
            for (target, runs) in &pass.strokes {
                self.pick(*target);
                for &run in runs {
                    self.paint(run);
                }
            }
        }
        self.window.run();
        while self.budget.shown < self.budget.images {
            self.image();
        }
    }
}

fn first_difference(now: &Grid, want: &Grid) -> Option<(usize, usize, Cell, Cell)> {
    let cols = want.cols() as usize;
    now.cells()
        .iter()
        .zip(want.cells())
        .position(|(a, b)| a != b)
        .map(|i| (i % cols, i / cols, now.cells()[i], want.cells()[i]))
}

/// Films the timelapse, rendering at most `limit` images (0 replays it without a picture).
pub(super) fn timelapse_clip(limit: usize) -> Reel {
    let script = read_script();
    let passes = plan(&script);
    let window = timelapse_window(&script);
    let start = cell_center(&window, 23, 15);
    let mut painter = Painter::new(window, Reel::limited(start, limit));
    let opening = script.frames()[0].duration_ms;
    painter
        .reel
        .frame(&mut painter.window, &format!("start @{opening}"));
    for (i, pass) in passes.iter().enumerate() {
        let k = i + 1;
        painter.play(k, pass);
        let doc = painter.window.state().editor.session.doc();
        let now = doc.cel(0, 0).unwrap();
        let want = script.cel(0, k).unwrap();
        if let Some((x, y, got, expected)) = first_difference(now, want) {
            panic!("after pass {k}, cell {x},{y} is {got:?} instead of {expected:?}");
        }
    }
    painter.reel
}

#[test]
#[ignore = "films the timelapse: needs a graphics adapter and ASCIITECT_FILM_OUT"]
fn film_the_timelapse() {
    timelapse_clip(usize::MAX).save(&out_dir().join("timelapse"));
}

#[test]
fn the_timelapse_paints_the_whole_pond_through_the_panels() {
    let reel = timelapse_clip(0);
    assert!(reel.images.is_empty());
}

#[test]
fn a_pass_paints_each_brush_by_rows_in_the_order_of_the_sheet() {
    let font = asciitect_io::default_font();
    let id = |ch: char| GlyphId(ch as u32);
    let ink = |ch, fg| Cell {
        ink: Some(asciitect_core::Ink {
            glyph: id(ch),
            fg: ColorId(fg),
        }),
        bg: Some(ColorId(1)),
    };
    let mut first = Grid::new(4, 2);
    for y in 0..2 {
        for x in 0..4 {
            first.set(
                x,
                y,
                Cell {
                    ink: None,
                    bg: Some(ColorId(1)),
                },
            );
        }
    }
    let mut second = first.clone();
    second.set(0, 0, ink('~', 0));
    second.set(1, 0, ink('~', 0));
    second.set(3, 0, ink('~', 0));
    second.set(2, 1, ink('*', 0));
    second.set(3, 1, ink('~', 2));
    let script = Document::from_parts(DocumentParts {
        cols: 4,
        rows: 2,
        palette: Document::new(1, 1, font.clone()).unwrap().palette,
        font,
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: vec![Layer {
            name: "Pond".to_owned(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        }],
        frames: vec![
            Frame { duration_ms: 700 },
            Frame { duration_ms: 500 },
            Frame { duration_ms: 900 },
        ],
        cels: vec![Grid::new(4, 2), first, second],
        slots: None,
        tags: vec![],
    })
    .unwrap();
    let passes = plan(&script);
    let water = Target {
        glyph: None,
        fg: None,
        bg: Some(ColorId(1)),
    };
    assert_eq!(
        passes[0],
        Pass {
            ms: 500,
            fill: Some(water),
            strokes: vec![]
        }
    );
    let t = |ch, fg| Target {
        glyph: Some(id(ch)),
        fg: Some(ColorId(fg)),
        bg: Some(ColorId(1)),
    };
    assert_eq!(
        passes[1],
        Pass {
            ms: 900,
            fill: None,
            strokes: vec![
                (t('*', 0), vec![Run { y: 1, x0: 2, x1: 2 }]),
                (
                    t('~', 0),
                    vec![Run { y: 0, x0: 0, x1: 1 }, Run { y: 0, x0: 3, x1: 3 }]
                ),
                (t('~', 2), vec![Run { y: 1, x0: 3, x1: 3 }]),
            ],
        }
    );
}
