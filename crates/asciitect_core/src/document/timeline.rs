//! Owned structural inverses: removing one frame retains only that frame's cels.
use super::{Document, Frame, Layer, Tag};
use crate::{Applied, Dirty, Grid, Op, OpError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimelineEdit {
    Frame {
        index: usize,
        value: Option<Frame>,
        cels: Vec<Grid>,
        tags: Vec<Tag>,
    },
    Layer {
        index: usize,
        value: Option<Layer>,
        cels: Vec<Grid>,
    },
    MoveFrame {
        from: usize,
        to: usize,
        tags: Vec<Tag>,
    },
    MoveLayer {
        from: usize,
        to: usize,
    },
    Duration {
        index: usize,
        ms: u32,
    },
    LayerProperties {
        index: usize,
        value: Layer,
    },
}

impl TimelineEdit {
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
                check_tags(&tags, count)?;
                if let Some(frame) = value {
                    if index > doc.frames.len() {
                        return Err(OpError::NoSuchCel);
                    }
                    check_grids(doc, &cels, n)?;
                    doc.frames.insert(index, frame);
                    doc.cels.splice(index * n..index * n, cels);
                    Self::Frame {
                        index,
                        value: None,
                        cels: vec![],
                        tags: std::mem::replace(&mut doc.tags, tags),
                    }
                } else {
                    if index >= doc.frames.len() || count == 0 || !cels.is_empty() {
                        return Err(OpError::NoSuchCel);
                    }
                    let frame = doc.frames.remove(index);
                    let cels = doc.cels.drain(index * n..(index + 1) * n).collect();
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
                    for f in (0..doc.frames.len()).rev() {
                        doc.cels.insert(f * n + index, cels.pop().unwrap());
                    }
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
                    for f in (0..doc.frames.len()).rev() {
                        cels.push(doc.cels.remove(f * n + index));
                    }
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
                move_item(&mut doc.frames, from, to);
                let n = doc.layers.len();
                if from < to {
                    doc.cels[from * n..(to + 1) * n].rotate_left(n);
                } else if from > to {
                    doc.cels[to * n..(from + 1) * n].rotate_right(n);
                }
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
                move_item(&mut doc.layers, from, to);
                for cels in doc.cels.chunks_mut(n) {
                    move_item(cels, from, to);
                }
                Self::MoveLayer { from: to, to: from }
            }
            Self::Duration { index, ms } => {
                let frame = doc.frames.get_mut(index).ok_or(OpError::NoSuchCel)?;
                changed = ms != frame.duration_ms;
                Self::Duration {
                    index,
                    ms: std::mem::replace(&mut frame.duration_ms, ms),
                }
            }
            Self::LayerProperties { index, value } => {
                let layer = doc.layers.get_mut(index).ok_or(OpError::NoSuchCel)?;
                changed = *layer != value;
                Self::LayerProperties {
                    index,
                    value: std::mem::replace(layer, value),
                }
            }
        };
        Ok(Applied {
            inverse: Op::Timeline(inverse),
            changed,
            dirty: if changed { Dirty::All } else { Dirty::None },
        })
    }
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
