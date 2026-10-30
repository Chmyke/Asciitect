//! ROLE: The groups of a drawing, told by the depths of its layers: a group holds the layers just
//! below it that are deeper than it, and its eye and padlock hold for them.
//! INVARIANTS: From the top layer down, the depth starts at 0 and rises by one at most, and only
//! right under a group; no depth passes `MAX_DEPTH`. Removing a layer that is not a group with
//! content keeps the rule; so does removing the content of a group from its lowest layer up.

use std::ops::Range;

use super::{Document, Layer, MAX_DEPTH};

/// Whether the depths of `layers`, bottom first, make groups.
pub(super) fn holds(layers: &[Layer]) -> bool {
    holds_by(
        layers
            .iter()
            .map(|layer| (layer.depth, layer.group.is_some())),
    )
}

/// `holds` for the depth of each layer and whether it is a group, bottom first.
pub(crate) fn holds_by(marks: impl DoubleEndedIterator<Item = (u8, bool)>) -> bool {
    let mut above: Option<(u8, bool)> = None;
    for (depth, group) in marks.rev() {
        let most = above.map_or(0, |(depth, group)| depth + u8::from(group));
        if depth > most || depth > MAX_DEPTH {
            return false;
        }
        above = Some((depth, group));
    }
    true
}

impl Document {
    /// The group that holds layer `layer`, if any.
    pub fn parent(&self, layer: usize) -> Option<usize> {
        let depth = self.layers.get(layer)?.depth;
        if depth == 0 {
            return None;
        }
        (layer + 1..self.layers.len()).find(|&above| self.layers[above].depth < depth)
    }

    /// The groups that hold layer `layer`, innermost first.
    pub fn ancestors(&self, layer: usize) -> impl Iterator<Item = usize> + '_ {
        std::iter::successors(self.parent(layer), move |&group| self.parent(group))
    }

    /// The layers group `group` holds, at any depth: the run just below it. Empty for a layer
    /// that is not a group or a group with nothing in it.
    pub fn content(&self, group: usize) -> Range<usize> {
        let Some(depth) = self.layers.get(group).map(|layer| layer.depth) else {
            return 0..0;
        };
        let mut start = group;
        while start > 0 && self.layers[start - 1].depth > depth {
            start -= 1;
        }
        start..group
    }

    /// Layer `layer` and everything it holds: what moves, hides or is deleted with it.
    pub fn subtree(&self, layer: usize) -> Range<usize> {
        self.content(layer).start..layer + 1
    }

    /// Whether layer `layer` is shown: its eye and the eyes of its groups are open.
    pub fn shown(&self, layer: usize) -> bool {
        self.layers.get(layer).is_some_and(|l| l.visible)
            && self
                .ancestors(layer)
                .all(|group| self.layers[group].visible)
    }

    /// Whether layer `layer` or one of its groups is locked: then nothing edits it.
    pub fn locked_in(&self, layer: usize) -> bool {
        self.layers.get(layer).is_some_and(|l| l.locked)
            || self.ancestors(layer).any(|group| self.layers[group].locked)
    }

    /// Whether the tools may draw on layer `layer`: unlocked, in no locked group, and not a group.
    pub fn paintable(&self, layer: usize) -> bool {
        self.layers.get(layer).is_some_and(|l| l.group.is_none()) && !self.locked_in(layer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Font, Group};

    /// A drawing whose layers, bottom first, have these depths and group marks.
    fn tree(marks: &[(u8, bool)]) -> Document {
        let mut doc = Document::new(2, 2, Font::new(1, 1).unwrap()).unwrap();
        for _ in 1..marks.len() {
            doc.add_layer("L");
        }
        for (layer, &(depth, group)) in marks.iter().enumerate() {
            let layer = doc.layer_mut(layer).unwrap();
            layer.depth = depth;
            layer.group = group.then_some(Group { open: true });
        }
        doc
    }

    #[test]
    fn depths_make_groups_only_under_a_group_one_level_at_a_time() {
        // Top first: group, its layer, its subgroup, the subgroup's layer, a top layer.
        let good = [(0, false), (2, false), (1, true), (1, false), (0, true)];
        assert!(holds_by(good.into_iter()));
        assert!(tree(&good).validate().is_ok());
        // Deeper under a layer that is not a group.
        assert!(!holds_by([(1, false), (0, false)].into_iter()));
        // Two levels at once.
        assert!(!holds_by([(2, false), (0, true)].into_iter()));
        // The top layer is at the top level.
        assert!(!holds_by([(1, false)].into_iter()));
        assert_eq!(
            tree(&[(1, false), (0, false)]).validate(),
            Err(crate::DocError::BadGroups)
        );
        // An empty group, and the deepest nesting allowed, but not one more.
        assert!(holds_by([(0, false), (0, true)].into_iter()));
        let deepest: Vec<_> = (0..=MAX_DEPTH).rev().map(|d| (d, true)).collect();
        assert!(holds_by(deepest.into_iter()));
        let deeper: Vec<_> = (0..=MAX_DEPTH + 1).rev().map(|d| (d, true)).collect();
        assert!(!holds_by(deeper.into_iter()));
    }

    #[test]
    fn a_group_holds_the_deeper_run_below_it() {
        let doc = tree(&[(0, false), (2, false), (1, true), (1, false), (0, true)]);
        assert_eq!(doc.content(4), 1..4);
        assert_eq!(doc.content(2), 1..2);
        assert_eq!(doc.content(3), 3..3);
        assert_eq!(doc.content(0), 0..0);
        assert_eq!(doc.subtree(2), 1..3);
        assert_eq!(doc.parent(1), Some(2));
        assert_eq!(doc.parent(3), Some(4));
        assert_eq!(doc.parent(4), None);
        assert_eq!(doc.ancestors(1).collect::<Vec<_>>(), [2, 4]);
    }

    #[test]
    fn eyes_and_padlocks_of_groups_hold_for_their_content() {
        let mut doc = tree(&[(0, false), (2, false), (1, true), (1, false), (0, true)]);
        assert!(doc.shown(1) && !doc.locked_in(1) && doc.paintable(1));
        assert!(!doc.paintable(2), "a group holds no drawing");
        doc.layer_mut(4).unwrap().visible = false;
        assert!(!doc.shown(1) && !doc.shown(3) && doc.shown(0));
        doc.layer_mut(2).unwrap().locked = true;
        assert!(doc.locked_in(1) && !doc.paintable(1) && !doc.locked_in(3));
    }
}
