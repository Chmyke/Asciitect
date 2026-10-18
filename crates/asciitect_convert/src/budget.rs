//! ROLE: What a step of the engine may still spend, and the rule that keeps a step within it.
//! INVARIANTS: Amounts are in hundredths of a work unit ("centi"), so that a piece of work that
//! costs a fraction of a unit (one pixel) is charged what it costs. A piece is charged before it
//! is done, at a price known beforehand. A step never starts a piece that would take it past
//! its budget, except its very first piece, so that every step moves the work on: a step costs
//! at most its budget or, when its first piece alone is dearer, that piece.

/// Hundredths of a work unit in a unit.
pub(crate) const CENTI: u64 = 100;

/// What a step may still spend, and what it spent.
#[derive(Debug)]
pub(crate) struct Budget {
    /// What is left, in centi.
    left: u64,
    /// What was charged, in centi.
    spent: u64,
}

impl Budget {
    /// A budget of `units` work units.
    pub fn of_units(units: u64) -> Self {
        Self {
            left: units.saturating_mul(CENTI),
            spent: 0,
        }
    }

    /// A budget that never runs out: the stages run to their end in one go.
    #[cfg(any(test, feature = "testing"))]
    pub fn unlimited() -> Self {
        Self {
            left: u64::MAX,
            spent: 0,
        }
    }

    /// Charges `centi` for a piece of work about to be done, and says whether to do it: `false`,
    /// and nothing charged, when the piece does not fit in what is left and something was
    /// already charged.
    ///
    /// WHY: deciding before the piece rather than after keeps the step within its budget, where
    /// stopping once the budget is reached would let the last piece run over it. The first piece
    /// always runs, else a piece dearer than a whole budget would never be done.
    pub fn take(&mut self, centi: u64) -> bool {
        if self.spent > 0 && centi > self.left {
            return false;
        }
        self.left = self.left.saturating_sub(centi);
        self.spent = self.spent.saturating_add(centi);
        true
    }

    /// Gives back `centi` of what the last piece was charged: it turned out cheaper than its
    /// price (a cell the picture leaves empty). At least one centi stays spent, so that a step
    /// that did something never reads as one that did nothing.
    pub fn refund(&mut self, centi: u64) {
        let back = centi.min(self.spent.saturating_sub(1));
        self.spent -= back;
        self.left = self.left.saturating_add(back);
    }

    /// What was charged, in centi.
    pub fn spent(&self) -> u64 {
        self.spent
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_piece_always_runs_and_later_ones_only_if_they_fit() {
        let mut budget = Budget::of_units(1);
        assert!(
            budget.take(250),
            "the first piece runs even beyond the budget"
        );
        assert!(!budget.take(1), "nothing is left after it");
        assert_eq!(budget.spent(), 250);

        let mut budget = Budget::of_units(2);
        assert!(budget.take(150));
        assert!(budget.take(50), "a piece that fits exactly runs");
        assert!(!budget.take(1));
        assert_eq!(budget.spent(), 200);
    }

    #[test]
    fn a_refund_frees_room_but_keeps_the_step_counted() {
        let mut budget = Budget::of_units(1);
        assert!(budget.take(100));
        budget.refund(70);
        assert_eq!(budget.spent(), 30);
        assert!(budget.take(70), "the refunded room can be spent again");
        budget.refund(1_000);
        assert_eq!(
            budget.spent(),
            1,
            "a step that did something stays above zero"
        );
    }

    #[test]
    fn an_unlimited_budget_takes_everything() {
        let mut budget = Budget::unlimited();
        for _ in 0..1_000 {
            assert!(budget.take(u64::MAX / 2_000));
        }
        assert!(Budget::of_units(u64::MAX).take(u64::MAX));
    }
}
