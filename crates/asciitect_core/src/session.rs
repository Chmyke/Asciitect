mod animation;
mod big_text;
mod blocks;
mod colors;
mod conversion;
mod effects;
mod filters;
mod fonts;
mod glyphs;
mod gradient;
mod groups;
mod layer_drag;
mod motion;
mod posed;
mod reference;
mod resize;
mod selection;
mod text;

pub use colors::Well;
pub use effects::TrackId;
pub use gradient::GradientSettings;
pub use selection::{PasteNotice, SelectionPreview, TransformFrame};

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt;

use asciitect_text::ErrorText;

use crate::boxes::{Sides, box_arms, joined, mirrored_sides};
use crate::brush_tip::corrected_extent;
use crate::cells::desktop_hint;
use crate::history::Spot;
use crate::shape::{Within, filled_ellipse_within, filled_rect_within};
use crate::{
    BoxStyle, BrushTip, Cell, CellChange, CellRect, Channel, ColorId, Dirty, DocError, Document,
    GlyphId, History, Ink, Look, MAX_CELLS, MAX_SIZE, MIN_SIZE, Mask, Op, Reflection, Region, Rgb,
    check_cells, flood_cells_within, footprint, line_cells, matching_cells, mirrored_writes,
    square_corner, thick_ellipse_cells, thick_rect_cells,
};

/// Pointer coordinates are clamped to this range so shapes stay bounded.
const POINTER_LIMIT: i32 = 4096;

/// What a pointer gesture does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// Paints the brush along the drag.
    Pencil,
    /// Empties the cells along the drag.
    Eraser,
    /// Paints the outline of a rectangle from press to release.
    Rect,
    /// Paints the outline of an ellipse inscribed in the box from press to release.
    Ellipse,
    /// Paints the brush over the identical cells connected by their sides to the pressed one.
    Fill,
    /// Paints a ramp of characters, from light to full, along the drag over the selection, or
    /// else over the cells the fill would paint from the pressed one.
    Gradient,
    /// Takes the pressed cell's glyph and colors into the brush; an empty cell changes nothing.
    Picker,
    /// Drags out a selection, or moves it when the press is inside it or pasted cells are
    /// floating.
    Select,
    /// Puts the text cursor on the pressed cell.
    Text,
    /// Moves or scales the reference picture; writes no cell.
    Reference,
    /// Moves, turns or scales the current layer by dragging on the canvas; writes no cell.
    MoveLayer,
}

impl Tool {
    /// Whether choosing this tool drops the selection: the tools that draw by hand do. The fill
    /// and the gradient keep it, to paint inside it; the picker and the tools that write no
    /// cell keep it too.
    pub fn drops_selection(self) -> bool {
        matches!(
            self,
            Tool::Pencil | Tool::Eraser | Tool::Rect | Tool::Ellipse | Tool::Text
        )
    }
}

/// What a drag of the Move layer tool changes on the layer's motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerHandle {
    /// The position follows the pointer, cell by cell.
    #[default]
    Move,
    /// The rotation follows the pointer around the pivot (Shift held).
    Rotate,
    /// The scale follows the pointer's distance from the pivot (Ctrl held).
    Scale,
}

/// The shape the Select tool makes: a variant of the tool, not a tool of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectShape {
    /// The rectangle dragged out from press to release.
    #[default]
    Rect,
    /// The cells the pointer goes through and those they surround.
    Lasso,
    /// The cells the fill would paint from the pressed one.
    Wand,
}

impl SelectShape {
    /// Every variant, in the order the interface offers them.
    pub const ALL: [SelectShape; 3] = [Self::Rect, Self::Lasso, Self::Wand];
}

/// What the Rectangle tool draws: a variant of the tool, not a tool of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RectShape {
    /// The outline (or the whole box, with Filled) in the brush glyph.
    #[default]
    Plain,
    /// A frame in the characters of the box style, joined with the frame lines already there.
    Box,
}

/// What the Text tool writes: a variant of the tool, not a tool of its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextShape {
    /// One cell per typed character, at a text cursor.
    #[default]
    Cells,
    /// Big letters of a FIGlet font, laid out by the interface, floating at the click.
    Big,
    /// The glyphs of the drawing's font made big, one cell per pixel, floating at the click.
    Pixels,
}

impl TextShape {
    /// Every variant, in the order the interface offers them.
    pub const ALL: [TextShape; 3] = [Self::Cells, Self::Big, Self::Pixels];
}

/// A cell a gesture writes, the copy that writes it, and the glyph it writes instead of the
/// brush glyph: the joined character of a box's frame, `None` elsewhere.
pub type ShapeWrite = ((i32, i32), Reflection, Option<GlyphId>);

/// How a new shape of the Select tool meets the selection already there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Combine {
    /// The shape becomes the selection.
    #[default]
    Replace,
    /// The shape joins the selection (Shift held).
    Add,
    /// The shape is taken out of the selection (Alt held).
    Remove,
    /// Only the cells both the shape and the selection hold stay (Shift and Alt held).
    Intersect,
}

/// A mouse button that can lead a pointer gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Draws with the active tool.
    Left,
    /// Draws with the right-click tool.
    Right,
}

/// How far the fill reaches, beyond the cells touching the pressed one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FillMode {
    /// Fills every matching cell of the cel, touching or not.
    pub everywhere: bool,
    /// Fills the matching cells of every frame of the layer too; it counts only with
    /// `everywhere`.
    pub all_frames: bool,
}

/// The tool settings that follow the person from one drawing to the next: they belong to the
/// person, not to the document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSettings {
    /// The tool of the right button.
    pub right_tool: Tool,
    /// The channels the painting tools write.
    pub mask: Mask,
    /// How far the fill reaches.
    pub fill: FillMode,
    /// Whether Rectangle and Ellipse paint their inside too.
    pub filled: bool,
    /// The tip of the pencil.
    pub pencil_tip: BrushTip,
    /// The tip of the eraser.
    pub eraser_tip: BrushTip,
    /// How thick Rectangle and Ellipse draw.
    pub thickness: u8,
    /// What the Rectangle tool draws, and the style of its boxes.
    pub rect_shape: RectShape,
    pub box_style: BoxStyle,
    /// The shape, dither and characters of the gradient.
    pub gradient: GradientSettings,
    /// What the Text tool writes, and the character chosen for the lit pixels of big pixels.
    pub text_shape: TextShape,
    pub pixel_ink: Option<char>,
}

/// What the painting tools write. `C` is the color type: palette indices in the document,
/// screen colors in previews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush<C = ColorId> {
    /// `None` paints no glyph, only the background.
    pub glyph: Option<GlyphId>,
    /// The color of the glyph.
    pub fg: C,
    /// `None` paints a transparent background.
    pub bg: Option<C>,
}

impl Brush<ColorId> {
    /// The cell this brush paints.
    pub fn cell(self) -> Cell {
        Cell {
            ink: self.glyph.map(|glyph| Ink { glyph, fg: self.fg }),
            bg: self.bg,
        }
    }
}

/// What the person is doing over several calls. While a pencil or eraser stroke, a glyph
/// stroke, a run of duration changes or a drag of the reference lasts, its edits gather into
/// one undo step: the group is opened by `begin_gesture` and closed by `end_gesture`, nowhere
/// else.
enum Gesture {
    /// A gesture of the active tool on the canvas.
    Pointer(Drag),
    /// A stroke in the glyph editor.
    Glyph(fonts::GlyphStroke),
    /// Duration changes, e.g. while a field is being dragged.
    Durations,
    /// Block changes, e.g. while an edge of a block is being dragged on the timeline.
    Blocks,
    /// A drag of the reference picture: it moves or scales it.
    Reference,
    /// Changes of a layer's motion, e.g. while a value field is being dragged.
    Motion,
}

impl Gesture {
    /// Whether the edits of the gesture gather into one undo step.
    fn groups(&self) -> bool {
        match self {
            Self::Pointer(drag) => {
                matches!(
                    drag.tool,
                    Tool::Pencil | Tool::Eraser | Tool::Fill | Tool::MoveLayer
                )
            }
            Self::Glyph(_) | Self::Durations | Self::Blocks | Self::Reference | Self::Motion => {
                true
            }
        }
    }
}

struct Drag {
    /// The button that leads the gesture: the other one is ignored until it ends.
    button: Button,
    /// The tool the gesture started with: a tool change mid-gesture must not re-route it.
    tool: Tool,
    start: (i32, i32),
    last: (i32, i32),
    /// The drag started inside the selection and moves it.
    moving: bool,
    selection_before: Option<Region>,
    /// The variant of a Select gesture, read at the press.
    select_shape: SelectShape,
    /// The press of a straight pencil or eraser stroke (Shift held at the press), which its drag
    /// keeps to the row or the column of; `None` for any other gesture.
    anchor: Option<(i32, i32)>,
    /// The row or column a straight stroke keeps to, once the drag has leant to one.
    axis: Option<Axis>,
    /// The style of a Rectangle gesture that draws a box, read at the press; `None` for any
    /// other gesture.
    box_style: Option<BoxStyle>,
    /// How a Select gesture's shape meets the selection before, read at the press.
    combine: Combine,
    /// The cells a lasso has gone through so far, in order; empty for any other gesture.
    path: Vec<(i32, i32)>,
    /// What the selection becomes if a Select rectangle that adds or removes is released where
    /// the pointer is: worked out when the pointer reaches a new cell, not each time it is drawn.
    combined: Option<Region>,
    /// The cells of a pencil or eraser stroke their owning copy has written so far: the other
    /// copies leave them alone (see `mirrored_writes`).
    owned: BTreeSet<(i32, i32)>,
    /// Where a Move layer gesture started; `None` for any other gesture.
    grab: Option<layer_drag::Grab>,
    /// The cells a Gradient gesture paints, fixed at the press; `None` for any other gesture,
    /// and for a gradient that paints nothing. Boxed: the other gestures do without it.
    zone: Option<Box<gradient::Zone>>,
}

/// The direction a straight pencil or eraser stroke keeps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    /// Along the row of the press.
    Row,
    /// Along the column of the press.
    Column,
}

/// Where a straight stroke pressed at `anchor` goes when the pointer is at `point`: kept to the
/// row or the column of the press, chosen by the first move away from it (a tie keeps the row).
fn straight_point(anchor: (i32, i32), axis: &mut Option<Axis>, point: (i32, i32)) -> (i32, i32) {
    let (dx, dy) = (point.0 - anchor.0, point.1 - anchor.1);
    if axis.is_none() && (dx, dy) != (0, 0) {
        *axis = Some(if dx.abs() >= dy.abs() {
            Axis::Row
        } else {
            Axis::Column
        });
    }
    match axis {
        Some(Axis::Row) => (point.0, anchor.1),
        Some(Axis::Column) => (anchor.0, point.1),
        None => point,
    }
}

/// Cells lifted or copied: the `w` by `h` box of a selection, row by row, and its shape.
#[derive(Clone)]
struct Clip {
    w: u32,
    h: u32,
    /// The cells of the box; those outside `shape` are empty.
    cells: Vec<Cell>,
    font: crate::Font,
    /// The cells of the box that belong to the clip, relative to its corner: its bounding box is
    /// `(0, 0, w, h)`. Only they are ever written.
    shape: Region,
}

/// Where the next typed character goes. `home_x` is the column a new line returns to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextCursor {
    pub x: i32,
    pub y: i32,
    home_x: i32,
}

/// A view of the drawing that reads, at its own pace, what changed since it last looked: the
/// canvas, the onion skin, the preview. The interface numbers them; `ViewId::CANVAS` is the
/// one `take_dirty` reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewId(pub usize);

impl ViewId {
    pub const CANVAS: ViewId = ViewId(0);
}

/// A document state within one session. Undo restores the historical component;
/// additions outside history keep their epoch, so they cannot masquerade as saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StateId {
    history: u64,
    external: u64,
}

/// The part of a session that a refused erasure is tied to: the notice lasts while none of it
/// changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct EraseRefusal {
    revision: u64,
    layer: usize,
    frame: usize,
    tool: Tool,
    right_tool: Tool,
    mask: Mask,
}

/// Why a command did nothing, when the person is owed the reason: shown until something changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The drawing would hold more cells than the budget allows (layers × frames × columns ×
    /// rows).
    TooManyCells {
        /// What the drawing would hold, `u64::MAX` when the product overflows.
        cells: u64,
        /// The budget of the session.
        limit: u64,
    },
    /// Typing on a locked layer.
    LayerLocked,
    /// A tool that previews in screen cells, on a layer turned or scaled at this frame.
    PosedLayer,
    /// A filter on a locked layer or a group.
    FilterLayerLocked,
    /// A filter that names a glyph the drawing's font no longer has.
    GlyphMissing,
    /// A layer that already holds `MAX_EFFECTS` live effects.
    EffectLimit,
    /// Apply on a locked layer, or on a group holding a locked layer.
    ApplyLayerLocked,
    /// Apply on an effect turned off.
    ApplyEffectOff,
    /// Apply on an effect that is not the first of its stack: the look would change.
    ApplyEffectNotFirst,
    /// Apply on a group in which a layer or a group has an effect on, which comes first.
    ApplyGroupHasEffects,
    /// Apply while fonts are tried: the screen shows a font the cells would not be written with.
    ApplyFontTrial,
}

impl Refused {
    /// The notice for this refusal.
    pub fn text(&self) -> ErrorText {
        match self {
            Self::TooManyCells { cells, limit } => ErrorText::TooManyCellsNotice {
                cells: *cells,
                limit: *limit,
                desktop_limit: desktop_hint(*limit),
            },
            Self::LayerLocked => ErrorText::LayerLocked,
            Self::PosedLayer => ErrorText::PosedLayer,
            Self::GlyphMissing => ErrorText::FilterGlyphMissing,
            Self::FilterLayerLocked => ErrorText::FilterLayerLocked,
            Self::EffectLimit => ErrorText::EffectLimit {
                max: crate::MAX_EFFECTS,
            },
            Self::ApplyLayerLocked => ErrorText::ApplyLayerLocked,
            Self::ApplyEffectOff => ErrorText::ApplyEffectOff,
            Self::ApplyEffectNotFirst => ErrorText::ApplyEffectNotFirst,
            Self::ApplyGroupHasEffects => ErrorText::ApplyGroupHasEffects,
            Self::ApplyFontTrial => ErrorText::ApplyFontTrial,
        }
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

/// A refusal and where it happened: the notice lasts while none of it changes. Two mechanisms end
/// it, as with `EraseRefusal`: `set_layer` and `set_frame` forget it, so that coming back to the
/// cel does not revive it; and `refused()` compares the revision, layer and frame stored here with
/// the session's, which guards any other way they could change without a new revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RefusedAt {
    revision: u64,
    layer: usize,
    frame: usize,
    refusal: Refused,
}

/// A number no session has had for its `motion_revision`.
fn fresh_motion_revision() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// An editing session: a document, its undo history and the tool state.
/// The interface only forwards gestures here; every rule lives on this side.
pub struct Session {
    doc: Document,
    history: History,
    /// The active tool; a gesture already started keeps the tool it began with.
    pub tool: Tool,
    /// The tool of the right button; never `Select` or `Text`.
    right_tool: Tool,
    /// Colors written here directly lose to a pending free color: use `set_brush_color`.
    pub brush: Brush,
    /// Colors chosen for the brush that are not in the palette yet.
    free_fg: Option<Rgb>,
    free_bg: Option<Rgb>,
    /// The glyphs chosen lately, the latest first; see `use_glyph`.
    recent: Vec<GlyphId>,
    /// The channels the painting tools write; never empty. Not part of the document.
    mask: Mask,
    /// How far the fill reaches. Not part of the document.
    pub fill: FillMode,
    /// Whether Rectangle and Ellipse paint their inside too. Not part of the document.
    pub filled: bool,
    /// Whether Rectangle and Ellipse make a square or a circle on screen (Shift held).
    square_shapes: bool,
    /// Whether the pencil and the eraser draw straight (Shift held): a press draws a line from
    /// the end of the last stroke, a drag keeps to the row or the column it first leans to.
    straight_strokes: bool,
    /// Where the last pencil or eraser stroke ended, for a straight line from it.
    stroke_end: Option<(i32, i32)>,
    /// The variant of the Select tool. Not part of the document, not saved.
    select_shape: SelectShape,
    /// The variant of the Rectangle tool. Not part of the document.
    rect_shape: RectShape,
    /// The variant of the Text tool.
    text_shape: TextShape,
    /// The character chosen for the lit pixels of big pixels; `None` for the default.
    pixel_ink: Option<char>,
    /// Where big letters are being typed: the cell clicked with a variant of big letters, until
    /// they are placed or given up.
    big_text: Option<(i32, i32)>,
    /// The style of the boxes; offered by the drawing's font whenever it offers any style (see
    /// `fit_box_style`). Not part of the document.
    box_style: BoxStyle,
    /// How the next Select gesture meets the selection (Shift, Alt), set by the interface.
    combine: Combine,
    /// What the next Move layer gesture changes, set by the interface (Shift, Ctrl).
    layer_handle: LayerHandle,
    /// Where the pointer is, in fractional cells of the screen, when the interface knows it.
    layer_pointer: Option<(f32, f32)>,
    /// The tip of the pencil. Not part of the document.
    pencil_tip: BrushTip,
    /// The tip of the eraser. Not part of the document.
    eraser_tip: BrushTip,
    /// How thick Rectangle and Ellipse draw, from `MIN_SIZE` to `MAX_SIZE`. Not part of
    /// the document.
    thickness: u8,
    /// The shape, dither and characters of the gradient. Not part of the document.
    gradient: GradientSettings,
    /// The filter whose panel is open: nothing of it is in the document until Apply.
    filter: Option<filters::OpenFilter>,
    /// An eraser gesture or a backspace did nothing because only Color was on: the state of
    /// the session at that moment, which the notice lasts as long as.
    erase_refused: Option<EraseRefusal>,
    /// The most cells the drawing may hold; `MAX_CELLS` unless a test lowers it.
    cell_budget: u64,
    /// The last refusal and the revision, layer and frame it happened at: it is owed to the
    /// person only while all three are still the same.
    refused: Option<RefusedAt>,
    palette_edit: Option<colors::PaletteEdit>,
    trial: Option<fonts::FontTrial>,
    gesture: Option<Gesture>,
    /// The track an undo or redo went back to, for the timeline to unfold: taken once.
    track_to_show: Option<(usize, TrackId)>,
    /// The layer and the effect of its stack an undo or redo of a stack edit just went back to,
    /// for the Effects section to show; `None` once taken.
    effect_to_show: Option<(usize, usize)>,
    /// An undo step of several edits is being recorded by `one_step`.
    in_step: bool,
    layer: usize,
    frame: usize,
    selection: Option<Region>,
    /// Grows each time the shape of `selection_outline` may have changed; a move does not count.
    selection_revision: u64,
    /// The last selection dropped, which Reselect brings back.
    dropped_selection: Option<Region>,
    clipboard: Option<Clip>,
    floating: Option<selection::Floating>,
    /// Counts the changes of the floating content, for views that keep a picture of it.
    floating_revision: u64,
    /// What the last paste of a text lost or left undrawn, while it matters.
    paste_notice: Option<PasteNotice>,
    text_cursor: Option<TextCursor>,
    revision: u64,
    /// Grows by one each time the frames change, and at each undo or redo.
    frames_revision: u64,
    /// Changes with `revision`, except for cells written on a layer that no motion effect moves
    /// (`motion_revision`).
    motion_revision: u64,
    external_epoch: u64,
    /// What each view has not seen yet, by `ViewId` number.
    unseen: Vec<Dirty>,
    /// The layer held still whose edits the canvas was told of as their cells alone (`record`):
    /// once the canvas shows that layer moving again, it must redraw everything, whether or not
    /// it asked while the layer was held (`take_dirty`).
    still_narrowed: Option<usize>,
}

/// The rule of a painting tool: what `brush` writes over a cell under `mask`.
fn painted(mask: Mask, brush: Brush) -> impl Fn(Cell) -> Cell {
    move |target| Cell::from(mask.paint(Look::from(target), brush))
}

/// The rule of the eraser: what is left of a cell under `mask`.
fn erased(mask: Mask) -> impl Fn(Cell) -> Cell {
    move |target| Cell::from(mask.erase(Look::from(target)))
}

/// `points` each widened by the `offsets` of a footprint, every cell once, in the order it first
/// appears.
fn widened(points: &[(i32, i32)], offsets: &[(i32, i32)]) -> Vec<(i32, i32)> {
    // Neighbouring dabs mostly overlap: reserving `points * offsets` would ask tens of megabytes
    // for a long thick line on every preview frame, for a fraction of them in use.
    let mut seen = std::collections::HashSet::new();
    let mut cells = Vec::new();
    for &(x, y) in points {
        for &(dx, dy) in offsets {
            let cell = (x + dx, y + dy);
            if seen.insert(cell) {
                cells.push(cell);
            }
        }
    }
    cells
}

fn clamp(x: i32, y: i32) -> (i32, i32) {
    (
        x.clamp(-POINTER_LIMIT, POINTER_LIMIT),
        y.clamp(-POINTER_LIMIT, POINTER_LIMIT),
    )
}

impl Session {
    /// Starts editing `doc` with the pencil on the first layer and frame; the brush prefers white
    /// ink and the `#` glyph.
    pub fn new(mut doc: Document) -> Self {
        let white = Rgb::new(255, 255, 255);
        let fg = match doc.palette.find(white) {
            Some(id) => id,
            None if doc.palette.is_empty() => doc.palette.push(white),
            None => ColorId(doc.palette.len() as u32 - 1),
        };
        let glyph = doc
            .font
            .by_char('#')
            .or_else(|| doc.font.glyphs().first().map(|g| g.id()));
        let mut session = Self {
            doc,
            history: History::new(),
            tool: Tool::Pencil,
            right_tool: Tool::Eraser,
            brush: Brush {
                glyph,
                fg,
                bg: None,
            },
            free_fg: None,
            free_bg: None,
            recent: Vec::new(),
            mask: Mask::ALL,
            fill: FillMode::default(),
            filled: false,
            square_shapes: false,
            straight_strokes: false,
            stroke_end: None,
            select_shape: SelectShape::default(),
            rect_shape: RectShape::default(),
            text_shape: TextShape::default(),
            pixel_ink: None,
            big_text: None,
            box_style: BoxStyle::default(),
            combine: Combine::default(),
            layer_handle: LayerHandle::default(),
            layer_pointer: None,
            pencil_tip: BrushTip::default(),
            eraser_tip: BrushTip::default(),
            thickness: MIN_SIZE,
            gradient: GradientSettings::default(),
            filter: None,
            erase_refused: None,
            cell_budget: MAX_CELLS,
            refused: None,
            palette_edit: None,
            trial: None,
            gesture: None,
            track_to_show: None,
            effect_to_show: None,
            in_step: false,
            layer: 0,
            frame: 0,
            selection: None,
            selection_revision: 0,
            dropped_selection: None,
            clipboard: None,
            floating: None,
            floating_revision: 0,
            paste_notice: None,
            text_cursor: None,
            revision: 0,
            frames_revision: 0,
            motion_revision: fresh_motion_revision(),
            external_epoch: 0,
            unseen: vec![Dirty::All],
            still_narrowed: None,
        };
        session.fit_box_style();
        session
    }

    /// The document being edited.
    pub fn doc(&self) -> &Document {
        &self.doc
    }

    /// Ends the session and returns the document, keeping a palette color being adjusted.
    #[cfg(any(test, feature = "testing"))]
    pub fn into_document(mut self) -> Document {
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        self.doc
    }

    /// Grows by one each time the document changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Grows by one each time the frames change (one added, removed or moved, a duration), and
    /// at each undo or redo, whatever it takes back: what refers to frames by their place holds
    /// as long as this does not move. Drawing, layers and colors leave it alone.
    pub fn frames_revision(&self) -> u64 {
        self.frames_revision
    }

    /// Changes each time the document changes in a way that may change what a motion effect
    /// shows: any change but cells written on a layer that no motion effect moves (its own or its
    /// groups'). Never the same in two sessions, so a new drawing never takes another's number.
    /// What a reader keeps of the moving layers (a `MotionCache`) holds while this does, with the
    /// same palette and font (a preview of either changes no revision).
    pub fn motion_revision(&self) -> u64 {
        self.motion_revision
    }

    /// The current document state, to compare with the state last saved.
    pub fn state_id(&self) -> StateId {
        StateId {
            history: self.history.state_id(),
            external: self.external_epoch,
        }
    }

    /// Estimated heap bytes retained by undo, redo and the current gesture.
    #[cfg(any(test, feature = "testing"))]
    pub fn history_bytes(&self) -> usize {
        self.history.retained_bytes()
    }

    /// Index of the layer being edited.
    pub fn layer(&self) -> usize {
        self.layer
    }

    /// Index of the frame being edited.
    pub fn frame(&self) -> usize {
        self.frame
    }

    /// Makes `layer` the edited layer, dropping any floating paste; the selection stays the same
    /// cells, now on that layer, so that a selection made on the wrong layer is not lost. Returns
    /// false, changing nothing, if there is no such layer. It ends the notices of a refusal, so
    /// that coming back to the layer does not revive them.
    pub fn set_layer(&mut self, layer: usize) -> bool {
        let valid = layer < self.doc.layers().len();
        if valid && layer != self.layer {
            self.settle_cel_edit();
            self.erase_refused = None;
            self.refused = None;
            self.layer = layer;
        }
        valid
    }

    /// The layer shown alone on the canvas, if any. It is a way of looking at the drawing, not
    /// part of it: it is not saved, exported or undone, but it follows its layer through the
    /// layer edits and their undo and redo, and goes with the layer if it is deleted.
    pub fn solo(&self) -> Option<usize> {
        self.history.tracked_layer()
    }

    /// Shows `layer` alone, or all the layers again when it already is; either way it becomes the
    /// edited layer, so that one does not draw on what is not shown. A layer that does not exist
    /// changes nothing.
    pub fn toggle_solo(&mut self, layer: usize) {
        if !self.set_layer(layer) {
            return;
        }
        let next = (self.solo() != Some(layer)).then_some(layer);
        self.history.track_layer(next);
        self.mark(Dirty::All);
    }

    /// Makes `frame` the edited frame, dropping any floating paste and keeping the selection,
    /// the same cells on that frame, as `set_layer` does; returns
    /// false, changing nothing, if there is no such frame. It ends the notices of a refusal, so
    /// that coming back to the frame does not revive them.
    pub fn set_frame(&mut self, frame: usize) -> bool {
        let valid = frame < self.doc.frames().len();
        if valid && frame != self.frame {
            self.settle_cel_edit();
            self.erase_refused = None;
            self.refused = None;
            self.frame = frame;
            self.mark(Dirty::All);
        }
        valid
    }

    /// Starts a gesture of the active tool at cell (`x`, `y`), which may lie outside the canvas.
    pub fn pointer_down(&mut self, x: i32, y: i32) {
        self.pointer_down_by(Button::Left, x, y);
    }

    /// Starts a gesture of `button` at cell (`x`, `y`): the active tool for the left button, the
    /// right-click tool for the right one. Ignored while the other button leads a gesture, and
    /// for the right button while pasted cells float.
    pub fn pointer_down_by(&mut self, button: Button, x: i32, y: i32) {
        if self
            .gesture_button()
            .is_some_and(|leading| leading != button)
        {
            return;
        }
        let tool = match button {
            Button::Left => self.tool,
            Button::Right => {
                if self.floating.is_some() {
                    return;
                }
                self.end_text();
                self.right_tool
            }
        };
        // A paste that drew nothing is explained until the next gesture.
        if self.paste_notice == Some(PasteNotice::Nothing) {
            self.paste_notice = None;
        }
        // The reference tool writes no cell and holds no button: its drag is the reference
        // gesture, begun by `begin_reference_gesture`.
        if tool == Tool::Reference {
            return;
        }
        // The tools work in the cells of the drawing: the press is taken back through the pose
        // of the layer. Where the screen shows nothing of the drawing, it does nothing.
        let Some((x, y)) = self.tool_cell(tool, x, y) else {
            return;
        };
        let point = clamp(x, y);
        // Shift and Alt only concern Select; they are read now, for the whole gesture.
        let combine = if tool == Tool::Select {
            self.combine
        } else {
            Combine::Replace
        };
        let moving = tool == Tool::Select
            && combine == Combine::Replace
            && (self.floating.is_some()
                || self
                    .selection
                    .as_ref()
                    .is_some_and(|region| region.contains(point)));
        if self.refuses_pose(tool) {
            self.refuse(Refused::PosedLayer);
            return;
        }
        if tool == Tool::MoveLayer && self.layer_locked() {
            self.refuse(Refused::LayerLocked);
            return;
        }
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        if self.floating.is_some() && tool != Tool::Select {
            self.cancel_selection_gesture();
        }
        // A fill keeps a palette color being adjusted until it paints (see `fill`): a press on
        // a cell that would not change still starts the gesture, so a drag fills the next one.
        if tool != Tool::Fill {
            self.finish_palette_edit();
        }
        self.erase_refused = None;
        // A previous gesture of this button whose release was lost ends here.
        self.end_gesture();
        if tool == Tool::Select && !moving && self.floating.is_some() {
            // A new shape added or removed starts from the floating cells set down.
            self.commit_floating();
        }
        let lasso = tool == Tool::Select && !moving && self.select_shape == SelectShape::Lasso;
        let straight = matches!(tool, Tool::Pencil | Tool::Eraser) && self.straight_strokes;
        // Shift + click goes on from the end of the last stroke in a straight line.
        let from = self.stroke_end.filter(|_| straight);
        let first = match from {
            Some(end) => line_cells(end, point),
            None => vec![point],
        };
        self.begin_gesture(Gesture::Pointer(Drag {
            button,
            tool,
            start: from.unwrap_or(point),
            last: point,
            anchor: straight.then_some(point),
            axis: None,
            moving,
            selection_before: self.selection.clone(),
            select_shape: self.select_shape,
            box_style: self.boxing(tool).then_some(self.box_style),
            combine,
            path: if lasso { vec![point] } else { Vec::new() },
            combined: None,
            owned: BTreeSet::new(),
            grab: (tool == Tool::MoveLayer).then(|| self.grab(point)),
            zone: if tool == Tool::Gradient {
                self.gradient_zone(point).map(Box::new)
            } else {
                None
            },
        }));
        match tool {
            Tool::Pencil => self.stroke_brush(&first),
            Tool::Eraser => {
                self.note_erase_refusal();
                self.stroke_erase(&first);
            }
            Tool::Fill => self.fill(point),
            Tool::Picker => self.pick(point),
            Tool::Select => {
                if moving {
                    self.begin_selection_move(point);
                } else {
                    self.begin_selection_shape(point);
                }
            }
            Tool::Text => {
                let inside = self
                    .doc
                    .cel(self.layer, self.frame)
                    .is_some_and(|grid| grid.in_bounds(point.0, point.1));
                if self.text_shape != TextShape::Cells {
                    self.anchor_big_text(inside.then_some(point));
                    return;
                }
                self.text_cursor = inside.then_some(TextCursor {
                    x: point.0,
                    y: point.1,
                    home_x: point.0,
                });
            }
            Tool::Rect | Tool::Ellipse | Tool::Gradient | Tool::Reference | Tool::MoveLayer => {}
        }
    }

    /// Continues the gesture to cell (`x`, `y`); does nothing without a gesture in progress.
    pub fn pointer_drag(&mut self, x: i32, y: i32) {
        // Where the screen shows nothing of the drawing, the gesture waits for the pointer to
        // come back, and goes on from where it left.
        let Some(tool) = self.gesture_tool() else {
            return;
        };
        let Some((x, y)) = self.tool_cell(tool, x, y) else {
            return;
        };
        let mut point = clamp(x, y);
        let Some(Gesture::Pointer(drag)) = &mut self.gesture else {
            return;
        };
        if let Some(anchor) = drag.anchor {
            point = straight_point(anchor, &mut drag.axis, point);
        }
        let previous = std::mem::replace(&mut drag.last, point);
        match drag.tool {
            Tool::Pencil => self.stroke_brush(&line_cells(previous, point)),
            Tool::Eraser => self.stroke_erase(&line_cells(previous, point)),
            // Each crossed cell fills as a click would; a filled cell already holds the brush,
            // so a cell the gesture handled fills nothing again.
            Tool::Fill => {
                for cell in line_cells(previous, point) {
                    self.fill(cell);
                }
            }
            Tool::MoveLayer => self.drag_layer(point),
            Tool::Select if drag.moving => {
                self.offset_floating(point.0 - previous.0, point.1 - previous.1)
            }
            Tool::Select if previous != point => match drag.select_shape {
                SelectShape::Rect => self.reshape_selection_rect(),
                // The first cell of the new stretch is the last one of the path.
                SelectShape::Lasso => drag
                    .path
                    .extend(line_cells(previous, point).into_iter().skip(1)),
                SelectShape::Wand => {}
            },
            _ => {}
        }
    }

    /// Ends a pointer gesture without applying its pending shape or selection.
    /// Pencil and eraser marks already drawn, and the placements of a reference drag, remain
    /// one undoable edit.
    pub fn cancel_pointer_gesture(&mut self) -> bool {
        if self.cancel_selection_gesture() {
            return true;
        }
        match self.gesture {
            Some(Gesture::Pointer(_) | Gesture::Glyph(_) | Gesture::Reference) => {
                self.end_gesture().is_some()
            }
            _ => false,
        }
    }

    /// Ends the gesture at cell (`x`, `y`), painting a pending line or rectangle, or finishing a
    /// selection or its move.
    pub fn pointer_up(&mut self, x: i32, y: i32) {
        self.pointer_up_by(Button::Left, x, y);
    }

    /// Ends the gesture at cell (`x`, `y`) when `button` leads it; the other button's release is
    /// ignored.
    pub fn pointer_up_by(&mut self, button: Button, x: i32, y: i32) {
        if self.gesture_button() != Some(button) {
            return;
        }
        let source = self
            .gesture_tool()
            .and_then(|tool| self.tool_cell(tool, x, y));
        // The last placement of a Move layer drag is part of its step: it goes before the end.
        if let (Some(Tool::MoveLayer), Some((x, y))) = (self.gesture_tool(), source) {
            let (x, y) = clamp(x, y);
            self.drag_layer((x, y));
        }
        let Some(Gesture::Pointer(drag)) = self.end_gesture() else {
            return;
        };
        // Released where the screen shows nothing of the drawing: where the drag last was.
        let point = source.map_or(drag.last, |(x, y)| clamp(x, y));
        match drag.tool {
            // The release adds nothing to a stroke: it ends where its drag last was.
            Tool::Pencil | Tool::Eraser => self.stroke_end = Some(drag.last),
            Tool::Rect | Tool::Ellipse => match drag.box_style {
                Some(style) => {
                    let writes = self.box_writes(&drag, point, style);
                    self.paint_box_writes(&writes);
                }
                None => {
                    let writes = self.shape_writes(&drag, point);
                    self.paint_writes(&writes);
                }
            },
            Tool::Select => {
                if drag.moving {
                    self.offset_floating(point.0 - drag.last.0, point.1 - drag.last.1);
                    if self
                        .floating
                        .as_ref()
                        .is_some_and(|floating| floating.source.is_some())
                    {
                        self.commit_floating();
                    }
                } else {
                    self.finish_selection_shape(drag, point);
                }
            }
            Tool::Gradient => self.paint_gradient(&drag, point),
            _ => {}
        }
    }

    /// Cells the gesture would write on release, with the copy that writes each: those of the
    /// line, rectangle or ellipse being dragged and of their reflections.
    pub fn preview(&self) -> Vec<((i32, i32), Reflection)> {
        self.drag()
            .map_or_else(Vec::new, |drag| match drag.box_style {
                Some(style) => self
                    .box_writes(drag, drag.last, style)
                    .into_iter()
                    .map(|(cell, reflection, _)| (cell, reflection))
                    .collect(),
                None => self.shape_writes(drag, drag.last),
            })
    }

    /// `preview` with the glyph each cell of a box's frame writes, joined with the drawing as
    /// the release will join it: show it with `painted_preview_with`.
    pub fn preview_cells(&self) -> Vec<ShapeWrite> {
        self.drag()
            .map_or_else(Vec::new, |drag| match drag.box_style {
                Some(style) => self.box_writes(drag, drag.last, style),
                None => self
                    .shape_writes(drag, drag.last)
                    .into_iter()
                    .map(|(cell, reflection)| (cell, reflection, None))
                    .collect(),
            })
    }

    /// The footprint of the hovered cell and its reflections, as the stroke would write them:
    /// the tip of the stroke in progress, else of `tip_tool`, else a single cell. During a
    /// stroke, the copies follow its press and leave the cells it owns alone.
    pub fn hover_copies(&self, at: (i32, i32)) -> Vec<((i32, i32), Reflection)> {
        let mirror = self.doc.mirror();
        let tool = match self.drag() {
            Some(drag) => Some(drag.tool),
            None => self.tip_tool(),
        };
        // With Shift held, the straight line a click would draw shows before the click.
        if let Some(end) = self.straight_line_start() {
            let copies = mirror.copies(&self.tip_cells(Some(self.tool), &line_cells(end, at)));
            return mirrored_writes(mirror, end, &copies, &mut BTreeSet::new());
        }
        let copies = mirror.copies(&self.tip_cells(tool, &[at]));
        match self.drag() {
            Some(drag) if matches!(drag.tool, Tool::Pencil | Tool::Eraser) => {
                mirrored_writes(mirror, drag.start, &copies, &mut drag.owned.clone())
            }
            _ => mirrored_writes(mirror, at, &copies, &mut BTreeSet::new()),
        }
    }

    /// Where a left click would start a straight line from, with no gesture in progress: the end
    /// of the last stroke, while Shift is held over the pencil or the eraser.
    fn straight_line_start(&self) -> Option<(i32, i32)> {
        let ready = self.straight_strokes
            && self.drag().is_none()
            && matches!(self.tool, Tool::Pencil | Tool::Eraser);
        self.stroke_end.filter(|_| ready)
    }

    /// The cells a Rectangle or Ellipse gesture writes once it reaches `end`, with the copy
    /// that writes each: what the preview shows and the release writes. Nothing for other tools.
    fn shape_writes(&self, drag: &Drag, end: (i32, i32)) -> Vec<((i32, i32), Reflection)> {
        let cells = match drag.tool {
            Tool::Rect | Tool::Ellipse => self.shape_cells(drag, end),
            _ => return Vec::new(),
        };
        let mirror = self.doc.mirror();
        mirrored_writes(
            mirror,
            drag.start,
            &mirror.copies(&cells),
            &mut BTreeSet::new(),
        )
    }

    /// The cells a box gesture of `style` writes once it reaches `end`, each with the copy that
    /// writes it and, on the frame, the character it becomes: what the preview shows and the
    /// release writes. The frame is worked out on the whole box, the drawing as it is before the
    /// gesture: copies that meet join as two boxes drawn one after the other would, whatever
    /// their order, and a cell some copy frames is a frame cell. With Filled, the inside takes
    /// the brush. A character the font lacks is never written: such a cell is left out.
    fn box_writes(&self, drag: &Drag, end: (i32, i32), style: BoxStyle) -> Vec<ShapeWrite> {
        let end = self.shape_end(drag, end);
        let frame = box_arms(drag.start, end);
        let mut cells: Vec<(i32, i32)> = frame.iter().map(|&(cell, _)| cell).collect();
        let (x0, x1) = (drag.start.0.min(end.0), drag.start.0.max(end.0));
        let (y0, y1) = (drag.start.1.min(end.1), drag.start.1.max(end.1));
        if self.filled && x1 - x0 >= 2 && y1 - y0 >= 2 {
            let inside = filled_rect_within((x0 + 1, y0 + 1), (x1 - 1, y1 - 1), self.drawable());
            cells.extend(inside);
        }
        let mirror = self.doc.mirror();
        let mut arms: HashMap<(i32, i32), Sides> = HashMap::with_capacity(frame.len());
        for reflection in mirror.reflections() {
            for &(cell, sides) in &frame {
                let turned = mirrored_sides(sides, reflection.turns());
                arms.entry(mirror.reflect(reflection, cell))
                    .and_modify(|all| *all = all.union(turned))
                    .or_insert(turned);
            }
        }
        // The drawing's own font: one being tried keeps its glyph numbers.
        let font = self.drawing_font();
        let grid = self.doc.cel(self.layer, self.frame);
        let existing = |(x, y): (i32, i32)| {
            let ink = grid?.get(x, y)?.ink?;
            font.get(ink.glyph)?.ch()
        };
        let has = |ch: char| font.by_char(ch).is_some();
        mirrored_writes(
            mirror,
            drag.start,
            &mirror.copies(&cells),
            &mut BTreeSet::new(),
        )
        .into_iter()
        .filter_map(|(cell, reflection)| match arms.get(&cell) {
            Some(&sides) => {
                let ch = joined(existing(cell), sides, style, has);
                font.by_char(ch)
                    .map(|glyph| (cell, reflection, Some(glyph)))
            }
            None => Some((cell, reflection, None)),
        })
        .collect()
    }

    /// The columns and rows where a cell can land on the canvas, itself or by a reflection: the
    /// canvas and its reflections across each axis that is on.
    fn drawable(&self) -> Within {
        let mirror = self.doc.mirror();
        let span = |axis: Option<u32>, side: u32| {
            let last = i64::from(side) - 1;
            let (low, high) = match axis {
                Some(axis) => {
                    let reflected = i64::from(axis) - 1;
                    ((reflected - last).min(0), reflected.max(last))
                }
                None => (0, last),
            };
            let fit = |v: i64| v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
            (fit(low), fit(high))
        };
        Within {
            x: span(mirror.vertical, self.doc.cols()),
            y: span(mirror.horizontal, self.doc.rows()),
        }
    }

    /// Whether Rectangle and Ellipse make a square or a circle on screen (Shift held).
    pub fn set_square_shapes(&mut self, on: bool) {
        self.square_shapes = on;
    }

    /// Whether the pencil and the eraser draw straight (Shift held), read at the press: a press
    /// draws a straight line from the end of the last stroke, and a drag keeps to the row or
    /// the column it first leans to.
    pub fn set_straight_strokes(&mut self, on: bool) {
        self.straight_strokes = on;
    }

    /// Where the last pencil or eraser stroke ended: the start of a straight line drawn with
    /// Shift + click. `None` before the first stroke of the session.
    pub fn stroke_end(&self) -> Option<(i32, i32)> {
        self.stroke_end
    }

    /// The corner opposite the press a Rectangle or Ellipse gesture reaches at `end`: squared on
    /// screen when Shift is held.
    fn shape_end(&self, drag: &Drag, end: (i32, i32)) -> (i32, i32) {
        if self.square_shapes {
            let geometry = self.doc.geometry();
            square_corner(drag.start, end, geometry.cell_w, geometry.cell_h)
        } else {
            end
        }
    }

    /// The cells a Rectangle or Ellipse gesture covers once it reaches `end`: squared on screen
    /// when Shift is held, then outlined `thickness` thick or filled by the Filled setting. A
    /// filled shape keeps only the cells that can land on the canvas (`drawable`); an outline is
    /// kept whole.
    fn shape_cells(&self, drag: &Drag, end: (i32, i32)) -> Vec<(i32, i32)> {
        let end = self.shape_end(drag, end);
        let (cols, rows) = self.thickness_extent();
        match (drag.tool, self.filled) {
            (Tool::Ellipse, false) => thick_ellipse_cells(drag.start, end, cols, rows),
            (Tool::Ellipse, true) => filled_ellipse_within(drag.start, end, self.drawable()),
            (_, false) => thick_rect_cells(drag.start, end, cols, rows),
            (_, true) => filled_rect_within(drag.start, end, self.drawable()),
        }
    }

    /// The columns and rows of the thickness: counted like a square tip of that size, so that a
    /// frame looks as thick on screen across as down.
    fn thickness_extent(&self) -> (u32, u32) {
        corrected_extent(u32::from(self.thickness), self.doc.geometry())
    }

    /// How thick Rectangle and Ellipse draw, in cells.
    pub fn thickness(&self) -> u8 {
        self.thickness
    }

    /// Makes Rectangle and Ellipse draw `thickness` cells thick, brought back into
    /// `MIN_SIZE..=MAX_SIZE`. A setting: it joins no undo step, and a shape in progress takes
    /// it, as its preview shows.
    pub fn set_thickness(&mut self, thickness: u8) {
        self.thickness = thickness.clamp(MIN_SIZE, MAX_SIZE);
    }

    /// What the Rectangle tool draws.
    pub fn rect_shape(&self) -> RectShape {
        self.rect_shape
    }

    /// Makes the Rectangle tool draw `shape`, for both buttons. A box falls back on the plain
    /// rectangle when the drawing's font offers no box style. A setting: it joins no undo step,
    /// and a gesture in progress keeps what it began with.
    pub fn set_rect_shape(&mut self, shape: RectShape) {
        self.rect_shape = shape;
        self.fit_box_style();
    }

    /// The style of the boxes.
    pub fn box_style(&self) -> BoxStyle {
        self.box_style
    }

    /// Makes the boxes draw in `style`. Returns false, changing nothing, when the drawing's font
    /// lacks some of its characters (see `box_offered`).
    pub fn set_box_style(&mut self, style: BoxStyle) -> bool {
        let offered = self.box_offered(style).is_ok();
        if offered {
            self.box_style = style;
        }
        offered
    }

    /// Whether the drawing's font has every character of `style`: else the ones it lacks, in the
    /// order of `style_chars`.
    pub fn box_offered(&self, style: BoxStyle) -> Result<(), Vec<char>> {
        let missing = crate::missing_chars(style, self.drawing_font());
        if missing.is_empty() {
            Ok(())
        } else {
            Err(missing)
        }
    }

    /// Whether a gesture of `tool` draws a box: Rectangle, with the box variant.
    pub fn boxing(&self, tool: Tool) -> bool {
        tool == Tool::Rect && self.rect_shape == RectShape::Box
    }

    /// Keeps the box style one the drawing's font offers: a style it no longer offers falls back
    /// on Single, else on ASCII, else the Rectangle tool on the plain rectangle, without a word.
    /// Called whenever the drawing may have changed font; a style offered again does not come
    /// back by itself.
    fn fit_box_style(&mut self) {
        if self.box_offered(self.box_style).is_ok() {
            return;
        }
        match [BoxStyle::Single, BoxStyle::Ascii]
            .into_iter()
            .find(|&style| self.box_offered(style).is_ok())
        {
            Some(style) => self.box_style = style,
            None => self.rect_shape = RectShape::Plain,
        }
    }

    /// The channels the painting tools write.
    pub fn mask(&self) -> Mask {
        self.mask
    }

    /// Flips one channel of the mask. Returns false, changing nothing, when it is the last one
    /// on: a mask is never empty.
    pub fn toggle_channel(&mut self, channel: Channel) -> bool {
        let Some(mask) = self.mask.toggled(channel) else {
            return false;
        };
        self.mask = mask;
        self.erase_refused = None;
        true
    }

    /// Whether an eraser gesture or a backspace has just done nothing because only Color is on,
    /// and nothing else has happened since: the person is owed an explanation. The notice goes
    /// with the next press, keystroke, mask toggle, undo or redo that changes something, and
    /// change of layer, frame or tool.
    pub fn erased_nothing(&self) -> bool {
        self.mask.erases_nothing() && self.erase_refused == Some(self.erase_refusal())
    }

    /// What the session looks like to a refused erasure: any change of it ends the notice. The
    /// fields the interface may set directly (the tool) are only compared here; the setters
    /// also forget the refusal, so coming back to a layer or a tool does not revive it.
    fn erase_refusal(&self) -> EraseRefusal {
        EraseRefusal {
            revision: self.revision,
            layer: self.layer,
            frame: self.frame,
            tool: self.tool,
            right_tool: self.right_tool,
            mask: self.mask,
        }
    }

    /// Notes that an erasure has just been refused, when the mask is what refuses it.
    pub(crate) fn note_erase_refusal(&mut self) {
        self.erase_refused = self.mask.erases_nothing().then(|| self.erase_refusal());
    }

    /// The last command that was refused, as long as the document has not changed since: the
    /// person is owed the reason. Any edit, undo or redo ends the notice, and so does choosing
    /// another layer or frame, since the reason may not hold there. Two mechanisms do it, as for
    /// `erased_nothing`: `set_layer` and `set_frame` forget the refusal, so coming back to the
    /// cel does not revive it; and the layer and frame stored with it are compared here, which
    /// guards any other way they could change without a new revision.
    pub fn refused(&self) -> Option<Refused> {
        self.refused.and_then(|at| {
            (at.revision == self.revision && at.layer == self.layer && at.frame == self.frame)
                .then_some(at.refusal)
        })
    }

    /// Notes that a command has just been refused, here and now. It changes nothing else.
    fn refuse(&mut self, refusal: Refused) {
        self.refused = Some(RefusedAt {
            revision: self.revision,
            layer: self.layer,
            frame: self.frame,
            refusal,
        });
    }

    /// How many cells the drawing may hold, layers × frames × columns × rows.
    pub fn cell_budget(&self) -> u64 {
        self.cell_budget
    }

    /// Lowers or raises the number of cells the drawing may hold, to try the refusals without
    /// building a drawing of millions of cells.
    #[cfg(any(test, feature = "testing"))]
    pub fn set_cell_budget(&mut self, cells: u64) {
        self.cell_budget = cells;
    }

    /// Whether a drawing of these dimensions fits the budget. When it does not, notes the
    /// refusal and changes nothing else: a command asks before it ends the gesture, the selection
    /// or the text entry, so that a refused command leaves the person where they were.
    fn require_cells(
        &mut self,
        layers: usize,
        frames: usize,
        cols: u32,
        rows: u32,
    ) -> Result<(), DocError> {
        let fit = check_cells(layers, frames, cols, rows, self.cell_budget);
        if let Err(DocError::TooManyCells { cells, limit }) = fit {
            self.refuse(Refused::TooManyCells { cells, limit });
        }
        fit
    }

    /// The button that leads the pointer gesture in progress.
    pub fn gesture_button(&self) -> Option<Button> {
        self.drag().map(|drag| drag.button)
    }

    /// The tool of the right button.
    pub fn right_tool(&self) -> Tool {
        self.right_tool
    }

    /// Makes `tool` the tool of the right button. Returns false, changing nothing, for `Select`
    /// and `Text`, which need more than one click, and for `Reference`, which is not a way to
    /// write cells.
    pub fn set_right_tool(&mut self, tool: Tool) -> bool {
        let valid = !matches!(
            tool,
            Tool::Select | Tool::Text | Tool::Reference | Tool::MoveLayer
        );
        if valid {
            self.erase_refused = None;
            self.right_tool = tool;
        }
        valid
    }

    /// The settings that follow the person from one drawing to the next.
    pub fn tool_settings(&self) -> ToolSettings {
        ToolSettings {
            right_tool: self.right_tool,
            mask: self.mask,
            fill: self.fill,
            filled: self.filled,
            pencil_tip: self.pencil_tip,
            eraser_tip: self.eraser_tip,
            thickness: self.thickness,
            rect_shape: self.rect_shape,
            box_style: self.box_style,
            gradient: self.gradient.clone(),
            text_shape: self.text_shape,
            pixel_ink: self.pixel_ink,
        }
    }

    /// Takes over the settings of another drawing; an invalid right-click tool leaves this one's,
    /// and a box style this drawing's font does not offer falls back as a change of font does.
    pub fn adopt_tool_settings(&mut self, settings: ToolSettings) {
        self.set_right_tool(settings.right_tool);
        self.mask = settings.mask;
        self.fill = settings.fill;
        self.filled = settings.filled;
        self.pencil_tip = settings.pencil_tip;
        self.eraser_tip = settings.eraser_tip;
        self.set_thickness(settings.thickness);
        self.box_style = settings.box_style;
        self.set_rect_shape(settings.rect_shape);
        self.set_gradient_shape(settings.gradient.shape);
        self.set_gradient_dither(settings.gradient.dither);
        self.set_gradient_chars(&settings.gradient.chars);
        self.set_text_shape(settings.text_shape);
        self.pixel_ink = settings.pixel_ink;
        self.erase_refused = None;
    }

    /// The tip of `tool`: only the pencil and the eraser have one.
    pub fn tip(&self, tool: Tool) -> Option<BrushTip> {
        match tool {
            Tool::Pencil => Some(self.pencil_tip),
            Tool::Eraser => Some(self.eraser_tip),
            _ => None,
        }
    }

    /// Gives the pencil or the eraser a new tip. Returns false, changing nothing, for another
    /// tool. A tip is a setting: it joins no undo step, and a stroke in progress takes it from
    /// its next point.
    pub fn set_tip(&mut self, tool: Tool, tip: BrushTip) -> bool {
        match tool {
            Tool::Pencil => self.pencil_tip = tip,
            Tool::Eraser => self.eraser_tip = tip,
            _ => return false,
        }
        true
    }

    /// The tool whose tip the size keys and the hover outline follow: the left tool when it is
    /// the pencil or the eraser, else the right tool when it is one, else none.
    pub fn tip_tool(&self) -> Option<Tool> {
        [self.tool, self.right_tool]
            .into_iter()
            .find(|tool| matches!(tool, Tool::Pencil | Tool::Eraser))
    }

    /// The shape tool whose thickness the brush group of the tool options shows: the left tool
    /// when it is Rectangle or Ellipse; none when it is the pencil or the eraser, which
    /// lead with their tip; else the right tool when it is a shape tool. A box counts as
    /// Rectangle here.
    pub fn shape_tool(&self) -> Option<Tool> {
        let shape = |tool: Tool| matches!(tool, Tool::Rect | Tool::Ellipse);
        if shape(self.tool) {
            return Some(self.tool);
        }
        if matches!(self.tool, Tool::Pencil | Tool::Eraser) {
            return None;
        }
        shape(self.right_tool).then_some(self.right_tool)
    }

    /// The tool of the pointer gesture in progress, which a tool change does not alter.
    pub fn gesture_tool(&self) -> Option<Tool> {
        self.drag().map(|drag| drag.tool)
    }

    /// Whether a tool gesture is in progress on the canvas (a button held, with the mouse or the
    /// keyboard cursor), a floating selection is being placed, text is being typed at its caret
    /// or big letters are anchored: the canvas then shows the current layer where the tools write
    /// it, without its motion effects.
    pub fn holding(&self) -> bool {
        self.drag().is_some()
            || self.floating.is_some()
            || self.accepts_text()
            || self.big_text.is_some()
    }

    /// The layer the canvas shows without its motion effects: the current one, while the session
    /// holds it (`holding`) and a motion effect moves it, so that the tools write where the
    /// cells are seen. A layer that does not move gives `None`.
    pub fn still_layer(&self) -> Option<usize> {
        (self.holding() && self.doc.moves(self.layer)).then_some(self.layer)
    }

    /// What cell (`x`, `y`) of the current layer would become under `tool` written by the copy
    /// `reflection`, its brush glyph turned, in screen colors: a free color shows before it joins
    /// the palette. `None` outside the canvas, and for the tools that do not write through the
    /// mask.
    pub fn painted_preview(
        &self,
        tool: Tool,
        x: i32,
        y: i32,
        reflection: Reflection,
    ) -> Option<Look<Rgb>> {
        self.painted_preview_with(tool, x, y, reflection, None)
    }

    /// `painted_preview`, writing `glyph` instead of the brush glyph when there is one: the
    /// joined character `preview_cells` gives a cell of a box's frame.
    pub fn painted_preview_with(
        &self,
        tool: Tool,
        x: i32,
        y: i32,
        reflection: Reflection,
        glyph: Option<GlyphId>,
    ) -> Option<Look<Rgb>> {
        let palette = &self.doc.palette;
        let target = self.doc.cel(self.layer, self.frame)?.get(x, y)?;
        let shown = Look {
            ink: match target.ink {
                Some(ink) => Some((ink.glyph, palette.get(ink.fg)?)),
                None => None,
            },
            bg: match target.bg {
                Some(id) => Some(palette.get(id)?),
                None => None,
            },
        };
        match tool {
            Tool::Eraser => Some(self.mask.erase(shown)),
            Tool::Pencil | Tool::Rect | Tool::Ellipse | Tool::Fill | Tool::Gradient => {
                let brush = Brush {
                    glyph: glyph.or_else(|| self.reflected_glyph(self.brush.glyph, reflection)),
                    fg: self.brush_rgb(Well::Glyph)?,
                    bg: self.brush_rgb(Well::Background),
                };
                Some(self.mask.paint(shown, brush))
            }
            Tool::Picker | Tool::Select | Tool::Text | Tool::Reference | Tool::MoveLayer => None,
        }
    }

    /// Whether `undo` has something to revert: a floating selection, a palette color being
    /// adjusted away from its original, or a recorded edit.
    pub fn can_undo(&self) -> bool {
        self.has_floating_selection() || self.palette_edit_changed() || self.history.can_undo()
    }

    /// Whether `redo` has something to reapply. A palette color adjusted away from its
    /// original would be kept as a step first, which leaves nothing to redo.
    pub fn can_redo(&self) -> bool {
        !self.palette_edit_changed() && self.history.can_redo()
    }

    /// Reverts the last edit and brings back the selection rectangle the step noted before it;
    /// while pasted cells float or a selection is being dragged, only discards that instead.
    pub fn undo(&mut self) {
        self.cancel_font_trial();
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        if self.cancel_selection_gesture() {
            return;
        }
        self.cancel_pointer_gesture();
        self.finish_palette_edit();
        let spot = self.history.undo_spot();
        let selection = self.history.undo_selection();
        let size = (self.doc.cols(), self.doc.rows());
        let previous = self.history.state_id();
        let brush = self.brush_colors();
        let dirty = self.history.undo(&mut self.doc);
        self.changed(dirty, previous);
        if self.history.state_id() != previous {
            self.frames_revision += 1;
        }
        self.forget_if_resized(size);
        self.clamp_active_cel();
        self.validate_brush_glyph();
        self.forget_removed_colors(brush);
        self.go_to(spot);
        self.restore_selection(selection);
    }

    /// Reapplies the last undone edit and brings back the selection rectangle the step noted after
    /// it; while pasted cells float or a selection is being dragged, only discards that instead.
    /// While a palette color is adjusted away from its original, does nothing: keeping the color
    /// would be a new step, which leaves nothing to redo (see `can_redo`).
    pub fn redo(&mut self) {
        if self.palette_edit_changed() {
            return;
        }
        self.cancel_font_trial();
        self.finish_duration_edit();
        self.finish_block_edit();
        self.finish_motion_edit();
        self.finish_glyph_stroke();
        if self.cancel_selection_gesture() {
            return;
        }
        self.cancel_pointer_gesture();
        self.finish_palette_edit();
        let spot = self.history.redo_spot();
        let selection = self.history.redo_selection();
        let size = (self.doc.cols(), self.doc.rows());
        let previous = self.history.state_id();
        let brush = self.brush_colors();
        let dirty = self.history.redo(&mut self.doc);
        self.changed(dirty, previous);
        if self.history.state_id() != previous {
            self.frames_revision += 1;
        }
        self.forget_if_resized(size);
        self.clamp_active_cel();
        self.validate_brush_glyph();
        self.forget_removed_colors(brush);
        self.go_to(spot);
        self.restore_selection(selection);
    }

    /// Shows where an undo or redo wrote: its layer and frame, or the frame whose duration
    /// changed. Elsewhere, the selection is dropped as for any change of layer or frame.
    fn go_to(&mut self, spot: Option<Spot>) {
        match spot {
            Some(Spot::Cel { layer, frame }) => {
                self.set_layer(layer);
                self.set_frame(frame);
            }
            Some(Spot::Duration { frame }) => {
                self.set_frame(frame);
            }
            Some(Spot::Key {
                layer,
                frame,
                track,
            }) => {
                self.set_layer(layer);
                self.set_frame(frame);
                self.track_to_show = Some((layer, track));
            }
            Some(Spot::Effect {
                layer,
                frame,
                effect,
            }) => {
                self.set_layer(layer);
                self.set_frame(frame);
                self.effect_to_show = Some((layer, effect));
            }
            None => {}
        }
    }

    /// Brings back the selection a step noted, after `go_to` has shown its layer and frame;
    /// a step that noted none leaves the selection as it is.
    fn restore_selection(&mut self, selection: Option<Option<Region>>) {
        if let Some(selection) = selection {
            self.set_selection(selection);
        }
    }

    /// The part of the canvas changed since the canvas last asked: what it must redraw.
    /// Everything once the layer held still that the canvas was told of cell by cell moves
    /// again: those cells show elsewhere, and their old places too.
    pub fn take_dirty(&mut self) -> Dirty {
        let dirty = self.take_changes(ViewId::CANVAS);
        if self.still_released() {
            self.still_narrowed = None;
            return Dirty::All;
        }
        dirty
    }

    /// Whether the canvas was told of edits on a layer held still that it no longer shows still.
    fn still_released(&self) -> bool {
        self.still_narrowed
            .is_some_and(|layer| self.still_layer() != Some(layer))
    }

    /// The part of the drawing changed since `view` last asked; everything, the first time.
    /// Each view keeps its own account, so none depends on when another one reads.
    pub fn take_changes(&mut self, view: ViewId) -> Dirty {
        if view.0 >= self.unseen.len() {
            self.unseen.resize(view.0 + 1, Dirty::All);
        }
        std::mem::replace(&mut self.unseen[view.0], Dirty::None)
    }

    /// Whether the canvas has pixels to refresh, including transient palette previews.
    pub fn needs_redraw(&self) -> bool {
        self.unseen[ViewId::CANVAS.0] != Dirty::None || self.still_released()
    }

    /// Tells every view that `dirty` changed.
    fn mark(&mut self, dirty: Dirty) {
        for unseen in &mut self.unseen {
            *unseen = unseen.union(dirty);
        }
    }

    /// Returns the palette entry for a color, adding it if needed.
    /// Growing the palette is not an undo step: an unused entry is harmless.
    pub fn add_color(&mut self, rgb: Rgb) -> ColorId {
        self.finish_glyph_stroke();
        let before = self.doc.palette.len();
        let id = self.doc.palette.find_or_push(rgb);
        if self.doc.palette.len() != before {
            self.revision += 1;
            self.motion_revision = fresh_motion_revision();
            self.external_epoch += 1;
            // A step to redo that appends colors would now put them on other ids.
            self.history.forget_redo_appending_colors();
        }
        id
    }

    /// Recolors every cell that refers to `id`. A palette edit in progress is kept first, so
    /// undo never goes back to a color that was only previewed.
    pub fn set_palette_color(&mut self, id: ColorId, rgb: Rgb) {
        self.finish_palette_edit();
        self.commit(Op::SetPaletteColor { id, rgb });
    }

    /// The rectangle spanned by two corners, clipped to the canvas.
    fn clip_rect(&self, a: (i32, i32), b: (i32, i32)) -> Option<CellRect> {
        let left = a.0.min(b.0).max(0);
        let top = a.1.min(b.1).max(0);
        let right = a.0.max(b.0).min(self.doc.cols() as i32 - 1);
        let bottom = a.1.max(b.1).min(self.doc.rows() as i32 - 1);
        (left <= right && top <= bottom).then(|| CellRect {
            x: left as u32,
            y: top as u32,
            w: (right - left + 1) as u32,
            h: (bottom - top + 1) as u32,
        })
    }

    /// Whether the tools leave the current layer alone: it or a group of it is locked, or it is
    /// a group, which holds no drawing.
    fn locked(&self) -> bool {
        !self.doc.paintable(self.layer)
    }

    /// Starts `gesture`, ending the one in progress; opens its undo step if it has one.
    fn begin_gesture(&mut self, gesture: Gesture) {
        self.end_gesture();
        if gesture.groups() {
            self.history.begin_group();
        }
        self.gesture = Some(gesture);
    }

    /// Ends the gesture in progress and closes its undo step; returns it.
    fn end_gesture(&mut self) -> Option<Gesture> {
        let gesture = self.gesture.take()?;
        if gesture.groups() {
            self.history.end_group();
        }
        Some(gesture)
    }

    /// The pointer gesture in progress.
    fn drag(&self) -> Option<&Drag> {
        match &self.gesture {
            Some(Gesture::Pointer(drag)) => Some(drag),
            _ => None,
        }
    }

    /// Records the edits `edit` makes as one undo step of their own. A glyph stroke ends
    /// there; the step of a pencil or eraser stroke or of a run of durations is cut around
    /// them, so that undo takes them back alone, and the gesture goes on in a new step. Called
    /// again from inside `edit`, it adds to the same step.
    fn one_step(&mut self, edit: impl FnOnce(&mut Self)) {
        if self.in_step {
            edit(self);
            return;
        }
        if matches!(self.gesture, Some(Gesture::Glyph(_))) {
            self.end_gesture();
        }
        let cut = self.gesture.as_ref().is_some_and(Gesture::groups);
        if cut {
            self.history.end_group();
        }
        self.history.begin_group();
        self.in_step = true;
        edit(self);
        self.in_step = false;
        self.history.end_group();
        if cut {
            self.history.begin_group();
        }
    }

    /// Applies an edit that does not belong to the gesture in progress, as its own undo step;
    /// a duration change joins a run of duration changes, a block change a run of block changes,
    /// a motion change a run of motion changes or a Move layer drag.
    fn commit(&mut self, op: Op) {
        let joins = matches!(
            (&self.gesture, &op),
            (
                Some(Gesture::Durations),
                Op::Timeline(crate::TimelineEdit::Duration { .. })
            ) | (
                Some(Gesture::Blocks),
                Op::Timeline(crate::TimelineEdit::Runs { .. })
            )
        ) || (self.in_motion_run()
            && matches!(op, Op::Timeline(crate::TimelineEdit::Motion { .. })));
        if joins {
            self.record(op);
        } else {
            self.one_step(|session| session.record(op));
        }
    }

    /// Applies an edit into the undo step that is open, if any.
    fn record(&mut self, op: Op) {
        // An edit is recorded over the drawing's own font, never over one being tried.
        self.cancel_font_trial();
        let previous = self.history.state_id();
        let frames = matches!(
            op,
            Op::Timeline(
                crate::TimelineEdit::Frame { .. }
                    | crate::TimelineEdit::MoveFrame { .. }
                    | crate::TimelineEdit::Duration { .. }
            )
        );
        // While the canvas shows the layer without its motion effects, a stroke on it changes
        // only the cells it writes there; the other views show it moving.
        let still_layer = self.still_layer();
        let still = still_layer.and_then(|layer| crate::op::still_dirty(&self.doc, &op, layer));
        let motion = !matches!(&op, Op::SetCells { layer, .. } if !self.doc.moves(*layer));
        if let Ok(dirty) = self.history.apply_owned(&mut self.doc, op) {
            if frames && self.history.state_id() != previous {
                self.frames_revision += 1;
            }
            match still {
                Some(canvas) if dirty != Dirty::None => {
                    let shown = self.unseen.get(ViewId::CANVAS.0).copied();
                    self.changed_with(dirty, previous, motion);
                    if let Some(shown) = shown {
                        self.unseen[ViewId::CANVAS.0] = shown.union(canvas);
                        self.still_narrowed = still_layer;
                    }
                }
                _ => self.changed_with(dirty, previous, motion),
            }
        }
    }

    fn changed(&mut self, dirty: Dirty, previous: u64) {
        self.changed_with(dirty, previous, true);
    }

    /// `changed`; `motion` false when the change cannot alter what a motion effect shows.
    fn changed_with(&mut self, dirty: Dirty, previous: u64, motion: bool) {
        if self.history.state_id() != previous {
            self.revision += 1;
            if motion {
                self.motion_revision = fresh_motion_revision();
            }
            // The font may have lost a character of the box style.
            self.fit_box_style();
        }
        self.mark(dirty);
    }

    /// Writes cells on the current layer and frame as one edit.
    /// Out-of-canvas positions are dropped; a later change to the same cell wins.
    fn write(&mut self, changes: impl IntoIterator<Item = (i32, i32, Cell)>) {
        if let Some(op) = self.cell_edit(self.frame, changes) {
            self.commit(op);
        }
    }

    /// The edit that writes `changes` on the current layer and the frame `frame`, if it changes
    /// a cell.
    fn cell_edit(
        &self,
        frame: usize,
        changes: impl IntoIterator<Item = (i32, i32, Cell)>,
    ) -> Option<Op> {
        if self.locked() {
            return None;
        }
        let grid = self.doc.cel(self.layer, frame)?;
        let mut merged: BTreeMap<(u32, u32), Cell> = BTreeMap::new();
        for (x, y, cell) in changes {
            if grid.in_bounds(x, y) {
                merged.insert((y as u32, x as u32), cell);
            }
        }
        let changes: Vec<CellChange> = merged
            .into_iter()
            .filter(|&((y, x), cell)| grid.get(x as i32, y as i32) != Some(cell))
            .map(|((y, x), cell)| CellChange { x, y, cell })
            .collect();
        (!changes.is_empty()).then_some(Op::SetCells {
            layer: self.layer,
            frame,
            changes,
        })
    }

    /// The edit that gives each cell at `points` of the frame `frame` the cell `rule` makes of
    /// it: the one place where a painting tool reads the cells it aims at.
    fn rule_edit(
        &self,
        frame: usize,
        points: &[(i32, i32)],
        rule: impl Fn(Cell) -> Cell,
    ) -> Option<Op> {
        let grid = self.doc.cel(self.layer, frame)?;
        self.cell_edit(
            frame,
            points
                .iter()
                .filter_map(|&(x, y)| grid.get(x, y).map(|target| (x, y, rule(target)))),
        )
    }

    /// Applies `rule` to the cells at `points` as one edit.
    fn write_with(&mut self, points: &[(i32, i32)], rule: impl Fn(Cell) -> Cell) {
        if let Some(op) = self.rule_edit(self.frame, points, rule) {
            self.commit(op);
        }
    }

    /// The edit that gives each cell of `writes` of the frame `frame` the cell `rule` makes of it
    /// for the copy that writes it: `rule_edit`, for a gesture and its reflections.
    fn mirrored_edit(
        &self,
        frame: usize,
        writes: &[((i32, i32), Reflection)],
        rule: impl Fn(Reflection, Cell) -> Cell,
    ) -> Option<Op> {
        let grid = self.doc.cel(self.layer, frame)?;
        self.cell_edit(
            frame,
            writes.iter().filter_map(|&((x, y), reflection)| {
                grid.get(x, y)
                    .map(|target| (x, y, rule(reflection, target)))
            }),
        )
    }

    /// `glyph` as the copy `reflection` paints it: turned by each of its flips.
    fn reflected_glyph(&self, glyph: Option<GlyphId>, reflection: Reflection) -> Option<GlyphId> {
        glyph.map(|id| {
            reflection.turns().iter().fold(id, |id, &turn| {
                crate::turn::turned_glyph(&self.doc.font, id, turn)
            })
        })
    }

    /// The rule of the brush for each copy of a gesture that writes `writes`, its glyph turned
    /// for each copy; its free colors join the palette only when a cell takes them.
    fn brush_rule(
        &mut self,
        writes: &[((i32, i32), Reflection)],
    ) -> impl Fn(Reflection, Cell) -> Cell + use<> {
        let points: Vec<(i32, i32)> = writes.iter().map(|&(point, _)| point).collect();
        let brush = self.resolve_brush(&points, self.brush.glyph);
        let brushes = Reflection::ALL.map(|reflection| Brush {
            glyph: self.reflected_glyph(brush.glyph, reflection),
            ..brush
        });
        let mask = self.mask;
        move |reflection, target| painted(mask, brushes[reflection.index()])(target)
    }

    /// The cells the pencil or eraser stroke in progress writes along `points`, with the copy
    /// that writes each; the stroke remembers the cells their owner wrote.
    fn stroke_writes(&mut self, points: &[(i32, i32)]) -> Vec<((i32, i32), Reflection)> {
        let mirror = self.doc.mirror();
        let Some(Gesture::Pointer(drag)) = &self.gesture else {
            return Vec::new();
        };
        let cells = self.tip_cells(Some(drag.tool), points);
        let Some(Gesture::Pointer(drag)) = &mut self.gesture else {
            return Vec::new();
        };
        mirrored_writes(mirror, drag.start, &mirror.copies(&cells), &mut drag.owned)
    }

    /// `points` each widened to the footprint of the tip of `tool`, every cell once, in the order
    /// it first appears. A tool without a tip, or a tip of one cell, leaves `points` as they are.
    /// The footprint is not cut to the canvas: the cells outside are ignored when written, and
    /// their reflections may still land inside.
    fn tip_cells(&self, tool: Option<Tool>, points: &[(i32, i32)]) -> Vec<(i32, i32)> {
        let tip = tool.and_then(|tool| self.tip(tool));
        let Some(tip) = tip.filter(|tip| tip.size > 1) else {
            return points.to_vec();
        };
        widened(points, &footprint(tip, self.doc.geometry()))
    }

    /// Paints the pencil stroke in progress along `points`, with its reflections: the cells join
    /// its step. A stroke that misses the canvas changes nothing.
    fn stroke_brush(&mut self, points: &[(i32, i32)]) {
        let writes = self.stroke_writes(points);
        let rule = self.brush_rule(&writes);
        if let Some(op) = self.mirrored_edit(self.frame, &writes, rule) {
            self.record(op);
        }
    }

    /// Erases along `points` for the eraser stroke in progress, with its reflections: the cells
    /// join its step.
    fn stroke_erase(&mut self, points: &[(i32, i32)]) {
        let writes = self.stroke_writes(points);
        let rule = erased(self.mask);
        if let Some(op) = self.mirrored_edit(self.frame, &writes, |_, target| rule(target)) {
            self.record(op);
        }
    }

    /// Paints with the brush the cells of `writes`, each turned for the copy that writes it, as
    /// one edit.
    fn paint_writes(&mut self, writes: &[((i32, i32), Reflection)]) {
        let rule = self.brush_rule(writes);
        if let Some(op) = self.mirrored_edit(self.frame, writes, rule) {
            self.commit(op);
        }
    }

    /// Paints the cells of a box's `writes` as one edit: the frame cells their joined glyph, the
    /// inside the brush glyph turned for the copy that writes it, both with the brush colors
    /// through the mask.
    fn paint_box_writes(&mut self, writes: &[ShapeWrite]) {
        let (framed, inside): (Vec<ShapeWrite>, Vec<ShapeWrite>) =
            writes.iter().partition(|&&(_, _, glyph)| glyph.is_some());
        // The free colors join the palette when a cell takes them; every frame cell has a glyph.
        let frame_points: Vec<(i32, i32)> = framed.iter().map(|&(cell, _, _)| cell).collect();
        let frame_glyph = framed.first().and_then(|&(_, _, glyph)| glyph);
        self.resolve_brush(&frame_points, frame_glyph);
        let inside: Vec<((i32, i32), Reflection)> = inside
            .iter()
            .map(|&(cell, reflection, _)| (cell, reflection))
            .collect();
        let rule = self.brush_rule(&inside);
        let (mask, brush) = (self.mask, self.brush);
        let op = {
            let Some(grid) = self.doc.cel(self.layer, self.frame) else {
                return;
            };
            self.cell_edit(
                self.frame,
                writes.iter().filter_map(|&((x, y), reflection, glyph)| {
                    let target = grid.get(x, y)?;
                    let cell = match glyph {
                        Some(glyph) => painted(
                            mask,
                            Brush {
                                glyph: Some(glyph),
                                ..brush
                            },
                        )(target),
                        None => rule(reflection, target),
                    };
                    Some((x, y, cell))
                }),
            )
        };
        if let Some(op) = op {
            self.commit(op);
        }
    }

    /// Whether filling at `point` would change the pressed cell of at least one copy, a free
    /// color the result takes counting as a change. A press off the canvas never fills, even
    /// where a reflection would land on it: the band around the canvas is not for painting.
    /// Looking does not register a free color: a no-op fill must leave the document and history
    /// alone.
    fn can_fill(&self, point: (i32, i32)) -> bool {
        if self.locked() {
            return false;
        }
        let Some(grid) = self
            .doc
            .cel(self.layer, self.frame)
            .filter(|grid| grid.in_bounds(point.0, point.1))
        else {
            return false;
        };
        let mirror = self.doc.mirror();
        mirror.reflections().into_iter().any(|reflection| {
            let (x, y) = mirror.reflect(reflection, point);
            grid.get(x, y).is_some_and(|target| {
                self.brush_changes(target, self.reflected_glyph(self.brush.glyph, reflection))
            })
        })
    }

    /// Whether the brush with `glyph` would change `target`, a free color the result takes
    /// counting as a change.
    fn brush_changes(&self, target: Cell, glyph: Option<GlyphId>) -> bool {
        let free_fg = self
            .free_fg
            .filter(|_| self.mask.takes_brush_fg(target, glyph.is_some()));
        let free_bg = self.free_bg.filter(|_| self.mask.has(Channel::Background));
        let palette = &self.doc.palette;
        let fg = match free_fg {
            Some(rgb) => match palette.find(rgb) {
                Some(id) => id,
                None => return true,
            },
            None => self.brush.fg,
        };
        let bg = match free_bg {
            Some(rgb) => match palette.find(rgb) {
                Some(id) => Some(id),
                None => return true,
            },
            None => self.brush.bg,
        };
        Cell::from(self.mask.paint(Look::from(target), Brush { glyph, fg, bg })) != target
    }

    /// Fills at `point`: the cells equal to the pressed one on the channels of the mask, touching
    /// it or, with `fill.everywhere`, anywhere in the cel, and with `fill.all_frames` in every
    /// frame of the layer. Each copy of the mirror does the same from its reflected cell with its
    /// turned glyph, unless that cell is off the canvas; every region is found on the drawing as
    /// it was before the click, then the shared-cell rule picks the copy of each cell. One undo
    /// step, which returns to the layer and frame it started on; the fills of one drag share
    /// that step. Cells equal on the masked channels are written alike, so the free colors are
    /// resolved on the pressed cells alone. A no-op fill leaves the document, the palette and
    /// the history alone.
    fn fill(&mut self, point: (i32, i32)) {
        if !self.can_fill(point) {
            return;
        }
        self.finish_palette_edit();
        let (layer, home) = (self.layer, self.frame);
        let mirror = self.doc.mirror();
        let Some(grid) = self.doc.cel(layer, home) else {
            return;
        };
        let presses: Vec<(Reflection, (i32, i32), Cell)> = mirror
            .reflections()
            .into_iter()
            .filter_map(|reflection| {
                let at = mirror.reflect(reflection, point);
                grid.get(at.0, at.1).map(|model| (reflection, at, model))
            })
            .collect();
        let pressed: Vec<((i32, i32), Reflection)> = presses
            .iter()
            .map(|&(reflection, at, _)| (at, reflection))
            .collect();
        let rule = self.brush_rule(&pressed);
        let frames = if self.fill.everywhere && self.fill.all_frames {
            0..self.doc.frames().len()
        } else {
            home..home + 1
        };
        let mut edits = Vec::new();
        let first = frames.start;
        for frame in frames {
            // A block's drawing is filled once, from the first of its frames the fill meets.
            if frame != first
                && self
                    .doc
                    .block(layer, frame)
                    .is_some_and(|block| block.start != frame)
            {
                continue;
            }
            let Some(grid) = self.doc.cel(layer, frame) else {
                continue;
            };
            // A selection keeps the fill inside it, as a fence: a press outside fills nothing.
            let selection = self.selection.as_ref();
            let inside = |cell: (i32, i32)| selection.is_none_or(|region| region.contains(cell));
            let copies: Vec<(Reflection, Vec<(i32, i32)>)> = presses
                .iter()
                .map(|&(reflection, at, model)| {
                    let region = if !inside(at) {
                        Vec::new()
                    } else if self.fill.everywhere {
                        let mut found = matching_cells(grid, model, self.mask);
                        found.retain(|&cell| inside(cell));
                        found
                    } else {
                        flood_cells_within(grid, at, self.mask, inside)
                    };
                    (reflection, region)
                })
                .collect();
            let writes = mirrored_writes(mirror, point, &copies, &mut BTreeSet::new());
            edits.extend(self.mirrored_edit(frame, &writes, &rule));
        }
        if edits.is_empty() {
            return;
        }
        let apply = |session: &mut Self| {
            session.history.set_home(Spot::Cel { layer, frame: home });
            for edit in edits {
                session.record(edit);
            }
        };
        // A fill drag holds its own step open (see `Gesture::groups`).
        if self.drag().is_some_and(|drag| drag.tool == Tool::Fill) {
            apply(self);
        } else {
            self.one_step(apply);
        }
    }

    fn pick(&mut self, point: (i32, i32)) {
        let cell = self
            .doc
            .cel(self.layer, self.frame)
            .and_then(|grid| grid.get(point.0, point.1));
        let Some(cell) = cell.filter(|cell| !cell.is_empty()) else {
            return;
        };
        if let Some(ink) = cell.ink {
            self.brush.glyph = Some(ink.glyph);
            self.brush.fg = ink.fg;
        } else {
            self.brush.glyph = None;
        }
        self.brush.bg = cell.bg;
        self.free_fg = None;
        self.free_bg = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Font, Outline, Palette, ellipse_cells, filled_ellipse_cells, filled_rect_cells, rect_cells,
    };

    fn document() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
        Document::new(6, 4, font).unwrap()
    }

    fn session() -> Session {
        Session::new(document())
    }

    fn at(session: &Session, x: i32, y: i32) -> Cell {
        session.doc().cel(0, 0).unwrap().get(x, y).unwrap()
    }

    /// `cells` as the preview gives them without a mirror: each written by the gesture itself.
    fn itself(cells: Vec<(i32, i32)>) -> Vec<((i32, i32), Reflection)> {
        cells
            .into_iter()
            .map(|cell| (cell, Reflection::Itself))
            .collect()
    }

    fn click(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    fn drag(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    fn painted(session: &Session) -> usize {
        session
            .doc()
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .filter(|c| !c.is_empty())
            .count()
    }

    #[test]
    fn the_initial_brush_is_usable() {
        let s = session();
        assert_eq!(s.brush.glyph, Some(GlyphId(35)));
        assert_eq!(
            s.doc().palette.get(s.brush.fg),
            Some(Rgb::new(255, 255, 255))
        );
        assert_eq!(s.brush.bg, None);
        assert_eq!(s.tool, Tool::Pencil);
    }

    #[test]
    fn without_white_the_brush_takes_the_last_color() {
        let mut doc = document();
        doc.palette = Palette::from_colors(vec![Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)]);
        assert_eq!(Session::new(doc).brush.fg, ColorId(1));
    }

    #[test]
    fn pencil_paints_the_brush_cell() {
        let mut s = session();
        s.brush.bg = Some(ColorId(1));
        click(&mut s, 2, 1);
        let expected = Cell {
            ink: Some(Ink {
                glyph: GlyphId(35),
                fg: s.brush.fg,
            }),
            bg: Some(ColorId(1)),
        };
        assert_eq!(at(&s, 2, 1), expected);
        assert_eq!(s.revision(), 1);
    }

    #[test]
    fn a_pencil_stroke_has_no_gaps_and_undoes_as_one_step() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        assert_eq!(painted(&s), 6);
        s.undo();
        assert_eq!(painted(&s), 0);
        assert!(!s.can_undo());
        s.redo();
        assert_eq!(painted(&s), 6);
    }

    #[test]
    fn eraser_clears_cells() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Eraser;
        drag(&mut s, (1, 0), (2, 0));
        assert_eq!(painted(&s), 4);
        assert!(at(&s, 1, 0).is_empty());
    }

    #[test]
    fn shift_click_draws_a_straight_line_from_the_end_of_the_last_stroke() {
        let mut s = session();
        assert_eq!(s.stroke_end(), None);
        click(&mut s, 0, 0);
        assert_eq!(s.stroke_end(), Some((0, 0)));
        s.set_straight_strokes(true);
        click(&mut s, 3, 3);
        assert_eq!(painted(&s), 4, "(0,0) to (3,3) on the diagonal");
        for i in 0..4 {
            assert!(!at(&s, i, i).is_empty());
        }
        assert_eq!(
            s.stroke_end(),
            Some((3, 3)),
            "the next line goes on from there"
        );
        s.undo();
        assert_eq!(painted(&s), 1, "the line is one step of its own");
    }

    #[test]
    fn shift_click_before_any_stroke_paints_the_pressed_cell() {
        let mut s = session();
        s.set_straight_strokes(true);
        click(&mut s, 2, 1);
        assert_eq!(painted(&s), 1);
    }

    #[test]
    fn the_eraser_draws_straight_too() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Eraser;
        click(&mut s, 1, 0);
        s.set_straight_strokes(true);
        click(&mut s, 4, 0);
        assert_eq!(
            painted(&s),
            2,
            "(1,0) to (4,0) erased, (0,0) and (5,0) left"
        );
    }

    #[test]
    fn a_shift_drag_keeps_to_the_row_it_first_leans_to() {
        let mut s = session();
        s.set_straight_strokes(true);
        s.pointer_down(0, 1);
        s.pointer_drag(2, 2);
        s.pointer_drag(5, 3);
        s.pointer_up(5, 3);
        assert_eq!(painted(&s), 6, "row 1, from column 0 to 5");
        assert!((0..6).all(|x| !at(&s, x, 1).is_empty()));
        assert_eq!(s.stroke_end(), Some((5, 1)), "the stroke ends on its row");
    }

    #[test]
    fn a_shift_drag_keeps_to_the_column_it_first_leans_to() {
        let mut s = session();
        s.set_straight_strokes(true);
        s.pointer_down(2, 0);
        s.pointer_drag(3, 2);
        s.pointer_drag(0, 3);
        s.pointer_up(0, 3);
        assert_eq!(painted(&s), 4, "column 2, from row 0 to 3");
        assert!((0..4).all(|y| !at(&s, 2, y).is_empty()));
    }

    #[test]
    fn without_shift_a_drag_goes_where_the_pointer_goes() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_drag(3, 3);
        s.pointer_up(3, 3);
        assert!(!at(&s, 3, 3).is_empty());
    }

    #[test]
    fn rect_draws_an_outline() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (1, 0), (4, 3));
        assert_eq!(painted(&s), 12);
        assert!(at(&s, 2, 1).is_empty());
    }

    /// A 10 by 8 drawing whose cells are `cell_w` by `cell_h` pixels.
    fn sized_session(cell_w: u32, cell_h: u32) -> Session {
        let mut font = Font::new(cell_w, cell_h).unwrap();
        let pixels = vec![true; (cell_w * cell_h) as usize];
        font.insert(GlyphId(35), Some('#'), pixels).unwrap();
        Session::new(Document::new(10, 8, font).unwrap())
    }

    fn painted_cells(session: &Session) -> std::collections::BTreeSet<(i32, i32)> {
        let cel = session.doc().cel(0, 0).unwrap();
        let mut cells = std::collections::BTreeSet::new();
        for y in 0..session.doc().rows() as i32 {
            for x in 0..session.doc().cols() as i32 {
                if !cel.get(x, y).unwrap().is_empty() {
                    cells.insert((x, y));
                }
            }
        }
        cells
    }

    fn inside(cells: Vec<(i32, i32)>) -> std::collections::BTreeSet<(i32, i32)> {
        cells
            .into_iter()
            .filter(|&(x, y)| (0..10).contains(&x) && (0..8).contains(&y))
            .collect()
    }

    #[test]
    fn an_ellipse_paints_its_outline_on_release() {
        let mut s = sized_session(1, 1);
        s.tool = Tool::Ellipse;
        drag(&mut s, (0, 0), (6, 4));
        assert_eq!(painted_cells(&s), inside(ellipse_cells((0, 0), (6, 4))));
        s.undo();
        assert!(painted_cells(&s).is_empty(), "one undo step");
    }

    #[test]
    fn filled_fills_rectangle_and_ellipse() {
        let mut s = sized_session(1, 1);
        s.filled = true;
        s.tool = Tool::Rect;
        drag(&mut s, (0, 0), (4, 3));
        assert_eq!(painted_cells(&s), inside(filled_rect_cells((0, 0), (4, 3))));
        s.undo();
        s.tool = Tool::Ellipse;
        drag(&mut s, (0, 0), (6, 4));
        assert_eq!(
            painted_cells(&s),
            inside(filled_ellipse_cells((0, 0), (6, 4)))
        );
    }

    #[test]
    fn shift_makes_the_box_square_on_screen() {
        let mut s = sized_session(8, 16);
        s.set_square_shapes(true);
        s.tool = Tool::Rect;
        s.pointer_down(0, 0);
        s.pointer_drag(5, 3);
        assert_eq!(s.preview(), itself(rect_cells((0, 0), (7, 3))));
        s.pointer_up(5, 3);
        assert_eq!(painted_cells(&s), inside(rect_cells((0, 0), (7, 3))));
    }

    #[test]
    fn shift_released_before_the_release_is_not_square() {
        let mut s = sized_session(8, 16);
        s.set_square_shapes(true);
        s.tool = Tool::Rect;
        s.pointer_down(0, 0);
        s.pointer_drag(5, 3);
        s.set_square_shapes(false);
        s.pointer_up(5, 3);
        assert_eq!(painted_cells(&s), inside(rect_cells((0, 0), (5, 3))));
    }

    #[test]
    fn an_ellipse_previews_and_escape_cancels_it() {
        let mut s = sized_session(1, 1);
        s.tool = Tool::Ellipse;
        s.pointer_down(1, 1);
        s.pointer_drag(7, 5);
        assert_eq!(s.preview(), itself(ellipse_cells((1, 1), (7, 5))));
        assert!(painted_cells(&s).is_empty(), "nothing before release");
        assert!(s.cancel_pointer_gesture());
        assert!(s.preview().is_empty());
        assert!(painted_cells(&s).is_empty());
    }

    #[test]
    fn shift_near_the_edge_is_cut_without_panic() {
        let mut s = sized_session(8, 16);
        s.set_square_shapes(true);
        s.tool = Tool::Ellipse;
        drag(&mut s, (8, 6), (0, 0));
        let first = painted_cells(&s);
        assert!(!first.is_empty());
        drag(&mut s, (8, 6), (-50, -50));
        assert!(painted_cells(&s).len() >= first.len());
    }

    #[test]
    fn filled_follows_the_tool_settings() {
        let mut s = session();
        s.filled = true;
        let settings = s.tool_settings();
        assert!(settings.filled);
        let mut other = session();
        assert!(!other.filled);
        other.adopt_tool_settings(settings);
        assert!(other.filled);
    }

    #[test]
    fn fill_replaces_the_connected_region() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (0, 0), (3, 3));
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        click(&mut s, 1, 1);
        assert_eq!(at(&s, 1, 1).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(at(&s, 2, 2).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(
            at(&s, 0, 0).ink.unwrap().glyph,
            GlyphId(35),
            "the outline is untouched"
        );
        assert!(at(&s, 5, 0).is_empty(), "outside the outline is untouched");
    }

    #[test]
    fn a_fill_drag_fills_each_new_cell_once_and_undoes_in_one_step() {
        let mut s = session();
        drag(&mut s, (2, 0), (2, 3));
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        s.pointer_down(0, 0);
        assert_eq!(at(&s, 1, 3).ink.unwrap().glyph, GlyphId(65));
        assert!(at(&s, 5, 0).is_empty(), "the press fills only its region");
        // The pointer jumps from x = 0 to 4: the column it crosses is filled too.
        s.pointer_drag(4, 0);
        for (x, y) in [(2, 1), (3, 0), (5, 3)] {
            assert_eq!(
                at(&s, x, y).ink.unwrap().glyph,
                GlyphId(65),
                "cell {x}, {y}"
            );
        }
        let revision = s.revision();
        s.pointer_drag(0, 0);
        s.pointer_drag(5, 3);
        assert_eq!(
            s.revision(),
            revision,
            "cells already handled fill nothing again"
        );
        s.pointer_up(5, 3);
        s.undo();
        assert_eq!(painted(&s), 4, "one undo takes the whole gesture back");
        assert_eq!(at(&s, 2, 0).ink.unwrap().glyph, GlyphId(35));
    }

    #[test]
    fn a_fill_drag_that_starts_on_a_filled_cell_fills_the_next_one() {
        let mut s = session();
        s.brush.glyph = Some(GlyphId(65));
        drag(&mut s, (0, 0), (0, 3));
        s.tool = Tool::Fill;
        let revision = s.revision();
        s.pointer_down(0, 0);
        assert_eq!(s.revision(), revision, "the press fills nothing");
        s.pointer_drag(1, 0);
        s.pointer_up(1, 0);
        assert_eq!(painted(&s), 24);
        s.undo();
        assert_eq!(painted(&s), 4, "the pencil stroke stays");
    }

    #[test]
    fn picker_loads_the_brush_from_a_cell() {
        let mut s = session();
        s.brush = Brush {
            glyph: Some(GlyphId(65)),
            fg: ColorId(4),
            bg: Some(ColorId(2)),
        };
        click(&mut s, 0, 0);
        s.brush = Brush {
            glyph: Some(GlyphId(35)),
            fg: ColorId(15),
            bg: None,
        };
        s.tool = Tool::Picker;
        click(&mut s, 3, 3);
        assert_eq!(
            s.brush.glyph,
            Some(GlyphId(35)),
            "an empty cell leaves the brush alone"
        );
        click(&mut s, 0, 0);
        assert_eq!(
            s.brush,
            Brush {
                glyph: Some(GlyphId(65)),
                fg: ColorId(4),
                bg: Some(ColorId(2))
            }
        );
    }

    #[test]
    fn a_locked_layer_ignores_painting() {
        let mut doc = document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Fill;
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
        assert!(!s.can_undo());
    }

    #[test]
    fn gestures_outside_the_canvas_are_clipped() {
        let mut s = session();
        drag(&mut s, (-3, 1), (9, 1));
        assert_eq!(painted(&s), 6);
        let after_line = painted(&s);
        let revision = s.revision();
        s.tool = Tool::Rect;
        drag(&mut s, (-100, -100), (100, 100));
        assert_eq!(
            painted(&s),
            after_line,
            "the outline lies outside the canvas"
        );
        assert_eq!(s.revision(), revision, "nothing was painted");
        s.tool = Tool::Fill;
        click(&mut s, -1, -1);
        assert_eq!(painted(&s), after_line);
        assert_eq!(
            s.revision(),
            revision,
            "a fill outside the canvas does nothing"
        );
        s.tool = Tool::Picker;
        click(&mut s, 99, 99);
        assert_eq!(
            s.revision(),
            revision,
            "picking outside the canvas does nothing"
        );
        s.pointer_drag(1, 1);
        s.pointer_up(1, 1);
        assert_eq!(painted(&s), after_line);
        assert_eq!(s.revision(), revision, "a stray release does nothing");
    }

    #[test]
    fn an_invalid_brush_paints_nothing() {
        let mut s = session();
        s.brush.glyph = Some(GlyphId(999));
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
    }

    #[test]
    fn palette_edits_are_undoable_and_added_colors_are_reused() {
        let mut s = session();
        let id = s.add_color(Rgb::new(1, 2, 3));
        assert_eq!(id, ColorId(64));
        assert_eq!(s.add_color(Rgb::new(1, 2, 3)), id);
        s.set_palette_color(id, Rgb::new(9, 9, 9));
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(9, 9, 9)));
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(1, 2, 3)));
    }

    #[test]
    fn layer_and_frame_selection_is_validated() {
        let mut doc = document();
        doc.add_layer("Top");
        let mut s = Session::new(doc);
        assert!(s.set_layer(1));
        assert!(!s.set_layer(2));
        assert!(!s.set_frame(1));
        assert_eq!((s.layer(), s.frame()), (1, 0));
        click(&mut s, 0, 0);
        assert!(s.doc().cel(0, 0).unwrap().get(0, 0).unwrap().is_empty());
        assert!(!s.doc().cel(1, 0).unwrap().get(0, 0).unwrap().is_empty());
    }

    #[test]
    fn the_selection_stays_the_same_cells_on_another_frame() {
        let mut s = session();
        s.insert_frame(false).unwrap();
        select(&mut s, (1, 1), (3, 2));
        let made = s.selection().cloned();
        assert!(s.set_frame(0));
        assert_eq!(s.selection(), made.as_ref());
    }

    #[test]
    fn shift_and_alt_keep_what_the_two_shapes_share() {
        let mut s = session();
        select(&mut s, (0, 0), (2, 2));
        s.set_combine(Combine::Intersect);
        select(&mut s, (1, 1), (4, 3));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 1,
                y: 1,
                w: 2,
                h: 2
            }))
        );
        s.set_combine(Combine::Intersect);
        select(&mut s, (5, 0), (5, 0));
        assert_eq!(s.selection(), None, "nothing shared, nothing left");
    }

    #[test]
    fn a_tool_that_draws_drops_the_selection_the_fill_keeps_it() {
        let mut s = session();
        select(&mut s, (0, 0), (1, 1));
        s.set_tool(Tool::Fill);
        assert!(s.selection().is_some(), "the fill paints inside it");
        s.set_tool(Tool::Gradient);
        s.set_tool(Tool::Picker);
        assert!(s.selection().is_some());
        s.set_tool(Tool::Pencil);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn choosing_a_tool_that_draws_puts_floating_cells_down() {
        let mut s = session();
        put(&mut s, 0, 0, 65);
        select(&mut s, (0, 0), (0, 0));
        s.copy();
        s.paste(2, 0);
        assert!(s.has_floating_selection());
        s.set_tool(Tool::Rect);
        assert!(!s.has_floating_selection());
        assert_eq!(glyph_at(&s, 2, 0), Some(65), "put down where it was pasted");
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn the_fill_stays_inside_the_selection() {
        let mut s = session();
        select(&mut s, (1, 1), (2, 2));
        s.set_tool(Tool::Fill);
        s.brush.glyph = Some(GlyphId(35));
        click(&mut s, 1, 1);
        for y in 0..4 {
            for x in 0..6 {
                let inside = (1..=2).contains(&x) && (1..=2).contains(&y);
                assert_eq!(glyph_at(&s, x, y).is_some(), inside, "({x}, {y})");
            }
        }
        click(&mut s, 5, 3);
        assert_eq!(glyph_at(&s, 5, 3), None, "a press outside fills nothing");
    }

    #[test]
    fn the_fill_everywhere_stays_inside_the_selection_too() {
        let mut s = session();
        select(&mut s, (0, 0), (0, 3));
        s.set_tool(Tool::Fill);
        s.fill.everywhere = true;
        s.brush.glyph = Some(GlyphId(35));
        click(&mut s, 0, 0);
        assert_eq!(glyph_at(&s, 0, 3), Some(35));
        assert_eq!(glyph_at(&s, 3, 3), None);
    }

    #[test]
    fn reselect_brings_back_the_selection_dropped() {
        let mut s = session();
        assert!(!s.can_reselect());
        select(&mut s, (1, 1), (2, 2));
        let made = s.selection().cloned();
        s.clear_selection();
        assert_eq!(s.selection(), None);
        s.reselect();
        assert_eq!(s.selection(), made.as_ref());
        s.set_tool(Tool::Pencil);
        s.reselect();
        assert_eq!(s.selection(), made.as_ref(), "after a tool dropped it too");
    }

    #[test]
    fn invert_selects_what_the_selection_leaves_out() {
        let mut s = session();
        s.invert_selection();
        assert_eq!(
            s.selection(),
            Region::rect(0, 0, 6, 4).as_ref(),
            "none: all"
        );
        s.clear_selection();
        select(&mut s, (0, 0), (5, 2));
        s.invert_selection();
        let cells: Vec<(i32, i32)> = s.selection().unwrap().cells().collect();
        assert_eq!(cells, (0..6).map(|x| (x, 3)).collect::<Vec<_>>());
        s.select_all();
        s.invert_selection();
        assert_eq!(s.selection(), None, "all: none");
    }

    #[test]
    fn fill_selection_paints_every_selected_cell_in_one_step() {
        let mut s = session();
        select(&mut s, (1, 1), (2, 1));
        s.brush.glyph = Some(GlyphId(35));
        s.fill_selection();
        assert_eq!(glyph_at(&s, 1, 1), Some(35));
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(glyph_at(&s, 3, 1), None);
        s.undo();
        assert_eq!(glyph_at(&s, 1, 1), None);
    }

    #[test]
    fn layer_via_copy_and_cut_put_the_cells_on_a_new_layer_above() {
        let mut s = session();
        put(&mut s, 1, 1, 65);
        put(&mut s, 4, 3, 65);
        select(&mut s, (0, 0), (2, 2));
        s.layer_via(false).unwrap();
        assert_eq!((s.doc().layers().len(), s.layer()), (2, 1));
        let on_new = |s: &Session, x, y| !s.doc().cel(1, 0).unwrap().get(x, y).unwrap().is_empty();
        assert!(on_new(&s, 1, 1), "copied");
        assert!(!on_new(&s, 4, 3), "only what was selected");
        assert!(
            !s.doc().cel(0, 0).unwrap().get(1, 1).unwrap().is_empty(),
            "a copy"
        );
        assert!(
            s.selection().is_some(),
            "the selection stays, on the new layer"
        );
        s.undo();
        assert_eq!(s.doc().layers().len(), 1, "one step");
        assert!(s.set_layer(0));
        select(&mut s, (0, 0), (2, 2));
        s.layer_via(true).unwrap();
        assert!(on_new(&s, 1, 1));
        assert!(
            s.doc().cel(0, 0).unwrap().get(1, 1).unwrap().is_empty(),
            "cut"
        );
        assert!(!s.doc().cel(0, 0).unwrap().get(4, 3).unwrap().is_empty());
        s.undo();
        assert_eq!(s.doc().layers().len(), 1);
        assert!(
            !s.doc().cel(0, 0).unwrap().get(1, 1).unwrap().is_empty(),
            "back"
        );
    }

    fn scaled(scale_x: f64, scale_y: f64) -> crate::transform::Transform {
        crate::transform::Transform {
            scale_x,
            scale_y,
            angle: 0.0,
        }
    }

    #[test]
    fn a_transformation_floats_until_placed_and_escape_gives_the_cells_back() {
        let mut s = session();
        put(&mut s, 0, 0, 65);
        put(&mut s, 1, 0, 35);
        let before = s.doc().clone();
        select(&mut s, (0, 0), (1, 0));
        s.transform_selection(scaled(-1.0, 1.0), (0, 0));
        assert!(s.is_transforming());
        assert_eq!(s.doc(), &before, "nothing written yet");
        assert_eq!(
            s.selection_preview_at(0, 0).unwrap().ink.unwrap().glyph.0,
            35
        );
        s.clear_selection();
        assert!(!s.has_floating_selection());
        assert_eq!(s.doc(), &before, "Escape gives them back");
        assert!(s.selection().is_some(), "and keeps the selection");
        s.transform_selection(scaled(-1.0, 1.0), (0, 0));
        s.commit_floating();
        assert_eq!(
            (glyph_at(&s, 0, 0), glyph_at(&s, 1, 0)),
            (Some(35), Some(65))
        );
        s.undo();
        assert_eq!(s.doc(), &before, "one undo step");
    }

    #[test]
    fn a_chain_of_transformations_starts_again_from_the_cells_each_time() {
        let mut s = session();
        put(&mut s, 0, 0, 65);
        put(&mut s, 1, 0, 35);
        put(&mut s, 2, 0, 65);
        put(&mut s, 3, 0, 35);
        let before = s.doc().clone();
        select(&mut s, (0, 0), (3, 0));
        s.transform_selection(scaled(0.25, 1.0), (0, 0));
        s.transform_selection(crate::transform::Transform::IDENTITY, (0, 0));
        s.commit_floating();
        assert_eq!(
            s.doc(),
            &before,
            "shrunk to one cell and back: nothing lost"
        );
    }

    #[test]
    fn the_frame_moves_with_the_floating_cells_and_an_offset_moves_the_result() {
        let mut s = session();
        put(&mut s, 1, 1, 65);
        select(&mut s, (1, 1), (1, 1));
        let frame = s.transform_frame().unwrap();
        assert_eq!((frame.x, frame.y, frame.w, frame.h), (1, 1, 1, 1));
        s.transform_selection(scaled(2.0, 1.0), (1, 0));
        let frame = s.transform_frame().unwrap();
        assert_eq!(
            (frame.x, frame.y),
            (1, 1),
            "the box before the transformation"
        );
        assert_eq!(frame.offset, (1, 0));
        // Two cells wide about the middle of (1, 1), a half cell going left: (0, 1) and (1, 1);
        // moved one cell right by the offset: (1, 1) and (2, 1).
        s.commit_floating();
        for x in [1, 2] {
            assert_eq!(glyph_at(&s, x, 1), Some(65), "({x}, 1)");
        }
        assert_eq!(glyph_at(&s, 0, 1), None);
        assert_eq!(glyph_at(&s, 3, 1), None);
    }

    #[test]
    fn a_locked_layer_refuses_a_transformation() {
        let mut s = session();
        put(&mut s, 0, 0, 65);
        select(&mut s, (0, 0), (0, 0));
        let mut doc = s.doc().clone();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        s.select_region(Region::rect(0, 0, 1, 1).unwrap());
        s.transform_selection(scaled(2.0, 2.0), (0, 0));
        assert!(!s.has_floating_selection());
    }

    #[test]
    fn the_selection_stays_the_same_cells_on_another_layer() {
        let mut doc = document();
        doc.add_layer("Top");
        let mut s = Session::new(doc);
        put(&mut s, 2, 1, 65);
        assert!(s.set_layer(1));
        put(&mut s, 2, 1, 65);
        select(&mut s, (1, 1), (3, 2));
        let made = s.selection().cloned();
        assert!(made.is_some());
        assert!(s.set_layer(0), "the selection was made on the wrong layer");
        assert_eq!(s.selection(), made.as_ref(), "kept on the new layer");
        s.delete_selection();
        assert!(s.doc().cel(0, 0).unwrap().get(2, 1).unwrap().is_empty());
        assert!(
            !s.doc().cel(1, 0).unwrap().get(2, 1).unwrap().is_empty(),
            "the deletion acts on the edited layer only"
        );
        assert!(s.set_layer(1));
        assert_eq!(s.selection(), made.as_ref(), "and back again");
    }

    fn put(session: &mut Session, x: i32, y: i32, glyph: u32) {
        session.tool = Tool::Pencil;
        session.brush.glyph = Some(GlyphId(glyph));
        click(session, x, y);
    }

    fn glyph_at(session: &Session, x: i32, y: i32) -> Option<u32> {
        at(session, x, y).ink.map(|ink| ink.glyph.0)
    }

    fn select(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.tool = Tool::Select;
        drag(session, from, to);
    }

    #[test]
    fn select_drag_gives_a_normalized_clipped_rect() {
        let mut s = session();
        select(&mut s, (4, 3), (1, 1));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 1,
                y: 1,
                w: 4,
                h: 3
            }))
        );
        select(&mut s, (5, 0), (20, 20));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 5,
                y: 0,
                w: 1,
                h: 4
            }))
        );
        select(&mut s, (-5, -5), (-1, -1));
        assert_eq!(s.selection(), None);
        s.select_all();
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 0,
                y: 0,
                w: 6,
                h: 4
            }))
        );
        s.clear_selection();
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn the_clipboard_reads_as_text_one_line_per_row() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
        font.insert(GlyphId(7), None, vec![true]).unwrap();
        let mut s = Session::new(Document::new(6, 4, font).unwrap());
        assert_eq!(s.clipboard_text(), None, "nothing copied yet");
        put(&mut s, 0, 0, 65);
        put(&mut s, 0, 1, 7);
        put(&mut s, 1, 1, 35);
        select(&mut s, (0, 0), (1, 1));
        s.copy();
        assert_eq!(s.clipboard_text().as_deref(), Some("A \n?#"));
    }

    #[test]
    fn copy_and_paste_duplicate_a_block_and_skip_empty_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 1, 65);
        put(&mut s, 4, 0, 65);
        select(&mut s, (0, 0), (1, 1));
        s.copy();
        s.paste(3, 0);
        s.commit_floating();
        assert_eq!(glyph_at(&s, 3, 0), Some(35));
        assert_eq!(glyph_at(&s, 4, 1), Some(65));
        assert_eq!(
            glyph_at(&s, 4, 0),
            Some(65),
            "empty clipboard cells do not erase"
        );
        assert_eq!(glyph_at(&s, 0, 0), Some(35), "the source is kept");
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 3,
                y: 0,
                w: 2,
                h: 2
            }))
        );
    }

    #[test]
    fn cut_and_delete_clear_the_selected_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (0, 0));
        s.cut();
        assert_eq!(glyph_at(&s, 0, 0), None);
        s.paste(5, 3);
        s.commit_floating();
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        select(&mut s, (1, 0), (1, 0));
        s.delete_selection();
        assert_eq!(glyph_at(&s, 1, 0), None);
    }

    #[test]
    fn paste_across_the_edge_is_clipped() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.copy();
        s.paste(5, 3);
        s.commit_floating();
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 5,
                y: 3,
                w: 1,
                h: 1
            }))
        );
        s.paste(-1, 0);
        s.commit_floating();
        assert_eq!(glyph_at(&s, 0, 0), Some(65));
        s.paste(50, 50);
        s.commit_floating();
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn move_selection_moves_cells_and_undoes_as_one_step() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 2);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 2), Some(35));
        assert_eq!(glyph_at(&s, 2, 2), Some(65));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 1,
                y: 2,
                w: 2,
                h: 1
            }))
        );
        s.undo();
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(glyph_at(&s, 1, 0), Some(65));
        assert_eq!(glyph_at(&s, 1, 2), None);
    }

    #[test]
    fn moving_onto_its_own_cells_keeps_every_cell() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 0);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 0), Some(35));
        assert_eq!(glyph_at(&s, 2, 0), Some(65));
    }

    #[test]
    fn dragging_inside_the_selection_moves_it() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (1, 1));
        drag(&mut s, (1, 1), (3, 2));
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 2,
                y: 1,
                w: 2,
                h: 2
            }))
        );
    }

    #[test]
    fn moving_off_the_canvas_drops_the_cells_and_the_selection() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(-3, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn dragging_a_selection_on_a_locked_layer_leaves_its_outline_in_place() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        let mut doc = s.into_document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        select(&mut s, (0, 0), (1, 1));
        let resting = s.selection_outline();
        assert!(resting.is_some());
        s.pointer_down(0, 0);
        s.pointer_drag(2, 1);
        assert_eq!(
            s.selection_outline(),
            resting,
            "the outline does not follow"
        );
        s.pointer_up(2, 1);
        assert_eq!(s.selection_outline(), resting);
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
    }

    #[test]
    fn a_locked_layer_ignores_selection_edits() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        let mut doc = s.into_document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(1, 0);
        assert_eq!(
            s.selection(),
            Some(&Region::from(CellRect {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            }))
        );
        s.delete_selection();
        s.cut();
        s.paste(2, 2);
        s.commit_floating();
        s.tool = Tool::Text;
        click(&mut s, 3, 3);
        s.type_char('A');
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(painted(&s), 1);
    }

    #[test]
    fn a_paste_refused_on_a_locked_layer_leaves_a_floating_paste_and_its_notice_alone() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (0, 0));
        s.copy();
        s.paste_system_text("#é", 2, 2);
        let lost = Some(PasteNotice::Lost {
            missing: 1,
            cut: false,
        });
        assert_eq!(s.paste_notice(), lost);
        // The public commands end a floating paste when they lock a layer, so lock it from inside.
        s.doc.layer_mut(0).unwrap().locked = true;
        let (outline, revision) = (s.selection_outline(), s.floating_revision());
        s.paste_system_text("#", 3, 3);
        s.paste(3, 3);
        assert!(s.has_floating_selection());
        assert_eq!(s.selection_outline(), outline);
        assert_eq!(s.floating_revision(), revision);
        assert_eq!(s.paste_notice(), lost);
    }

    #[test]
    fn typing_writes_glyphs_and_moves_the_cursor() {
        let mut s = session();
        s.brush.fg = ColorId(4);
        s.tool = Tool::Text;
        click(&mut s, 1, 1);
        assert_eq!(s.text_cursor().map(|c| (c.x, c.y)), Some((1, 1)));
        s.type_char('A');
        s.type_char('#');
        s.type_char('?');
        assert_eq!(glyph_at(&s, 1, 1), Some(65));
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(at(&s, 1, 1).ink.unwrap().fg, ColorId(4));
        assert_eq!(
            s.text_cursor().map(|c| (c.x, c.y)),
            Some((3, 1)),
            "unknown characters are skipped"
        );
        s.text_newline();
        s.type_char('A');
        assert_eq!(glyph_at(&s, 1, 2), Some(65));
        s.text_backspace();
        assert_eq!(glyph_at(&s, 1, 2), None);
        s.text_backspace();
        assert_eq!(
            s.text_cursor().map(|c| (c.x, c.y)),
            Some((0, 2)),
            "backspace can move left of the text origin"
        );
    }

    #[test]
    fn typing_past_the_edge_or_without_a_cursor_is_harmless() {
        let mut s = session();
        s.type_char('A');
        s.text_newline();
        s.text_backspace();
        assert_eq!(painted(&s), 0);
        s.tool = Tool::Text;
        click(&mut s, 5, 0);
        s.type_char('A');
        s.type_char('A');
        assert_eq!(painted(&s), 1);
        assert_eq!(s.text_cursor().map(|c| c.x), Some(7));
        click(&mut s, -1, 0);
        assert_eq!(s.text_cursor(), None);
    }

    #[test]
    fn a_tool_change_mid_gesture_does_not_change_how_the_gesture_ends() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_drag(3, 0);
        s.tool = Tool::Rect;
        s.pointer_up(5, 3);
        assert_eq!(painted(&s), 4, "the release paints nothing extra");
        s.undo();
        assert_eq!(painted(&s), 0, "the stroke closed as one group");
        assert!(!s.can_undo());
    }

    #[test]
    fn a_lost_pointer_up_does_not_merge_later_edits_into_the_stroke() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_drag(2, 0);
        // No pointer_up: the stroke is abandoned and a new gesture starts.
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        click(&mut s, 5, 3);
        s.undo();
        assert_eq!(painted(&s), 3, "only the fill is reverted");
        assert_eq!(at(&s, 0, 0).ink.unwrap().glyph, GlyphId(35));
        assert!(at(&s, 5, 3).is_empty());
    }

    #[test]
    fn take_dirty_reports_what_changed_since_the_last_call() {
        let mut s = session();
        assert_eq!(
            s.take_dirty(),
            Dirty::All,
            "a new session needs a full draw"
        );
        assert_eq!(s.take_dirty(), Dirty::None);
        click(&mut s, 2, 1);
        drag(&mut s, (4, 3), (5, 3));
        let both = CellRect {
            x: 2,
            y: 1,
            w: 4,
            h: 3,
        };
        assert_eq!(s.take_dirty(), Dirty::Cells(both));
        assert_eq!(s.take_dirty(), Dirty::None);
        let stroke = CellRect {
            x: 4,
            y: 3,
            w: 2,
            h: 1,
        };
        s.undo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.redo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.set_palette_color(ColorId(0), Rgb::new(1, 2, 3));
        assert_eq!(s.take_dirty(), Dirty::All);
    }

    #[test]
    fn a_stroke_on_a_moving_layer_held_still_redraws_its_cells_on_the_canvas_only() {
        use crate::LiveEffect;
        use crate::effects::Effect;
        let mut doc = document();
        doc.layer_mut(0).unwrap().motion.effects = vec![LiveEffect::new(Effect::Wave)];
        let mut s = Session::new(doc);
        let other = ViewId(1);
        s.take_dirty();
        s.take_changes(other);
        s.pointer_down(2, 1);
        assert_eq!(s.still_layer(), Some(0));
        s.take_dirty();
        s.take_changes(other);
        s.pointer_drag(3, 1);
        let cell = CellRect {
            x: 3,
            y: 1,
            w: 1,
            h: 1,
        };
        assert_eq!(
            s.take_dirty(),
            Dirty::Cells(cell),
            "the canvas shows the layer still"
        );
        assert_eq!(
            s.take_changes(other),
            Dirty::All,
            "the other views show it moving"
        );
        s.pointer_up(3, 1);
        assert_eq!(s.still_layer(), None);
        assert!(s.needs_redraw(), "the layer moves again");
        assert_eq!(
            s.take_dirty(),
            Dirty::All,
            "the release redraws everything once"
        );
        assert_eq!(s.take_dirty(), Dirty::None, "and only once");
        // Undone without a gesture, the layer moves again: everything is redrawn.
        s.undo();
        assert_eq!(s.take_dirty(), Dirty::All);
    }

    #[test]
    fn a_gesture_held_still_redraws_everything_once_however_it_ends() {
        use crate::LiveEffect;
        use crate::effects::Effect;
        let mut doc = document();
        doc.add_frame(100);
        doc.layer_mut(0).unwrap().motion.effects = vec![LiveEffect::new(Effect::Wave)];
        let mut s = Session::new(doc);
        type End = fn(&mut Session, i32);
        let ends: [(&str, End); 3] = [
            ("released", |s, y| s.pointer_up(3, y)),
            ("cancelled", |s, _| {
                s.cancel_pointer_gesture();
            }),
            ("another frame", |s, _| {
                s.set_frame(1);
            }),
        ];
        for (y, (how, end)) in (0..).zip(ends) {
            s.take_dirty();
            // Pressed and drawn without the canvas asking in between, as in one frame; each time
            // on cells still blank.
            s.pointer_down(2, y);
            s.pointer_drag(3, y);
            end(&mut s, y);
            assert_eq!(s.still_layer(), None, "{how}");
            assert_eq!(s.take_dirty(), Dirty::All, "{how}: the layer moves again");
            assert_eq!(s.take_dirty(), Dirty::None, "{how}: once");
        }
    }

    #[test]
    fn cells_written_on_a_layer_that_does_not_move_keep_the_motion_revision() {
        use crate::LiveEffect;
        use crate::effects::Effect;
        let mut doc = document();
        doc.add_layer("still");
        doc.layer_mut(0).unwrap().motion.effects = vec![LiveEffect::new(Effect::Wave)];
        let mut s = Session::new(doc);
        assert_ne!(
            s.motion_revision(),
            Session::new(document()).motion_revision(),
            "never the number of another session"
        );
        s.set_layer(1);
        let kept = s.motion_revision();
        click(&mut s, 2, 1);
        assert_eq!(s.motion_revision(), kept, "the layer above does not move");
        s.set_layer(0);
        click(&mut s, 2, 1);
        assert_ne!(s.motion_revision(), kept, "the moving layer changed");
        let kept = s.motion_revision();
        s.undo();
        assert_ne!(s.motion_revision(), kept, "an undo may change anything");
    }

    #[test]
    fn changing_frame_asks_for_a_full_redraw() {
        let mut doc = document();
        doc.add_frame(100);
        let mut s = Session::new(doc);
        s.take_dirty();
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::All);
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::None, "same frame: nothing to redraw");
        assert!(!s.set_frame(9));
        assert_eq!(s.take_dirty(), Dirty::None);
    }

    #[test]
    fn the_selection_outline_follows_the_gesture() {
        let mut s = session();
        s.tool = Tool::Select;
        assert_eq!(s.selection_outline().map(|region| region.bounds()), None);
        s.pointer_down(1, 1);
        s.pointer_drag(9, 2);
        let dragging = Outline {
            x: 1,
            y: 1,
            w: 5,
            h: 2,
        };
        assert_eq!(
            s.selection_outline().map(|region| region.bounds()),
            Some(dragging),
            "clipped while it is drawn"
        );
        s.pointer_up(3, 2);
        let resting = Outline {
            x: 1,
            y: 1,
            w: 3,
            h: 2,
        };
        assert_eq!(
            s.selection_outline().map(|region| region.bounds()),
            Some(resting)
        );
        s.pointer_down(2, 1);
        s.pointer_drag(0, 0);
        let moving = Outline {
            x: -1,
            y: 0,
            w: 3,
            h: 2,
        };
        assert_eq!(
            s.selection_outline().map(|region| region.bounds()),
            Some(moving),
            "may leave the canvas while it moves"
        );
        let unmoved = CellRect {
            x: 1,
            y: 1,
            w: 3,
            h: 2,
        };
        assert_eq!(
            s.selection(),
            Some(&Region::from(unmoved)),
            "nothing moves before release"
        );
        s.pointer_up(0, 0);
        let dropped = Outline {
            x: 0,
            y: 0,
            w: 2,
            h: 2,
        };
        assert_eq!(
            s.selection_outline().map(|region| region.bounds()),
            Some(dropped)
        );
    }

    #[test]
    fn text_goes_to_the_canvas_only_with_the_text_tool_and_a_cursor() {
        let mut s = session();
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(!s.accepts_text(), "no cursor yet");
        click(&mut s, 1, 1);
        assert!(s.accepts_text());
        s.tool = Tool::Pencil;
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(s.accepts_text(), "the cursor survives a tool change");
        s.end_text();
        assert!(!s.accepts_text());
        assert_eq!(s.text_cursor(), None);
    }
}
