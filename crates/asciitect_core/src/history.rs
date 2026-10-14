//! ROLE: Grouped reversible edits and identities of the states they connect.
//! OWNER: The editing session owns its history and retained operation buffers.
//! INVARIANTS: A state id is never reused for a new edit; a gesture replays as one group.

use crate::op::apply_owned;
use crate::{Dirty, Document, Op, OpError};

/// Linear undo/redo. Edits made between `begin_group` and `end_group`
/// (one pencil stroke, for instance) undo as a single step.
#[derive(Default)]
pub struct History {
    undo: Vec<Group>,
    redo: Vec<Group>,
    open: Option<Group>,
    state: u64,
    next_state: u64,
}

/// The operations restore the state from before this group was recorded.
struct Group {
    operations: Vec<Op>,
    state: u64,
}

/// Where a step of the history writes, for the editor to show it: the cells of a layer in a
/// frame, or the duration of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    Cel { layer: usize, frame: usize },
    Duration { frame: usize },
}

impl Group {
    /// Where the group writes first when replayed (operations replay last-recorded-first).
    fn spot(&self) -> Option<Spot> {
        self.operations.iter().rev().find_map(|op| match op {
            Op::SetCells { layer, frame, .. } => Some(Spot::Cel {
                layer: *layer,
                frame: *frame,
            }),
            Op::Timeline(crate::TimelineEdit::Duration { index, .. }) => {
                Some(Spot::Duration { frame: *index })
            }
            _ => None,
        })
    }
}

impl History {
    /// An empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// Identifies this exact historical state, including edits inside an open group.
    pub fn state_id(&self) -> u64 {
        self.state
    }

    /// Estimated retained heap bytes, excluding allocator overhead.
    pub fn retained_bytes(&self) -> usize {
        let payload = |group: &Group| {
            group.operations.capacity() * std::mem::size_of::<Op>()
                + group
                    .operations
                    .iter()
                    .map(Op::retained_bytes)
                    .sum::<usize>()
        };
        (self.undo.capacity() + self.redo.capacity()) * std::mem::size_of::<Group>()
            + self
                .undo
                .iter()
                .chain(&self.redo)
                .chain(self.open.iter())
                .map(payload)
                .sum::<usize>()
    }

    /// Opens a group so the next edits undo as one step; does nothing if one is already open.
    pub fn begin_group(&mut self) {
        if self.open.is_none() {
            self.open = Some(Group {
                operations: Vec::new(),
                state: self.state,
            });
        }
    }

    /// Closes the open group; a group that recorded no edit is dropped.
    pub fn end_group(&mut self) {
        if let Some(group) = self.open.take()
            && !group.operations.is_empty()
        {
            self.undo.push(group);
        }
    }

    /// Applies an edit and records how to undo it. Edits that change nothing are not recorded.
    pub fn apply(&mut self, doc: &mut Document, op: &Op) -> Result<Dirty, OpError> {
        self.apply_owned(doc, op.clone())
    }

    /// `apply`, taking the edit by value so it is not cloned.
    pub fn apply_owned(&mut self, doc: &mut Document, op: Op) -> Result<Dirty, OpError> {
        let applied = apply_owned(doc, op)?;
        if !applied.changed {
            return Ok(Dirty::None);
        }
        self.redo.clear();
        match &mut self.open {
            Some(group) => group.operations.push(applied.inverse),
            None => self.undo.push(Group {
                operations: vec![applied.inverse],
                state: self.state,
            }),
        }
        self.next_state += 1;
        self.state = self.next_state;
        Ok(applied.dirty)
    }

    /// Whether `undo` has an edit to revert, including one in the open group.
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
            || self
                .open
                .as_ref()
                .is_some_and(|group| !group.operations.is_empty())
    }

    /// Whether `redo` has an edit to reapply.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Where `undo` would write, ignoring the open group.
    pub(crate) fn undo_spot(&self) -> Option<Spot> {
        self.undo.last().and_then(Group::spot)
    }

    /// Where `redo` would write.
    pub(crate) fn redo_spot(&self) -> Option<Spot> {
        self.redo.last().and_then(Group::spot)
    }

    /// Closes the open group, then reverts the last group; returns what to redraw, `Dirty::None`
    /// when there is nothing to undo.
    pub fn undo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.undo, &mut self.redo, doc, &mut self.state)
    }

    /// Closes the open group, then reapplies the last undone group; returns what to redraw,
    /// `Dirty::None` when there is nothing to redo.
    pub fn redo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.redo, &mut self.undo, doc, &mut self.state)
    }

    /// Pops a group from `from`, applies it last-edit-first, and pushes the
    /// group that reverses it onto `to`.
    fn replay(
        from: &mut Vec<Group>,
        to: &mut Vec<Group>,
        doc: &mut Document,
        state: &mut u64,
    ) -> Dirty {
        let Some(group) = from.pop() else {
            return Dirty::None;
        };
        let mut dirty = Dirty::None;
        let mut reverse = Vec::with_capacity(group.operations.len());
        for op in group.operations.into_iter().rev() {
            // Recorded inverses were produced by `apply`, so they fit the state they restore.
            // A failure here is a broken invariant: loud in development, skipped in release.
            match apply_owned(doc, op) {
                Ok(applied) => {
                    dirty = dirty.union(applied.dirty);
                    reverse.push(applied.inverse);
                }
                Err(error) => {
                    debug_assert!(false, "recorded inverse no longer applies: {error}");
                }
            }
        }
        if !reverse.is_empty() {
            to.push(Group {
                operations: reverse,
                state: *state,
            });
            *state = group.state;
        }
        dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, CellChange, ColorId, Font, GlyphId, Ink};

    #[test]
    fn undo_and_redo_transfer_the_stored_canvas_without_cloning_it() {
        let mut doc = doc();
        let previous = doc.cels()[0].cells().as_ptr();
        let mut history = History::new();
        history
            .apply(
                &mut doc,
                &Op::ReplaceCanvas {
                    cols: 4,
                    rows: 2,
                    cels: vec![crate::Grid::new(4, 2)],
                },
            )
            .unwrap();
        let resized = doc.cels()[0].cells().as_ptr();
        history.undo(&mut doc);
        assert_eq!(doc.cels()[0].cells().as_ptr(), previous);
        history.redo(&mut doc);
        assert_eq!(doc.cels()[0].cells().as_ptr(), resized);
    }

    #[test]
    fn retained_memory_counts_payloads_in_undo_redo_and_open_groups() {
        let mut doc = doc();
        let mut history = History::new();
        assert_eq!(history.retained_bytes(), 0);
        history.begin_group();
        history.apply(&mut doc, &put(0)).unwrap();
        assert!(history.retained_bytes() >= std::mem::size_of::<CellChange>());
        history.end_group();
        history
            .apply(
                &mut doc,
                &Op::ReplaceCanvas {
                    cols: 64,
                    rows: 64,
                    cels: vec![crate::Grid::new(64, 64)],
                },
            )
            .unwrap();
        history.undo(&mut doc);
        let retained = history.retained_bytes();
        assert!(retained >= 64 * 64 * std::mem::size_of::<Cell>());
        history.apply(&mut doc, &put(1)).unwrap();
        assert!(
            history.retained_bytes() < retained,
            "a new branch drops the old redo payload"
        );
    }

    #[test]
    fn a_new_branch_never_reuses_a_state_id() {
        // The window calls a drawing saved when its state id is the saved one: an edit made
        // after an undo must not look like the state that was saved.
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(0)).unwrap();
        let saved = history.state_id();
        history.undo(&mut doc);
        history.apply(&mut doc, &put(1)).unwrap();
        assert_ne!(history.state_id(), saved);
        history.undo(&mut doc);
        history.redo(&mut doc);
        assert_ne!(history.state_id(), saved);
    }

    fn doc() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        Document::new(3, 1, font).unwrap()
    }

    fn put(x: u32) -> Op {
        let cell = Cell {
            ink: Some(Ink {
                glyph: GlyphId(1),
                fg: ColorId(15),
            }),
            bg: None,
        };
        Op::SetCells {
            layer: 0,
            frame: 0,
            changes: vec![CellChange { x, y: 0, cell }],
        }
    }

    #[test]
    fn undo_and_redo_walk_the_same_states() {
        let mut doc = doc();
        let mut history = History::new();
        let blank = doc.clone();
        history.apply(&mut doc, &put(0)).unwrap();
        let one = doc.clone();
        history.apply(&mut doc, &put(1)).unwrap();
        let two = doc.clone();

        assert_ne!(history.undo(&mut doc), Dirty::None);
        assert_eq!(doc, one);
        history.undo(&mut doc);
        assert_eq!(doc, blank);
        assert!(!history.can_undo());
        assert_eq!(history.undo(&mut doc), Dirty::None);

        history.redo(&mut doc);
        assert_eq!(doc, one);
        history.redo(&mut doc);
        assert_eq!(doc, two);
        assert!(!history.can_redo());
    }

    #[test]
    fn a_group_is_undone_and_redone_as_one_step() {
        let mut doc = doc();
        let mut history = History::new();
        let blank = doc.clone();
        history.begin_group();
        history.apply(&mut doc, &put(0)).unwrap();
        history.apply(&mut doc, &put(1)).unwrap();
        history.apply(&mut doc, &put(2)).unwrap();
        history.end_group();
        let full = doc.clone();

        history.undo(&mut doc);
        assert_eq!(doc, blank);
        history.redo(&mut doc);
        assert_eq!(doc, full);
        history.undo(&mut doc);
        assert_eq!(doc, blank);
    }

    #[test]
    fn a_new_edit_clears_redo_and_noops_are_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(0)).unwrap();
        history.undo(&mut doc);
        assert!(history.can_redo());
        history.apply(&mut doc, &put(1)).unwrap();
        assert!(!history.can_redo());

        let mut fresh = History::new();
        let empty = Op::SetCells {
            layer: 0,
            frame: 0,
            changes: Vec::new(),
        };
        assert_eq!(fresh.apply(&mut doc, &empty), Ok(Dirty::None));
        assert!(!fresh.can_undo());
        fresh.begin_group();
        fresh.end_group();
        assert!(!fresh.can_undo());
    }

    #[test]
    fn a_group_writing_the_same_cell_twice_keeps_its_order() {
        let mut doc = doc();
        let mut history = History::new();
        let blank = doc.clone();
        let bg_only = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        let overwrite = Op::SetCells {
            layer: 0,
            frame: 0,
            changes: vec![CellChange {
                x: 0,
                y: 0,
                cell: bg_only,
            }],
        };
        history.begin_group();
        history.apply(&mut doc, &put(0)).unwrap();
        history.apply(&mut doc, &overwrite).unwrap();
        history.end_group();
        let full = doc.clone();
        assert_eq!(full.cel(0, 0).unwrap().get(0, 0), Some(bg_only));

        history.undo(&mut doc);
        assert_eq!(doc, blank);
        history.redo(&mut doc);
        assert_eq!(doc, full);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "recorded inverse no longer applies: cell outside the canvas")]
    fn undoing_on_a_document_the_inverse_does_not_fit_is_loud_in_development() {
        let mut history = History::new();
        history.apply(&mut doc(), &put(2)).unwrap();
        let mut narrow = Document::new(1, 1, doc().font).unwrap();
        history.undo(&mut narrow);
    }

    #[test]
    fn a_failed_op_is_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        assert!(history.apply(&mut doc, &put(9)).is_err());
        assert!(!history.can_undo());
    }
}
