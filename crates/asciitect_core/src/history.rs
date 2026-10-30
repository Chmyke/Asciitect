//! ROLE: Grouped reversible edits and identities of the states they connect; a step can also
//! bring back the selection.
//! OWNER: The editing session owns its history and retained operation buffers.
//! INVARIANTS: A state id is never reused for a new edit; a gesture replays as one group.

use std::collections::VecDeque;

use crate::op::apply_owned;
use crate::{Dirty, Document, Op, OpError, Region};

/// Most memory the steps to undo and redo may hold, in bytes. Past it the oldest steps are
/// forgotten; the last one is always kept, whatever its size.
pub const MAX_HISTORY_BYTES: usize = 512 * 1024 * 1024;

/// Linear undo/redo. Edits made between `begin_group` and `end_group`
/// (one pencil stroke, for instance) undo as a single step.
pub struct History {
    /// Oldest first.
    undo: VecDeque<Group>,
    redo: VecDeque<Group>,
    open: Option<Group>,
    state: u64,
    next_state: u64,
    /// What the groups of `undo` and `redo` hold, in bytes.
    kept: usize,
    limit: usize,
    /// A layer kept in step with the layer edits the history applies, undoes and redoes; see
    /// `track_layer`.
    tracked: Option<usize>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            undo: VecDeque::new(),
            redo: VecDeque::new(),
            open: None,
            state: 0,
            next_state: 0,
            kept: 0,
            limit: MAX_HISTORY_BYTES,
            tracked: None,
        }
    }
}

/// The operations restore the state from before this group was recorded.
struct Group {
    operations: Vec<Op>,
    state: u64,
    /// What the operations hold, in bytes; counted when the group is closed.
    bytes: usize,
    /// Where an undo or a redo of the group shows the editor, when it is not where the group
    /// wrote first.
    home: Option<Spot>,
    /// The selection around the group, when the step that recorded it noted one.
    selections: Option<Selections>,
}

impl Group {
    fn new(operations: Vec<Op>, state: u64) -> Self {
        Self {
            operations,
            state,
            bytes: 0,
            home: None,
            selections: None,
        }
    }

    /// The group, done recording: its weight is counted once, here.
    fn closed(mut self) -> Self {
        self.bytes = self.payload();
        self
    }

    fn payload(&self) -> usize {
        self.operations.capacity() * std::mem::size_of::<Op>()
            + self
                .operations
                .iter()
                .map(Op::retained_bytes)
                .sum::<usize>()
    }
}

/// Where a step of the history writes, for the editor to show it: the cells of a layer in a
/// frame, the duration of a frame, or a track of a layer at a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    Cel {
        layer: usize,
        frame: usize,
    },
    Duration {
        frame: usize,
    },
    /// A motion edit: the frame and track (a property, or a setting of a live effect) it was made
    /// at. Its edit holds only the layer's whole motion, so the session notes this spot as the
    /// step's home.
    Key {
        layer: usize,
        frame: usize,
        track: crate::TrackId,
    },
    /// An edit of a layer's stack of live effects as a whole (adding, removing, moving, turning
    /// off, applying one): the frame it was made at and the effect it was about.
    Effect {
        layer: usize,
        frame: usize,
        effect: usize,
    },
}

/// The selection before and after a step, for undo and redo to bring back. A region shares its
/// cells, so noting one copies none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Selections {
    pub before: Option<Region>,
    pub after: Option<Region>,
}

impl Group {
    /// Where the group is shown when replayed: its home, else where it writes first
    /// (operations replay last-recorded-first).
    fn spot(&self) -> Option<Spot> {
        self.home.or_else(|| self.written_spot())
    }

    fn written_spot(&self) -> Option<Spot> {
        self.operations.iter().rev().find_map(|op| match op {
            Op::SetCells { layer, frame, .. } | Op::SetDrawing { layer, frame, .. } => {
                Some(Spot::Cel {
                    layer: *layer,
                    frame: *frame,
                })
            }
            Op::Timeline(crate::TimelineEdit::Duration { index, .. }) => {
                Some(Spot::Duration { frame: *index })
            }
            Op::Timeline(crate::TimelineEdit::Runs { layer, start, .. }) => Some(Spot::Cel {
                layer: *layer,
                frame: *start,
            }),
            // A motion holds no frame: the session sets its `Spot::Key` as the step's home.
            Op::Timeline(crate::TimelineEdit::Motion { .. }) => None,
            _ => None,
        })
    }
}

impl History {
    /// An empty history.
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty history that keeps at most `limit` bytes of steps.
    #[cfg(any(test, feature = "testing"))]
    pub fn with_limit(limit: usize) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    /// Identifies this exact historical state, including edits inside an open group.
    pub fn state_id(&self) -> u64 {
        self.state
    }

    /// Estimated retained heap bytes, excluding allocator overhead.
    pub fn retained_bytes(&self) -> usize {
        (self.undo.capacity() + self.redo.capacity()) * std::mem::size_of::<Group>()
            + self.kept
            + self.open.as_ref().map_or(0, Group::payload)
    }

    /// Starts following the layer at `layer`, or stops with `None`. Layers have no identity beyond
    /// their index, so an insertion, a move, a removal, and the undo or redo of one, would leave
    /// an index held outside on the wrong layer: the history moves this one with them, and drops
    /// it when its layer is removed.
    pub fn track_layer(&mut self, layer: Option<usize>) {
        self.tracked = layer;
    }

    /// The followed layer, where it is now.
    pub fn tracked_layer(&self) -> Option<usize> {
        self.tracked
    }

    /// Where the followed layer is once `op` is applied; `None` when `op` leaves it where it is.
    fn followed_by(&self, op: &Op) -> Option<Option<usize>> {
        match (op, self.tracked) {
            (Op::Timeline(edit), Some(layer)) => Some(edit.follow_layer(layer)),
            _ => None,
        }
    }

    /// Opens a group so the next edits undo as one step; does nothing if one is already open.
    pub fn begin_group(&mut self) {
        if self.open.is_none() {
            self.open = Some(Group::new(Vec::new(), self.state));
        }
    }

    /// Sets the place the open group shows when undone or redone, instead of the first one it
    /// writes; does nothing without an open group.
    pub(crate) fn set_home(&mut self, spot: Spot) {
        if let Some(group) = &mut self.open {
            group.home = Some(spot);
        }
    }

    /// Notes the selection before and after the open group; nothing without an open group.
    pub(crate) fn set_selections(&mut self, selections: Selections) {
        if let Some(group) = &mut self.open {
            group.selections = Some(selections);
        }
    }

    /// Closes the open group; a group that recorded no edit is dropped.
    pub fn end_group(&mut self) {
        if let Some(group) = self.open.take()
            && !group.operations.is_empty()
        {
            self.push_undo(group);
        }
    }

    /// Adds a closed step to undo, then forgets the oldest steps while the history holds more
    /// than its limit, keeping the newest.
    fn push_undo(&mut self, group: Group) {
        let group = group.closed();
        self.kept += group.bytes;
        self.undo.push_back(group);
        while self.kept > self.limit && self.undo.len() > 1 {
            if let Some(oldest) = self.undo.pop_front() {
                self.kept -= oldest.bytes;
            }
        }
    }

    /// Applies an edit and records how to undo it. Edits that change nothing are not recorded.
    pub fn apply(&mut self, doc: &mut Document, op: &Op) -> Result<Dirty, OpError> {
        self.apply_owned(doc, op.clone())
    }

    /// `apply`, taking the edit by value so it is not cloned.
    pub fn apply_owned(&mut self, doc: &mut Document, op: Op) -> Result<Dirty, OpError> {
        let followed = self.followed_by(&op);
        let applied = apply_owned(doc, op)?;
        if !applied.changed {
            return Ok(Dirty::None);
        }
        if let Some(layer) = followed {
            self.tracked = layer;
        }
        self.kept -= self.redo.drain(..).map(|group| group.bytes).sum::<usize>();
        match &mut self.open {
            Some(group) => group.operations.push(applied.inverse),
            None => self.push_undo(Group::new(vec![applied.inverse], self.state)),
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

    /// Forgets the steps to redo from the first one that appends colors to the palette: once
    /// the palette has grown outside the history, they would put the colors on other ids. The
    /// steps to redo before it are kept.
    pub(crate) fn forget_redo_appending_colors(&mut self) {
        let appends = |group: &Group| {
            group
                .operations
                .iter()
                .any(|op| matches!(op, Op::AppendColors { colors } if !colors.is_empty()))
        };
        // The next step to redo is the last one: the first to append is the last that does.
        if let Some(index) = self.redo.iter().rposition(appends) {
            self.kept -= self
                .redo
                .drain(..=index)
                .map(|group| group.bytes)
                .sum::<usize>();
        }
    }

    /// Whether `redo` has an edit to reapply.
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Where `undo` would write, ignoring the open group.
    pub(crate) fn undo_spot(&self) -> Option<Spot> {
        self.undo.back().and_then(Group::spot)
    }

    /// Where `redo` would write.
    pub(crate) fn redo_spot(&self) -> Option<Spot> {
        self.redo.back().and_then(Group::spot)
    }

    /// The selection `undo` would bring back, if the step it reverts noted one.
    pub(crate) fn undo_selection(&self) -> Option<Option<Region>> {
        self.undo
            .back()
            .and_then(|group| group.selections.as_ref())
            .map(|selections| selections.before.clone())
    }

    /// The selection `redo` would bring back, if the step it reapplies noted one.
    pub(crate) fn redo_selection(&self) -> Option<Option<Region>> {
        self.redo
            .back()
            .and_then(|group| group.selections.as_ref())
            .map(|selections| selections.after.clone())
    }

    /// Closes the open group, then reverts the last group; returns what to redraw, `Dirty::None`
    /// when there is nothing to undo.
    pub fn undo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        let Some(group) = self.undo.pop_back() else {
            return Dirty::None;
        };
        self.kept -= group.bytes;
        let (reverse, dirty) = self.replay(group, doc);
        if let Some(reverse) = reverse {
            self.kept += reverse.bytes;
            self.redo.push_back(reverse);
        }
        dirty
    }

    /// Closes the open group, then reapplies the last undone group; returns what to redraw,
    /// `Dirty::None` when there is nothing to redo.
    pub fn redo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        let Some(group) = self.redo.pop_back() else {
            return Dirty::None;
        };
        self.kept -= group.bytes;
        let (reverse, dirty) = self.replay(group, doc);
        if let Some(reverse) = reverse {
            self.push_undo(reverse);
        }
        dirty
    }

    /// Applies `group` last-edit-first; returns the closed group that reverses it, if any of
    /// it applied, and what to redraw.
    ///
    /// Recorded inverses were produced by `apply`, so they fit the state they restore. When one
    /// no longer applies, the document was changed behind the history's back (a bug, but one a
    /// release build must survive without a panic or a half-trusted step): the rest of the
    /// group is still applied, then every step is forgotten and the whole canvas is to redraw.
    fn replay(&mut self, group: Group, doc: &mut Document) -> (Option<Group>, Dirty) {
        let mut dirty = Dirty::None;
        let mut reverse = Vec::with_capacity(group.operations.len());
        let mut broken = false;
        for op in group.operations.into_iter().rev() {
            let followed = self.followed_by(&op);
            match apply_owned(doc, op) {
                Ok(applied) => {
                    if let Some(layer) = followed {
                        self.tracked = layer;
                    }
                    dirty = dirty.union(applied.dirty);
                    reverse.push(applied.inverse);
                }
                Err(_) => broken = true,
            }
        }
        if broken {
            self.tracked = None;
            self.forget_every_step();
            return (None, Dirty::All);
        }
        if reverse.is_empty() {
            return (None, dirty);
        }
        let mut reversed = Group::new(reverse, self.state).closed();
        reversed.home = group.home;
        reversed.selections = group.selections;
        self.state = group.state;
        (Some(reversed), dirty)
    }

    /// Empties the undo and redo steps and the open group; the drawing is then in a state of its
    /// own, which no step leads to and no saved state matches.
    fn forget_every_step(&mut self) {
        self.undo = VecDeque::new();
        self.redo = VecDeque::new();
        self.open = None;
        self.kept = 0;
        self.next_state += 1;
        self.state = self.next_state;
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

    #[test]
    fn past_its_limit_the_history_forgets_its_oldest_steps_and_keeps_the_newest() {
        let mut doc = doc();
        let mut probe = History::new();
        probe.apply(&mut doc, &put(0)).unwrap();
        let step = probe.kept;
        assert!(step > 0);
        let mut doc = self::doc();
        let mut history = History::with_limit(2 * step);
        for x in 0..3 {
            history.apply(&mut doc, &put(x)).unwrap();
            assert!(history.kept <= 2 * step);
        }
        assert_eq!(history.undo.len(), 2, "the first step is forgotten");
        history.undo(&mut doc);
        history.undo(&mut doc);
        assert!(!history.can_undo());
        assert!(
            doc.cel(0, 0).unwrap().get(0, 0).unwrap().ink.is_some(),
            "kept"
        );
        assert!(doc.cel(0, 0).unwrap().get(1, 0).unwrap().ink.is_none());
        // Redo brings both back, within the limit.
        history.redo(&mut doc);
        history.redo(&mut doc);
        assert!(doc.cel(0, 0).unwrap().get(2, 0).unwrap().ink.is_some());
        assert_eq!(history.kept, 2 * step);
        // A step larger than the limit is still kept, alone.
        let mut history = History::with_limit(1);
        history.apply(&mut doc, &put(0)).unwrap();
        history.apply(&mut doc, &put(1)).unwrap();
        assert_eq!(history.undo.len(), 1);
        assert!(history.can_undo());
    }

    #[test]
    fn the_count_of_kept_bytes_follows_every_move_of_a_step() {
        let mut doc = doc();
        let mut history = History::new();
        let counted = |history: &History| {
            history
                .undo
                .iter()
                .chain(&history.redo)
                .map(Group::payload)
                .sum::<usize>()
        };
        history.apply(&mut doc, &put(0)).unwrap();
        history.begin_group();
        history.apply(&mut doc, &put(1)).unwrap();
        history.apply(&mut doc, &put(2)).unwrap();
        history.end_group();
        assert_eq!(history.kept, counted(&history));
        history.undo(&mut doc);
        assert_eq!(history.kept, counted(&history));
        history.redo(&mut doc);
        history.undo(&mut doc);
        history.undo(&mut doc);
        assert_eq!(history.kept, counted(&history));
        history.apply(&mut doc, &put(0)).unwrap();
        assert_eq!(history.kept, counted(&history), "redo was dropped");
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

    /// Crops the canvas to its first `cols` columns without the history knowing: the steps that
    /// wrote further right no longer fit what the document holds.
    fn crop_outside_the_history(doc: &mut Document, cols: u32) {
        let old = doc.cel(0, 0).unwrap();
        let mut grid = crate::Grid::new(cols, 1);
        for x in 0..cols as i32 {
            grid.set(x, 0, old.get(x, 0).unwrap());
        }
        let cropped = Op::ReplaceCanvas {
            cols,
            rows: 1,
            cels: vec![grid],
        };
        apply_owned(doc, cropped).unwrap();
    }

    fn assert_history_is_empty(history: &History) {
        assert!(!history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(history.kept, 0);
        assert!(history.open.is_none());
    }

    #[test]
    fn an_inverse_that_no_longer_applies_empties_the_history() {
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(2)).unwrap();
        crop_outside_the_history(&mut doc, 1);
        let before = history.state_id();

        // The same in development and in release: no panic, and no step left to trust.
        assert_eq!(history.undo(&mut doc), Dirty::All);
        assert_history_is_empty(&history);
        assert_eq!(doc.validate(), Ok(()));
        assert_ne!(history.state_id(), before, "the drawing is in a new state");
        assert_eq!(history.undo(&mut doc), Dirty::None);
        assert_eq!(history.redo(&mut doc), Dirty::None);
    }

    #[test]
    fn a_redo_that_no_longer_applies_empties_the_history_too() {
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(0)).unwrap();
        history.apply(&mut doc, &put(2)).unwrap();
        history.undo(&mut doc);
        history.undo(&mut doc);
        assert!(history.can_redo());
        crop_outside_the_history(&mut doc, 2);
        // The first step to redo still fits; the second no longer does.
        assert_ne!(history.redo(&mut doc), Dirty::All);
        assert!(history.can_undo() && history.can_redo());
        assert_eq!(history.redo(&mut doc), Dirty::All);
        assert_history_is_empty(&history);
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn a_broken_step_takes_the_older_steps_with_it_and_its_group_is_still_finished() {
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(0)).unwrap();
        history.begin_group();
        history.apply(&mut doc, &put(1)).unwrap();
        history.apply(&mut doc, &put(2)).unwrap();
        history.end_group();
        crop_outside_the_history(&mut doc, 2);

        // The group is undone last-edit-first: the write at x = 2 no longer fits, the one at
        // x = 1 still does. The older step is forgotten, not undone.
        assert_eq!(history.undo(&mut doc), Dirty::All);
        assert_history_is_empty(&history);
        let grid = doc.cel(0, 0).unwrap();
        assert!(
            grid.get(0, 0).unwrap().ink.is_some(),
            "the older step stays"
        );
        assert!(
            grid.get(1, 0).unwrap().ink.is_none(),
            "the group was finished"
        );
    }

    #[test]
    fn a_failed_op_is_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        assert!(history.apply(&mut doc, &put(9)).is_err());
        assert!(!history.can_undo());
    }

    #[test]
    fn a_group_shows_its_home_when_undone_and_redone() {
        let write = |frame, x| Op::SetCells {
            layer: 0,
            frame,
            changes: vec![CellChange {
                x,
                y: 0,
                cell: Cell {
                    ink: Some(Ink {
                        glyph: GlyphId(1),
                        fg: ColorId(15),
                    }),
                    bg: None,
                },
            }],
        };
        let mut doc = doc();
        doc.add_frame(100);
        let mut history = History::new();
        let home = Spot::Cel { layer: 0, frame: 1 };
        history.begin_group();
        history.set_home(home);
        history.apply(&mut doc, &write(1, 0)).unwrap();
        history.apply(&mut doc, &write(0, 0)).unwrap();
        history.end_group();
        assert_eq!(history.undo_spot(), Some(home));
        history.undo(&mut doc);
        assert_eq!(history.redo_spot(), Some(home));
        history.redo(&mut doc);
        assert_eq!(history.undo_spot(), Some(home));

        history.begin_group();
        history.apply(&mut doc, &write(1, 1)).unwrap();
        history.apply(&mut doc, &write(0, 1)).unwrap();
        history.end_group();
        // Without a home, a group shows the last cel it writes when replayed, so the redo shows
        // the first cel the group wrote.
        assert_eq!(history.undo_spot(), Some(Spot::Cel { layer: 0, frame: 0 }));
        history.undo(&mut doc);
        assert_eq!(history.redo_spot(), Some(Spot::Cel { layer: 0, frame: 1 }));
    }
}
