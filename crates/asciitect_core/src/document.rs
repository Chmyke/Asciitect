use std::fmt;

mod cels;
mod compose;
mod groups;
mod timeline;
pub use cels::Span;
pub use compose::{Composition, Placed, Pose, Posing, Stratum};
pub use timeline::{FrameCel, LayerRuns, Motions, Run, TimelineEdit};

use cels::CelStore;

use asciitect_text::ErrorText;

use crate::cells::desktop_hint;
use crate::effects::Chain;
use crate::{
    Cell, CellGeometry, CellRect, CellShape, ColorId, Font, GlyphId, Grid, MAX_CANVAS, MAX_CELLS,
    MAX_REFERENCE_OFFSET, MAX_REFERENCE_WIDTH, Mirror, Motion, Op, OpError, Palette, Placement,
    Property, Reference, Rgb, check_cells,
};

/// What makes a layer a group: the layers just below it that are deeper are its content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Group {
    /// Whether the timeline shows its content.
    pub open: bool,
}

/// The most groups a layer may be in.
pub const MAX_DEPTH: u8 = 8;

/// The name and flags of one layer; its cells are the document's cels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    /// Hidden layers are left out of `Document::flatten`.
    pub visible: bool,
    /// When set, a `Session` leaves the layer's cells alone while drawing, typing or editing a
    /// selection, and will not delete it.
    pub locked: bool,
    /// The animated transform of the layer; neutral until keyed.
    /// WHY boxed: `Op` holds a `Layer` by value in every history step, and four inline tracks
    /// would take an `Op` from 72 to about 190 bytes.
    pub motion: Box<Motion>,
    /// `Some` for a group, which holds no drawing of its own: its eye, padlock, opacity and
    /// motion apply to its content.
    pub group: Option<Group>,
    /// How many groups hold the layer; 0 at the top. `Document::validate` checks that the
    /// depths make a tree (`groups.rs`).
    pub depth: u8,
}

impl Layer {
    /// A visible, unlocked layer that does not move, at the top level.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            visible: true,
            locked: false,
            motion: Box::default(),
            group: None,
            depth: 0,
        }
    }
}

/// One step of the animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// How long the frame shows, in milliseconds.
    pub duration_ms: u32,
}

/// A named range of frames, both ends included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    /// Index of the first frame.
    pub from: usize,
    /// Index of the last frame, included.
    pub to: usize,
}

/// The most characters the name of a converted layer keeps.
const MAX_LAYER_NAME_CHARS: usize = 64;

/// The name a converted layer named `name` takes in the drawing: its first 64 characters.
///
/// WHY: one cut, read by the edits that add the layer and by whatever shows its name before
/// (the workshop's result line), so that both say the same name.
pub fn layer_name(name: &str) -> String {
    name.chars().take(MAX_LAYER_NAME_CHARS).collect()
}

/// The layer a conversion makes, ready to join the drawing on top of the others.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewLayer {
    /// Cut to its first 64 characters when the layer joins the drawing, so that the preview and
    /// the apply agree.
    pub name: String,
    /// Appended to the palette, in order.
    pub colors: Vec<Rgb>,
    /// One grid per frame, frames that do not exist yet included.
    pub cels: Vec<Grid>,
    /// Durations of the frames to add at the end, in ms.
    pub new_frames: Vec<u32>,
    /// The length of the palette the layer was computed against: its first color is
    /// `ColorId(palette_len)`.
    pub palette_len: usize,
}

impl NewLayer {
    /// Whether the layer fits `doc` as it is, its glyphs read in `font`: the palette, canvas
    /// and frames it was computed for, and only glyphs and colors it will have.
    pub(crate) fn check(&self, doc: &Document, font: &Font) -> Result<(), DocError> {
        let fits = self.palette_len == doc.palette.len()
            && self.cels.len().checked_sub(self.new_frames.len()) == Some(doc.frames.len())
            && self
                .cels
                .iter()
                .all(|grid| (grid.cols(), grid.rows()) == (doc.cols, doc.rows));
        if !fits {
            return Err(DocError::Outdated);
        }
        let colors = self.palette_len + self.colors.len();
        for cell in self.cels.iter().flat_map(Grid::cells) {
            if let Some(ink) = cell.ink {
                if !font.contains(ink.glyph) {
                    return Err(DocError::UnknownGlyph(ink.glyph));
                }
                if ink.fg.0 as usize >= colors {
                    return Err(DocError::UnknownColor(ink.fg));
                }
            }
            if let Some(bg) = cell.bg
                && bg.0 as usize >= colors
            {
                return Err(DocError::UnknownColor(bg));
            }
        }
        Ok(())
    }

    /// The edits that add the layer to `doc`, which it fits: its colors, then the missing
    /// frames, empty on the other layers, then the layer on top, visible and unlocked.
    pub(crate) fn into_ops(self, doc: &Document) -> Vec<Op> {
        let empty = || Grid::new(doc.cols, doc.rows);
        let mut ops = vec![Op::AppendColors {
            colors: self.colors,
        }];
        for (offset, &duration_ms) in self.new_frames.iter().enumerate() {
            ops.push(Op::Timeline(TimelineEdit::Frame {
                index: doc.frames.len() + offset,
                value: Some(Frame { duration_ms }),
                cels: (0..doc.layers.len())
                    .map(|_| FrameCel::Own(empty()))
                    .collect(),
                tags: doc.tags.as_slice().into(),
                // Frames added at the end move no key.
                motions: None,
            }));
        }
        ops.push(Op::Timeline(TimelineEdit::Layer {
            index: doc.layers.len(),
            value: Some(Layer {
                name: layer_name(&self.name),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            }),
            runs: self
                .cels
                .into_iter()
                .map(|grid| Run { len: 1, grid })
                .collect(),
        }));
        ops
    }
}

/// Why a set of parts does not form a valid document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocError {
    /// A side of the canvas is 0 or larger than `MAX_CANVAS`.
    BadCanvasSize,
    /// There is no layer.
    NoLayer,
    /// There is no frame.
    NoFrame,
    /// The number of cels is not layers times frames.
    CelCount,
    /// A drawing is shared by frames that are not consecutive or not of one layer, or is
    /// shared by none.
    BadBlocks,
    /// Layers × frames × columns × rows is over the limit.
    TooManyCells {
        /// What the drawing would hold, `u64::MAX` when the product overflows.
        cells: u64,
        /// The most cells a drawing may hold here.
        limit: u64,
    },
    /// A cel does not have the canvas size.
    CelSize,
    /// A cell refers to a glyph the font does not have.
    UnknownGlyph(GlyphId),
    /// A cell refers to a color the palette does not have.
    UnknownColor(ColorId),
    /// The tag at this index ends before it starts or after the last frame.
    BadTag(usize),
    /// A mirror axis lies outside the canvas.
    BadMirror,
    /// A picture has no pixel, or its pixels do not fill four bytes each.
    BadPicture,
    /// The reference's opacity, width or position is outside its limits.
    BadPlacement,
    /// The depths of the layers do not make groups: a layer is deeper than the group above it
    /// allows, or deeper than `MAX_DEPTH`.
    BadGroups,
    /// A converted layer was computed for another state of the drawing: its palette length,
    /// canvas size or frame count has changed since.
    Outdated,
}

impl DocError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::BadCanvasSize => ErrorText::BadCanvasSize { max: MAX_CANVAS },
            Self::NoLayer => ErrorText::NoLayer,
            Self::NoFrame => ErrorText::NoFrame,
            Self::CelCount => ErrorText::CelCount,
            Self::BadBlocks => ErrorText::BadBlocks,
            Self::TooManyCells { cells, limit } => ErrorText::TooManyCells {
                cells: *cells,
                limit: *limit,
                desktop_limit: desktop_hint(*limit),
            },
            Self::CelSize => ErrorText::CelSize,
            Self::UnknownGlyph(id) => ErrorText::UnknownGlyph { id: id.0 },
            Self::UnknownColor(id) => ErrorText::UnknownColor { id: id.0 },
            Self::BadTag(index) => ErrorText::BadTag { index: *index },
            Self::BadMirror => ErrorText::BadMirror,
            Self::BadPicture => ErrorText::BadPicture,
            Self::BadPlacement => ErrorText::BadPlacement {
                max_width: MAX_REFERENCE_WIDTH,
                max_offset: MAX_REFERENCE_OFFSET,
            },
            Self::BadGroups => ErrorText::BadGroups {
                max_depth: MAX_DEPTH,
            },
            Self::Outdated => ErrorText::Outdated,
        }
    }
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for DocError {}

/// Everything needed to rebuild a document, e.g. from a file.
pub struct DocumentParts {
    /// Canvas width, in cells.
    pub cols: u32,
    /// Canvas height, in cells.
    pub rows: u32,
    /// The colors the cels refer to.
    pub palette: Palette,
    /// The glyphs the cels refer to.
    pub font: Font,
    /// Whether the cells are as large as the glyphs or square.
    pub cell_shape: CellShape,
    /// Where the mirror axes are; they must fit the canvas.
    pub mirror: Mirror,
    /// Bottom layer first.
    pub layers: Vec<Layer>,
    /// In playback order.
    pub frames: Vec<Frame>,
    /// The drawings. With `slots: None`, one per layer and frame,
    /// `cels[frame * layers.len() + layer]`; otherwise each drawing once, in any order.
    pub cels: Vec<Grid>,
    /// For each layer and frame, `slots[frame * layers.len() + layer]` is the index in `cels` of
    /// the drawing it shows. `None` is one drawing per case, in the order of `cels`.
    pub slots: Option<Vec<u32>>,
    pub tags: Vec<Tag>,
}

/// A drawing: one grid of cells per layer and frame, one font, one palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    cols: u32,
    rows: u32,
    /// The colors cells refer to by `ColorId`.
    pub palette: Palette,
    /// The glyphs cells refer to by `GlyphId`.
    pub font: Font,
    /// Whether the cells are as large as the glyphs or square.
    cell_shape: CellShape,
    /// Where the mirror axes are.
    mirror: Mirror,
    /// Bottom layer first.
    layers: Vec<Layer>,
    frames: Vec<Frame>,
    /// The drawings, and which one each frame of each layer shows.
    cels: CelStore,
    /// Named frame ranges; `validate` checks that they fit the frames.
    pub tags: Vec<Tag>,
    /// The picture laid under the cells to trace over. It is no layer: nothing that is drawn,
    /// flattened or exported reads it.
    reference: Option<Reference>,
}

/// One cell of a frame, from what its visible layers hold there, top layer first: the first
/// glyph met is kept, and the first background stops the descent, hiding what is below it.
/// `None` when a layer that had to be read holds nothing there.
fn stack(layers: impl Iterator<Item = Option<Cell>>) -> Option<Cell> {
    let mut cell = Cell::EMPTY;
    for below in layers {
        let below = below?;
        if cell.ink.is_none() {
            cell.ink = below.ink;
        }
        if below.bg.is_some() {
            cell.bg = below.bg;
            break;
        }
    }
    Some(cell)
}

impl Document {
    /// A blank document: native cells, one layer, one 100 ms frame, the default palette.
    pub fn new(cols: u32, rows: u32, font: Font) -> Result<Self, DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        Ok(Self {
            cols,
            rows,
            palette: Palette::resurrect_64(),
            font,
            cell_shape: CellShape::Native,
            mirror: Mirror::OFF,
            layers: vec![Layer {
                name: asciitect_text::LayerText::DefaultLayer { n: 1 }.to_string(),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: CelStore::dense(1, vec![Grid::new(cols, rows)]),
            tags: Vec::new(),
            reference: None,
        })
    }

    /// Builds a document from its parts, or returns the first problem `validate` finds.
    pub fn from_parts(parts: DocumentParts) -> Result<Self, DocError> {
        let doc = Self::assemble(parts);
        doc.validate()?;
        Ok(doc)
    }

    /// For a reader that checked every cell against the font and the palette while it built the
    /// grids: checks everything else (sizes, counts, tags, the cell budget).
    ///
    /// WHY: `from_parts` walks every cell again, which a drawing of tens of millions of cells
    /// pays for in one block, long after the reader paid for each cell as it came. A cell the
    /// reader did not check is the caller's mistake, and loud in development.
    pub fn from_checked_cells(parts: DocumentParts) -> Result<Self, DocError> {
        let doc = Self::assemble(parts);
        doc.validate_structure()?;
        debug_assert!(
            doc.validate().is_ok(),
            "a reader of checked cells handed over a cell the font or the palette lacks"
        );
        Ok(doc)
    }

    fn assemble(parts: DocumentParts) -> Self {
        let layers = parts.layers.len();
        Self {
            cols: parts.cols,
            rows: parts.rows,
            palette: parts.palette,
            font: parts.font,
            cell_shape: parts.cell_shape,
            mirror: parts.mirror,
            layers: parts.layers,
            frames: parts.frames,
            cels: match parts.slots {
                Some(slots) => CelStore::linked(layers, parts.cels, slots),
                None => CelStore::dense(layers, parts.cels),
            },
            tags: parts.tags,
            reference: None,
        }
    }

    /// The same document holding `reference` (or none), or `DocError::BadPlacement` when its
    /// placement is outside the limits. The one way to build a document that has a reference.
    pub fn with_reference(mut self, reference: Option<Reference>) -> Result<Self, DocError> {
        if reference.as_ref().is_some_and(|r| !r.placement.is_valid()) {
            return Err(DocError::BadPlacement);
        }
        self.reference = reference;
        Ok(self)
    }

    /// The drawing `Session::apply_conversion` makes of this one with `layer`, everything else
    /// untouched: what a preview of the conversion shows. `DocError::Outdated` when the layer
    /// was computed for another state of the drawing.
    pub fn with_new_layer(&self, layer: &NewLayer) -> Result<Document, DocError> {
        layer.check(self, &self.font)?;
        let mut doc = self.clone();
        for op in layer.clone().into_ops(self) {
            crate::apply_owned(&mut doc, op).map_err(|error| match error {
                OpError::UnknownGlyph(id) => DocError::UnknownGlyph(id),
                OpError::UnknownColor(id) => DocError::UnknownColor(id),
                _ => DocError::Outdated,
            })?;
        }
        Ok(doc)
    }

    /// The drawing reduced to its frame `frame`: the cels of every layer there, and the
    /// palette, font, cell shape, mirror axes, layers and reference as they are; no tag. Each
    /// layer keeps, without keys, the pose it has at `frame`, rounded to whole units as the
    /// panel shows it. A frame past the last is empty on every layer, as the frames a converted
    /// layer adds are. Nothing of the other frames is copied.
    ///
    /// A layer moved by a motion effect, its own or its groups', holds instead the grid it shows
    /// at `frame`, and the stacks baked into it are emptied (`baked`): the drawing shows the
    /// cells the frame shows.
    ///
    /// WHY: what the workshop shows of a conversion is one frame of `with_new_layer`; made from
    /// this one frame, it costs one frame, however long the animation is, and is drawn by the
    /// same function as the whole drawing.
    pub fn one_frame(&self, frame: usize) -> Document {
        let layers = self.layers.len();
        let (baked, emptied) = self.baked(frame);
        let cels = baked
            .into_iter()
            .enumerate()
            .map(|(layer, grid)| {
                grid.or_else(|| self.cel(layer, frame).cloned())
                    .unwrap_or_else(|| Grid::new(self.cols, self.rows))
            })
            .collect();
        let duration_ms = self
            .frames
            .get(frame)
            .or(self.frames.last())
            .map_or(100, |frame| frame.duration_ms);
        Document {
            cols: self.cols,
            rows: self.rows,
            palette: self.palette.clone(),
            font: self.font.clone(),
            cell_shape: self.cell_shape,
            mirror: self.mirror,
            layers: self
                .layers
                .iter()
                .zip(emptied)
                .map(|(layer, emptied)| {
                    let mut layer = layer.clone();
                    for property in Property::ALL {
                        layer.motion.freeze(property, frame);
                    }
                    if emptied {
                        layer.motion.effects.clear();
                    }
                    for effect in &mut layer.motion.effects {
                        effect.freeze_all(frame);
                    }
                    layer
                })
                .collect(),
            frames: vec![Frame { duration_ms }],
            cels: CelStore::dense(layers, cels),
            tags: Vec::new(),
            reference: self.reference.clone(),
        }
    }

    /// Canvas width, in cells.
    pub fn cols(&self) -> u32 {
        self.cols
    }

    /// Canvas height, in cells.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// Whether the cells are as large as the glyphs or square.
    pub fn cell_shape(&self) -> CellShape {
        self.cell_shape
    }

    /// The picture laid under the cells, or `None` when there is none.
    pub fn reference(&self) -> Option<&Reference> {
        self.reference.as_ref()
    }

    /// The size of a cell in pixels and the place of the glyph in it, from the font and the
    /// cell shape.
    pub fn geometry(&self) -> CellGeometry {
        CellGeometry::of(&self.font, self.cell_shape)
    }

    /// Gives the cells another shape and returns the previous one.
    pub(crate) fn set_cell_shape(&mut self, shape: CellShape) -> CellShape {
        std::mem::replace(&mut self.cell_shape, shape)
    }

    /// Where the mirror axes are.
    pub fn mirror(&self) -> Mirror {
        self.mirror
    }

    /// Moves the mirror axes and returns the previous ones.
    pub(crate) fn set_mirror(&mut self, mirror: Mirror) -> Mirror {
        std::mem::replace(&mut self.mirror, mirror)
    }

    /// Swaps in another reference (or none) and returns the previous one. The caller guarantees
    /// a valid placement.
    pub(crate) fn set_reference(&mut self, reference: Option<Reference>) -> Option<Reference> {
        std::mem::replace(&mut self.reference, reference)
    }

    /// The placement of the reference, writable, or `None` when there is no reference. The
    /// caller guarantees a valid placement.
    pub(crate) fn placement_mut(&mut self) -> Option<&mut Placement> {
        self.reference
            .as_mut()
            .map(|reference| &mut reference.placement)
    }

    /// All layers, bottom first.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// The layer at index `layer`, writable, or `None` if there is none.
    #[cfg(any(test, feature = "testing"))]
    pub fn layer_mut(&mut self, layer: usize) -> Option<&mut Layer> {
        self.layers.get_mut(layer)
    }

    /// All frames, in playback order.
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// The cells of one layer in one frame, or `None` if either index does not exist.
    pub fn cel(&self, layer: usize, frame: usize) -> Option<&Grid> {
        self.in_bounds(layer, frame)
            .then(|| self.cels.get(layer, frame))
            .flatten()
    }

    /// `cel`, writable.
    pub fn cel_mut(&mut self, layer: usize, frame: usize) -> Option<&mut Grid> {
        if !self.in_bounds(layer, frame) {
            return None;
        }
        self.cels.get_mut(layer, frame)
    }

    /// The frames of the block that holds this layer's drawing in this frame, or `None` if
    /// either index does not exist. A drawing shared by several frames is one block; writing
    /// through any of its frames changes them all.
    pub fn block(&self, layer: usize, frame: usize) -> Option<Span> {
        if !self.in_bounds(layer, frame) {
            return None;
        }
        self.cels.block(layer, frame)
    }

    /// `start..=end` widened to the edges of the blocks it meets on the layer. The caller knows
    /// both frames and the layer exist.
    pub(crate) fn aligned(&self, layer: usize, start: usize, end: usize) -> (usize, usize) {
        self.cels.aligned(layer, start, end)
    }

    /// Copies of the blocks of the layer over `start..=end`, in frame order; `None` when either
    /// end cuts a block or is outside the document.
    pub(crate) fn runs(&self, layer: usize, start: usize, end: usize) -> Option<Vec<Run>> {
        self.cels.runs(layer, start, end)
    }

    /// Whether every block is one frame long: no drawing is shared.
    pub fn is_dense(&self) -> bool {
        self.cels.is_dense()
    }

    /// Every drawing the document stores, once: a drawing shared by several frames is listed a
    /// single time, so this is not `cel(layer, frame)` for every case (see `cel_slots`).
    pub fn cels(&self) -> &[Grid] {
        self.cels.grids()
    }

    /// For each layer and frame, `cel_slots()[frame * layers().len() + layer]` is the index in
    /// `cels()` of the drawing it shows.
    pub fn cel_slots(&self) -> &[u32] {
        self.cels.slots()
    }

    fn in_bounds(&self, layer: usize, frame: usize) -> bool {
        layer < self.layers.len() && frame < self.frames.len()
    }

    /// Swaps in a canvas of another size and returns the previous one. The caller guarantees
    /// one grid of `cols` by `rows` per stored drawing, in `cels()` order: the table of which
    /// frames show which drawing is left untouched, so blocks stay shared.
    pub(crate) fn replace_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        cels: Vec<Grid>,
    ) -> (u32, u32, Vec<Grid>) {
        let previous = self.cels.replace_grids(cels);
        let size = (self.cols, self.rows);
        self.cols = cols;
        self.rows = rows;
        (size.0, size.1, previous)
    }

    /// Adds an empty layer on top and returns its index.
    #[cfg(any(test, feature = "testing"))]
    pub fn add_layer(&mut self, name: &str) -> usize {
        let old = self.layers.len();
        let (cols, rows) = (self.cols, self.rows);
        self.cels.push_layer(|| Grid::new(cols, rows));
        self.layers.push(Layer {
            name: name.to_owned(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        });
        old
    }

    /// Appends an empty frame and returns its index.
    #[cfg(any(test, feature = "testing"))]
    pub fn add_frame(&mut self, duration_ms: u32) -> usize {
        let (cols, rows) = (self.cols, self.rows);
        self.cels
            .push_frame((0..self.layers.len()).map(|_| Grid::new(cols, rows)));
        self.frames.push(Frame { duration_ms });
        self.frames.len() - 1
    }

    /// Merges the visible layers of a frame into one grid of cells.
    ///
    /// Going down from the top layer, each case keeps the first glyph met and
    /// stops at the first opaque background: a background hides what is below it.
    pub fn flatten(&self, frame: usize) -> Option<Grid> {
        let canvas = CellRect {
            x: 0,
            y: 0,
            w: self.cols,
            h: self.rows,
        };
        self.flatten_rect(frame, canvas)
    }

    /// Merges one cell without allocating a grid, using the same layer order as `flatten`. It
    /// places every layer, live effects included: for many cells, `evaluate` the frame once and
    /// read each with `composed_cell`.
    pub fn flatten_cell(&self, frame: usize, x: i32, y: i32) -> Option<Cell> {
        self.composed_cell(&self.evaluate(frame)?, x, y)
    }

    /// `flatten_cell` of the frame `composition` evaluates, which the caller places once for
    /// all the cells it reads.
    pub fn composed_cell(&self, composition: &Composition, x: i32, y: i32) -> Option<Cell> {
        self.compose_cell(composition, x, y, None)
    }

    /// `composed_cell`, with `replace` standing for what the layer it names shows at that cell,
    /// once posed: how a preview shows cells that are not written yet. The cell goes through the
    /// layer's live effects, as the drawing's cells do.
    pub(crate) fn compose_cell(
        &self,
        composition: &Composition,
        x: i32,
        y: i32,
        replace: Option<(usize, Cell)>,
    ) -> Option<Cell> {
        let frame = composition.frame;
        if frame >= self.frames.len()
            || x < 0
            || y < 0
            || x as u32 >= self.cols
            || y as u32 >= self.rows
        {
            return None;
        }
        let geo = self.geometry();
        stack(composition.layers.iter().map(|placed| {
            match replace {
                // A cell not written yet has no place in a moved grid: it goes through the
                // colour effects alone.
                Some((replaced, cell)) if replaced == placed.layer => Some(
                    placed
                        .effects
                        .as_deref()
                        .map_or(cell, |chain| chain.apply(cell)),
                ),
                _ => self.posed_cell(
                    self.placed_grid(placed, frame)?,
                    &placed.posing,
                    placed.cell_effects(),
                    &geo,
                    x,
                    y,
                ),
            }
        }))
    }

    /// `flatten` for one rectangle of the canvas. `None` when the frame does not
    /// exist, or the rectangle is empty or reaches outside the canvas.
    pub fn flatten_rect(&self, frame: usize, rect: CellRect) -> Option<Grid> {
        self.flatten_rect_only(frame, rect, None)
    }

    /// `flatten_rect` with the layer `only` alone when it is `Some`, shown whatever its eye says
    /// and posed as everywhere else: how the screen shows a layer in solo. It reads that layer's
    /// cel and nothing else, and copies no part of the drawing. `None` also when the layer does
    /// not exist.
    pub fn flatten_rect_only(
        &self,
        frame: usize,
        rect: CellRect,
        only: Option<usize>,
    ) -> Option<Grid> {
        if only.is_some_and(|layer| layer >= self.layers.len()) || !self.holds_rect(frame, rect) {
            return None;
        }
        self.merge(frame, rect, &self.placed_only(frame, only))
    }

    /// Whether frame `frame` exists and `rect` is a rectangle of the canvas with cells.
    fn holds_rect(&self, frame: usize, rect: CellRect) -> bool {
        let inside = rect.w > 0
            && rect.h > 0
            && u64::from(rect.x) + u64::from(rect.w) <= u64::from(self.cols)
            && u64::from(rect.y) + u64::from(rect.h) <= u64::from(self.rows);
        frame < self.frames.len() && inside
    }

    /// The cells of `rect` in frame `frame`, from the layers of `placed` (top first) stacked by
    /// the rule of `flatten`, whatever their opacity. `None` when one of them lacks a cel of the
    /// canvas size; `rect` and `frame` are known to fit (`holds_rect`).
    fn merge(&self, frame: usize, rect: CellRect, placed: &[Placed]) -> Option<Grid> {
        // The cels of those layers, top layer first.
        let grids: Vec<&Grid> = placed
            .iter()
            .map(|placed| {
                self.placed_grid(placed, frame)
                    .filter(|grid| (grid.cols(), grid.rows()) == (self.cols, self.rows))
            })
            .collect::<Option<_>>()?;
        let mut cells = Vec::with_capacity(rect.w as usize * rect.h as usize);
        if placed.iter().all(|placed| placed.posing.is_identity()) {
            // Read row by row rather than through `flatten_cell`, which looks each layer up
            // again for every cell.
            let visible: Vec<(&[Cell], Option<&Chain>)> = grids
                .iter()
                .zip(placed)
                .map(|(grid, placed)| (grid.cells(), placed.cell_effects()))
                .collect();
            let cols = self.cols as usize;
            for y in rect.y as usize..(rect.y + rect.h) as usize {
                let row = y * cols + rect.x as usize..y * cols + (rect.x + rect.w) as usize;
                for index in row {
                    cells.push(stack(visible.iter().map(|&(layer, effects)| {
                        Some(effects.map_or(layer[index], |chain| chain.apply(layer[index])))
                    }))?);
                }
            }
        } else {
            let geo = self.geometry();
            for y in rect.y as i32..(rect.y + rect.h) as i32 {
                for x in rect.x as i32..(rect.x + rect.w) as i32 {
                    cells.push(stack(placed.iter().zip(&grids).map(|(placed, grid)| {
                        self.posed_cell(grid, &placed.posing, placed.cell_effects(), &geo, x, y)
                    }))?);
                }
            }
        }
        Some(Grid::from_cells(rect.w, rect.h, cells))
    }

    /// Checks every structural invariant and every glyph and color reference.
    pub fn validate(&self) -> Result<(), DocError> {
        self.validate_structure()?;
        self.validate_references()
    }

    /// Everything `validate` checks but what the cells hold: the canvas, the counts, the cell
    /// budget, the size of each cel, the tags. Costs a step per cel, not per cell.
    fn validate_structure(&self) -> Result<(), DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&self.cols) || !valid.contains(&self.rows) {
            return Err(DocError::BadCanvasSize);
        }
        if self.layers.is_empty() {
            return Err(DocError::NoLayer);
        }
        if self.frames.is_empty() {
            return Err(DocError::NoFrame);
        }
        // The product of two lengths can wrap on a 32-bit target: checked, so that it never
        // matches a short list of cels by accident.
        let expected = self.layers.len().checked_mul(self.frames.len());
        if expected != Some(self.cels.slots().len()) {
            return Err(DocError::CelCount);
        }
        // Before any walk over the cells: a drawing too large to hold is refused unread.
        check_cells(
            self.layers.len(),
            self.frames.len(),
            self.cols,
            self.rows,
            MAX_CELLS,
        )?;
        if self
            .cels
            .grids()
            .iter()
            .any(|grid| grid.cols() != self.cols || grid.rows() != self.rows)
        {
            return Err(DocError::CelSize);
        }
        self.cels.check(self.frames.len())?;
        if !self.mirror.fits(self.cols, self.rows) {
            return Err(DocError::BadMirror);
        }
        if !groups::holds(&self.layers) {
            return Err(DocError::BadGroups);
        }
        for (index, tag) in self.tags.iter().enumerate() {
            if tag.from > tag.to || tag.to >= self.frames.len() {
                return Err(DocError::BadTag(index));
            }
        }
        if self
            .reference
            .as_ref()
            .is_some_and(|reference| !reference.placement.is_valid())
        {
            return Err(DocError::BadPlacement);
        }
        Ok(())
    }

    /// Every glyph and color a cell refers to must exist: the walk over every cell.
    fn validate_references(&self) -> Result<(), DocError> {
        for cell in self.cels.grids().iter().flat_map(Grid::cells) {
            if let Some(ink) = cell.ink {
                if !self.font.contains(ink.glyph) {
                    return Err(DocError::UnknownGlyph(ink.glyph));
                }
                if !self.palette.contains(ink.fg) {
                    return Err(DocError::UnknownColor(ink.fg));
                }
            }
            if let Some(bg) = cell.bg
                && !self.palette.contains(bg)
            {
                return Err(DocError::UnknownColor(bg));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ink;

    fn font() -> Font {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        font.insert(GlyphId(2), Some('b'), vec![true]).unwrap();
        font
    }

    fn ink(glyph: u32) -> Option<Ink> {
        Some(Ink {
            glyph: GlyphId(glyph),
            fg: ColorId(15),
        })
    }

    #[test]
    fn new_document_has_one_layer_and_one_frame() {
        let doc = Document::new(4, 3, font()).unwrap();
        assert_eq!((doc.cols(), doc.rows()), (4, 3));
        assert_eq!(doc.layers().len(), 1);
        assert_eq!(doc.frames(), &[Frame { duration_ms: 100 }]);
        assert_eq!(doc.palette.len(), 64);
        assert!(doc.cel(0, 0).is_some());
        assert!(doc.cel(1, 0).is_none());
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn a_new_document_uses_the_default_palette() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        let doc = Document::new(2, 2, font).unwrap();
        assert_eq!(doc.palette, Palette::resurrect_64());
    }

    #[test]
    fn new_rejects_bad_canvas_sizes() {
        assert_eq!(
            Document::new(0, 3, font()).unwrap_err(),
            DocError::BadCanvasSize
        );
        assert_eq!(
            Document::new(3, MAX_CANVAS + 1, font()).unwrap_err(),
            DocError::BadCanvasSize
        );
    }

    #[test]
    fn add_layer_keeps_existing_cels_in_place() {
        let mut doc = Document::new(2, 1, font()).unwrap();
        doc.add_frame(50);
        let marked = Cell {
            ink: ink(1),
            bg: None,
        };
        doc.cel_mut(0, 1).unwrap().set(1, 0, marked);
        assert_eq!(doc.add_layer("Top"), 1);
        assert_eq!(doc.cel(0, 1).unwrap().get(1, 0), Some(marked));
        assert_eq!(doc.cel(1, 1).unwrap().get(1, 0), Some(Cell::EMPTY));
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn flatten_takes_the_top_glyph_and_the_first_background() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(1),
                bg: Some(ColorId(4)),
            },
        );
        doc.cel_mut(1, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(2),
                bg: None,
            },
        );
        let flat = doc.flatten(0).unwrap();
        assert_eq!(
            flat.get(0, 0),
            Some(Cell {
                ink: ink(2),
                bg: Some(ColorId(4))
            })
        );
    }

    #[test]
    fn flatten_hides_glyphs_under_an_opaque_background() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(1),
                bg: None,
            },
        );
        doc.cel_mut(1, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(2)),
            },
        );
        let flat = doc.flatten(0).unwrap();
        assert_eq!(
            flat.get(0, 0),
            Some(Cell {
                ink: None,
                bg: Some(ColorId(2))
            })
        );
    }

    #[test]
    fn flatten_skips_hidden_layers_and_unknown_frames() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(1),
                bg: None,
            },
        );
        doc.cel_mut(1, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(2),
                bg: None,
            },
        );
        doc.layer_mut(1).unwrap().visible = false;
        assert_eq!(
            doc.flatten(0).unwrap().get(0, 0),
            Some(Cell {
                ink: ink(1),
                bg: None
            })
        );
        assert!(doc.flatten(1).is_none());
    }

    #[test]
    fn validate_catches_dangling_references_and_bad_tags() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: ink(9),
                bg: None,
            },
        );
        assert_eq!(doc.validate(), Err(DocError::UnknownGlyph(GlyphId(9))));
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(99)),
            },
        );
        assert_eq!(doc.validate(), Err(DocError::UnknownColor(ColorId(99))));
        let mut stray = ink(1).unwrap();
        stray.fg = ColorId(999);
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: Some(stray),
                bg: None,
            },
        );
        assert_eq!(doc.validate(), Err(DocError::UnknownColor(ColorId(999))));
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell::EMPTY);
        doc.tags.push(Tag {
            name: "idle".into(),
            from: 0,
            to: 3,
        });
        assert_eq!(doc.validate(), Err(DocError::BadTag(0)));
        // One frame past the last one is already too far.
        doc.tags[0].to = 1;
        assert_eq!(doc.validate(), Err(DocError::BadTag(0)));
        doc.tags[0].to = 0;
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn flatten_cell_is_none_off_the_canvas_or_past_the_last_frame() {
        let mut doc = Document::new(4, 3, font()).unwrap();
        let marked = Cell {
            ink: ink(1),
            bg: Some(ColorId(4)),
        };
        doc.cel_mut(0, 0).unwrap().set(3, 2, marked);
        assert_eq!(doc.flatten_cell(0, 3, 2), Some(marked));
        // With every layer hidden no cel is read, so only the bounds check can refuse.
        for visible in [true, false] {
            doc.layer_mut(0).unwrap().visible = visible;
            for (frame, x, y) in [(0, -1, 0), (0, 0, -1), (0, 4, 0), (0, 0, 3), (1, 0, 0)] {
                assert_eq!(doc.flatten_cell(frame, x, y), None, "({frame}, {x}, {y})");
            }
        }
        assert_eq!(doc.flatten_cell(0, 3, 2), Some(Cell::EMPTY));
    }

    fn parts() -> DocumentParts {
        DocumentParts {
            cols: 2,
            rows: 1,
            palette: Palette::resurrect_64(),
            font: font(),
            cell_shape: CellShape::Native,
            mirror: Mirror::OFF,
            layers: vec![Layer {
                name: "Base".into(),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: vec![Grid::new(2, 1)],
            slots: None,
            tags: Vec::new(),
        }
    }

    #[test]
    fn writing_through_one_frame_of_a_block_changes_them_all() {
        let mut doc = Document::from_parts(DocumentParts {
            frames: vec![Frame { duration_ms: 100 }; 3],
            slots: Some(vec![0, 0, 0]),
            ..parts()
        })
        .unwrap();
        let cell = Cell {
            ink: ink(1),
            bg: None,
        };
        doc.cel_mut(0, 1).unwrap().set(1, 0, cell);
        assert_eq!(doc.cel(0, 0).unwrap().get(1, 0), Some(cell));
        assert_eq!(doc.cel(0, 2).unwrap().get(1, 0), Some(cell));
        assert_eq!(doc.cels().len(), 1);
        assert_eq!(doc.block(0, 2), Some(Span { start: 0, len: 3 }));
        assert!(!doc.is_dense());
    }

    #[test]
    fn a_split_drawing_is_refused_by_validate() {
        let broken = Document::from_parts(DocumentParts {
            frames: vec![Frame { duration_ms: 100 }; 3],
            cels: vec![Grid::new(2, 1), Grid::new(2, 1)],
            slots: Some(vec![0, 1, 0]),
            ..parts()
        });
        assert_eq!(broken.unwrap_err(), DocError::BadBlocks);
    }

    #[test]
    fn from_parts_keeps_the_cell_shape_whatever_the_font() {
        // A 1 x 1 font is already square: the shape is still the one the parts say.
        for shape in [CellShape::Native, CellShape::Square] {
            let doc = Document::from_parts(DocumentParts {
                cell_shape: shape,
                ..parts()
            })
            .unwrap();
            assert_eq!(doc.cell_shape(), shape);
            assert_eq!(doc.geometry(), CellGeometry::new(1, 1, shape));
        }
    }

    type Breakage = fn(&mut DocumentParts);

    /// Each way the structure of the parts can be broken, and the error it is.
    fn broken_structures() -> [(Breakage, DocError); 8] {
        [
            (|p| p.cols = 0, DocError::BadCanvasSize),
            (|p| p.rows = MAX_CANVAS + 1, DocError::BadCanvasSize),
            (|p| p.layers.clear(), DocError::NoLayer),
            (|p| p.frames.clear(), DocError::NoFrame),
            (|p| p.cels.push(Grid::new(2, 1)), DocError::CelCount),
            (|p| p.cels.clear(), DocError::CelCount),
            (|p| p.cels[0] = Grid::new(1, 1), DocError::CelSize),
            (
                |p| {
                    p.tags.push(Tag {
                        name: "late".into(),
                        from: 0,
                        to: 1,
                    })
                },
                DocError::BadTag(0),
            ),
        ]
    }

    #[test]
    fn from_parts_refuses_each_broken_structure() {
        assert!(Document::from_parts(parts()).is_ok());
        for (index, (break_it, expected)) in broken_structures().into_iter().enumerate() {
            let mut broken = parts();
            break_it(&mut broken);
            assert_eq!(
                Document::from_parts(broken).unwrap_err(),
                expected,
                "case {index}"
            );
        }
    }

    /// 48 frames of a 1024 by 1024 grid held once: 50,331,648 cells, over every budget.
    fn over_the_budget(cell: Cell) -> DocumentParts {
        let mut shared = Grid::new(MAX_CANVAS, MAX_CANVAS);
        shared.set(0, 0, cell);
        let mut huge = parts();
        huge.cols = MAX_CANVAS;
        huge.rows = MAX_CANVAS;
        huge.frames = vec![Frame { duration_ms: 100 }; 48];
        huge.cels = vec![shared; 48];
        huge
    }

    const OVER_THE_BUDGET: DocError = DocError::TooManyCells {
        cells: 50_331_648,
        limit: MAX_CELLS,
    };

    #[test]
    fn from_checked_cells_refuses_each_broken_structure() {
        assert_eq!(
            Document::from_checked_cells(parts()),
            Document::from_parts(parts())
        );
        for (index, (break_it, expected)) in broken_structures().into_iter().enumerate() {
            let mut broken = parts();
            break_it(&mut broken);
            assert_eq!(
                Document::from_checked_cells(broken).unwrap_err(),
                expected,
                "case {index}"
            );
        }
        // The budget is a structure check too: the reader's cells being right does not make a
        // drawing too large to hold any smaller.
        assert_eq!(
            Document::from_checked_cells(over_the_budget(Cell::EMPTY)).unwrap_err(),
            OVER_THE_BUDGET
        );
    }

    // Proves two things at once. The structure is right and only a cell is stray, so a
    // `from_checked_cells` that walked the cells itself would return `Err(UnknownGlyph)` and
    // this test would fail for want of a panic; and a debug build still checks the reader's
    // promise, by the assertion at the end of `from_checked_cells`.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "a reader of checked cells")]
    fn from_checked_cells_is_loud_in_development_about_a_cell_nobody_checked() {
        let mut stray = parts();
        stray.cels[0].set(
            0,
            0,
            Cell {
                ink: ink(9),
                bg: None,
            },
        );
        let _ = Document::from_checked_cells(stray);
    }

    #[test]
    fn validate_refuses_a_document_over_the_budget_before_reading_its_cells() {
        // Its first cell names a glyph the font lacks, so only a budget checked before the walk
        // over the cells can be the answer.
        let huge = over_the_budget(Cell {
            ink: ink(9),
            bg: None,
        });
        assert_eq!(Document::from_parts(huge).unwrap_err(), OVER_THE_BUDGET);
    }

    #[test]
    fn a_wrong_number_of_cels_is_reported_before_the_budget() {
        // 70,000 layers and frames promise more cells than any budget allows, but a single cel
        // is there: the missing cels are the first thing wrong.
        let mut broken = parts();
        broken.layers = vec![broken.layers[0].clone(); 70_000];
        broken.frames = vec![Frame { duration_ms: 100 }; 70_000];
        broken.cols = MAX_CANVAS;
        broken.rows = MAX_CANVAS;
        assert_eq!(
            Document::from_parts(broken).unwrap_err(),
            DocError::CelCount
        );
    }

    #[test]
    fn validate_refuses_a_reference_placed_outside_its_limits() {
        let picture = crate::Picture::new(1, 1, vec![0; 4].into(), vec![0].into()).unwrap();
        let mut doc = Document::from_parts(parts()).unwrap();
        assert_eq!(
            doc.reference(),
            None,
            "a document from parts has no reference"
        );
        doc.reference = Some(Reference::fitted(picture, 16, 8));
        assert_eq!(doc.validate(), Ok(()));
        type Breakage = fn(&mut Placement);
        let cases: [Breakage; 4] = [
            |p| p.opacity = 101,
            |p| p.width = 0,
            |p| p.width = MAX_REFERENCE_WIDTH + 1,
            |p| p.y = MAX_REFERENCE_OFFSET + 1,
        ];
        for (index, break_it) in cases.into_iter().enumerate() {
            let mut broken = doc.clone();
            break_it(broken.placement_mut().unwrap());
            assert_eq!(
                broken.validate(),
                Err(DocError::BadPlacement),
                "case {index}"
            );
        }
    }

    #[test]
    fn document_errors_explain_themselves() {
        let cases = [
            (
                DocError::BadCanvasSize,
                "canvas must be 1 to 1024 cells per side",
            ),
            (DocError::NoLayer, "a document needs at least one layer"),
            (DocError::NoFrame, "a document needs at least one frame"),
            (DocError::CelCount, "expected one cel per layer and frame"),
            (
                DocError::BadBlocks,
                "the drawings of the frames are not in one run per layer",
            ),
            (DocError::CelSize, "a cel does not match the canvas size"),
            (DocError::UnknownGlyph(GlyphId(7)), "unknown glyph 7"),
            (DocError::UnknownColor(ColorId(99)), "unknown color 99"),
            (DocError::BadTag(2), "tag 2 does not fit the frames"),
            (DocError::BadMirror, "a mirror axis lies outside the canvas"),
            (
                DocError::Outdated,
                "the drawing changed since the layer was computed",
            ),
            (
                DocError::TooManyCells {
                    cells: 52_428_800,
                    limit: 50_000_000,
                },
                "too many cells: 52,428,800 is over the limit of 50,000,000 \
                 (layers × frames × width × height)",
            ),
        ];
        for (error, text) in cases {
            assert_eq!(error.to_string(), text);
        }
    }

    #[test]
    fn flatten_rect_matches_the_same_part_of_the_full_flatten() {
        let mut doc = Document::new(4, 3, font()).unwrap();
        doc.add_layer("Top");
        for (layer, x, y, glyph, bg) in [
            (0, 1, 1, 1, Some(4)),
            (1, 2, 1, 2, None),
            (0, 2, 1, 1, Some(2)),
            (1, 3, 2, 2, Some(5)),
        ] {
            let cell = Cell {
                ink: ink(glyph),
                bg: bg.map(ColorId),
            };
            doc.cel_mut(layer, 0).unwrap().set(x, y, cell);
        }
        let full = doc.flatten(0).unwrap();
        let rect = CellRect {
            x: 1,
            y: 1,
            w: 3,
            h: 2,
        };
        let part = doc.flatten_rect(0, rect).unwrap();
        assert_eq!((part.cols(), part.rows()), (3, 2));
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(part.get(x, y), full.get(x + 1, y + 1), "({x}, {y})");
            }
        }
        let merged = Cell {
            ink: ink(2),
            bg: Some(ColorId(2)),
        };
        assert_eq!(
            part.get(1, 0),
            Some(merged),
            "top glyph over the lower background"
        );
    }

    #[test]
    fn a_cel_of_another_size_flattens_to_nothing_rather_than_panicking() {
        // Only reachable by writing a grid through `cel_mut`; `validate` refuses such a document.
        let mut doc = Document::new(3, 2, font()).unwrap();
        *doc.cel_mut(0, 0).unwrap() = Grid::new(1, 1);
        assert!(doc.validate().is_err());
        assert_eq!(doc.flatten(0), None);
    }

    #[test]
    fn flatten_rect_refuses_what_is_not_on_the_canvas() {
        let doc = Document::new(4, 3, font()).unwrap();
        let one = CellRect {
            x: 0,
            y: 0,
            w: 1,
            h: 1,
        };
        assert!(doc.flatten_rect(1, one).is_none(), "no such frame");
        for rect in [
            CellRect {
                x: 0,
                y: 0,
                w: 0,
                h: 1,
            },
            CellRect {
                x: 0,
                y: 0,
                w: 1,
                h: 0,
            },
            CellRect {
                x: 3,
                y: 0,
                w: 2,
                h: 1,
            },
            CellRect {
                x: 0,
                y: 2,
                w: 1,
                h: 2,
            },
            CellRect {
                x: u32::MAX,
                y: 0,
                w: 2,
                h: 1,
            },
        ] {
            assert!(doc.flatten_rect(0, rect).is_none(), "{rect:?}");
        }
        let corner = CellRect {
            x: 3,
            y: 2,
            w: 1,
            h: 1,
        };
        assert!(doc.flatten_rect(0, corner).is_some());
    }
}
