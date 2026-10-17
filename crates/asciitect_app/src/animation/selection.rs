//! The frames the timeline acts on: the current one, or a run of frames picked with Shift.
use std::ops::RangeInclusive;

/// A run of frames in a row, or none: then the timeline acts on the current frame alone. The
/// run is not part of the drawing; it holds only while the current frame is the one it ended
/// on and the frames have not changed since (`Session::frames_revision`), so going to another
/// frame, an undo, or a change of the frames from elsewhere brings the timeline back to one
/// frame. Drawing, layers and colors leave it alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameSelection {
    run: Option<Run>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Run {
    /// Where Shift + click extends from.
    anchor: usize,
    frames: RangeInclusive<usize>,
    /// The current frame when the run was made.
    focus: usize,
    /// The frames revision when the run was made.
    revision: u64,
}

impl FrameSelection {
    /// The current frame alone.
    pub fn single() -> Self {
        Self::default()
    }

    /// Extends the selection to frame `to`, which becomes current, from the start of the run
    /// in hold, or from `current` when there is none: a run is corrected without being made
    /// again.
    pub fn extend(&mut self, current: usize, to: usize, revision: u64) {
        let anchor = match &self.run {
            Some(run) if run.focus == current && run.revision == revision => run.anchor,
            _ => current,
        };
        self.run = Some(Run {
            anchor,
            frames: anchor.min(to)..=anchor.max(to),
            focus: to,
            revision,
        });
    }

    /// Selects `frames` after an action that changed them, `focus` being current. Shift +
    /// click then extends from the end of the run farther from it.
    pub fn set(&mut self, frames: RangeInclusive<usize>, focus: usize, revision: u64) {
        let (start, end) = (*frames.start(), *frames.end());
        let anchor = if focus.saturating_sub(start) >= end.saturating_sub(focus) {
            start
        } else {
            end
        };
        self.run = Some(Run {
            anchor,
            frames,
            focus,
            revision,
        });
    }

    /// Keeps the run in hold through a change the timeline made to its own frames, from
    /// revision `from` to `to`, such as a new duration for all of them.
    pub fn carry(&mut self, from: u64, to: u64) {
        if let Some(run) = &mut self.run
            && run.revision == from
        {
            run.revision = to;
        }
    }

    /// The frames the timeline acts on when `current` is the current frame of a drawing at
    /// `revision` that has `count` frames.
    pub fn frames(&self, current: usize, revision: u64, count: usize) -> RangeInclusive<usize> {
        match &self.run {
            Some(run)
                if run.focus == current
                    && run.revision == revision
                    && *run.frames.end() < count
                    && run.frames.contains(&current) =>
            {
                run.frames.clone()
            }
            _ => current..=current,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shift_range_keeps_its_anchor() {
        let r = 7;
        let mut selection = FrameSelection::single();
        selection.extend(3, 8, r);
        selection.extend(8, 6, r);
        assert_eq!(selection.frames(6, r, 10), 3..=6);
        assert_eq!(selection.frames(5, r, 10), 5..=5, "the current frame moved");
        assert_eq!(selection.frames(6, r + 1, 10), 6..=6, "the drawing changed");
        selection.extend(9, 7, r);
        assert_eq!(
            selection.frames(7, r, 10),
            7..=9,
            "a run no longer in hold starts again from the current frame"
        );
        selection.set(3..=8, 4, r);
        assert_eq!(selection.frames(4, r, 10), 3..=8);
        assert_eq!(selection.frames(4, r, 5), 4..=4, "the run no longer fits");
    }

    #[test]
    fn a_run_holds_through_a_change_made_to_it() {
        let mut selection = FrameSelection::single();
        selection.extend(2, 5, 7);
        selection.carry(7, 8);
        assert_eq!(selection.frames(5, 8, 10), 2..=5);
        selection.carry(6, 9);
        assert_eq!(
            selection.frames(5, 9, 10),
            5..=5,
            "a run made before another change does not come back"
        );
    }
}
