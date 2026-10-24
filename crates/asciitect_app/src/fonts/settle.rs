//! A value that settles: it is taken once no change came for `SETTLE_DELAY` seconds.
//!
//! The panel uses it so a slider or a field that changes many times in a row only costs one
//! rebuild of the preview, once the person stops moving it. Times are plain seconds given by
//! the caller, so the logic runs the same with any clock and needs no interface.

/// How long a value must stay unchanged before it is taken, in seconds.
pub const SETTLE_DELAY: f64 = 0.5;

/// The last value of a changing setting, with the time of its last change.
///
/// Nothing is kept until the first `changed`. The value is not required to be `Clone`: it is
/// handed out once, by `due`, and forgotten.
pub struct Settle<T> {
    pending: Option<(T, f64)>,
}

// Written by hand: a derive would ask `T` to implement `Default` too, which the import
// options do not.
impl<T> Default for Settle<T> {
    fn default() -> Self {
        Self { pending: None }
    }
}

impl<T> Settle<T> {
    /// Keeps `value` as the latest one, changed at `now`. An earlier waiting value is replaced.
    pub fn changed(&mut self, value: T, now: f64) {
        self.pending = Some((value, now));
    }

    /// The waiting value, once `SETTLE_DELAY` has passed since its last change. Taking it
    /// forgets it, so it is given once.
    pub fn due(&mut self, now: f64) -> Option<T> {
        match &self.pending {
            Some((_, changed_at)) if now - changed_at >= SETTLE_DELAY => {
                self.pending.take().map(|(value, _)| value)
            }
            _ => None,
        }
    }

    /// The value waiting to settle, if any.
    pub fn value(&self) -> Option<&T> {
        self.pending.as_ref().map(|(value, _)| value)
    }

    /// Whether a value is waiting to settle.
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
    }

    /// The time left before the waiting value is due, never below zero. The caller asks the
    /// interface to repaint after this long, so the value is taken without a further input.
    pub fn left(&self, now: f64) -> Option<f64> {
        self.pending
            .as_ref()
            .map(|(_, changed_at)| (SETTLE_DELAY - (now - changed_at)).max(0.0))
    }

    /// Forgets the waiting value, if any.
    pub fn clear(&mut self) {
        self.pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_changes_a_fifth_of_a_second_apart_give_one_value_half_a_second_after_the_last() {
        let mut settle = Settle::default();
        settle.changed(1, 0.0);
        settle.changed(2, 0.2);
        settle.changed(3, 0.4);

        assert_eq!(settle.due(0.85), None);
        assert_eq!(settle.due(0.9), Some(3));
        assert_eq!(settle.due(1.5), None);
    }

    #[test]
    fn nothing_changed_is_never_due() {
        let mut settle: Settle<u32> = Settle::default();

        assert!(!settle.waiting());
        assert_eq!(settle.left(10.0), None);
        assert_eq!(settle.due(10.0), None);
    }

    #[test]
    fn the_waiting_value_can_be_looked_at_without_taking_it() {
        let mut settle = Settle::default();
        assert_eq!(settle.value(), None);
        settle.changed(4, 0.0);

        assert_eq!(settle.value(), Some(&4));
        assert_eq!(settle.due(1.0), Some(4));
        assert_eq!(settle.value(), None);
    }

    #[test]
    fn clear_forgets_the_waiting_value() {
        let mut settle = Settle::default();
        settle.changed("kept", 0.0);
        assert!(settle.waiting());

        settle.clear();

        assert!(!settle.waiting());
        assert_eq!(settle.due(5.0), None);
    }

    #[test]
    fn left_counts_down_to_zero() {
        let mut settle = Settle::default();
        settle.changed(7, 1.0);

        assert_eq!(settle.left(1.0), Some(SETTLE_DELAY));
        assert_eq!(settle.left(1.25), Some(0.25));
        assert_eq!(settle.left(2.0), Some(0.0));
        assert_eq!(settle.left(3.0), Some(0.0));
    }
}
