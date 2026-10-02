use crate::{Dirty, Document, Op, OpError, apply};

/// Linear undo/redo. Edits made between `begin_group` and `end_group`
/// (one pencil stroke, for instance) undo as a single step.
#[derive(Default)]
pub struct History {
    undo: Vec<Vec<Op>>,
    redo: Vec<Vec<Op>>,
    open: Option<Vec<Op>>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_group(&mut self) {
        if self.open.is_none() {
            self.open = Some(Vec::new());
        }
    }

    pub fn end_group(&mut self) {
        if let Some(group) = self.open.take()
            && !group.is_empty()
        {
            self.undo.push(group);
        }
    }

    /// Applies an edit and records how to undo it. Edits that change nothing are not recorded.
    pub fn apply(&mut self, doc: &mut Document, op: &Op) -> Result<Dirty, OpError> {
        let applied = apply(doc, op)?;
        if applied.dirty == Dirty::None {
            return Ok(Dirty::None);
        }
        self.redo.clear();
        match &mut self.open {
            Some(group) => group.push(applied.inverse),
            None => self.undo.push(vec![applied.inverse]),
        }
        Ok(applied.dirty)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.open.as_ref().is_some_and(|group| !group.is_empty())
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.undo, &mut self.redo, doc)
    }

    pub fn redo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.redo, &mut self.undo, doc)
    }

    /// Pops a group from `from`, applies it last-edit-first, and pushes the
    /// group that reverses it onto `to`.
    fn replay(from: &mut Vec<Vec<Op>>, to: &mut Vec<Vec<Op>>, doc: &mut Document) -> Dirty {
        let Some(group) = from.pop() else {
            return Dirty::None;
        };
        let mut dirty = Dirty::None;
        let mut reverse = Vec::with_capacity(group.len());
        for op in group.iter().rev() {
            // Recorded inverses were produced by `apply`, so they fit the state they restore.
            // A failure here is a broken invariant: loud in development, skipped in release.
            match apply(doc, op) {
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
            to.push(reverse);
        }
        dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, CellChange, ColorId, Font, GlyphId, Ink};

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

    #[test]
    fn a_failed_op_is_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        assert!(history.apply(&mut doc, &put(9)).is_err());
        assert!(!history.can_undo());
    }
}
