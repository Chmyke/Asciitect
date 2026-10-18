//! ROLE: The engine of a conversion: the stages of the plan (E1 sampling, E2 image settings,
//! the colours, the edge map, E4 ranking) run step by step, and every stage a change of plan
//! leaves valid is kept. What the workshop of the application drives.
//! INVARIANTS: A step charges each piece of work its price in work units before doing it, and
//! never starts a piece that would take it past `STEP_UNITS`, except its first piece: a step
//! costs at most `STEP_UNITS`, or the price of that one piece. What the engine computes depends
//! on the input and the plan alone, never on the pace (how many steps, of what size): every
//! stage takes its pixels, samples or cells in one fixed order and keeps its partial sums
//! between steps. A stage is kept while its key, the settings it reads, is unchanged: the
//! samples once per frame; the adjusted picture (and its edge map) per frame, by brightness,
//! contrast, gamma and sharpen; the colours by their source and, from the image, by the image
//! settings, always over every frame; the ranking per frame by everything it reads. No clock,
//! no thread, no hash table.

use std::sync::Arc;

use asciitect_core::{CellGeometry, CellShape, Font, GlyphId, MAX_CANVAS, Rgb};

use crate::adjust::{Adjusted, Adjuster, adjusting_estimate};
use crate::budget::{Budget, CENTI};
use crate::colours::{Colours, KMeans};
use crate::dither::dithered;
use crate::glyphs::{GlyphInfo, GlyphTable};
use crate::methods::{
    EdgeMapper, cell_edges, density_ramp, density_units, edgeless_units, edges_units, has_an_edge,
    mapping_estimate, rank_cell_blocks, rank_cell_density, rank_cell_edges,
};
use crate::preselect::{Effort, preselect};
use crate::rank::{CellPixels, CellRank, empty_cell_units, rank_cell_shape, shape_units};
use crate::sample::{Area, Sampler, Samples, Source, sampling_estimate};
use crate::select::{GlyphChoices, Ranked};
use crate::settings::{ColourSource, Method, Settings};

/// The work units a step spends: under a millisecond on the desktop machine the units were
/// measured on (a million units last 8.5 ms there).
///
/// WHY: in the browser the runner of the application (`asciitect_app::work`) runs a step, then
/// more while a display frame has spent less than its budget of 650 000 units: a frame spends
/// its budget and up to one step more. A step of a seventh of that budget keeps a frame within
/// 16 % of it; a step of 600 000 made every frame run two of them, twice the budget.
pub const STEP_UNITS: u64 = 100_000;

/// The most pixels a drawing to convert may have: the same bound as
/// `asciitect_render::MAX_PIXELS`, the largest image the renderer allocates.
///
/// WHY: it keeps every product of the sizes of a drawing within a `usize`, even on wasm32. It
/// does not bound the memory: a frame of this many pixels already needs 2.4 GB of image planes,
/// and `MAX_ENGINE_BYTES` is the bound that decides.
pub const MAX_PIXELS: u64 = 1 << 26;

/// The most memory the image planes of a conversion may take, in bytes: 512 MiB.
///
/// WHY: the engine keeps, for every frame, 36 bytes per drawing pixel: 16 for the samples, 16
/// for the adjusted picture and 4 for the edge map. Past what the machine can give, an
/// allocation does not fail politely: on wasm32 it stops the page. A conversion it cannot hold
/// is refused at once instead (`ConvertError::TooLarge`), before anything is allocated.
pub const MAX_ENGINE_BYTES: u64 = 512 * 1024 * 1024;

/// The bytes of image planes the engine keeps per drawing pixel of a frame.
const PLANE_BYTES: u64 = 36;

/// Starting a stage: the buffers it allocates, in centi.
const START_CENTI: u64 = 100;
/// Building the glyph lists of a ranking, for each glyph of the font, for each halving of their
/// number and each word of a mask: the sort that finds the distinct masks. An estimate, not
/// measured: a few tens of microseconds for a font of hundreds of glyphs.
const LIST_CENTI: u64 = 60;
/// Leaving one cell empty, when there is no colour to rank with.
const EMPTY_FILL_CENTI: u64 = 1;

/// What a conversion reads: the pictures, where they lie, and the drawing they become.
pub struct Input {
    /// The frames of the picture, each a decoded image; one for a still picture.
    pub frames: Vec<Source>,
    /// Where every frame lies over the drawing, in drawing pixels.
    pub area: Area,
    /// The drawing, in cells.
    pub cols: u32,
    pub rows: u32,
    /// The font of the drawing: the glyphs the cells are drawn with.
    pub font: Font,
    /// The cell pitch of the drawing.
    pub shape: CellShape,
    /// The palette of the drawing: the colours of `ColourSource::Drawing`.
    pub palette: Vec<Rgb>,
}

/// Which frames a plan ranks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frames {
    /// This frame alone: the preview.
    One(usize),
    /// Every frame: what Apply writes.
    All,
}

/// What to compute.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub settings: Settings,
    pub glyphs: GlyphChoices,
    pub effort: Effort,
    pub frames: Frames,
    /// The glyphs of the Density ramp, in any order: the editable scale of spec 5.3. `None`
    /// takes every glyph the font draws. Only Density reads it. Of the glyphs given, those that
    /// draw nothing, those that are banned and those the font does not hold are left out, and
    /// of several that draw the same cell the lowest in the font is kept; the ramp is ordered
    /// by ink, and the flat of the ink still ends it when none of them fills the cell.
    pub ramp: Option<Vec<GlyphId>>,
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stepped {
    /// The work units it spent.
    pub cost: u64,
    /// Whether the plan in force is now fully computed.
    pub done: bool,
}

/// Why an input cannot be converted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvertError {
    /// The input has no frame.
    NoFrame,
    /// A frame's buffer does not hold `width * height * 4` bytes.
    FrameSize,
    /// The drawing has no cell.
    EmptyGrid,
    /// The drawing is wider or taller than `MAX_CANVAS` cells, has more than `MAX_PIXELS`
    /// pixels, or its frames would need more than `MAX_ENGINE_BYTES` of image planes.
    TooLarge,
}

impl std::fmt::Display for ConvertError {
    /// What to tell the person, in English, as the interface is.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoFrame => "The image holds no picture.",
            Self::FrameSize => "The image could not be read.",
            Self::EmptyGrid => "The drawing has no cells.",
            Self::TooLarge => "This drawing is too large to convert.",
        })
    }
}

impl std::error::Error for ConvertError {}

/// The image settings E2 reads: a picture adjusted with the same ones is the same picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ImageKey {
    brightness: i8,
    contrast: i8,
    gamma: u8,
    sharpen: u8,
}

impl ImageKey {
    fn of(settings: &Settings) -> Self {
        let settings = settings.clamped();
        Self {
            brightness: settings.brightness,
            contrast: settings.contrast,
            gamma: settings.gamma,
            sharpen: settings.sharpen,
        }
    }

    /// Settings that hold these image settings: what `Adjuster` reads.
    fn settings(self) -> Settings {
        Settings {
            brightness: self.brightness,
            contrast: self.contrast,
            gamma: self.gamma,
            sharpen: self.sharpen,
            ..Settings::default()
        }
    }
}

/// What the colours read: the palette of the drawing never changes; colours from the image
/// depend on their number and on the adjusted pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ColoursKey {
    Drawing,
    FromImage(u8, ImageKey),
}

impl ColoursKey {
    fn of(settings: &Settings) -> Self {
        let settings = settings.clamped();
        match settings.colours {
            ColourSource::Drawing => Self::Drawing,
            ColourSource::FromImage(count) => Self::FromImage(count, ImageKey::of(&settings)),
        }
    }
}

/// What the glyph lists of a ranking read.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ListKey {
    method: Method,
    /// The bans, and the favourites for the methods that read them.
    choices: GlyphChoices,
    /// The glyphs of the ramp, sorted, each once (Density); `None` for every glyph, and for the
    /// other methods.
    ramp: Option<Vec<GlyphId>>,
}

/// Everything the ranking of a frame reads. A setting a method does not read is held at a fixed
/// value, so that moving it keeps the ranking.
#[derive(Clone, Debug, PartialEq, Eq)]
struct RankKey {
    lists: ListKey,
    texture: u8,
    dither: u8,
    edge_threshold: u8,
    /// The glyphs the preselection keeps (Shape); `None` for every glyph.
    keep: Option<usize>,
    colours: ColoursKey,
    image: ImageKey,
}

impl RankKey {
    /// What the ranking of `plan` reads.
    ///
    /// WHY: Shape and Blocks read the texture, the dither and the favourites, and Shape the
    /// effort; Density reads the dither and its ramp; Edges reads its threshold, and is not
    /// dithered. Every method reads the bans, the colours and the adjusted picture. The
    /// variants and the seed are the selection's: they never rank anything again. The ramp is
    /// a set: given in another order, or with a glyph twice, it is the same ramp.
    fn of(plan: &Plan) -> Self {
        let settings = plan.settings.clamped();
        let method = settings.method;
        let shape_like = matches!(method, Method::Shape | Method::Blocks);
        let ramp = match (&plan.ramp, method) {
            (Some(ramp), Method::Density) => {
                let mut ramp = ramp.clone();
                ramp.sort_unstable();
                ramp.dedup();
                Some(ramp)
            }
            _ => None,
        };
        Self {
            lists: ListKey {
                method,
                choices: if shape_like {
                    plan.glyphs.clone()
                } else {
                    plan.glyphs.bans_only()
                },
                ramp,
            },
            texture: if shape_like { settings.texture } else { 0 },
            dither: if method == Method::Edges {
                0
            } else {
                settings.dither
            },
            edge_threshold: if method == Method::Edges {
                settings.edge_threshold
            } else {
                0
            },
            keep: if method == Method::Shape {
                plan.effort.glyphs()
            } else {
                None
            },
            colours: ColoursKey::of(&settings),
            image: ImageKey::of(&settings),
        }
    }
}

/// What the plan in force asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Wanted {
    rank: RankKey,
    frames: Frames,
}

/// The glyphs a ranking lists, places in the glyph table.
struct Lists {
    key: ListKey,
    /// Shape and Edges: the usable glyphs, one per distinct mask; Blocks: the block glyphs among
    /// them; Density: its ramp. None of them banned.
    glyphs: Vec<usize>,
    /// The favourites that can be candidates (Shape), or the block glyphs among them (Blocks);
    /// none for the other methods.
    favourites: Vec<usize>,
    /// The pixels `glyphs` light, in all: the price of Edges reads it.
    lit: u64,
}

impl Lists {
    /// The lists of `key` from `table`.
    fn new(table: &GlyphTable, key: ListKey) -> Self {
        let infos = table.infos();
        let allowed: Vec<usize> = (0..infos.len())
            .filter(|&place| !key.choices.is_banned(infos[place].id))
            .collect();
        let glyphs = match key.method {
            Method::Shape | Method::Edges => table.usable_distinct(&allowed),
            Method::Blocks => table.block_distinct(&allowed),
            Method::Density => match &key.ramp {
                // The ramp is sorted: a glyph of the font is looked up in it.
                Some(ramp) => {
                    let chosen: Vec<usize> = allowed
                        .iter()
                        .copied()
                        .filter(|&place| ramp.binary_search(&infos[place].id).is_ok())
                        .collect();
                    density_ramp(table, &chosen)
                }
                None => density_ramp(table, &allowed),
            },
        };
        let favourites = (0..infos.len())
            .filter(|&place| {
                key.choices.is_favourite(infos[place].id)
                    && table.is_usable(place)
                    && (key.method != Method::Blocks || table.is_block(place))
            })
            .collect();
        let lit = glyphs
            .iter()
            .map(|&place| u64::from(infos[place].ink))
            .sum();
        Self {
            key,
            glyphs,
            favourites,
            lit,
        }
    }

    /// What ranking a cell of `pixels` pixels costs with `key` and these lists, in a palette of
    /// `colours` colours, in work units.
    fn cell_price(&self, key: &RankKey, pixels: u32, colours: usize) -> u64 {
        cell_price(
            key,
            self.glyphs.len(),
            self.favourites.len(),
            self.lit,
            pixels,
            colours,
        )
    }

    /// What `new` costs for `table`, in centi.
    fn price(table: &GlyphTable) -> u64 {
        let glyphs = table.infos().len() as u64;
        let (cell_w, cell_h) = table.cell_size();
        let words = (u64::from(cell_w) * u64::from(cell_h)).div_ceil(64);
        let halvings = u64::from(u64::BITS - glyphs.leading_zeros());
        START_CENTI + glyphs * halvings * words * LIST_CENTI
    }
}

/// A stage under way, or done.
enum Stage<W, D> {
    Working(W),
    Done(D),
}

/// A ranking under way.
struct Ranking {
    key: RankKey,
    colours: Arc<Colours>,
    lists: Arc<Lists>,
    /// What ranking a cell the picture covers costs, in centi: its price. A cell the picture
    /// leaves empty costs `empty_centi`, a cell Edges finds without an edge `edgeless_centi`.
    cell_centi: u64,
    empty_centi: u64,
    edgeless_centi: u64,
    /// The cells ranked so far, row by row.
    cells: Vec<Option<CellRank>>,
}

/// A complete ranking, and what it was made with.
struct RankedFrame {
    key: RankKey,
    /// Shared, so that a caller keeps it while the engine goes on (see `Engine::ranked`).
    ranked: Arc<Ranked>,
    colours: Arc<Colours>,
}

/// One frame and the stages computed from it.
struct Frame {
    source: Source,
    sampled: Option<Stage<Sampler, Samples>>,
    /// The adjusted picture, and the image settings it is (being) made with.
    adjusted: Option<(ImageKey, Stage<Adjuster, Adjusted>)>,
    /// The edge map of the adjusted picture; dropped whenever that picture is made anew.
    edges: Option<Stage<EdgeMapper, Vec<f32>>>,
    /// The ranking under way, if any.
    ranking: Option<Ranking>,
    /// The latest complete ranking, if any: it may be that of an earlier plan.
    ranked: Option<RankedFrame>,
}

impl Frame {
    fn is_sampled(&self) -> bool {
        matches!(self.sampled, Some(Stage::Done(_)))
    }

    /// The adjusted picture, when it is done with the image settings `key`.
    fn adjusted(&self, key: ImageKey) -> Option<&Adjusted> {
        match &self.adjusted {
            Some((made_with, Stage::Done(adjusted))) if *made_with == key => Some(adjusted),
            _ => None,
        }
    }

    /// Whether the edge map is done, from the picture adjusted with `key`.
    fn has_edges(&self, key: ImageKey) -> bool {
        self.adjusted(key).is_some() && matches!(self.edges, Some(Stage::Done(_)))
    }

    /// Whether the latest complete ranking is that of `key`.
    fn is_ranked(&self, key: &RankKey) -> bool {
        self.ranked.as_ref().is_some_and(|done| done.key == *key)
    }
}

/// A piece of the plan to compute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Task {
    Sample(usize),
    Adjust(usize),
    Colours,
    Edges(usize),
    Rank(usize),
}

/// How many times each stage was started: what the tests read to know a stage was kept.
#[cfg(any(test, feature = "testing"))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Starts {
    pub samples: u32,
    pub images: u32,
    pub colours: u32,
    pub edges: u32,
    pub rankings: u32,
}

/// The engine of a conversion. `new`, then `set` a plan, then `step` until it says it is done;
/// `ranked` gives what is computed. A new plan can be set at any time.
pub struct Engine {
    frames: Vec<Frame>,
    area: Area,
    cols: u32,
    rows: u32,
    table: GlyphTable,
    /// The pixels every glyph of the font lights, in all: what the progress prices Edges with
    /// before the glyph lists of a plan are built.
    ink: u64,
    /// The palette of the drawing, as colours.
    drawing: Arc<Colours>,
    /// The latest colours drawn from the image, and the drawing of others under way.
    colours: Option<(ColoursKey, Arc<Colours>)>,
    clustering: Option<(ColoursKey, KMeans)>,
    /// The latest glyph lists built: every frame of a plan ranks with the same.
    lists: Option<Arc<Lists>>,
    plan: Option<Plan>,
    wanted: Option<Wanted>,
    /// The steps taken since the plan in force was set.
    steps: u32,
    #[cfg(any(test, feature = "testing"))]
    starts: Starts,
}

// The workshop runs the engine on a worker thread on the desktop.
const _: fn() = || {
    fn send<T: Send>() {}
    send::<Engine>();
};

impl Engine {
    /// The engine for `input`, with no plan yet.
    ///
    /// It builds the masks of every glyph of the font at the cell pitch, and the OKLab of every
    /// colour of the palette, at once: a few milliseconds for a font of hundreds of glyphs and a
    /// palette of thousands of colours (at most 65 536 are read), more for a font of thousands
    /// of large glyphs. Everything else waits for `step`.
    ///
    /// # Errors
    /// `NoFrame` without a frame, `FrameSize` when a frame's buffer is not `width * height * 4`
    /// bytes, `EmptyGrid` for a drawing without cells, `TooLarge` for one beyond `MAX_CANVAS`
    /// cells on a side or `MAX_PIXELS` pixels, or whose frames would need more than
    /// `MAX_ENGINE_BYTES` of image planes (36 bytes per drawing pixel per frame).
    pub fn new(input: Input) -> Result<Self, ConvertError> {
        let Input {
            frames,
            area,
            cols,
            rows,
            font,
            shape,
            palette,
        } = input;
        if frames.is_empty() {
            return Err(ConvertError::NoFrame);
        }
        let well_sized = |frame: &Source| {
            u128::from(frame.width) * u128::from(frame.height) * 4 == frame.rgba.len() as u128
        };
        if !frames.iter().all(well_sized) {
            return Err(ConvertError::FrameSize);
        }
        if cols == 0 || rows == 0 {
            return Err(ConvertError::EmptyGrid);
        }
        let geometry = CellGeometry::of(&font, shape);
        let pixels = u64::from(cols)
            .checked_mul(u64::from(geometry.cell_w))
            .and_then(|width| width.checked_mul(u64::from(rows)))
            .and_then(|area| area.checked_mul(u64::from(geometry.cell_h)));
        let planes = pixels
            .and_then(|pixels| pixels.checked_mul(PLANE_BYTES))
            .and_then(|frame| frame.checked_mul(frames.len() as u64));
        if cols > MAX_CANVAS
            || rows > MAX_CANVAS
            || pixels.is_none_or(|pixels| pixels > MAX_PIXELS)
            || planes.is_none_or(|bytes| bytes > MAX_ENGINE_BYTES)
        {
            return Err(ConvertError::TooLarge);
        }
        let table = GlyphTable::new(&font, shape);
        let ink = table.infos().iter().map(|info| u64::from(info.ink)).sum();
        Ok(Self {
            frames: frames
                .into_iter()
                .map(|source| Frame {
                    source,
                    sampled: None,
                    adjusted: None,
                    edges: None,
                    ranking: None,
                    ranked: None,
                })
                .collect(),
            area,
            cols,
            rows,
            table,
            ink,
            drawing: Arc::new(Colours::drawing(&palette)),
            colours: None,
            clustering: None,
            lists: None,
            plan: None,
            wanted: None,
            steps: 0,
            #[cfg(any(test, feature = "testing"))]
            starts: Starts::default(),
        })
    }

    /// The glyphs of the font, in its order: what a glyph of a candidate is looked up in.
    pub fn glyphs(&self) -> &[GlyphInfo] {
        self.table.infos()
    }

    /// Whether the font has a block glyph to draw with: without one, Blocks draws flats only.
    pub fn has_blocks(&self) -> bool {
        self.table.has_blocks()
    }

    /// The number of frames.
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    /// What to compute next; every stage whose inputs are unchanged is kept.
    ///
    /// Cheap: nothing is computed here. A frame of `Frames::One` beyond the last ranks nothing.
    pub fn set(&mut self, plan: &Plan) {
        if self.plan.as_ref() == Some(plan) {
            return;
        }
        let wanted = Wanted {
            rank: RankKey::of(plan),
            frames: plan.frames,
        };
        if self.wanted.as_ref() != Some(&wanted) {
            self.steps = 0;
        }
        self.plan = Some(plan.clone());
        self.wanted = Some(wanted);
    }

    /// Does the next `STEP_UNITS` of work, or less when less is left, and says whether the plan
    /// in force is done.
    pub fn step(&mut self) -> Stepped {
        self.step_with(Budget::of_units(STEP_UNITS))
    }

    /// `step` with a budget of `units` work units instead of `STEP_UNITS`: what the tests use
    /// to show that the pace changes nothing.
    #[cfg(any(test, feature = "testing"))]
    pub fn step_within(&mut self, units: u64) -> Stepped {
        self.step_with(Budget::of_units(units))
    }

    /// How many times each stage was started since `new`.
    #[cfg(any(test, feature = "testing"))]
    pub fn starts(&self) -> Starts {
        self.starts
    }

    fn step_with(&mut self, mut budget: Budget) -> Stepped {
        while let Some(&task) = self.tasks().first() {
            if !self.run(task, &mut budget) {
                break;
            }
        }
        if budget.spent() > 0 {
            self.steps = self.steps.saturating_add(1);
        }
        Stepped {
            cost: budget.spent().div_ceil(CENTI),
            done: self.tasks().is_empty(),
        }
    }

    /// Work done and to do, in steps, for the plan in force.
    ///
    /// The work to do is an estimate made from the prices of the pieces left, exact for a stage
    /// under way where it can be, otherwise counting every pixel as covered and every iteration
    /// of the clustering as made: it is refined as the steps go, and it is 0 once the plan is
    /// done. Every step that does something adds one to the work done.
    pub fn progress(&self) -> (u32, u32) {
        let tasks = self.tasks();
        let left: u64 = match &self.wanted {
            Some(wanted) => tasks
                .into_iter()
                .map(|task| self.estimate(task, &wanted.rank))
                .sum(),
            None => 0,
        };
        let step = STEP_UNITS * CENTI;
        let to_do = u32::try_from(left.div_ceil(step)).unwrap_or(u32::MAX);
        (self.steps, self.steps.saturating_add(to_do))
    }

    /// The latest complete ranking of `frame` and the colours it uses; it may be that of an
    /// earlier plan while `step` catches up.
    ///
    /// WHY: shared handles, not borrows: the engine spends most of its time inside a job of the
    /// runner, and the workshop keeps its own copy of what it shows, to select, to answer a
    /// click and to fill the shade panel, without copying a ranking.
    pub fn ranked(&self, frame: usize) -> Option<(Arc<Ranked>, Arc<Colours>)> {
        let done = self.frames.get(frame)?.ranked.as_ref()?;
        Some((done.ranked.clone(), done.colours.clone()))
    }

    /// The pieces of the plan in force left to compute, in the order they run.
    ///
    /// WHY: worked out afresh from the stages each time rather than kept as a queue, so that a
    /// new plan never has a queue to mend: what is done with the right key is skipped, what is
    /// under way with the right key goes on, everything else starts over.
    fn tasks(&self) -> Vec<Task> {
        let Some(wanted) = &self.wanted else {
            return Vec::new();
        };
        let key = &wanted.rank;
        let count = self.frames.len();
        let planned = match wanted.frames {
            Frames::One(frame) => frame..frame.saturating_add(1).min(count),
            Frames::All => 0..count,
        };
        let to_rank: Vec<usize> = planned
            .filter(|&frame| !self.frames[frame].is_ranked(key))
            .collect();
        if to_rank.is_empty() {
            return Vec::new();
        }
        let colours_ready = self.colours_for(key.colours).is_some();
        // The colours of the image are drawn from every frame.
        let to_adjust: Vec<usize> = match key.colours {
            ColoursKey::FromImage(..) if !colours_ready => (0..count).collect(),
            _ => to_rank.clone(),
        };
        let mut tasks = Vec::new();
        for &frame in &to_adjust {
            if !self.frames[frame].is_sampled() {
                tasks.push(Task::Sample(frame));
            }
            if self.frames[frame].adjusted(key.image).is_none() {
                tasks.push(Task::Adjust(frame));
            }
        }
        if !colours_ready {
            tasks.push(Task::Colours);
        }
        for &frame in &to_rank {
            if key.lists.method == Method::Edges && !self.frames[frame].has_edges(key.image) {
                tasks.push(Task::Edges(frame));
            }
            tasks.push(Task::Rank(frame));
        }
        tasks
    }

    /// The colours of `key`, when they are ready.
    fn colours_for(&self, key: ColoursKey) -> Option<Arc<Colours>> {
        match key {
            ColoursKey::Drawing => Some(self.drawing.clone()),
            ColoursKey::FromImage(..) => match &self.colours {
                Some((made_with, colours)) if *made_with == key => Some(colours.clone()),
                _ => None,
            },
        }
    }

    /// The drawing, in pixels.
    fn size(&self) -> (usize, usize) {
        let (cell_w, cell_h) = self.table.cell_size();
        (
            self.cols as usize * cell_w as usize,
            self.rows as usize * cell_h as usize,
        )
    }

    /// The plan in force; only called while there is one, since `tasks` is empty without it.
    fn key(&self) -> RankKey {
        self.wanted
            .as_ref()
            .map(|wanted| wanted.rank.clone())
            .expect("a task comes from a plan")
    }

    /// Goes on with `task` while `budget` allows; `true` once it is done.
    fn run(&mut self, task: Task, budget: &mut Budget) -> bool {
        match task {
            Task::Sample(frame) => self.run_sample(frame, budget),
            Task::Adjust(frame) => self.run_adjust(frame, budget),
            Task::Colours => self.run_colours(budget),
            Task::Edges(frame) => self.run_edges(frame, budget),
            Task::Rank(frame) => self.run_rank(frame, budget),
        }
    }

    fn run_sample(&mut self, frame: usize, budget: &mut Budget) -> bool {
        let (width, height) = self.size();
        let (cell_w, cell_h) = self.table.cell_size();
        let state = &mut self.frames[frame];
        if !matches!(state.sampled, Some(Stage::Working(_))) {
            if !budget.take(Sampler::setup_centi(width, height)) {
                return false;
            }
            let sampler = Sampler::new(
                &state.source,
                self.area,
                self.cols,
                self.rows,
                cell_w,
                cell_h,
            );
            state.sampled = Some(Stage::Working(sampler));
            #[cfg(any(test, feature = "testing"))]
            {
                self.starts.samples += 1;
            }
        }
        let Some(Stage::Working(sampler)) = &mut state.sampled else {
            unreachable!("the sampling was just started");
        };
        if !sampler.run(budget) {
            return false;
        }
        if let Some(Stage::Working(sampler)) = state.sampled.take() {
            state.sampled = Some(Stage::Done(sampler.finish()));
        }
        true
    }

    fn run_adjust(&mut self, frame: usize, budget: &mut Budget) -> bool {
        let key = self.key().image;
        let Frame {
            sampled,
            adjusted,
            edges,
            ..
        } = &mut self.frames[frame];
        let Some(Stage::Done(samples)) = sampled else {
            unreachable!("a frame is sampled before it is adjusted");
        };
        let under_way =
            matches!(adjusted, Some((made_with, Stage::Working(_))) if *made_with == key);
        if !under_way {
            if !budget.take(START_CENTI) {
                return false;
            }
            // The former picture and its edges are dropped before the new planes are allocated,
            // not kept beside them: the memory never holds both.
            *adjusted = None;
            *edges = None;
            *adjusted = Some((key, Stage::Working(Adjuster::new(samples, &key.settings()))));
            #[cfg(any(test, feature = "testing"))]
            {
                self.starts.images += 1;
            }
        }
        let Some((_, Stage::Working(adjuster))) = adjusted else {
            unreachable!("the adjustment was just started");
        };
        if !adjuster.run(samples, budget) {
            return false;
        }
        if let Some((key, Stage::Working(adjuster))) = adjusted.take() {
            *adjusted = Some((key, Stage::Done(adjuster.finish())));
        }
        true
    }

    fn run_colours(&mut self, budget: &mut Budget) -> bool {
        let key = self.key();
        let ColoursKey::FromImage(count, image) = key.colours else {
            unreachable!("the colours of the drawing are always ready");
        };
        let under_way =
            matches!(&self.clustering, Some((made_with, _)) if *made_with == key.colours);
        if !under_way {
            if !budget.take(START_CENTI) {
                return false;
            }
            self.clustering = Some((key.colours, KMeans::start(count)));
            #[cfg(any(test, feature = "testing"))]
            {
                self.starts.colours += 1;
            }
        }
        let frames: Vec<&Adjusted> = self
            .frames
            .iter()
            .filter_map(|frame| frame.adjusted(image))
            .collect();
        debug_assert_eq!(frames.len(), self.frames.len(), "every frame is adjusted");
        let Some((_, kmeans)) = &mut self.clustering else {
            unreachable!("the clustering was just started");
        };
        if !kmeans.run(&frames, budget) || !budget.take(kmeans.colours_centi()) {
            return false;
        }
        self.colours = Some((key.colours, Arc::new(kmeans.colours())));
        self.clustering = None;
        true
    }

    fn run_edges(&mut self, frame: usize, budget: &mut Budget) -> bool {
        let key = self.key().image;
        let (width, height) = self.size();
        let state = &mut self.frames[frame];
        let Some((_, Stage::Done(adjusted))) = &state.adjusted else {
            unreachable!("a frame is adjusted before its edges are mapped");
        };
        debug_assert_eq!(
            state.adjusted.as_ref().map(|(made_with, _)| *made_with),
            Some(key)
        );
        if !matches!(state.edges, Some(Stage::Working(_))) {
            if !budget.take(START_CENTI) {
                return false;
            }
            state.edges = Some(Stage::Working(EdgeMapper::new(width as u32, height as u32)));
            #[cfg(any(test, feature = "testing"))]
            {
                self.starts.edges += 1;
            }
        }
        let Some(Stage::Working(mapper)) = &mut state.edges else {
            unreachable!("the edge map was just started");
        };
        if !mapper.run(adjusted, budget) {
            return false;
        }
        if let Some(Stage::Working(mapper)) = state.edges.take() {
            state.edges = Some(Stage::Done(mapper.finish()));
        }
        true
    }

    fn run_rank(&mut self, frame: usize, budget: &mut Budget) -> bool {
        let key = self.key();
        let under_way = self.frames[frame]
            .ranking
            .as_ref()
            .is_some_and(|ranking| ranking.key == key);
        if !under_way && !self.start_ranking(frame, key, budget) {
            return false;
        }
        let (cols, rows) = (self.cols, self.rows);
        let cells = cols as usize * rows as usize;
        let (cell_w, cell_h) = self.table.cell_size();
        let table = &self.table;
        let state = &mut self.frames[frame];
        let Some(ranking) = &mut state.ranking else {
            unreachable!("the ranking was just started");
        };
        if ranking.colours.is_empty() {
            // No colour to draw with (a picture with nothing covered, an empty palette): every
            // cell stays empty, and none is ranked.
            if !budget.take(cells as u64 * EMPTY_FILL_CENTI) {
                return false;
            }
            ranking.cells.resize(cells, None);
        }
        let Some((_, Stage::Done(adjusted))) = &state.adjusted else {
            unreachable!("a frame is adjusted before it is ranked");
        };
        let edges = match &state.edges {
            Some(Stage::Done(edges)) => Some(edges.as_slice()),
            _ => None,
        };
        while ranking.cells.len() < cells {
            if !budget.take(ranking.cell_centi) {
                return false;
            }
            let index = ranking.cells.len();
            let (x, y) = (
                (index % cols as usize) as u32,
                (index / cols as usize) as u32,
            );
            let read = CellPixels::of(adjusted, cols, cell_w, cell_h, x, y);
            let rank = read.map(|cell| rank_cell(ranking, table, cell, edges, cols, x, y));
            // A cell that turned out cheaper than its price gives the difference back.
            let cost = match &rank {
                None => ranking.empty_centi,
                Some((_, cost)) => *cost,
            };
            budget.refund(ranking.cell_centi.saturating_sub(cost));
            ranking.cells.push(rank.map(|(rank, _)| rank));
        }
        if let Some(ranking) = state.ranking.take() {
            state.ranked = Some(RankedFrame {
                ranked: Arc::new(Ranked::new(
                    cols,
                    rows,
                    ranking.colours.len(),
                    ranking.cells,
                )),
                key: ranking.key,
                colours: ranking.colours,
            });
        }
        true
    }

    /// Starts the ranking of `frame` with `key`, building its glyph lists first when the
    /// latest are not those of `key`; `false` when `budget` cannot afford the next piece.
    fn start_ranking(&mut self, frame: usize, key: RankKey, budget: &mut Budget) -> bool {
        let lists = match &self.lists {
            Some(lists) if lists.key == key.lists => lists.clone(),
            _ => {
                if !budget.take(Lists::price(&self.table)) {
                    return false;
                }
                let lists = Arc::new(Lists::new(&self.table, key.lists.clone()));
                self.lists = Some(lists.clone());
                lists
            }
        };
        if !budget.take(START_CENTI) {
            return false;
        }
        let colours = self
            .colours_for(key.colours)
            .expect("the colours are ready before a frame is ranked");
        let (cell_w, cell_h) = self.table.cell_size();
        let pixels = cell_w * cell_h;
        let cell_centi = CENTI * lists.cell_price(&key, pixels, colours.len());
        let cells = self.cols as usize * self.rows as usize;
        self.frames[frame].ranking = Some(Ranking {
            key,
            colours,
            lists,
            cell_centi,
            empty_centi: CENTI * empty_cell_units(pixels),
            edgeless_centi: CENTI * edgeless_units(pixels),
            cells: Vec::with_capacity(cells),
        });
        #[cfg(any(test, feature = "testing"))]
        {
            self.starts.rankings += 1;
        }
        true
    }

    /// What is left of `task`, in centi: exact where the stage under way knows it, an estimate
    /// otherwise.
    fn estimate(&self, task: Task, key: &RankKey) -> u64 {
        let (width, height) = self.size();
        let pixels = width * height;
        match task {
            Task::Sample(frame) => match &self.frames[frame].sampled {
                Some(Stage::Working(sampler)) => sampler.left_centi(),
                _ => sampling_estimate(&self.frames[frame].source, self.area, width, height),
            },
            Task::Adjust(frame) => match &self.frames[frame].adjusted {
                Some((made_with, Stage::Working(adjuster))) if *made_with == key.image => {
                    adjuster.left_centi()
                }
                _ => START_CENTI + adjusting_estimate(pixels, &key.image.settings()),
            },
            Task::Colours => {
                let frames = self.frames.len();
                match (&self.clustering, key.colours) {
                    (Some((made_with, kmeans)), _) if *made_with == key.colours => {
                        kmeans.left_centi(pixels, frames)
                    }
                    (_, ColoursKey::FromImage(count, _)) => {
                        START_CENTI + KMeans::start(count).left_centi(pixels, frames)
                    }
                    (_, ColoursKey::Drawing) => 0,
                }
            }
            Task::Edges(frame) => match &self.frames[frame].edges {
                Some(Stage::Working(mapper)) => mapper.left_centi(),
                _ => START_CENTI + mapping_estimate(pixels),
            },
            Task::Rank(frame) => self.rank_estimate(frame, key),
        }
    }

    /// What is left of ranking `frame` with `key`, in centi.
    fn rank_estimate(&self, frame: usize, key: &RankKey) -> u64 {
        let cells = self.cols as u64 * self.rows as u64;
        if let Some(ranking) = &self.frames[frame].ranking
            && ranking.key == *key
        {
            return (cells - ranking.cells.len() as u64) * ranking.cell_centi;
        }
        let (cell_w, cell_h) = self.table.cell_size();
        let colours = match key.colours {
            ColoursKey::Drawing => self.drawing.len(),
            ColoursKey::FromImage(count, _) => self
                .colours_for(key.colours)
                .map_or(usize::from(count), |colours| colours.len()),
        };
        let pixels = cell_w * cell_h;
        let (lists_centi, cell_units) = match &self.lists {
            Some(lists) if lists.key == key.lists => (0, lists.cell_price(key, pixels, colours)),
            // Before the lists are built, every glyph of the font stands in for them.
            _ => {
                let glyphs = self.table.infos().len();
                let units = cell_price(key, glyphs, 0, self.ink, pixels, colours);
                (Lists::price(&self.table), units)
            }
        };
        lists_centi + START_CENTI + cells * cell_units * CENTI
    }
}

/// What ranking a cell of `pixels` pixels the picture covers costs with `key`, among `glyphs`
/// glyphs that light `lit` pixels in all and `favourites` favourites, in a palette of `colours`
/// colours, in work units.
fn cell_price(
    key: &RankKey,
    glyphs: usize,
    favourites: usize,
    lit: u64,
    pixels: u32,
    colours: usize,
) -> u64 {
    match key.lists.method {
        Method::Shape => shape_units(pixels, glyphs, key.keep, favourites, colours),
        Method::Blocks => shape_units(pixels, glyphs, None, favourites, colours),
        Method::Density => density_units(pixels, colours),
        Method::Edges => edges_units(pixels, glyphs, lit, colours),
    }
}

/// The ranking of `cell`, at column `x` and row `y` of a drawing `cols` cells wide, for
/// `ranking`, and what it cost in centi; `edges` is the edge map of the frame, which Edges
/// reads.
fn rank_cell(
    ranking: &Ranking,
    table: &GlyphTable,
    cell: CellPixels,
    edges: Option<&[f32]>,
    cols: u32,
    x: u32,
    y: u32,
) -> (CellRank, u64) {
    let key = &ranking.key;
    let lists = &ranking.lists;
    let colours = &ranking.colours;
    let mut cost = ranking.cell_centi;
    let rank = match key.lists.method {
        Method::Shape => {
            let cell = dithered(cell, colours, key.dither, x, y);
            let kept;
            let glyphs: &[usize] = match key.keep {
                Some(keep) if keep < lists.glyphs.len() => {
                    kept = preselect(&cell, table, &lists.glyphs, colours, key.texture, keep);
                    &kept
                }
                _ => &lists.glyphs,
            };
            rank_cell_shape(
                &cell,
                table,
                glyphs,
                &lists.favourites,
                colours,
                key.texture,
            )
        }
        Method::Blocks => {
            let cell = dithered(cell, colours, key.dither, x, y);
            rank_cell_blocks(
                &cell,
                table,
                &lists.glyphs,
                &lists.favourites,
                colours,
                key.texture,
            )
        }
        Method::Density => {
            let cell = dithered(cell, colours, key.dither, x, y);
            rank_cell_density(&cell, &lists.glyphs, table, colours)
        }
        Method::Edges => {
            let map = edges.expect("the edge map is made before Edges ranks");
            let (cell_w, cell_h) = table.cell_size();
            let edges = cell_edges(map, cols, cell_w, cell_h, x, y);
            if !has_an_edge(&edges, key.edge_threshold) {
                cost = ranking.edgeless_centi;
            }
            rank_cell_edges(
                &cell,
                &edges,
                key.edge_threshold,
                table,
                &lists.glyphs,
                colours,
            )
        }
    };
    (rank, cost)
}
