//! ROLE: the edits of the frames and layers, and their exact inverses.
//! WHY: a drawing may serve a block of frames, so an inverse keeps blocks, not cases: removing a
//! frame retains only what that frame alone held, and undoing gives back the same sharing.
use super::{Document, Frame, Layer, Tag, groups};
use crate::{Applied, Dirty, Grid, Motion, Op, OpError};

/// A block: `len` consecutive frames of one layer showing `grid`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    /// How many frames the block covers; at least 1.
    pub len: usize,
    pub grid: Grid,
}

/// The blocks of the layer at `layer` from frame `start` on, in frame order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayerRuns {
    pub layer: usize,
    pub start: usize,
    pub runs: Vec<Run>,
}

/// What one layer shows in a frame being inserted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FrameCel {
    /// A drawing of its own. Refused strictly inside a block, which it would cut in two.
    Own(Grid),
    /// The drawing of the frame before: that block grows by one frame.
    JoinBefore,
    /// The drawing of the frame after: that block grows by one frame, from its start.
    JoinAfter,
}

/// A change to the frames or layers, applied through `Op::Timeline`; applying one yields its
/// inverse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimelineEdit {
    /// Inserts a frame when `value` is `Some`, removes the frame at `index` when it is `None`;
    /// the only frame cannot be removed.
    Frame {
        /// Where the frame is inserted, or which frame is removed.
        index: usize,
        /// The frame to insert, or `None` to remove one.
        value: Option<Frame>,
        /// For an insertion, what each layer shows there, bottom first; empty for a removal. A
        /// removal's inverse gives `Own` for a block of that frame alone, `JoinAfter` for the
        /// first frame of a longer block, `JoinBefore` otherwise.
        cels: Vec<FrameCel>,
        /// The document's tags once the edit is done. A boxed slice, so that the edit carries its
        /// motions and an `Op` keeps its size (`op.rs` checks it).
        tags: Box<[Tag]>,
        /// The motion of each layer once the edit is done, bottom first: keys shift with the
        /// frames as tags do. `None` leaves every motion as it is: what an edit that moves no
        /// key gives, e.g. when no layer has one, or frames are added at the end.
        motions: Motions,
    },
    /// Inserts a layer when `value` is `Some`, removes the layer at `index` when it is `None`; the
    /// only layer cannot be removed.
    Layer {
        /// Where the layer is inserted, or which layer is removed.
        index: usize,
        /// The layer to insert, or `None` to remove one.
        value: Option<Layer>,
        /// For an insertion, the layer's blocks in frame order, covering every frame; empty for
        /// a removal.
        runs: Vec<Run>,
    },
    /// Moves the frame at `from` to index `to`, shifting the frames between. A block the move
    /// leaves in pieces is cut: each piece after the first shows a copy of its drawing.
    MoveFrame {
        from: usize,
        to: usize,
        /// The document's tags once the move is done; a boxed slice, as for `Frame`.
        tags: Box<[Tag]>,
        /// The motion of each layer once the move is done, as for `Frame`.
        motions: Motions,
        /// `None` to move. The inverse of a move that met blocks of several frames holds `Some`:
        /// for each layer where one met `min(from, to)..=max(from, to)`, bottom first, the blocks
        /// the range met before the move, put back as they were once the frame is moved back.
        /// The other layers were not cut, and moving back undoes them exactly. The inverse of a
        /// move back is always a plain move (`None`).
        rows: Option<Vec<LayerRuns>>,
    },
    /// Moves the layer at `from` to index `to` in every frame, shifting the layers between.
    MoveLayer {
        from: usize,
        to: usize,
    },
    Duration {
        index: usize,
        ms: u32,
    },
    /// Replaces the name and flags of the layer at `index`; its motion stays, changed by
    /// `Motion` only, so that a stale copy of the layer cannot undo a motion edit.
    LayerProperties {
        index: usize,
        value: Layer,
    },
    /// Puts the layers in a new order and gives them new depths, as one edit: the layer at
    /// index `k` becomes the one that was at `order[k].0`, at depth `order[k].1`. The groups the
    /// depths make must hold (`groups.rs`). How a layer enters or leaves a group, and how a group
    /// moves with its content.
    Restack {
        /// Boxed, as in `Layer`, so that an `Op` keeps its size.
        order: Box<[(usize, u8)]>,
    },
    /// Replaces the motion of the layer at `layer`: its tracks, their keys and curves.
    Motion {
        layer: usize,
        /// Boxed, as in `Layer`: every `Op` of the history weighs as much as the largest one.
        value: Box<Motion>,
    },
    /// Replaces the blocks of `layer` over `start..start + the sum of the lens`. Both ends must
    /// fall on edges of blocks.
    Runs {
        layer: usize,
        start: usize,
        runs: Vec<Run>,
    },
}

/// The motions of every layer, bottom first, that an edit of the frames leaves.
///
/// WHY boxed: a thin pointer keeps `Op` at its size (`op.rs` checks it); an inline `Vec` would
/// grow every step of the history for the rare edit that carries keys.
pub type Motions = Option<Box<Vec<Motion>>>;

impl TimelineEdit {
    /// Where the layer at `layer` is once this edit is applied: `None` if the edit removes it.
    /// Layers have no identity beyond their index, so whatever follows one through the edits
    /// of the history asks this.
    pub fn follow_layer(&self, layer: usize) -> Option<usize> {
        match *self {
            Self::Layer {
                index,
                value: Some(_),
                ..
            } => Some(if layer >= index { layer + 1 } else { layer }),
            Self::Layer {
                index, value: None, ..
            } => match layer.cmp(&index) {
                std::cmp::Ordering::Less => Some(layer),
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(layer - 1),
            },
            Self::MoveLayer { from, to } => Some(if layer == from {
                to
            } else if from < layer && layer <= to {
                layer - 1
            } else if to <= layer && layer < from {
                layer + 1
            } else {
                layer
            }),
            Self::Restack { ref order } => order.iter().position(|&(old, _)| old == layer),
            Self::Frame { .. }
            | Self::MoveFrame { .. }
            | Self::Duration { .. }
            | Self::LayerProperties { .. }
            | Self::Motion { .. }
            | Self::Runs { .. } => Some(layer),
        }
    }

    pub(crate) fn retained_bytes(&self) -> usize {
        let grids: Vec<&Grid> = match self {
            Self::Frame { cels, .. } => cels
                .iter()
                .filter_map(|cel| match cel {
                    FrameCel::Own(grid) => Some(grid),
                    FrameCel::JoinBefore | FrameCel::JoinAfter => None,
                })
                .collect(),
            Self::Layer { runs, .. } | Self::Runs { runs, .. } => {
                runs.iter().map(|run| &run.grid).collect()
            }
            Self::MoveFrame {
                rows: Some(rows), ..
            } => rows
                .iter()
                .flat_map(|row| row.runs.iter().map(|run| &run.grid))
                .collect(),
            _ => Vec::new(),
        };
        let tags = match self {
            Self::Frame { tags, .. } | Self::MoveFrame { tags, .. } => &tags[..],
            _ => &[],
        };
        let name = match self {
            Self::Layer { value: Some(l), .. } | Self::LayerProperties { value: l, .. } => {
                l.name.capacity() + motion_bytes(&l.motion)
            }
            _ => 0,
        };
        let holders = match self {
            Self::Frame { cels, .. } => std::mem::size_of_val(cels.as_slice()),
            Self::Layer { runs, .. } | Self::Runs { runs, .. } => {
                std::mem::size_of_val(runs.as_slice())
            }
            Self::MoveFrame {
                rows: Some(rows), ..
            } => {
                std::mem::size_of_val(rows.as_slice())
                    + rows
                        .iter()
                        .map(|row| std::mem::size_of_val(row.runs.as_slice()))
                        .sum::<usize>()
            }
            _ => 0,
        };
        let motions = match self {
            Self::Frame {
                motions: Some(motions),
                ..
            }
            | Self::MoveFrame {
                motions: Some(motions),
                ..
            } => {
                std::mem::size_of::<Vec<Motion>>() + motions.iter().map(motion_bytes).sum::<usize>()
            }
            Self::Motion { value, .. } => motion_bytes(value),
            _ => 0,
        };
        holders
            + grids
                .iter()
                .map(|g| std::mem::size_of_val(g.cells()))
                .sum::<usize>()
            + std::mem::size_of_val(tags)
            + tags.iter().map(|t| t.name.capacity()).sum::<usize>()
            + name
            + motions
    }

    pub(crate) fn apply(self, doc: &mut Document) -> Result<Applied, OpError> {
        let mut changed = true;
        // What the canvas shows: every edit redraws it all (adding, removing and moving cels, and
        // hiding or showing a layer), except a duration and a layer's name or lock, set below.
        let mut dirty = Dirty::All;
        let inverse = match self {
            Self::Frame {
                index,
                value,
                cels,
                tags,
                motions,
            } => {
                let n = doc.layers.len();
                let count = if value.is_some() {
                    doc.frames.len() + 1
                } else {
                    doc.frames.len().saturating_sub(1)
                };
                // Removing the only frame: refused as a missing cel, before tags are checked.
                if count == 0 {
                    return Err(OpError::NoSuchCel);
                }
                check_tags(&tags, count)?;
                check_motions(doc, motions.as_deref(), count)?;
                if let Some(frame) = value {
                    if index > doc.frames.len() {
                        return Err(OpError::NoSuchCel);
                    }
                    if cels.len() != n {
                        return Err(OpError::BadCanvas);
                    }
                    check_grids(
                        doc,
                        cels.iter().filter_map(|cel| match cel {
                            FrameCel::Own(grid) => Some(grid),
                            FrameCel::JoinBefore | FrameCel::JoinAfter => None,
                        }),
                    )?;
                    if !doc.cels.insert_frame(index, cels) {
                        return Err(OpError::NoSuchCel);
                    }
                    doc.frames.insert(index, frame);
                    Self::Frame {
                        index,
                        value: None,
                        cels: vec![],
                        tags: replace_tags(doc, tags),
                        motions: replace_motions(doc, motions),
                    }
                } else {
                    if index >= doc.frames.len() || !cels.is_empty() {
                        return Err(OpError::NoSuchCel);
                    }
                    let cels = doc.cels.remove_frame(index).ok_or(OpError::NoSuchCel)?;
                    let frame = doc.frames.remove(index);
                    Self::Frame {
                        index,
                        value: Some(frame),
                        cels,
                        tags: replace_tags(doc, tags),
                        motions: replace_motions(doc, motions),
                    }
                }
            }
            Self::Layer { index, value, runs } => {
                let n = doc.layers.len();
                if let Some(layer) = value {
                    if index > n {
                        return Err(OpError::NoSuchCel);
                    }
                    let covered = runs.iter().map(|run| run.len).try_fold(0usize, |sum, len| {
                        (len > 0).then(|| sum.checked_add(len)).flatten()
                    });
                    if covered != Some(doc.frames.len()) {
                        return Err(OpError::BadCanvas);
                    }
                    if !layer.motion.fits(doc.frames.len()) {
                        return Err(OpError::OutOfBounds);
                    }
                    check_grids(doc, runs.iter().map(|run| &run.grid))?;
                    let marks = |l: &Layer| (l.depth, l.group.is_some());
                    let with = doc.layers[..index]
                        .iter()
                        .map(marks)
                        .chain(std::iter::once(marks(&layer)))
                        .chain(doc.layers[index..].iter().map(marks));
                    if !groups::holds_by(with.collect::<Vec<_>>().into_iter()) {
                        return Err(OpError::NoSuchCel);
                    }
                    if !doc.cels.insert_layer(index, runs) {
                        return Err(OpError::NoSuchCel);
                    }
                    doc.layers.insert(index, layer);
                    Self::Layer {
                        index,
                        value: None,
                        runs: vec![],
                    }
                } else {
                    if index >= n || n == 1 || !runs.is_empty() {
                        return Err(OpError::NoSuchCel);
                    }
                    let without = doc
                        .layers
                        .iter()
                        .enumerate()
                        .filter(|&(l, _)| l != index)
                        .map(|(_, l)| (l.depth, l.group.is_some()));
                    if !groups::holds_by(without.collect::<Vec<_>>().into_iter()) {
                        return Err(OpError::NoSuchCel);
                    }
                    let runs = doc.cels.remove_layer(index).ok_or(OpError::NoSuchCel)?;
                    Self::Layer {
                        index,
                        value: Some(doc.layers.remove(index)),
                        runs,
                    }
                }
            }
            Self::MoveFrame {
                from,
                to,
                tags,
                motions,
                rows,
            } => {
                if from >= doc.frames.len() || to >= doc.frames.len() {
                    return Err(OpError::NoSuchCel);
                }
                check_tags(&tags, doc.frames.len())?;
                check_motions(doc, motions.as_deref(), doc.frames.len())?;
                if let Some(rows) = &rows {
                    check_grids(
                        doc,
                        rows.iter()
                            .flat_map(|row| row.runs.iter().map(|run| &run.grid)),
                    )?;
                }
                // The blocks the move may cut, as they are: what its inverse puts back. A move in
                // place, or one that meets no block of several frames, cuts nothing. A move back
                // gives the state before the move it undoes, and that move is a plain function of
                // that state: its inverse is that move again, with nothing kept.
                let back = rows.is_some();
                let before = if from == to || back {
                    Vec::new()
                } else {
                    doc.cels.rows(from.min(to), from.max(to))
                };
                match rows {
                    None => {
                        changed = from != to
                            || *tags != *doc.tags
                            || motions.as_deref().is_some_and(|motions| {
                                motions.iter().ne(doc.layers.iter().map(|l| &*l.motion))
                            });
                        doc.cels.move_frame(from, to);
                    }
                    Some(rows) => {
                        if !doc.cels.move_frame_back(from, to, rows) {
                            return Err(OpError::NoSuchCel);
                        }
                    }
                }
                move_item(&mut doc.frames, from, to);
                Self::MoveFrame {
                    from: to,
                    to: from,
                    tags: replace_tags(doc, tags),
                    motions: replace_motions(doc, motions),
                    rows: (!before.is_empty()).then_some(before),
                }
            }
            Self::MoveLayer { from, to } => {
                let n = doc.layers.len();
                if from >= n || to >= n {
                    return Err(OpError::NoSuchCel);
                }
                let mut marks: Vec<(u8, bool)> = doc
                    .layers
                    .iter()
                    .map(|l| (l.depth, l.group.is_some()))
                    .collect();
                move_item(&mut marks, from, to);
                if !groups::holds_by(marks.into_iter()) {
                    return Err(OpError::NoSuchCel);
                }
                changed = from != to;
                doc.cels.move_layer(from, to);
                move_item(&mut doc.layers, from, to);
                Self::MoveLayer { from: to, to: from }
            }
            Self::Duration { index, ms } => {
                let frame = doc.frames.get_mut(index).ok_or(OpError::NoSuchCel)?;
                changed = ms != frame.duration_ms;
                dirty = Dirty::None;
                Self::Duration {
                    index,
                    ms: std::mem::replace(&mut frame.duration_ms, ms),
                }
            }
            Self::LayerProperties { index, mut value } => {
                let layer = doc.layers.get_mut(index).ok_or(OpError::NoSuchCel)?;
                // The motion stays: `value` takes the layer's, and the inverse carries back the
                // one `value` came with, which it ignores the same way. So do the depth and
                // whether it is a group, which `Restack` and `Layer` change; only whether a group
                // is open is taken.
                std::mem::swap(&mut value.motion, &mut layer.motion);
                value.depth = layer.depth;
                value.group = layer.group.map(|own| value.group.unwrap_or(own));
                changed = layer.name != value.name
                    || layer.visible != value.visible
                    || layer.locked != value.locked
                    || layer.group != value.group;
                // A name and a lock leave every pixel as it was; showing or hiding does not.
                if layer.visible == value.visible {
                    dirty = Dirty::None;
                }
                Self::LayerProperties {
                    index,
                    value: std::mem::replace(layer, value),
                }
            }
            Self::Restack { order } => {
                let n = doc.layers.len();
                let mut seen = vec![false; n];
                let permutes = order.len() == n
                    && order
                        .iter()
                        .all(|&(old, _)| old < n && !std::mem::replace(&mut seen[old], true));
                if !permutes {
                    return Err(OpError::NoSuchCel);
                }
                let marks = order
                    .iter()
                    .map(|&(old, depth)| (depth, doc.layers[old].group.is_some()));
                if !groups::holds_by(marks.collect::<Vec<_>>().into_iter()) {
                    return Err(OpError::NoSuchCel);
                }
                changed = order
                    .iter()
                    .enumerate()
                    .any(|(k, &(old, depth))| old != k || doc.layers[old].depth != depth);
                let mut back = vec![(0, 0); n];
                for (k, &(old, _)) in order.iter().enumerate() {
                    back[old] = (k, doc.layers[old].depth);
                }
                let olds: Vec<usize> = order.iter().map(|&(old, _)| old).collect();
                doc.cels.permute_layers(&olds);
                let mut taken: Vec<Option<Layer>> = doc.layers.drain(..).map(Some).collect();
                doc.layers = order
                    .iter()
                    .map(|&(old, depth)| {
                        let mut layer = taken[old].take().expect("a permutation takes each once");
                        layer.depth = depth;
                        layer
                    })
                    .collect();
                Self::Restack {
                    order: back.into_boxed_slice(),
                }
            }
            Self::Motion { layer, value } => {
                let frames = doc.frames.len();
                let layer_ref = doc.layers.get_mut(layer).ok_or(OpError::NoSuchCel)?;
                if !value.fits(frames) {
                    return Err(OpError::OutOfBounds);
                }
                changed = *layer_ref.motion != *value;
                Self::Motion {
                    layer,
                    value: std::mem::replace(&mut layer_ref.motion, value),
                }
            }
            Self::Runs { layer, start, runs } => {
                if layer >= doc.layers.len() {
                    return Err(OpError::NoSuchCel);
                }
                check_grids(doc, runs.iter().map(|run| &run.grid))?;
                let runs = doc
                    .cels
                    .replace_runs(layer, start, runs)
                    .ok_or(OpError::NoSuchCel)?;
                Self::Runs { layer, start, runs }
            }
        };
        Ok(Applied {
            inverse: Op::Timeline(inverse),
            changed,
            dirty: if changed { dirty } else { Dirty::None },
        })
    }
}

pub(super) fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else if from > to {
        items[to..=from].rotate_right(1);
    }
}
/// Whether `motions`, when given, has one motion per layer, each fitting `count` frames. Without
/// them the edit leaves every motion as it is: each must still fit.
fn check_motions(
    doc: &Document,
    motions: Option<&Vec<Motion>>,
    count: usize,
) -> Result<(), OpError> {
    let fit = match motions {
        Some(motions) => motions.len() == doc.layers.len() && motions.iter().all(|m| m.fits(count)),
        None => doc.layers.iter().all(|l| l.motion.fits(count)),
    };
    if fit {
        Ok(())
    } else {
        Err(OpError::OutOfBounds)
    }
}

/// Gives each layer its motion from `motions`, if any; returns the motions it replaced.
fn replace_motions(doc: &mut Document, motions: Motions) -> Motions {
    let motions = motions?;
    let before = doc
        .layers
        .iter_mut()
        .zip(*motions)
        .map(|(layer, motion)| std::mem::replace(&mut *layer.motion, motion))
        .collect();
    Some(Box::new(before))
}

/// The heap a motion holds: its box, its keys and its effects.
fn motion_bytes(motion: &Motion) -> usize {
    std::mem::size_of::<Motion>()
        + std::mem::size_of_val(motion.position.keys.as_slice())
        + std::mem::size_of_val(motion.anchor.keys.as_slice())
        + std::mem::size_of_val(motion.scale.keys.as_slice())
        + std::mem::size_of_val(motion.rotation.keys.as_slice())
        + std::mem::size_of_val(motion.opacity.keys.as_slice())
        + std::mem::size_of_val(motion.effects.as_slice())
        + motion
            .effects
            .iter()
            .map(crate::effects::LiveEffect::heap_bytes)
            .sum::<usize>()
}

/// Gives the document `tags`; returns the tags it replaced.
fn replace_tags(doc: &mut Document, tags: Box<[Tag]>) -> Box<[Tag]> {
    std::mem::replace(&mut doc.tags, tags.into_vec()).into_boxed_slice()
}

fn check_tags(tags: &[Tag], count: usize) -> Result<(), OpError> {
    if count == 0 || tags.iter().any(|t| t.from > t.to || t.to >= count) {
        return Err(OpError::OutOfBounds);
    }
    Ok(())
}
/// Whether each grid has the canvas size and only glyphs and colors the document has.
fn check_grids<'a>(
    doc: &Document,
    grids: impl IntoIterator<Item = &'a Grid>,
) -> Result<(), OpError> {
    let grids: Vec<&Grid> = grids.into_iter().collect();
    if grids
        .iter()
        .any(|g| g.cols() != doc.cols || g.rows() != doc.rows)
    {
        return Err(OpError::BadCanvas);
    }
    for g in grids {
        for &c in g.cells() {
            crate::op::check_cell(doc, c)?;
        }
    }
    Ok(())
}
