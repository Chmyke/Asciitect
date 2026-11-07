//! ROLE: the gestures on groups: wrap a layer in a group, take a group apart, delete a group with
//! what it holds, and put a layer and what it holds at a new place and depth, as a drag in the
//! timeline does. Each is one undo step, and gives back the edits it made, in order, for what
//! follows the layers by their index (the unfolded tracks of the timeline).
//! INVARIANTS: every edit sent keeps the groups whole (`document/groups.rs`): a gesture that
//! would break them changes nothing.

use std::ops::RangeInclusive;

use super::Session;
use crate::{DocError, Grid, Group, Layer, MAX_DEPTH, Op, Run, TimelineEdit};

impl Session {
    /// Wraps the current layer, and what it holds, in a new open group just above it, which
    /// becomes current. Refused, changing nothing, past `MAX_DEPTH` groups or the cell budget.
    pub fn group_layer(&mut self) -> Result<Vec<TimelineEdit>, DocError> {
        let doc = &self.doc;
        let (layer, subtree) = (self.layer, doc.subtree(self.layer));
        let depth = doc.layers()[layer].depth;
        if subtree.clone().any(|l| doc.layers()[l].depth >= MAX_DEPTH) {
            return Err(DocError::BadGroups);
        }
        self.require_cells(
            doc.layers().len() + 1,
            doc.frames().len(),
            doc.cols(),
            doc.rows(),
        )?;
        self.finish_cel_edit();
        let value = Layer {
            group: Some(Group { open: true }),
            depth,
            ..Layer::new(
                asciitect_text::LayerText::DefaultGroup {
                    n: self.doc.layers().len() + 1,
                }
                .to_string(),
            )
        };
        let Op::Timeline(insert) = self.empty_layer(layer + 1, value) else {
            unreachable!("an empty layer is a timeline edit");
        };
        let order = (0..=self.doc.layers().len())
            .map(|l| {
                let depth = if l == layer + 1 {
                    depth
                } else {
                    let old = if l > layer + 1 { l - 1 } else { l };
                    self.doc.layers()[old].depth + u8::from(subtree.contains(&old))
                };
                (l, depth)
            })
            .collect();
        let edits = self.commit_edits(vec![insert, TimelineEdit::Restack { order }]);
        self.layer = layer + 1;
        Ok(edits)
    }

    /// Takes the current group apart: what it held stays in place, one level up, and the group
    /// row goes. Nothing, changing nothing, when the current layer is not a group or is locked.
    pub fn ungroup(&mut self) -> Vec<TimelineEdit> {
        let group = self.layer;
        let doc = &self.doc;
        if doc.layers()[group].group.is_none() || doc.locked_in(group) {
            return Vec::new();
        }
        self.finish_cel_edit();
        let doc = &self.doc;
        let content = doc.content(group);
        let order = (0..doc.layers().len())
            .map(|l| (l, doc.layers()[l].depth - u8::from(content.contains(&l))))
            .collect();
        let remove = TimelineEdit::Layer {
            index: group,
            value: None,
            runs: vec![],
        };
        let edits = self.commit_edits(vec![TimelineEdit::Restack { order }, remove]);
        self.layer = group.saturating_sub(1);
        self.clamp_active_cel();
        edits
    }

    /// Deletes the current layer, a group with everything it holds, unless that is every layer
    /// or it is locked.
    pub fn delete_layer(&mut self) -> Vec<TimelineEdit> {
        let subtree = self.doc.subtree(self.layer);
        if subtree.len() == self.doc.layers().len() || self.doc.locked_in(self.layer) {
            return Vec::new();
        }
        self.finish_cel_edit();
        // From the lowest layer up, so that each removal takes a layer that holds nothing.
        let index = subtree.start;
        let removals = subtree
            .map(|_| TimelineEdit::Layer {
                index,
                value: None,
                runs: vec![],
            })
            .collect();
        let edits = self.commit_edits(removals);
        self.layer = index.min(self.doc.layers().len() - 1);
        self.clamp_active_cel();
        edits
    }

    /// Moves the current layer, and what it holds, past the next layer above (`up`) or below,
    /// at the depth nearest its own that the new place allows: it walks into and out of groups.
    pub fn step_layer(&mut self, up: bool) -> Option<TimelineEdit> {
        let at = self.doc.subtree(self.layer).start;
        let to = if up { at + 1 } else { at.checked_sub(1)? };
        let depths = self.depths_at(to)?;
        let own = self.doc.layers()[self.layer].depth;
        self.place_layer(to, own.clamp(*depths.start(), *depths.end()))
    }

    /// The depths the current layer may take when it and what it holds are put so that its
    /// lowest layer has index `to` among the other layers: from the depth of the layer that
    /// would be just below (so that it does not join the moved group) to the depth just under
    /// the layer that would be just above (one more for an open group). `None` past the end.
    pub fn depths_at(&self, to: usize) -> Option<RangeInclusive<u8>> {
        self.depths_for(self.layer, to)
    }

    /// `depths_at` for layer `layer`, current or not: what a drag of it may land on.
    pub fn depths_for(&self, layer: usize, to: usize) -> Option<RangeInclusive<u8>> {
        let doc = &self.doc;
        if layer >= doc.layers().len() {
            return None;
        }
        let subtree = doc.subtree(layer);
        let rest: Vec<usize> = (0..doc.layers().len())
            .filter(|l| !subtree.contains(l))
            .collect();
        if to > rest.len() {
            return None;
        }
        let low = to
            .checked_sub(1)
            .map_or(0, |below| doc.layers()[rest[below]].depth);
        let high = rest.get(to).map_or(0, |&above| {
            // Never inside a closed group: what lands there would leave the timeline's rows.
            let closed = doc
                .ancestors(above)
                .filter(|&g| doc.layers()[g].group.is_some_and(|g| !g.open))
                .map(|g| doc.layers()[g].depth)
                .min();
            let above = &doc.layers()[above];
            let most = above.depth + u8::from(above.group.is_some_and(|g| g.open));
            closed.map_or(most, |depth| most.min(depth))
        });
        let own = doc.layers()[layer].depth;
        let deepest = subtree.map(|l| doc.layers()[l].depth - own).max()?;
        let high = high.min(MAX_DEPTH - deepest);
        (low <= high).then_some(low..=high)
    }

    /// Puts the current layer, and what it holds, so that its lowest layer has index `to` among
    /// the other layers, at depth `depth`; it stays current. `None`, changing nothing, when the
    /// depth is not one of `depths_at(to)`, the layer is locked, or it is already there.
    pub fn place_layer(&mut self, to: usize, depth: u8) -> Option<TimelineEdit> {
        if !self.depths_at(to).is_some_and(|d| d.contains(&depth)) || self.doc.locked_in(self.layer)
        {
            return None;
        }
        let doc = &self.doc;
        let subtree = doc.subtree(self.layer);
        let shift = i16::from(depth) - i16::from(doc.layers()[self.layer].depth);
        let rest: Vec<usize> = (0..doc.layers().len())
            .filter(|l| !subtree.contains(l))
            .collect();
        let olds: Vec<usize> = rest[..to]
            .iter()
            .copied()
            .chain(subtree.clone())
            .chain(rest[to..].iter().copied())
            .collect();
        let order: Box<[(usize, u8)]> = olds
            .iter()
            .map(|&old| {
                let depth = i16::from(doc.layers()[old].depth);
                let depth = if subtree.contains(&old) {
                    depth + shift
                } else {
                    depth
                };
                (old, depth as u8)
            })
            .collect();
        let current = to + (self.layer - subtree.start);
        if order
            .iter()
            .enumerate()
            .all(|(k, &(old, d))| old == k && d == self.doc.layers()[old].depth)
        {
            return None;
        }
        self.finish_cel_edit();
        let edit = self
            .commit_edits(vec![TimelineEdit::Restack { order }])
            .pop();
        self.layer = current;
        edit
    }

    /// Applies `edits` in order as one undo step and gives them back.
    fn commit_edits(&mut self, edits: Vec<TimelineEdit>) -> Vec<TimelineEdit> {
        self.one_step(|s| {
            for edit in &edits {
                s.commit(Op::Timeline(edit.clone()));
            }
        });
        edits
    }

    /// The edit that inserts `value` at `index`, its frames each an empty block of one frame.
    pub(super) fn empty_layer(&self, index: usize, value: Layer) -> Op {
        let runs = (0..self.doc.frames().len())
            .map(|_| Run {
                len: 1,
                grid: Grid::new(self.doc.cols(), self.doc.rows()),
            })
            .collect();
        Op::Timeline(TimelineEdit::Layer {
            index,
            value: Some(value),
            runs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Font, Tool};

    /// Layers "0", "1", "2", bottom first, each with a cell drawn at its own column.
    fn three() -> Session {
        let mut doc = Document::new(4, 2, Font::new(1, 1).unwrap()).unwrap();
        doc.add_layer("1");
        doc.add_layer("2");
        Session::new(doc)
    }

    fn shape(s: &Session) -> Vec<(String, u8, bool)> {
        s.doc()
            .layers()
            .iter()
            .map(|l| (l.name.clone(), l.depth, l.group.is_some()))
            .collect()
    }

    fn names(s: &Session) -> Vec<&str> {
        s.doc().layers().iter().map(|l| l.name.as_str()).collect()
    }

    #[test]
    fn default_names_speak_the_language_of_their_creation() {
        use asciitect_text::{Lang, with_lang};
        let mut s = with_lang(Lang::Fr, || {
            let mut s = Session::new(Document::new(4, 2, Font::new(1, 1).unwrap()).unwrap());
            s.group_layer().unwrap();
            s
        });
        assert_eq!(names(&s), ["Calque 1", "Groupe 2"]);
        // Once given, a name belongs to the drawing: another language leaves it as it is.
        s.group_layer().unwrap();
        assert_eq!(names(&s)[..2], ["Calque 1", "Groupe 2"]);
        assert!(names(&s).contains(&"Group 3"), "{:?}", names(&s));
    }

    #[test]
    fn grouping_wraps_the_layer_in_one_undo_step() {
        let mut s = three();
        let before = s.doc().clone();
        s.set_layer(1);
        s.group_layer().unwrap();
        assert_eq!(s.layer(), 2);
        assert_eq!(names(&s), ["Layer 1", "1", "Group 4", "2"]);
        assert_eq!(s.doc().content(2), 1..2);
        assert_eq!(s.doc().layers()[1].depth, 1);
        s.undo();
        assert_eq!(*s.doc(), before);
        s.redo();
        assert_eq!(s.doc().content(2), 1..2);
        // A group in a group, then the group taken apart: its content goes up a level.
        s.group_layer().unwrap();
        assert_eq!(s.doc().content(3), 1..3);
        assert_eq!(s.doc().layers()[1].depth, 2);
        s.set_layer(2);
        assert!(!s.ungroup().is_empty());
        assert_eq!(names(&s), ["Layer 1", "1", "Group 5", "2"]);
        assert_eq!(s.doc().layers()[1].depth, 1);
        s.undo();
        assert_eq!(s.doc().content(3), 1..3);
        s.set_layer(0);
        assert!(s.ungroup().is_empty(), "not a group");
    }

    #[test]
    fn deleting_a_group_takes_its_content_in_one_step() {
        let mut s = three();
        s.set_layer(1);
        s.group_layer().unwrap();
        let grouped = s.doc().clone();
        s.delete_layer();
        assert_eq!(names(&s), ["Layer 1", "2"]);
        s.undo();
        assert_eq!(*s.doc(), grouped);
        // Not when that would leave no layer.
        let mut alone = Session::new(Document::new(2, 2, Font::new(1, 1).unwrap()).unwrap());
        alone.group_layer().unwrap();
        alone.delete_layer();
        assert_eq!(alone.doc().layers().len(), 2);
    }

    #[test]
    fn a_layer_enters_and_leaves_a_group_at_the_depths_allowed() {
        let mut s = three();
        s.set_layer(1);
        s.group_layer().unwrap();
        // "Layer 1" (0) goes into the group, under "1": just below it, at depth 1.
        s.set_layer(0);
        assert_eq!(s.depths_at(0), Some(0..=1));
        assert!(s.place_layer(0, 1).is_some());
        assert_eq!(s.doc().content(2), 0..2);
        // At the top, only the top level; past the end, nothing.
        assert_eq!(s.depths_at(3), Some(0..=0));
        assert_eq!(s.depths_at(4), None);
        assert!(s.place_layer(3, 1).is_none());
        assert!(s.place_layer(3, 0).is_some());
        assert_eq!(names(&s), ["1", "Group 4", "2", "Layer 1"]);
        assert_eq!(s.layer(), 3, "the layer stays current");
        // The group moves with its content.
        s.set_layer(1);
        assert!(s.place_layer(2, 0).is_some());
        assert!(s.place_layer(2, 0).is_none(), "already there");
        assert_eq!(
            shape(&s)[2..],
            [("1".into(), 1, false), ("Group 4".into(), 0, true)]
        );
        s.undo();
        assert_eq!(names(&s), ["1", "Group 4", "2", "Layer 1"]);
    }

    #[test]
    fn stepping_walks_a_layer_into_and_out_of_a_group() {
        let mut s = three();
        s.set_layer(1);
        s.group_layer().unwrap();
        // "2" (top) steps down past the group row: it lands in the group, at the top of it.
        s.set_layer(3);
        assert!(s.step_layer(false).is_some());
        assert_eq!(
            shape(&s)[1..],
            [
                ("1".into(), 1, false),
                ("2".into(), 1, false),
                ("Group 4".into(), 0, true),
            ]
        );
        // Then down past "1", still in the group; then out at the bottom, at the top level.
        assert!(s.step_layer(false).is_some());
        assert_eq!(names(&s), ["Layer 1", "2", "1", "Group 4"]);
        assert!(s.step_layer(false).is_some());
        assert_eq!(shape(&s)[0], ("2".into(), 0, false));
        assert!(s.step_layer(false).is_none(), "already at the bottom");
    }

    #[test]
    fn a_group_holds_no_drawing_and_its_padlock_holds_its_content() {
        let mut s = three();
        s.set_layer(1);
        s.group_layer().unwrap();
        s.set_tool(Tool::Pencil);
        let before = s.doc().clone();
        s.pointer_down(0, 0);
        s.pointer_up(0, 0);
        assert_eq!(*s.doc(), before, "the group is not drawn on");
        let mut locked = s.doc().layers()[2].clone();
        locked.locked = true;
        s.update_layer(locked);
        s.set_layer(1);
        let before = s.doc().clone();
        s.pointer_down(1, 0);
        s.pointer_up(1, 0);
        assert_eq!(
            *s.doc(),
            before,
            "a layer of a locked group is not drawn on"
        );
        s.delete_layer();
        assert_eq!(*s.doc(), before, "nor deleted");
        assert!(
            s.set_animated(crate::Property::Opacity, true).is_err(),
            "nor animated"
        );
        assert_eq!(*s.doc(), before);
    }
}
