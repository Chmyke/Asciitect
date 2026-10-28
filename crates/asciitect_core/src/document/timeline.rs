//! Owned structural inverses: removing one frame retains only that frame's cels.
use super::{Document, Frame, Layer, Tag};
use crate::{Applied, Dirty, Grid, Op, OpError};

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
        /// For an insertion, one grid per layer, bottom first; empty for a removal.
        cels: Vec<Grid>,
        /// The document's tags once the edit is done.
        tags: Vec<Tag>,
    },
    /// Inserts a layer when `value` is `Some`, removes the layer at `index` when it is `None`; the
    /// only layer cannot be removed.
    Layer {
        /// Where the layer is inserted, or which layer is removed.
        index: usize,
        /// The layer to insert, or `None` to remove one.
        value: Option<Layer>,
        /// For an insertion, the layer's grid in each frame, in frame order; empty for a removal.
        cels: Vec<Grid>,
    },
    /// Moves the frame at `from` to index `to`, shifting the frames between.
    MoveFrame {
        from: usize,
        to: usize,
        /// The document's tags once the move is done.
        tags: Vec<Tag>,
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
    /// Replaces the name and flags of the layer at `index`.
    LayerProperties {
        index: usize,
        value: Layer,
    },
}

impl TimelineEdit {
    /// Where the layer at `layer` is once this edit is applied: `None` if the edit removes it.
    /// Layers have no identity beyond their index, so whatever follows one through the edits
    /// of the history asks this.
    pub(crate) fn follow_layer(&self, layer: usize) -> Option<usize> {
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
            Self::Frame { .. }
            | Self::MoveFrame { .. }
            | Self::Duration { .. }
            | Self::LayerProperties { .. } => Some(layer),
        }
    }

    pub(crate) fn retained_bytes(&self) -> usize {
        let grids = match self {
            Self::Frame { cels, .. } | Self::Layer { cels, .. } => cels.as_slice(),
            _ => &[],
        };
        let tags = match self {
            Self::Frame { tags, .. } | Self::MoveFrame { tags, .. } => tags.as_slice(),
            _ => &[],
        };
        let name = match self {
            Self::Layer { value: Some(l), .. } | Self::LayerProperties { value: l, .. } => {
                l.name.capacity()
            }
            _ => 0,
        };
        std::mem::size_of_val(grids)
            + grids
                .iter()
                .map(|g| std::mem::size_of_val(g.cells()))
                .sum::<usize>()
            + std::mem::size_of_val(tags)
            + tags.iter().map(|t| t.name.capacity()).sum::<usize>()
            + name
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
                if let Some(frame) = value {
                    if index > doc.frames.len() {
                        return Err(OpError::NoSuchCel);
                    }
                    check_grids(doc, &cels, n)?;
                    edit_dense(doc, n, |grids| {
                        grids.splice(index * n..index * n, cels);
                    })?;
                    doc.frames.insert(index, frame);
                    Self::Frame {
                        index,
                        value: None,
                        cels: vec![],
                        tags: std::mem::replace(&mut doc.tags, tags),
                    }
                } else {
                    if index >= doc.frames.len() || !cels.is_empty() {
                        return Err(OpError::NoSuchCel);
                    }
                    let cels = edit_dense(doc, n, |grids| {
                        grids.drain(index * n..(index + 1) * n).collect()
                    })?;
                    let frame = doc.frames.remove(index);
                    Self::Frame {
                        index,
                        value: Some(frame),
                        cels,
                        tags: std::mem::replace(&mut doc.tags, tags),
                    }
                }
            }
            Self::Layer {
                index,
                value,
                mut cels,
            } => {
                let n = doc.layers.len();
                if let Some(layer) = value {
                    if index > n {
                        return Err(OpError::NoSuchCel);
                    }
                    check_grids(doc, &cels, doc.frames.len())?;
                    let frames = doc.frames.len();
                    edit_dense(doc, n + 1, |grids| {
                        for f in (0..frames).rev() {
                            grids.insert(f * n + index, cels.pop().unwrap());
                        }
                    })?;
                    doc.layers.insert(index, layer);
                    Self::Layer {
                        index,
                        value: None,
                        cels: vec![],
                    }
                } else {
                    if index >= n || n == 1 || !cels.is_empty() {
                        return Err(OpError::NoSuchCel);
                    }
                    let frames = doc.frames.len();
                    edit_dense(doc, n - 1, |grids| {
                        for f in (0..frames).rev() {
                            cels.push(grids.remove(f * n + index));
                        }
                    })?;
                    cels.reverse();
                    Self::Layer {
                        index,
                        value: Some(doc.layers.remove(index)),
                        cels,
                    }
                }
            }
            Self::MoveFrame { from, to, tags } => {
                if from >= doc.frames.len() || to >= doc.frames.len() {
                    return Err(OpError::NoSuchCel);
                }
                check_tags(&tags, doc.frames.len())?;
                changed = from != to || tags != doc.tags;
                let n = doc.layers.len();
                edit_dense(doc, n, |grids| {
                    if from < to {
                        grids[from * n..(to + 1) * n].rotate_left(n);
                    } else if from > to {
                        grids[to * n..(from + 1) * n].rotate_right(n);
                    }
                })?;
                move_item(&mut doc.frames, from, to);
                Self::MoveFrame {
                    from: to,
                    to: from,
                    tags: std::mem::replace(&mut doc.tags, tags),
                }
            }
            Self::MoveLayer { from, to } => {
                let n = doc.layers.len();
                if from >= n || to >= n {
                    return Err(OpError::NoSuchCel);
                }
                changed = from != to;
                edit_dense(doc, n, |grids| {
                    for cels in grids.chunks_mut(n) {
                        move_item(cels, from, to);
                    }
                })?;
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
            Self::LayerProperties { index, value } => {
                let layer = doc.layers.get_mut(index).ok_or(OpError::NoSuchCel)?;
                changed = *layer != value;
                // A name and a lock leave every pixel as it was; showing or hiding does not.
                if layer.visible == value.visible {
                    dirty = Dirty::None;
                }
                Self::LayerProperties {
                    index,
                    value: std::mem::replace(layer, value),
                }
            }
        };
        Ok(Applied {
            inverse: Op::Timeline(inverse),
            changed,
            dirty: if changed { dirty } else { Dirty::None },
        })
    }
}

/// Runs `edit` on the document's drawings laid out one per case, `grids[frame * layers + layer]`,
/// and keeps the result for `layers` layers. Refused while a drawing serves several frames: these
/// edits do not know blocks yet.
fn edit_dense<R>(
    doc: &mut Document,
    layers: usize,
    edit: impl FnOnce(&mut Vec<Grid>) -> R,
) -> Result<R, OpError> {
    doc.cels.edit_dense(layers, edit).ok_or(OpError::NoSuchCel)
}

fn move_item<T>(items: &mut [T], from: usize, to: usize) {
    if from < to {
        items[from..=to].rotate_left(1);
    } else if from > to {
        items[to..=from].rotate_right(1);
    }
}
fn check_tags(tags: &[Tag], count: usize) -> Result<(), OpError> {
    if count == 0 || tags.iter().any(|t| t.from > t.to || t.to >= count) {
        return Err(OpError::OutOfBounds);
    }
    Ok(())
}
fn check_grids(doc: &Document, cels: &[Grid], count: usize) -> Result<(), OpError> {
    if cels.len() != count
        || cels
            .iter()
            .any(|g| g.cols() != doc.cols || g.rows() != doc.rows)
    {
        return Err(OpError::BadCanvas);
    }
    for g in cels {
        for &c in g.cells() {
            crate::op::check_cell(doc, c)?;
        }
    }
    Ok(())
}
