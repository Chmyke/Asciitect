//! ROLE: A frame of the document as its visible layers, each with the poses its motion and its
//! groups' give it there and its opacity, the cell a posed layer shows at each cell of the
//! canvas, and the strata of layers that fade as one.
//! INVARIANTS: The identity pose shows a layer as drawn. A pose moves by whole cells; scale and
//! rotation copy whole cells (glyph, colors) from the drawing, read at the middle of each cell of
//! the canvas in pixels, so that cells keep their proportions; the glyph is turned to the nearest
//! quarter. What comes from outside the drawing is transparent; what leaves the canvas is cut.
//! A layer in groups goes through its groups' poses, outermost first, then its own: the same
//! cells as the group's content stacked, then posed as one layer (spec R4 5.1). Before any pose,
//! a cell goes through the live effects of the layer, then of its groups, innermost first
//! (spec R5b): one chain per layer and frame, `effects_at`. A layer whose stack holds a motion
//! effect that moves something (R5c) is read whole instead, once per composition: `Placed::moved`
//! is its final grid, which `placed_grid` gives every reader, and no chain applies to it.

use std::sync::Arc;

use super::Document;
use crate::effects::{Chain, LiveEffect, MotionCache, shown, shown_cached};
use crate::turn::turned_glyph;
use crate::{Cell, CellGeometry, CellPoint, CellRect, Grid, Property, Turn};

/// Where and how a layer is shown at one frame: its motion resolved, positions in whole cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// How far the layer is moved, in cells.
    pub offset: CellPoint,
    /// The size factor, 1 as drawn.
    pub scale: f64,
    /// The turn, in degrees, clockwise.
    pub degrees: f64,
    /// The pivot of scale and rotation, in cells from the middle of the canvas.
    pub anchor: CellPoint,
}

/// How far a source point may fall short of a cell edge, in cells, and still count in the cell
/// past that edge.
/// WHY: away from the quarters, the middle of a cell turned back can come out a hair under the
/// edge it lies on.
const EDGE: f64 = 1e-9;

/// `sin` and `cos` of `degrees`, exact on the quarters so that a quarter turn moves cells exactly.
fn sin_cos(degrees: f64) -> (f64, f64) {
    let quarters = degrees / 90.0;
    if (quarters - quarters.round()).abs() < 1e-12 {
        match (quarters.round() as i64).rem_euclid(4) {
            0 => (0.0, 1.0),
            1 => (1.0, 0.0),
            2 => (0.0, -1.0),
            _ => (-1.0, 0.0),
        }
    } else {
        degrees.to_radians().sin_cos()
    }
}

/// The index of the cell that coordinate `at` (in cells) falls in, if one of `0..len` does.
fn cell_index(at: f64, len: u32) -> Option<u32> {
    let index = (at + EDGE).floor();
    (index >= 0.0 && index < f64::from(len)).then_some(index as u32)
}

impl Pose {
    /// The layer as drawn.
    pub const IDENTITY: Pose = Pose {
        offset: (0, 0),
        scale: 1.0,
        degrees: 0.0,
        anchor: (0, 0),
    };

    /// Whether the pose only moves the layer: no scale, and no turn but whole turns.
    pub fn is_translation(&self) -> bool {
        self.scale == 1.0 && self.degrees % 360.0 == 0.0
    }

    /// Whether the pose shows the layer as drawn.
    pub fn is_identity(&self) -> bool {
        self.is_translation() && self.offset == (0, 0)
    }

    /// The quarter turns the glyphs take, clockwise, from 0 to 3: the nearest to `degrees`.
    pub fn quarter(&self) -> u8 {
        ((self.degrees / 90.0).round() as i64).rem_euclid(4) as u8
    }

    /// The cell of a `cols` by `rows` drawing that cell (`x`, `y`) of the canvas shows under this
    /// pose, with cells of `geo`; `None` when it comes from outside the drawing.
    pub fn source_cell(
        &self,
        geo: &CellGeometry,
        cols: u32,
        rows: u32,
        x: i32,
        y: i32,
    ) -> Option<(u32, u32)> {
        if self.is_translation() {
            let sx = i64::from(x) - i64::from(self.offset.0);
            let sy = i64::from(y) - i64::from(self.offset.1);
            let inside = (0..i64::from(cols)).contains(&sx) && (0..i64::from(rows)).contains(&sy);
            return inside.then_some((sx as u32, sy as u32));
        }
        if self.scale <= 0.0 {
            return None;
        }
        let (cw, ch) = (f64::from(geo.cell_w), f64::from(geo.cell_h));
        // In pixels, y down: the middle of the canvas cell, less the offset, about the pivot.
        let pivot_x = (f64::from(cols) / 2.0 + f64::from(self.anchor.0)) * cw;
        let pivot_y = (f64::from(rows) / 2.0 + f64::from(self.anchor.1)) * ch;
        let dx = (f64::from(x) + 0.5 - f64::from(self.offset.0)) * cw - pivot_x;
        let dy = (f64::from(y) + 0.5 - f64::from(self.offset.1)) * ch - pivot_y;
        // Turned back by `degrees` (clockwise, y down), then shrunk back by the scale.
        let (sin, cos) = sin_cos(self.degrees);
        let qx = (dx * cos + dy * sin) / self.scale;
        let qy = (dy * cos - dx * sin) / self.scale;
        Some((
            cell_index((qx + pivot_x) / cw, cols)?,
            cell_index((qy + pivot_y) / ch, rows)?,
        ))
    }
}

/// The turns that take a glyph through `quarter` quarters, clockwise.
fn turns(quarter: u8) -> &'static [Turn] {
    match quarter % 4 {
        0 => &[],
        1 => &[Turn::RotateRight],
        2 => &[Turn::RotateRight, Turn::RotateRight],
        _ => &[Turn::RotateLeft],
    }
}

/// The poses that bring a layer's drawing to the canvas: its groups', outermost first, then its
/// own, the identities left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Posing {
    poses: Vec<Pose>,
}

impl Posing {
    /// The posing of one pose.
    pub fn single(pose: Pose) -> Self {
        Self {
            poses: if pose.is_identity() {
                Vec::new()
            } else {
                vec![pose]
            },
        }
    }

    /// The poses, outermost first.
    pub fn poses(&self) -> &[Pose] {
        &self.poses
    }

    /// Whether the layer shows as drawn.
    pub fn is_identity(&self) -> bool {
        self.poses.is_empty()
    }

    /// Whether every pose only moves the layer: then `offset` is the whole move.
    pub fn is_translation(&self) -> bool {
        self.poses.iter().all(Pose::is_translation)
    }

    /// How far the poses move the layer, in cells, added up.
    pub fn offset(&self) -> CellPoint {
        self.poses.iter().fold((0, 0), |(x, y), pose| {
            (
                x.saturating_add(pose.offset.0),
                y.saturating_add(pose.offset.1),
            )
        })
    }

    /// The quarter turns the glyphs take, clockwise, from 0 to 3: the poses' added up.
    pub fn quarter(&self) -> u8 {
        self.poses
            .iter()
            .fold(0, |q, pose| (q + pose.quarter()) % 4)
    }

    /// The cell of a `cols` by `rows` drawing that cell (`x`, `y`) of the canvas shows through
    /// every pose, with cells of `geo`; `None` when it comes from outside the drawing.
    pub fn source_cell(
        &self,
        geo: &CellGeometry,
        cols: u32,
        rows: u32,
        x: i32,
        y: i32,
    ) -> Option<(u32, u32)> {
        let mut at = (x, y);
        for pose in &self.poses {
            let (sx, sy) = pose.source_cell(geo, cols, rows, at.0, at.1)?;
            // A cell of a canvas, which holds at most `MAX_CANVAS` cells a side.
            at = (sx as i32, sy as i32);
        }
        let inside = (0..i64::from(cols)).contains(&i64::from(at.0))
            && (0..i64::from(rows)).contains(&i64::from(at.1));
        inside.then_some((at.0 as u32, at.1 as u32))
    }
}

/// One layer of a composition, with its poses and opacity at the composition's frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    /// Index of the layer, bottom first.
    pub layer: usize,
    pub posing: Posing,
    /// Percent, 1 to 100: its own opacity times its groups', rounded.
    pub opacity: u8,
    /// The outermost of the layer and its groups whose own opacity is not full: the layers that
    /// share it fade as one. `None` when all are full.
    pub fading: Option<usize>,
    /// Whether a layer or group inside `fading` fades too: then the layer fades on its own,
    /// in a stratum of its own, rather than merged with its neighbours.
    pub fades_inside: bool,
    /// The colour effects of the layer and its groups at the frame, read before the pose; `None`
    /// when they change nothing. With `moved`, they serve only a cell standing for the drawing's
    /// (a preview): `moved` holds them already.
    pub effects: Option<Arc<Chain>>,
    /// The layer's drawing at the frame through its whole stack and its groups', motion effects
    /// and colour effects alike, before the pose; `None` when no motion effect moves anything
    /// there, and the cells then go through `effects` one by one.
    pub moved: Option<Arc<Grid>>,
}

impl Placed {
    /// The chain the cells of `Document::placed_grid` go through: none for a grid already moved.
    pub(crate) fn cell_effects(&self) -> Option<&Chain> {
        match self.moved {
            Some(_) => None,
            None => self.effects.as_deref(),
        }
    }
}

/// Layers that fade as one, merged by the rule of `flatten`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stratum {
    pub grid: Grid,
    /// Percent, 1 to 100.
    pub opacity: u8,
}

/// A frame as its visible layers, posed.
#[derive(Clone, Debug, PartialEq)]
pub struct Composition {
    pub frame: usize,
    /// The visible layers, top layer first, as `flatten` stacks them.
    pub layers: Vec<Placed>,
}

impl Composition {
    /// Whether a layer shown fades: then the frame is more than its flattened cells.
    pub fn fades(&self) -> bool {
        self.layers.iter().any(|placed| placed.opacity < 100)
    }
}

impl Document {
    /// The pose of layer `layer` at frame `frame`: its motion there, position and anchor rounded
    /// to the nearest cell. The identity for a layer that does not exist or does not move.
    pub fn pose(&self, layer: usize, frame: usize) -> Pose {
        let Some(motion) = self.layers.get(layer).map(|layer| &*layer.motion) else {
            return Pose::IDENTITY;
        };
        if motion.is_neutral() {
            return Pose::IDENTITY;
        }
        let at = frame as f64;
        let point = |property| {
            let [x, y] = motion.value_at(property, at);
            (x.round() as i32, y.round() as i32)
        };
        Pose {
            offset: point(Property::Position),
            anchor: point(Property::Anchor),
            scale: motion.value_at(Property::Scale, at)[0] / 100.0,
            degrees: motion.value_at(Property::Rotation, at)[0],
        }
    }

    /// The poses of layer `layer` and its groups at frame `frame`, outermost first.
    pub fn posing(&self, layer: usize, frame: usize) -> Posing {
        self.posing_below(layer, frame, None)
    }

    /// `posing` with the groups counted up to `top`, not included.
    fn posing_below(&self, layer: usize, frame: usize, top: Option<usize>) -> Posing {
        Posing {
            poses: self
                .chain(layer, top)
                .into_iter()
                .map(|l| self.pose(l, frame))
                .filter(|pose| !pose.is_identity())
                .collect(),
        }
    }

    /// The live effects layer `layer` goes through at frame `frame`: its own, top of its stack
    /// first, then its groups', innermost first. `None` when none is on or none changes a cell.
    pub fn effects_at(&self, layer: usize, frame: usize) -> Option<Arc<Chain>> {
        self.effects_below(layer, frame, None)
    }

    /// `effects_at` with the groups counted up to `top`, not included, as `posing_below`.
    fn effects_below(&self, layer: usize, frame: usize, top: Option<usize>) -> Option<Arc<Chain>> {
        let chain = self.chain(layer, top);
        let stacks = chain.iter().rev().map(|&l| &self.layers[l].motion.effects);
        if stacks
            .clone()
            .all(|stack| stack.iter().all(|live| !live.on))
        {
            return None;
        }
        let made = Chain::of(stacks.flatten(), frame, &self.palette, &self.font);
        (!made.is_identity()).then(|| Arc::new(made))
    }

    /// The live effects of layer `layer` and its groups up to `top` (not included), as
    /// `effects_below` reads them: the layer's, then its groups', innermost first.
    fn stack_below(&self, layer: usize, top: Option<usize>) -> impl Iterator<Item = &LiveEffect> {
        self.chain(layer, top)
            .into_iter()
            .rev()
            .flat_map(|l| self.layers[l].motion.effects.iter())
    }

    /// Whether a motion effect is switched on in the stack of layer `layer` or of its groups.
    pub fn moves(&self, layer: usize) -> bool {
        self.moves_below(layer, None)
    }

    /// `moves`, the groups counted up to `top` (not included), as `stack_below` reads them.
    fn moves_below(&self, layer: usize, top: Option<usize>) -> bool {
        layer < self.layers.len()
            && self
                .stack_below(layer, top)
                .any(|live| live.on && live.effect.moves())
    }

    /// The grid layer `layer` shows at frame `frame` through its stack and its groups' up to `top`
    /// (not included), when a motion effect moves something there (`effects::shown`); the
    /// earlier frames its Trails read come from `cache` when there is one.
    fn moved_below(
        &self,
        layer: usize,
        frame: usize,
        top: Option<usize>,
        cache: Option<&MotionCache>,
    ) -> Option<Arc<Grid>> {
        // A layer without a motion effect on keeps today's path, without collecting its stack.
        if !self.moves_below(layer, top) {
            return None;
        }
        let stack: Vec<&LiveEffect> = self.stack_below(layer, top).collect();
        let cel_at = |f: usize| self.cel(layer, f);
        match cache {
            Some(cache) => shown_cached(
                &stack,
                frame,
                &cel_at,
                &self.palette,
                &self.font,
                cache,
                (layer, top),
            ),
            None => shown(&stack, frame, &cel_at, &self.palette, &self.font),
        }
        .map(Arc::new)
    }

    /// For a drawing of frame `frame` alone (`one_frame`): for each layer whose stack or its
    /// groups' holds a motion effect on, the grid it shows there through its stack and its
    /// groups' up to the outermost of them that holds one; and which layers' stacks that grid
    /// holds, to be emptied. Every layer under a group with a motion effect is baked through
    /// it, so emptying that group's stack takes nothing from a layer not baked. The groups above
    /// hold colour effects only, which still apply to the baked grid as to any cell.
    /// WHY: a motion effect depends on more than its settings at the frame (Wave's travelled
    /// path, Jitter's step, Trails' earlier frames): frozen into a one-frame drawing it would
    /// show other cells.
    pub(super) fn baked(&self, frame: usize) -> (Vec<Option<Grid>>, Vec<bool>) {
        let count = self.layers.len();
        let (mut grids, mut emptied) = (vec![None; count], vec![false; count]);
        let moving = |l: usize| {
            self.layers[l]
                .motion
                .effects
                .iter()
                .any(|live| live.on && live.effect.moves())
        };
        for (layer, baked) in grids.iter_mut().enumerate() {
            if self.layers[layer].group.is_some() {
                continue;
            }
            // Outermost first: the first holding a motion effect is the outermost one.
            let chain = self.chain(layer, None);
            let Some(at) = chain.iter().position(|&l| moving(l)) else {
                continue;
            };
            for &l in &chain[at..] {
                emptied[l] = true;
            }
            let top = self.parent(chain[at]);
            *baked = match self.moved_below(layer, frame, top, None) {
                Some(grid) => Some((*grid).clone()),
                // Nothing moves at this frame: the colour effects of the same stack.
                None => {
                    self.cel(layer, frame)
                        .map(|cel| match self.effects_below(layer, frame, top) {
                            Some(chain) => {
                                let cells = cel.cells().iter().map(|&c| chain.apply(c)).collect();
                                Grid::from_cells(cel.cols(), cel.rows(), cells)
                            }
                            None => cel.clone(),
                        })
                }
            };
        }
        (grids, emptied)
    }

    /// The drawing of `placed` at frame `frame` as the composition reads it: its grid moved by
    /// its stack, else its cel. The only way to the cells of a placed layer; they then go through
    /// `Placed::cell_effects`.
    pub fn placed_grid<'a>(&'a self, placed: &'a Placed, frame: usize) -> Option<&'a Grid> {
        match &placed.moved {
            Some(grid) => Some(grid),
            None => self.cel(placed.layer, frame),
        }
    }

    /// `effects_at` as the screen shows layer `layer` while `only` is in solo: the groups that
    /// hold `only` are left out, as `flatten_rect_only` leaves them out.
    pub fn effects_only(
        &self,
        layer: usize,
        frame: usize,
        only: Option<usize>,
    ) -> Option<Arc<Chain>> {
        self.effects_below(layer, frame, only.and_then(|only| self.parent(only)))
    }

    /// Layer `layer` at frame `frame` with its poses and effects, at full opacity and fading
    /// with nothing: how one layer is read alone (the onion skin, the canvas's own layer).
    pub fn placed_layer(&self, layer: usize, frame: usize) -> Placed {
        self.placed_layer_only(layer, frame, None)
    }

    /// `placed_layer`, its effects as the screen shows them while `only` is in solo
    /// (`effects_only`).
    pub fn placed_layer_only(&self, layer: usize, frame: usize, only: Option<usize>) -> Placed {
        Placed {
            layer,
            posing: self.posing(layer, frame),
            opacity: 100,
            fading: None,
            fades_inside: false,
            effects: self.effects_only(layer, frame, only),
            moved: self.moved_below(layer, frame, only.and_then(|only| self.parent(only)), None),
        }
    }

    /// Layer `layer` and its groups up to `top` (not included), outermost first.
    fn chain(&self, layer: usize, top: Option<usize>) -> Vec<usize> {
        let mut chain: Vec<usize> = self
            .ancestors(layer)
            .take_while(|&group| Some(group) != top)
            .collect();
        chain.reverse();
        chain.push(layer);
        chain
    }

    /// Layer `layer` placed at frame `frame`, its groups counted up to `top` (not included);
    /// `None` when it shows nothing there: a group, or an opacity of 0. `still`, it is read
    /// without its motion effects nor its groups'. `cache` as for `moved_below`.
    fn place(
        &self,
        layer: usize,
        frame: usize,
        top: Option<usize>,
        still: bool,
        cache: Option<&MotionCache>,
    ) -> Option<Placed> {
        if self.layers.get(layer)?.group.is_some() {
            return None;
        }
        let mut opacity = 1.0;
        let (mut fading, mut fades_inside) = (None, false);
        for l in self.chain(layer, top) {
            let own = self.layers[l].motion.opacity.shown(frame);
            opacity *= f64::from(own) / 100.0;
            if own < 100 {
                fades_inside |= fading.is_some();
                fading = fading.or(Some(l));
            }
        }
        let opacity = (opacity * 100.0).round() as u8;
        (opacity > 0).then(|| Placed {
            layer,
            posing: self.posing_below(layer, frame, top),
            opacity,
            fading,
            fades_inside,
            effects: self.effects_below(layer, frame, top),
            moved: if still {
                None
            } else {
                self.moved_below(layer, frame, top, cache)
            },
        })
    }

    /// The visible layers of frame `frame`, top first, each with its poses and opacity there.
    pub(super) fn placed(&self, frame: usize) -> impl Iterator<Item = Placed> + '_ {
        self.placed_with(frame, None, None)
    }

    /// `placed`, layer `still` read without its motion effects (`placed_still`).
    fn placed_with<'s>(
        &'s self,
        frame: usize,
        still: Option<usize>,
        cache: Option<&'s MotionCache>,
    ) -> impl Iterator<Item = Placed> + 's {
        (0..self.layers.len())
            .rev()
            .filter(|&layer| self.shown(layer))
            .filter_map(move |layer| self.place(layer, frame, None, Some(layer) == still, cache))
    }

    /// `placed`, or with `only`, that layer alone whatever its eye says; for a group, its
    /// content as its own eyes show it, through the group's poses and opacity: the screen of a
    /// layer in solo. The groups that hold `only` are left out.
    pub(super) fn placed_only(&self, frame: usize, only: Option<usize>) -> Vec<Placed> {
        self.placed_still(frame, only, None)
    }

    /// `placed_only`, layer `still` (and it alone) read without its motion effects nor its
    /// groups': how the canvas shows the layer under a gesture.
    pub fn placed_still(
        &self,
        frame: usize,
        only: Option<usize>,
        still: Option<usize>,
    ) -> Vec<Placed> {
        self.placed_cached(frame, only, still, None)
    }

    /// `placed_still`, the earlier frames of the Trails read through `cache` when there is one.
    fn placed_cached(
        &self,
        frame: usize,
        only: Option<usize>,
        still: Option<usize>,
        cache: Option<&MotionCache>,
    ) -> Vec<Placed> {
        let Some(only) = only else {
            return self.placed_with(frame, still, cache).collect();
        };
        let outer = self.parent(only);
        self.subtree(only)
            .rev()
            .filter(|&layer| {
                layer == only
                    || self
                        .chain(layer, Some(only))
                        .into_iter()
                        .all(|l| self.layers[l].visible)
            })
            .filter_map(|layer| self.place(layer, frame, outer, Some(layer) == still, cache))
            .collect()
    }

    /// Whether a layer shown at frame `frame` fades there: then the frame is more than its
    /// flattened cells.
    pub fn fades(&self, frame: usize) -> bool {
        self.placed(frame).any(|placed| placed.opacity < 100)
    }

    /// The strata of `rect` in frame `frame`, bottom first: neighbouring layers of one opacity
    /// that fade as one (`Placed::fading`) merge by the rule of `flatten`, a stratum per change.
    /// A drawing without fading gives one stratum at 100, the cells of `flatten_rect_only`.
    /// `None` as for `flatten_rect_only`.
    pub fn strata_rect(
        &self,
        frame: usize,
        rect: CellRect,
        only: Option<usize>,
    ) -> Option<Vec<Stratum>> {
        self.strata_rect_still(frame, rect, only, None)
    }

    /// `strata_rect`, layer `still` read without its motion effects nor its groups'
    /// (`placed_still`): the canvas under a gesture, never an export.
    pub fn strata_rect_still(
        &self,
        frame: usize,
        rect: CellRect,
        only: Option<usize>,
        still: Option<usize>,
    ) -> Option<Vec<Stratum>> {
        self.strata(frame, rect, only, still, None)
    }

    /// `strata_rect_still`, for a reader that goes through frames near one another (an export,
    /// the canvas and its onion skin): the earlier frames the Trails read come from `cache`,
    /// which the caller keeps from one call to the next for this drawing as it is, and drops when
    /// it changes. The same strata as without the cache.
    pub fn strata_rect_cached(
        &self,
        frame: usize,
        rect: CellRect,
        only: Option<usize>,
        still: Option<usize>,
        cache: &MotionCache,
    ) -> Option<Vec<Stratum>> {
        self.strata(frame, rect, only, still, Some(cache))
    }

    fn strata(
        &self,
        frame: usize,
        rect: CellRect,
        only: Option<usize>,
        still: Option<usize>,
        cache: Option<&MotionCache>,
    ) -> Option<Vec<Stratum>> {
        if only.is_some_and(|layer| layer >= self.layers.len()) || !self.holds_rect(frame, rect) {
            return None;
        }
        let placed = self.placed_cached(frame, only, still, cache);
        let mut strata = Vec::new();
        let mut start = 0;
        // Layers merge when they fade as one: same opacity, same fading group, and nothing inside
        // that group fading on its own (such a layer is a stratum alone).
        let key = |p: &Placed| (p.opacity, p.fading, p.fades_inside.then_some(p.layer));
        while start < placed.len() || strata.is_empty() {
            let first = placed.get(start).map(key);
            let end = start
                + placed[start..]
                    .iter()
                    .take_while(|p| Some(key(p)) == first)
                    .count();
            strata.push(Stratum {
                grid: self.merge(frame, rect, &placed[start..end])?,
                opacity: first.map_or(100, |(opacity, ..)| opacity),
            });
            start = end;
        }
        strata.reverse();
        Some(strata)
    }

    /// Frame `frame` as its visible layers, posed; `None` when the frame does not exist.
    pub fn evaluate(&self, frame: usize) -> Option<Composition> {
        (frame < self.frames.len()).then(|| Composition {
            frame,
            layers: self.placed(frame).collect(),
        })
    }

    /// What layer `placed.layer` shows at cell (`x`, `y`) of the canvas in frame `frame`: the
    /// cell of its drawing that the pose brings there, through its effects, glyph turned by the
    /// pose's quarter, or an empty cell when the pose brings nothing. `None` when the layer has no drawing at that
    /// frame or the cell is off the canvas.
    pub fn placed_cell(&self, placed: &Placed, frame: usize, x: i32, y: i32) -> Option<Cell> {
        let inside = (0..i64::from(self.cols)).contains(&i64::from(x))
            && (0..i64::from(self.rows)).contains(&i64::from(y));
        if !inside {
            return None;
        }
        let grid = self.placed_grid(placed, frame)?;
        self.posed_cell(
            grid,
            &placed.posing,
            placed.cell_effects(),
            &self.geometry(),
            x,
            y,
        )
    }

    /// What `grid`, through `effects` then posed by `posing`, shows at cell (`x`, `y`) of the
    /// canvas, with cells of `geo`; `None` only when `grid` lacks the cell the poses read.
    pub(super) fn posed_cell(
        &self,
        grid: &Grid,
        posing: &Posing,
        effects: Option<&Chain>,
        geo: &CellGeometry,
        x: i32,
        y: i32,
    ) -> Option<Cell> {
        let through = |cell: Cell| effects.map_or(cell, |chain| chain.apply(cell));
        if posing.is_identity() {
            return grid.get(x, y).map(through);
        }
        let Some((sx, sy)) = posing.source_cell(geo, self.cols, self.rows, x, y) else {
            return Some(Cell::EMPTY);
        };
        let mut cell = through(grid.get(sx as i32, sy as i32)?);
        if let Some(ink) = &mut cell.ink {
            for &turn in turns(posing.quarter()) {
                ink.glyph = turned_glyph(&self.font, ink.glyph, turn);
            }
        }
        Some(cell)
    }
}

#[cfg(test)]
mod tests {
    use super::super::stack;
    use super::*;
    use crate::{ColorId, Font, GlyphId, Ink, Op, Property, Value, apply};
    use std::collections::BTreeSet;

    const A: GlyphId = GlyphId(1);
    const HORIZONTAL: GlyphId = GlyphId(2);
    const VERTICAL: GlyphId = GlyphId(3);

    fn font(w: u32, h: u32) -> Font {
        let mut font = Font::new(w, h).unwrap();
        let bits = || vec![true; (w * h) as usize];
        font.insert(A, Some('a'), bits()).unwrap();
        font.insert(HORIZONTAL, Some('─'), bits()).unwrap();
        font.insert(VERTICAL, Some('│'), bits()).unwrap();
        font
    }

    fn inked(glyph: GlyphId) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(15),
            }),
            bg: None,
        }
    }

    fn draw(doc: &mut Document, layer: usize, frame: usize, cells: &[(i32, i32)], glyph: GlyphId) {
        let grid = doc.cel_mut(layer, frame).unwrap();
        for &(x, y) in cells {
            grid.set(x, y, inked(glyph)).unwrap();
        }
    }

    fn key(doc: &mut Document, layer: usize, property: Property, frame: usize, value: Value) {
        let motion = &mut doc.layer_mut(layer).unwrap().motion;
        assert!(motion.set(property, Some(frame), value));
    }

    /// The cells of frame 0 that hold a glyph, with the glyph.
    fn glyphs(doc: &Document) -> BTreeSet<(i32, i32, GlyphId)> {
        let grid = doc.flatten(0).unwrap();
        let mut out = BTreeSet::new();
        for y in 0..grid.rows() as i32 {
            for x in 0..grid.cols() as i32 {
                if let Some(ink) = grid.get(x, y).unwrap().ink {
                    out.insert((x, y, ink.glyph));
                }
            }
        }
        out
    }

    fn places(doc: &Document) -> BTreeSet<(i32, i32)> {
        glyphs(doc).into_iter().map(|(x, y, _)| (x, y)).collect()
    }

    #[test]
    fn identity_pose_renders_as_before() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("middle");
        doc.add_layer("top");
        draw(&mut doc, 0, 0, &[(0, 0), (1, 1), (5, 3)], A);
        draw(&mut doc, 1, 0, &[(1, 1), (2, 2)], HORIZONTAL);
        doc.cel_mut(1, 0).unwrap().set(
            3,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(4)),
            },
        );
        draw(&mut doc, 2, 0, &[(3, 0), (4, 3)], VERTICAL);
        // A motion keyed to the neutral values is still the identity.
        key(&mut doc, 2, Property::Position, 0, Value::Point((0, 0)));
        assert!(doc.pose(2, 0).is_identity());

        let mut expected = Grid::new(6, 4);
        for y in 0..4 {
            for x in 0..6 {
                let cell = stack(
                    (0..3)
                        .rev()
                        .map(|layer| doc.cel(layer, 0).unwrap().get(x, y)),
                );
                expected.set(x, y, cell.unwrap());
            }
        }
        assert_eq!(doc.flatten(0), Some(expected.clone()));
        for y in 0..4 {
            for x in 0..6 {
                assert_eq!(doc.flatten_cell(0, x, y), expected.get(x, y), "({x}, {y})");
            }
        }
    }

    #[test]
    fn position_moves_by_whole_cells() {
        let mut doc = Document::new(12, 12, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 5)], A);
        key(&mut doc, 0, Property::Position, 0, Value::Point((3, -2)));
        assert_eq!(places(&doc), BTreeSet::from([(8, 3)]));
        assert_eq!(doc.flatten_cell(0, 8, 3), Some(inked(A)));
        assert_eq!(doc.flatten_cell(0, 5, 5), Some(Cell::EMPTY));
    }

    #[test]
    fn position_between_keys_rounds_to_nearest() {
        let mut doc = Document::new(8, 8, font(8, 8)).unwrap();
        for _ in 0..4 {
            doc.add_frame(100);
        }
        key(&mut doc, 0, Property::Position, 0, Value::Point((0, 0)));
        key(&mut doc, 0, Property::Position, 4, Value::Point((3, -3)));
        let offsets: Vec<_> = (0..5).map(|frame| doc.pose(0, frame).offset).collect();
        // 0.75 -> 1, 1.5 -> 2, 2.25 -> 2.
        assert_eq!(offsets, [(0, 0), (1, -1), (2, -2), (2, -2), (3, -3)]);
    }

    #[test]
    fn scale_two_covers_two_by_two() {
        let mut doc = Document::new(10, 10, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 5)], A);
        key(&mut doc, 0, Property::Scale, 0, Value::Number(200));
        assert_eq!(
            places(&doc),
            BTreeSet::from([(5, 5), (6, 5), (5, 6), (6, 6)])
        );
    }

    #[test]
    fn quarter_turn_turns_the_glyph() {
        // An odd canvas: the pivot is the middle of cell (4, 4), which stays in place.
        let mut doc = Document::new(9, 9, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(4, 4)], HORIZONTAL);
        for (degrees, glyph) in [(90, VERTICAL), (30, HORIZONTAL), (60, VERTICAL)] {
            key(&mut doc, 0, Property::Rotation, 0, Value::Number(degrees));
            let shown = glyphs(&doc);
            assert!(shown.contains(&(4, 4, glyph)), "{degrees}: {shown:?}");
            assert!(shown.iter().all(|&(_, _, g)| g == glyph), "{degrees}");
        }
        assert_eq!(doc.pose(0, 0).quarter(), 1);
    }

    #[test]
    fn quarter_turn_keeps_proportions_in_8x16() {
        let mut doc = Document::new(10, 10, font(8, 16)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 4), (6, 4)], A);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(90));
        // 16 by 16 pixels on either side of the pivot's column: two cells wide, one tall,
        // turned down under the pivot. A turn of cells rather than pixels would stand it up.
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (6, 5)]));
    }

    #[test]
    fn what_leaves_the_canvas_is_cut() {
        let mut doc = Document::new(10, 10, font(8, 8)).unwrap();
        let full = Cell {
            ink: Some(Ink {
                glyph: A,
                fg: ColorId(15),
            }),
            bg: Some(ColorId(2)),
        };
        for y in 0..10 {
            for x in 0..10 {
                doc.cel_mut(0, 0).unwrap().set(x, y, full);
            }
        }
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(45));
        let grid = doc.flatten(0).unwrap();
        for corner in [(0, 0), (9, 0), (0, 9), (9, 9)] {
            assert_eq!(
                grid.get(corner.0, corner.1),
                Some(Cell::EMPTY),
                "{corner:?}"
            );
        }
        assert_eq!(grid.get(5, 5), Some(full));
        // Far off to the side, every way.
        key(
            &mut doc,
            0,
            Property::Position,
            0,
            Value::Point((4096, -4096)),
        );
        assert!(doc.flatten(0).unwrap().cells().iter().all(|c| c.is_empty()));
    }

    #[test]
    fn extreme_scales_do_not_panic() {
        let mut doc = Document::new(200, 100, font(8, 8)).unwrap();
        for y in 0..100 {
            for x in 0..200 {
                doc.cel_mut(0, 0).unwrap().set(x, y, inked(A));
            }
        }
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(17));
        key(&mut doc, 0, Property::Scale, 0, Value::Number(1));
        let tiny = places(&doc).len();
        assert!((1..=4).contains(&tiny), "{tiny}");
        key(&mut doc, 0, Property::Scale, 0, Value::Number(1600));
        assert_eq!(places(&doc).len(), 200 * 100);
    }

    #[test]
    fn square_cells_change_the_render_not_the_pose() {
        let mut doc = Document::new(10, 10, font(8, 16)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 4), (6, 4)], A);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(90));
        let pose = doc.pose(0, 0);
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (6, 5)]));

        apply(
            &mut doc,
            &Op::SetCellShape {
                shape: crate::CellShape::Square,
            },
        )
        .unwrap();
        assert_eq!(doc.pose(0, 0), pose);
        // In square cells a quarter turn is a turn of the cells: the pair stands up.
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (5, 6)]));
    }

    #[test]
    fn hidden_layers_are_not_composed() {
        let mut doc = Document::new(6, 6, font(8, 8)).unwrap();
        doc.add_layer("middle");
        doc.add_layer("top");
        draw(&mut doc, 1, 0, &[(1, 1)], A);
        key(&mut doc, 1, Property::Position, 0, Value::Point((2, 0)));
        doc.layer_mut(1).unwrap().visible = false;
        let composition = doc.evaluate(0).unwrap();
        assert_eq!(composition.frame, 0);
        let layers: Vec<_> = composition.layers.iter().map(|p| p.layer).collect();
        assert_eq!(layers, [2, 0]);
        assert!(places(&doc).is_empty());
        assert!(doc.evaluate(1).is_none());
        // In solo the hidden layer shows, posed.
        let solo = doc
            .flatten_rect_only(
                0,
                crate::CellRect {
                    x: 0,
                    y: 0,
                    w: 6,
                    h: 6,
                },
                Some(1),
            )
            .unwrap();
        assert_eq!(solo.get(3, 1), Some(inked(A)));
    }

    #[test]
    fn placed_cell_reads_the_turned_source() {
        let mut doc = Document::new(9, 9, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(4, 4)], HORIZONTAL);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(180));
        let placed = Placed {
            layer: 0,
            posing: doc.posing(0, 0),
            opacity: 100,
            fading: None,
            fades_inside: false,
            effects: None,
            moved: None,
        };
        assert_eq!(placed.posing.quarter(), 2);
        assert_eq!(doc.placed_cell(&placed, 0, 4, 4), Some(inked(HORIZONTAL)));
        assert_eq!(doc.placed_cell(&placed, 0, 0, 0), Some(Cell::EMPTY));
        assert_eq!(doc.placed_cell(&placed, 3, 4, 4), None);
        assert_eq!(doc.placed_cell(&placed, 0, 9, 4), None);
    }

    /// Makes layer `group` a group holding the `count` layers just below it.
    fn group(doc: &mut Document, group: usize, count: usize) {
        let depth = doc.layers()[group].depth;
        doc.layer_mut(group).unwrap().group = Some(crate::Group { open: true });
        for layer in group - count..group {
            doc.layer_mut(layer).unwrap().depth += depth + 1;
        }
        doc.validate().unwrap();
    }

    fn canvas(doc: &Document) -> CellRect {
        CellRect {
            x: 0,
            y: 0,
            w: doc.cols(),
            h: doc.rows(),
        }
    }

    #[test]
    fn a_drawing_without_fading_is_one_stratum_of_its_flattened_cells() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("top");
        draw(&mut doc, 0, 0, &[(0, 0), (1, 1)], A);
        draw(&mut doc, 1, 0, &[(1, 1)], HORIZONTAL);
        let strata = doc.strata_rect(0, canvas(&doc), None).unwrap();
        assert_eq!(
            strata,
            [Stratum {
                grid: doc.flatten(0).unwrap(),
                opacity: 100
            }]
        );
        // Nothing shown at all is still one empty stratum.
        doc.layer_mut(0).unwrap().visible = false;
        doc.layer_mut(1).unwrap().visible = false;
        let strata = doc.strata_rect(0, canvas(&doc), None).unwrap();
        assert_eq!(strata.len(), 1);
        assert!(strata[0].grid.is_blank() && strata[0].opacity == 100);
    }

    #[test]
    fn a_faded_layer_is_a_stratum_of_its_own_and_zero_is_nothing() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("middle");
        doc.add_layer("top");
        for layer in 0..3 {
            draw(&mut doc, layer, 0, &[(layer as i32, 0)], A);
        }
        doc.layer_mut(1)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(40));
        let strata = doc.strata_rect(0, canvas(&doc), None).unwrap();
        let opacities: Vec<u8> = strata.iter().map(|s| s.opacity).collect();
        assert_eq!(opacities, [100, 40, 100], "bottom first");
        assert_eq!(strata[1].grid.get(1, 0), Some(inked(A)));
        assert_eq!(strata[1].grid.get(0, 0), Some(Cell::EMPTY));
        // The text and every other flatten keep the top glyph whatever the opacity.
        assert_eq!(doc.flatten_cell(0, 1, 0), Some(inked(A)));
        // At 0 the layer shows nothing anywhere, flatten included.
        doc.layer_mut(1)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(0));
        assert_eq!(doc.strata_rect(0, canvas(&doc), None).unwrap().len(), 1);
        assert_eq!(doc.flatten_cell(0, 1, 0), Some(Cell::EMPTY));
    }

    #[test]
    fn a_faded_group_fades_its_content_as_one_stratum() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("inner top");
        doc.add_layer("group");
        group(&mut doc, 2, 2);
        draw(&mut doc, 0, 0, &[(0, 0)], A);
        draw(&mut doc, 1, 0, &[(0, 0), (1, 0)], HORIZONTAL);
        doc.layer_mut(2)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(50));
        let strata = doc.strata_rect(0, canvas(&doc), None).unwrap();
        assert_eq!(strata.len(), 1);
        assert_eq!(strata[0].opacity, 50);
        // Inside, the top glyph wins as on any stack.
        assert_eq!(strata[0].grid.get(0, 0), Some(inked(HORIZONTAL)));
        // A faded layer inside multiplies: 50 % of 50 %.
        doc.layer_mut(0)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(50));
        let opacities: Vec<u8> = doc
            .strata_rect(0, canvas(&doc), None)
            .unwrap()
            .iter()
            .map(|s| s.opacity)
            .collect();
        assert_eq!(opacities, [25, 50]);
        // Two layers faded each inside the faded group fade each on its own, not merged.
        doc.layer_mut(1)
            .unwrap()
            .motion
            .set(Property::Opacity, None, Value::Number(50));
        let strata = doc.strata_rect(0, canvas(&doc), None).unwrap();
        assert_eq!(strata.len(), 2);
        assert!(strata.iter().all(|s| s.opacity == 25));
        assert_eq!(
            strata[0].grid.get(0, 0),
            Some(inked(A)),
            "the lower layer kept"
        );
    }

    #[test]
    fn a_turned_group_shows_its_content_stacked_then_turned() {
        let mut doc = Document::new(9, 9, font(8, 8)).unwrap();
        doc.add_layer("upper");
        doc.add_layer("group");
        group(&mut doc, 2, 2);
        draw(&mut doc, 0, 0, &[(6, 4), (4, 1)], HORIZONTAL);
        draw(&mut doc, 1, 0, &[(5, 2)], A);
        // The same content on one layer, turned by itself.
        let mut flat = Document::new(9, 9, font(8, 8)).unwrap();
        draw(&mut flat, 0, 0, &[(6, 4), (4, 1)], HORIZONTAL);
        draw(&mut flat, 0, 0, &[(5, 2)], A);
        key(&mut flat, 0, Property::Rotation, 0, Value::Number(90));
        key(&mut doc, 2, Property::Rotation, 0, Value::Number(90));
        assert_eq!(doc.flatten(0), flat.flatten(0));
        assert!(
            glyphs(&doc).contains(&(4, 6, VERTICAL)),
            "{:?}",
            glyphs(&doc)
        );
        // A layer moved inside a moved group goes both ways.
        key(&mut doc, 2, Property::Rotation, 0, Value::Number(0));
        key(&mut doc, 2, Property::Position, 0, Value::Point((1, 0)));
        key(&mut doc, 1, Property::Position, 0, Value::Point((0, 2)));
        assert_eq!(doc.posing(1, 0).offset(), (1, 2));
        assert!(places(&doc).contains(&(6, 4)), "{:?}", places(&doc));
    }

    #[test]
    fn a_hidden_group_hides_its_content_and_its_solo_shows_it() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("inner");
        doc.add_layer("group");
        group(&mut doc, 2, 1);
        draw(&mut doc, 0, 0, &[(0, 0)], A);
        draw(&mut doc, 1, 0, &[(1, 0)], A);
        doc.layer_mut(2).unwrap().visible = false;
        assert_eq!(places(&doc), BTreeSet::from([(0, 0)]));
        let solo = doc.flatten_rect_only(0, canvas(&doc), Some(2)).unwrap();
        assert_eq!(solo.get(1, 0), Some(inked(A)));
        assert_eq!(solo.get(0, 0), Some(Cell::EMPTY));
    }

    #[test]
    fn source_cell_follows_the_formula() {
        let geo = CellGeometry::new(8, 8, crate::CellShape::Native);
        let turn = Pose {
            degrees: 90.0,
            ..Pose::IDENTITY
        };
        // Clockwise about the middle of a 9 by 9 canvas: what is right of the middle shows below it.
        assert_eq!(turn.source_cell(&geo, 9, 9, 4, 6), Some((6, 4)));
        assert_eq!(turn.source_cell(&geo, 9, 9, 2, 4), Some((4, 6)));
        let anchored = Pose {
            anchor: (-4, -4),
            ..turn
        };
        // Pivot on the middle of cell (0, 0).
        assert_eq!(anchored.source_cell(&geo, 9, 9, 0, 2), Some((2, 0)));
        assert_eq!(anchored.source_cell(&geo, 9, 9, 2, 0), None);
        assert_eq!(Pose::IDENTITY.source_cell(&geo, 9, 9, 9, 0), None);
        assert_eq!(Pose::IDENTITY.source_cell(&geo, 9, 9, -1, 0), None);
        assert_eq!(
            Pose {
                degrees: -90.0,
                ..Pose::IDENTITY
            }
            .quarter(),
            3
        );
        assert!(
            Pose {
                offset: (1, 0),
                degrees: 720.0,
                ..Pose::IDENTITY
            }
            .is_translation()
        );
    }
}
