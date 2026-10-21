//! ROLE: The conversion workshop: a picture (the reference, a file, a pasted image) converted
//! into a new layer of the drawing. It opens over the editor with two columns docked to the
//! sides, computes through the engine on a worker (`job`), shows its result on the very drawing
//! between them (`preview`), and Apply adds the layer, with its colours, as one undo step.
//! INVARIANTS: Nothing enters the session before Apply: the result is painted over the canvas,
//! so nothing can be saved, exported or backed up before it is applied. Cancel and Escape close
//! the workshop at any time, while it computes or applies too, and change nothing: its job is
//! dropped with it. The view comes back as it was; the session (its frame, selection, floating
//! paste, edit under way) is never touched before Apply.
//!
//! WHERE LATER WORK GOES: what the person tunes lives in `Tuning`; after a change of it,
//! `Open::ask_preview` asks the job for a preview (`job::Work::Preview`), and a change that
//! does not rank again (a rule, a glyph choice the ranking ignores) calls `Open::reselect`.
//! The settings column is drawn by `Open::settings_column`, the shade column by
//! `Open::shade_column`; the sources come from `source`. What the workshop is left with when
//! it closes is remembered (`memory`), in the preferences too. For an animation, the colours
//! Apply would add are counted over every image while nothing else computes (`Work::Count`).

mod glyph_sheet;
mod job;
mod layout;
mod memory;
mod preview;
mod settings_panel;
mod shade_panel;
mod source;

use std::sync::Arc;

use asciitect_convert::{
    Candidate, ColourSource, Colours, Effort, Frames, GlyphChoices, Locks, Ranked, Recipe, Rule,
    Selection, Settings, Shade, appended_colours, applied_layer, converted, nearest_shapes,
    new_layer, select, with_rule,
};
use asciitect_core::{Document, GlyphId};
use asciitect_render::Image;
use eframe::egui::{self, Align, CursorIcon, Key, Label, Layout, Modifiers, Rect, Ui, Vec2};

use crate::editor::Editor;
use crate::frame::{self, Display};
use crate::view::{self, View};
use crate::work::Pilot;

pub use job::EngineJob;
use job::{Computer, Outcome, Work};
pub use memory::Remembered;
use preview::Preview;
use settings_panel::SettingsPanel;
use shade_panel::{Action, Picked, Seen, ShadePanel, shade_candidates, text_zone};
use source::Picture;
pub use source::{PASTED_NAME, REFERENCE_NAME, WorkshopSource};

/// The heading of the workshop.
pub const TITLE: &str = "Convert image";
/// What the middle says before a cell is clicked.
pub const CLICK_HELP: &str = "Click a cell to replace every cell of the same shade";

/// What came of the workshop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkshopEvent {
    /// The layer was added to the drawing.
    Applied,
    /// The workshop closed without changing anything.
    Closed,
}

/// Everything the person tunes: the recipe of the conversion (settings, seed, glyph choices,
/// rules, Density ramp), the locks of the dice, the count of colours From image gives back and
/// the frame of the picture shown.
#[derive(Clone, Debug, PartialEq)]
pub struct Tuning {
    pub recipe: Recipe,
    pub locks: Locks,
    /// The count of colours drawn from the picture, kept while the drawing's palette is used.
    pub count: u8,
    /// The picture frame shown, which goes in the same frame of the drawing.
    pub frame: usize,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            recipe: Recipe::default(),
            locks: Locks::default(),
            count: memory::default_count(),
            frame: 0,
        }
    }
}

/// The result shown: the ranking of the frame shown, kept here so that a click or a choice
/// selects again while the engine computes, and what its selection made.
struct Shown {
    settings: Settings,
    /// How hard the ranking shown was computed: quickly while a slider is held.
    effort: Effort,
    ranked: Arc<Ranked>,
    colours: Arc<Colours>,
    selection: Selection,
    /// The colours the layer would add to the palette.
    added: usize,
}

/// An open workshop.
struct Open {
    picture: Picture,
    tuning: Tuning,
    /// `None` when the engine refused the drawing or was lost: nothing can be computed.
    computer: Option<Computer>,
    preview: Preview,
    shown: Option<Shown>,
    /// The shade picked by a click on the drawing, and the cells drawn with it (`lit`).
    picked: Option<Picked>,
    lit: Vec<(u32, u32)>,
    /// What draws the cells of the shade picked, best first: the glyphs that may replace it.
    candidates: Vec<Candidate>,
    /// The permitted glyphs that look most like the shade's own: they fill the tiles.
    similar: Vec<GlyphId>,
    /// What went wrong, said in the settings column.
    message: Option<String>,
    /// The view the editor had: it comes back when the workshop closes.
    view: View,
    /// The reference as the canvas shows it, laid under the result when the canvas shows
    /// another frame than the one the result is of.
    ground: crate::reference::ReferenceTexture,
    /// The drawing is to be fitted between the columns once they are laid out.
    fit: bool,
    /// Whether a slider is held: the previews are then computed quickly.
    sliding: bool,
    /// The settings column.
    panel: SettingsPanel,
    /// The shade column.
    shades: ShadePanel,
    /// Whether Hold to compare is held: the source picture shows in place of the result.
    comparing: bool,
    /// Where the source picture was painted last, while compared.
    compared: Option<Rect>,
    /// The frame of the source compared, as a picture the reference painting takes.
    source: Option<(usize, asciitect_core::Picture)>,
    /// The recipe the colours of every image were last counted for, and how many Apply would
    /// add with it (`None` when the count could not be made).
    counted: Option<(Recipe, Option<usize>)>,
}

/// The workshop. `open` it on a source, `show` it every frame while `is_open`.
#[derive(Default)]
pub struct Workshop {
    pub is_open: bool,
    state: Option<Box<Open>>,
    pilot: Pilot,
    /// Held by every job of the engine while it exists: what `jobs_alive` counts.
    alive: Arc<()>,
    /// What the workshop was left with when it last closed: where the window opens it next.
    remembered: Remembered,
}

impl Workshop {
    /// Opens on `source`, starting from `remembered`, and starts computing the preview. The
    /// drawing is fitted between the columns; the view comes back on closing. The session is
    /// left as it is: its frame, its selection, a paste floating, an edit under way.
    pub fn open(&mut self, editor: &mut Editor, source: WorkshopSource, remembered: &Remembered) {
        let doc = editor.session.doc();
        let (picture, engine) = match Picture::of(source, doc) {
            Ok(picture) => {
                let engine = picture.engine(doc);
                (picture, engine)
            }
            Err(message) => (Picture::default(), Err(message)),
        };
        // Without an engine nothing is computed: Blocks is not said to be missing then.
        let has_blocks = match &engine {
            Ok(engine) => engine.has_blocks(),
            Err(_) => true,
        };
        let tuning = remembered.tuning(&doc.font, has_blocks);
        let (computer, message) = match engine {
            Ok(engine) => (Some(Computer::new(engine, self.pilot, &self.alive)), None),
            Err(message) => (None, Some(message)),
        };
        let panel = SettingsPanel::new(has_blocks);
        let mut open = Box::new(Open {
            picture,
            tuning,
            computer,
            preview: Preview::default(),
            shown: None,
            picked: None,
            lit: Vec::new(),
            candidates: Vec::new(),
            similar: Vec::new(),
            message,
            view: editor.view,
            ground: crate::reference::ReferenceTexture::default(),
            fit: true,
            sliding: false,
            panel,
            shades: ShadePanel::default(),
            comparing: false,
            compared: None,
            source: None,
            counted: None,
        });
        open.ask_preview();
        self.state = Some(open);
        self.is_open = true;
    }

    /// How the next computations advance. The result never depends on it.
    pub fn set_pilot(&mut self, pilot: Pilot) {
        self.pilot = pilot;
        if let Some(computer) = self.state.as_mut().and_then(|open| open.computer.as_mut()) {
            computer.set_pilot(pilot);
        }
    }

    /// Gives the conversion `settings` and computes its preview again.
    pub fn set_settings(&mut self, settings: Settings) {
        if let Some(open) = &mut self.state {
            open.retune(settings);
        }
    }

    /// Gives the conversion the replacement `rules` and computes its preview again.
    pub fn set_rules(&mut self, rules: Vec<Rule>) {
        if let Some(open) = &mut self.state {
            open.tuning.recipe.rules = rules;
            open.ask_preview();
        }
    }

    /// Gives the conversion the glyph `choices` and computes its preview again.
    pub fn set_glyphs(&mut self, choices: GlyphChoices) {
        if let Some(open) = &mut self.state {
            open.tuning.recipe.glyphs = choices;
            open.ask_preview();
        }
    }

    /// The workshop, every frame: shows the columns and the result over the drawing, acts on
    /// Cancel, Escape and Apply, then takes what the engine finished.
    ///
    /// WHY: the buttons come first, so that a Cancel or an Escape in the frame where Apply
    /// finishes wins: once the person closes, nothing lands.
    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<WorkshopEvent> {
        let open = self.state.as_mut()?;
        let shown = layout::window(ctx, |ui, columns| {
            let middle = layout::middle(ui, columns);
            open.middle(ui, &middle, editor);
            layout::column(ui, columns.left, |ui| {
                open.settings_column(ui, editor.session.doc());
            });
            let (asked, action) = layout::column(ui, columns.right, |ui| {
                open.shade_column(ui, editor.session.doc())
            });
            (columns, asked, action)
        });
        let (columns, asked, action) = shown.inner;
        editor.overlay_right = Some(columns.left.right());
        editor.overlay_left = Some(columns.right.left());
        if open.fit {
            open.fit = false;
            editor.fit_pending = true;
            ctx.request_repaint();
        }
        let escape =
            shown.on_top && ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
        if asked == Some(Asked::Cancel) || escape {
            self.close(editor);
            return Some(WorkshopEvent::Closed);
        }
        if let Some(action) = action {
            open.act(ctx, editor, action);
        }
        if asked == Some(Asked::Apply) {
            open.apply();
        }
        if open.receive(ctx, editor) {
            self.close(editor);
            return Some(WorkshopEvent::Applied);
        }
        open.count_colours();
        None
    }

    /// Closes, dropping whatever computes: the view comes back, and what the person tuned is
    /// remembered for the next time.
    fn close(&mut self, editor: &mut Editor) {
        if let Some(open) = self.state.take() {
            editor.view = open.view;
            self.remembered = Remembered::of(&open.tuning, &editor.session.doc().font);
        }
        editor.overlay_right = None;
        editor.overlay_left = None;
        editor.fit_pending = false;
        self.is_open = false;
    }

    /// What the workshop was left with when it last closed, or what `remember` gave it.
    pub fn remembered(&self) -> &Remembered {
        &self.remembered
    }

    /// Starts the next openings from `remembered`: what the preferences kept.
    pub fn remember(&mut self, remembered: Remembered) {
        self.remembered = remembered;
    }

    /// What the workshop says went wrong, if anything.
    pub fn message(&self) -> Option<&str> {
        self.state.as_ref()?.message.as_deref()
    }

    /// Whether the engine computes, or has work waiting.
    pub fn is_computing(&self) -> bool {
        self.computer().is_some_and(Computer::is_busy)
    }

    /// Whether the engine counts, unasked, the colours of every image of an animation.
    pub fn is_counting(&self) -> bool {
        self.computer().is_some_and(Computer::is_counting)
    }

    /// What the workshop would remember now: the tuning of the open workshop, its glyphs named
    /// by their characters in `font` (the drawing's), else what it was left with last.
    ///
    /// WHY: the window keeps the preferences from this, so that a window closed on an open
    /// workshop keeps what was tuned in it.
    pub fn remembered_now(&self, font: &asciitect_core::Font) -> Remembered {
        match &self.state {
            Some(open) => Remembered::of(&open.tuning, font),
            None => self.remembered.clone(),
        }
    }

    /// The jobs of the engine that exist, on a worker or in the frames: at most one.
    pub fn jobs_alive(&self) -> usize {
        Arc::strong_count(&self.alive) - 1
    }

    /// The settings of the result shown on the drawing.
    pub fn shown_settings(&self) -> Option<Settings> {
        Some(self.state.as_ref()?.shown.as_ref()?.settings)
    }

    /// How hard the result shown on the drawing was computed.
    pub fn shown_effort(&self) -> Option<Effort> {
        Some(self.state.as_ref()?.shown.as_ref()?.effort)
    }

    /// How many cells share the shade picked by a click on the drawing.
    pub fn shade_cells(&self) -> Option<usize> {
        Some(self.state.as_ref()?.picked?.cells)
    }

    /// The shade picked by a click on the drawing.
    pub fn picked_shade(&self) -> Option<Shade> {
        Some(self.state.as_ref()?.picked?.shade)
    }

    /// The cells lit on the drawing: those of the shade picked.
    pub fn lit_cells(&self) -> &[(u32, u32)] {
        self.state.as_ref().map_or(&[], |open| &open.lit)
    }

    /// Where the source picture shows on screen while Hold to compare is held; `None` while the
    /// result shows.
    pub fn comparing(&self) -> Option<Rect> {
        self.state.as_ref()?.compared
    }

    /// How the result shown over the drawing was rendered.
    pub fn preview_display(&self) -> Option<Display> {
        self.state.as_ref()?.preview.display()
    }

    /// The pixels of the result shown over the drawing, as its texture holds them.
    pub fn preview_image(&self) -> Option<&Image> {
        self.state.as_ref()?.preview.image()
    }

    /// What the person tunes, while the workshop is open.
    pub fn tuning(&self) -> Option<&Tuning> {
        Some(&self.state.as_ref()?.tuning)
    }

    fn computer(&self) -> Option<&Computer> {
        self.state.as_ref()?.computer.as_ref()
    }
}

/// What a button of the columns asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    Cancel,
    Apply,
}

impl Open {
    /// Gives the conversion `settings` and computes its preview again. The rules name colours
    /// by their place: when the source of the colours or their count changes, they would name
    /// others, and go.
    fn retune(&mut self, settings: Settings) {
        let recipe = &mut self.tuning.recipe;
        if recipe.settings.colours != settings.colours {
            recipe.rules.clear();
        }
        recipe.settings = settings;
        self.ask_preview();
    }

    /// Asks the engine for the preview of the tuning as it is now; the latest asked wins.
    fn ask_preview(&mut self) {
        let effort = if self.sliding {
            Effort::Preview
        } else {
            Effort::Full
        };
        let plan = self
            .tuning
            .recipe
            .plan(effort, Frames::One(self.tuning.frame));
        if let Some(computer) = &mut self.computer {
            computer.ask(Work::Preview(plan));
        }
    }

    /// Whether Apply was asked and has not landed: both columns are then still.
    fn is_applying(&self) -> bool {
        self.computer.as_ref().is_some_and(Computer::is_applying)
    }

    /// Asks the engine for the layer of the tuning as it is now.
    fn apply(&mut self) {
        if let Some(computer) = &mut self.computer {
            computer.ask(Work::Apply(self.tuning.recipe.clone()));
        }
    }

    /// Takes what the engine finished. Returns whether the layer was applied.
    fn receive(&mut self, ctx: &egui::Context, editor: &mut Editor) -> bool {
        let Some(computer) = &mut self.computer else {
            return false;
        };
        match computer.poll(ctx) {
            Ok(None) => false,
            Ok(Some(Outcome::Ranked {
                plan,
                ranked,
                colours,
            })) => {
                self.shown = Some(Shown {
                    settings: plan.settings,
                    effort: plan.effort,
                    selection: select(&ranked, &self.tuning.recipe.choices()),
                    ranked,
                    colours,
                    added: 0,
                });
                self.show_selection(ctx, editor);
                // Received after the frame was drawn: the next one shows it.
                ctx.request_repaint();
                false
            }
            Ok(Some(Outcome::Applied)) => self.land(editor),
            Ok(Some(Outcome::Counted(recipe))) => {
                // The engine stays at home this frame, holding the selection of every image.
                let added = computer.engine().and_then(|engine| {
                    let selections: Vec<&Selection> = engine.selections()?.iter().collect();
                    let palette = editor.session.doc().palette.colors();
                    let colours = engine.selection_colours()?;
                    Some(appended_colours(&selections, colours, palette).len())
                });
                self.counted = Some((recipe, added));
                ctx.request_repaint();
                false
            }
            Err(message) => {
                self.computer = None;
                self.message = Some(message);
                false
            }
        }
    }

    /// Counts, while nothing else computes, the colours Apply would add with every image of an
    /// animation: the preview selects one image only, and the others may use colours it does
    /// not. Anything asked afterwards stops the count (`Computer::ask`).
    ///
    /// WHY: only for an animation whose colours come from the picture: one image is all the
    /// preview needs, and the drawing's own palette adds nothing.
    fn count_colours(&mut self) {
        let recipe = &self.tuning.recipe;
        let wanted = self.picture.frames.len() > 1
            && matches!(recipe.settings.colours, ColourSource::FromImage(_))
            && !self.sliding
            && self
                .shown
                .as_ref()
                .is_some_and(|shown| shown.effort == Effort::Full)
            && self
                .counted
                .as_ref()
                .is_none_or(|(counted, _)| counted != recipe);
        if let Some(computer) = &mut self.computer
            && wanted
            && !computer.is_busy()
        {
            computer.ask(Work::Count(recipe.clone()));
        }
    }

    /// The colours Apply would add to the palette, as far as they are known: those of the image
    /// shown for a still picture or the drawing's palette, those of every image once counted
    /// for an animation.
    fn added(&self) -> Option<usize> {
        let shown = self.shown.as_ref()?;
        let one_is_all = self.picture.frames.len() <= 1
            || self.tuning.recipe.settings.colours == ColourSource::Drawing;
        if one_is_all {
            return Some(shown.added);
        }
        match &self.counted {
            Some((recipe, added)) if *recipe == self.tuning.recipe => *added,
            _ => None,
        }
    }

    /// Adds the layer the apply work made; `false`, saying why, when the drawing refuses it.
    fn land(&mut self, editor: &mut Editor) -> bool {
        let Some(engine) = self.computer.as_ref().and_then(Computer::engine) else {
            return false;
        };
        let picture = &self.picture;
        let doc = editor.session.doc();
        let Some(layer) = applied_layer(engine, doc, &picture.layer, &picture.durations) else {
            return false;
        };
        match editor.session.apply_conversion(layer) {
            Ok(()) => true,
            Err(error) => {
                self.message = Some(error.to_string());
                false
            }
        }
    }

    /// Selects the kept ranking again under the choices as they are now, and shows what the
    /// selection makes on the drawing.
    fn reselect(&mut self, ctx: &egui::Context, editor: &Editor) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        shown.selection = select(&shown.ranked, &self.tuning.recipe.choices());
        self.show_selection(ctx, editor);
    }

    /// Shows on the drawing what the selection kept makes, and lights the cells of the shade
    /// picked in it.
    ///
    /// WHY: apart from `reselect`, so that a new ranking is selected once, not twice.
    fn show_selection(&mut self, ctx: &egui::Context, editor: &Editor) {
        let Some(shown) = &mut self.shown else {
            return;
        };
        let doc = editor.session.doc();
        let made = converted(&[&shown.selection], &shown.colours, doc.palette.colors());
        shown.added = made.colors.len();
        let frame = self.tuning.frame;
        let layer = new_layer(
            doc,
            &self.picture.layer,
            made,
            frame,
            &self.picture.durations,
        );
        if let Err(message) = self
            .preview
            .show_layer(ctx, doc, &layer, frame, doc.cell_shape())
        {
            self.message = Some(message);
        }
        self.light_shade(ctx, doc);
    }

    /// Does what a click in the shade column asked: a rule added at the end of the list (the
    /// shade picked becomes what it was replaced by) or removed, selected again at once; a glyph
    /// banned or favoured, or allowed again, which ranks again.
    fn act(&mut self, ctx: &egui::Context, editor: &Editor, action: Action) {
        // Apply took the tuning as it was: a change now would not reach the layer.
        if self.is_applying() {
            return;
        }
        let recipe = &mut self.tuning.recipe;
        match action {
            Action::Replace(rule) => {
                recipe.rules = with_rule(&recipe.rules, rule);
                if let Some(picked) = &mut self.picked {
                    picked.shade = rule.to;
                }
                self.reselect(ctx, editor);
            }
            Action::Remove(place) => {
                if place < recipe.rules.len() {
                    recipe.rules.remove(place);
                }
                self.reselect(ctx, editor);
            }
            Action::Ban(glyph) => {
                if recipe.glyphs.is_banned(glyph) {
                    recipe.glyphs.allow(glyph);
                } else {
                    recipe.glyphs.ban(glyph);
                }
                self.ask_preview();
            }
            Action::Favour(glyph) => {
                if recipe.glyphs.is_favourite(glyph) {
                    recipe.glyphs.allow(glyph);
                } else {
                    recipe.glyphs.favour(glyph);
                }
                self.ask_preview();
            }
        }
    }

    /// The middle: the result over the drawing, which a click picks a shade of and the wheel
    /// and the middle button move as on the canvas.
    fn middle(&mut self, ui: &Ui, response: &egui::Response, editor: &mut Editor) {
        let Some(area) = editor.canvas_area else {
            return;
        };
        let doc = editor.session.doc();
        let shape = doc.cell_shape();
        let (width, height) = frame::display(doc, shape, u32::MAX).size;
        let image_px = Vec2::new(width as f32, height as f32);
        let ppp = ui.ctx().pixels_per_point();
        let panning = crate::canvas::zoom_and_pan(ui, response, editor, area, image_px, ppp);
        let image = editor.view.image_rect(area, image_px, ppp);
        if response.hover_pos().is_some_and(|pos| image.contains(pos)) {
            let icon = if panning {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Crosshair
            };
            ui.ctx().set_cursor_icon(icon);
        }
        let click = response
            .interact_pointer_pos()
            .filter(|pos| image.contains(*pos));
        // While Apply runs a click picks nothing: the shade column is still.
        if response.clicked()
            && !panning
            && !self.is_applying()
            && let Some(pos) = click
        {
            let doc = editor.session.doc();
            let (x, y) = view::cell_at(image, doc.cols(), doc.rows(), pos);
            self.pick(ui.ctx(), editor, x, y);
        }
        let painter = ui.painter().with_clip_rect(area.intersect(response.rect));
        // The canvas shows the session's frame; over another one, the empty cells of the result
        // would show its cells: the ground is laid again under the result.
        if editor.session.frame() != self.tuning.frame && self.preview.display().is_some() {
            let ground = crate::reference::Ground {
                transparency: false,
                reference: self.ground.shown(ui.ctx(), image, editor),
            };
            ground.paint(&painter, image);
        }
        self.compared = None;
        if self.comparing {
            self.compared = self.paint_source(&painter, image, editor);
        } else {
            self.preview.paint(&painter, image);
        }
    }

    /// Paints the frame shown of the source picture where it lies over the drawing at `image`,
    /// as the reference is painted. Returns where it lies on screen.
    fn paint_source(
        &mut self,
        painter: &egui::Painter,
        image: Rect,
        editor: &Editor,
    ) -> Option<Rect> {
        let area = self.picture.area?;
        let frame = self.tuning.frame;
        if self.source.as_ref().is_none_or(|(at, _)| *at != frame) {
            let source = self.picture.frames.get(frame)?;
            let picture = asciitect_core::Picture::new(
                source.width,
                source.height,
                source.rgba.clone(),
                Arc::from(Vec::new()),
            )
            .ok()?;
            self.source = Some((frame, picture));
        }
        let (_, picture) = self.source.as_ref()?;
        let rect = (area.x, area.y, area.width, area.height);
        self.preview
            .paint_source(painter, picture, rect, image, editor)
    }

    /// Picks the shade of cell (`x`, `y`) of the result, and lights up every cell drawn with it.
    fn pick(&mut self, ctx: &egui::Context, editor: &Editor, x: i32, y: i32) {
        let Some(shown) = &self.shown else {
            return;
        };
        let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else {
            return;
        };
        let Some(shade) = shown.selection.shade(x, y) else {
            return;
        };
        self.picked = Some(Picked { shade, cells: 0 });
        self.light_shade(ctx, editor.session.doc());
    }

    /// Lights the cells of the shade picked in the selection shown, and finds what may replace
    /// it: the glyphs its cells ranked, and the permitted glyphs that look most like its own.
    fn light_shade(&mut self, ctx: &egui::Context, doc: &Document) {
        let (Some(shown), Some(picked)) = (&self.shown, &mut self.picked) else {
            return;
        };
        self.lit = shown.selection.cells_with(picked.shade);
        picked.cells = self.lit.len();
        self.candidates = shade_candidates(&shown.ranked, &self.lit);
        let glyphs = &self.tuning.recipe.glyphs;
        self.similar = nearest_shapes(
            &doc.font,
            doc.cell_shape(),
            picked.shade.glyph,
            shade_panel::TILES,
            |glyph| !glyphs.is_banned(glyph),
        );
        self.preview
            .highlight(ctx, &self.lit, doc.cols(), doc.rows());
    }

    /// The left column: the title and what went wrong, then the settings of `doc`'s
    /// conversion. A change computes again, quickly while a slider is held and fully once it
    /// is let go.
    fn settings_column(&mut self, ui: &mut Ui, doc: &Document) {
        ui.heading(TITLE);
        source_line(ui, &self.picture);
        // Two lines, whatever the message: what follows never moves.
        let width = ui.available_width();
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(width, 2.0 * row(ui)), egui::Sense::hover());
        if let Some(message) = &self.message {
            ui.put(rect, Label::new(message.as_str()).wrap());
        }
        ui.separator();
        let colours = self.tuning.recipe.settings.colours;
        // Greyed while Apply runs: Apply took the tuning as it was, and a change now would not
        // reach the layer.
        let still = self.is_applying();
        let edited = ui
            .add_enabled_ui(!still, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| self.panel.show(ui, doc, &mut self.tuning))
                    .inner
            })
            .inner;
        if self.tuning.recipe.settings.colours != colours {
            self.tuning.recipe.rules.clear();
        }
        if edited.changed || (self.sliding && !edited.held) {
            self.sliding = edited.changed && edited.held;
            self.ask_preview();
        }
    }

    /// The right column: the shade picked, its replacements and the rules, then at the bottom
    /// Hold to compare, the click help, what the result is, how far the engine is, Cancel and
    /// Apply. Returns the button pressed and what the shade column asked.
    fn shade_column(&mut self, ui: &mut Ui, doc: &Document) -> (Option<Asked>, Option<Action>) {
        let mut asked = None;
        let applying = self.is_applying();
        let can_apply = self.computer.is_some() && !applying;
        let name = self.preview.layer_name();
        let result = self
            .added()
            .map_or_else(String::new, |added| result_line(name, &added.to_string()));
        // Longer than the line ever gets (the whole name, the most colours): its zone keeps its
        // height before the first result too.
        let result_template = result_line(&self.picture.layer, &u16::MAX.to_string());
        let progress = self
            .computer
            .as_ref()
            .and_then(Computer::progress)
            .map_or_else(String::new, |progress| {
                format!("Converting… {} / {}", progress.done, progress.total)
            });
        let share = self.picked.map_or_else(String::new, |picked| {
            format!("{} cells share this shade", picked.cells)
        });
        let mut action = None;
        let can_compare = self.picture.area.is_some() && !self.picture.frames.is_empty();
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            let row = Vec2::new(ui.available_width(), layout::button_height(ui));
            ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
                if ui.button("Cancel").clicked() {
                    asked = Some(Asked::Cancel);
                }
                if ui
                    .add_enabled(can_apply, egui::Button::new("Apply"))
                    .clicked()
                {
                    asked = Some(Asked::Apply);
                }
            });
            // Each zone keeps its place and its height, empty or not.
            text_zone(ui, &result, &result_template);
            let most = u32::MAX.to_string();
            text_zone(ui, &progress, &format!("Converting… {most} / {most}"));
            text_zone(ui, &share, &format!("{most} cells share this shade"));
            text_zone(ui, CLICK_HELP, CLICK_HELP);
            let compare = ui.add_enabled(can_compare, egui::Button::new(shade_panel::COMPARE));
            let held = compare.is_pointer_button_down_on();
            if held != self.comparing {
                self.comparing = held;
                // The middle was painted before this column: the next frame shows the change.
                ui.ctx().request_repaint();
            }
            self.image_chooser(ui, !applying);
            ui.separator();
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                // Greyed while Apply runs, as the settings are.
                if applying {
                    ui.disable();
                }
                egui::ScrollArea::vertical()
                    .id_salt("workshop-shade")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        action = self.shade_panel(ui, doc);
                    });
            });
        });
        (asked, action)
    }

    /// The choice of the image shown, `Image {i} of {n}` over a slider, in a bottom-up `ui`:
    /// greyed for a still picture rather than absent, so that nothing moves. A change shows that
    /// image, which goes in the same frame of the drawing.
    fn image_chooser(&mut self, ui: &mut Ui, enabled: bool) {
        let images = self.picture.frames.len().max(1);
        let mut shown = self.tuning.frame + 1;
        let width = ui.available_width();
        let height = ui.spacing().interact_size.y;
        // Bottom-up: the slider's place first, then the name above it.
        let (slider_rect, _) =
            ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
        let name = format!("Image {shown} of {images}");
        let most = asciitect_io::MAX_ANIMATION_FRAMES;
        let template = format!("Image {most} of {most}");
        let font = egui::TextStyle::Body.resolve(ui.style());
        let zone = ui.ctx().fonts_mut(|fonts| {
            fonts
                .layout(template, font, egui::Color32::PLACEHOLDER, width)
                .size()
                .y
        });
        let (label_rect, _) = ui.allocate_exact_size(Vec2::new(width, zone), egui::Sense::hover());
        let label = ui.put(label_rect, Label::new(name).wrap());
        let changed = ui
            .scope_builder(egui::UiBuilder::new().max_rect(slider_rect), |ui| {
                ui.spacing_mut().slider_width = width;
                let slider = egui::Slider::new(&mut shown, 1..=images).show_value(false);
                ui.add_enabled(enabled && images > 1, slider)
                    .labelled_by(label.id)
                    .changed()
            })
            .inner;
        if changed && shown - 1 != self.tuning.frame {
            self.tuning.frame = shown - 1;
            self.ask_preview();
        }
    }

    /// The shade picked, its replacements and the rules.
    fn shade_panel(&mut self, ui: &mut Ui, doc: &Document) -> Option<Action> {
        let shown = self.shown.as_ref();
        let seen = Seen {
            font: &doc.font,
            picked: self.picked,
            candidates: &self.candidates,
            similar: &self.similar,
            colours: shown.map(|shown| &*shown.colours),
            rules: &self.tuning.recipe.rules,
            rule_cells: shown.map_or(&[], |shown| shown.selection.rule_cells()),
            glyphs: &self.tuning.recipe.glyphs,
        };
        self.shades.show(ui, &seen)
    }
}

/// The source's line under the title, `{name} · {w} × {h}`, on one line: a name too long for
/// the column ends early with `…`, the size is always whole; the whole line shows on
/// hovering it. Nothing is cut.
fn source_line(ui: &mut Ui, picture: &Picture) {
    if picture.title.is_empty() {
        ui.label("");
        return;
    }
    let size = format!(" · {} × {}", picture.size.0, picture.size.1);
    let whole = format!("{}{size}", picture.title);
    let width = ui.available_width();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let fits = |text: &str| {
        ui.ctx().fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x
                <= width
        })
    };
    let line = if fits(&whole) {
        whole.clone()
    } else {
        // The longest start of the name that fits with `…` and the size.
        let chars: Vec<char> = picture.title.chars().collect();
        let with = |kept: usize| format!("{}…{size}", chars[..kept].iter().collect::<String>());
        let (mut low, mut high) = (0, chars.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(&with(middle)) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        with(low)
    };
    ui.add(Label::new(line).extend()).on_hover_text(whole);
}

/// What the result line says of a layer named `name` adding `added` colours.
fn result_line(name: &str, added: &str) -> String {
    format!("Result: a new layer “{name}”, {added} colours added to the palette")
}

/// The height of a line of text, in points.
fn row(ui: &Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body)
}
