//! The frames the timeline acts on: the current one, or frames picked with Shift (a run in a
//! row) or Ctrl (one by one).

/// Frames picked, or none: then the timeline acts on the current frame alone. The pick is not
/// part of the drawing; it holds only while the current frame is the one it ended on and the
/// frames have not changed since (`Session::frames_revision`), so going to another frame, an
/// undo, or a change of the frames from elsewhere brings the timeline back to one frame.
/// Drawing, layers and colors leave it alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameSelection {
    pick: Option<Pick>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pick {
    /// Where Shift + click extends from.
    anchor: usize,
    /// Sorted, each once, the current frame among them.
    frames: Vec<usize>,
    /// The current frame when the pick was made.
    focus: usize,
    /// The frames revision when the pick was made.
    revision: u64,
}

impl FrameSelection {
    /// The current frame alone.
    pub fn single() -> Self {
        Self::default()
    }

    /// The pick in hold when `current` is the current frame at `revision`.
    fn held(&self, current: usize, revision: u64) -> Option<&Pick> {
        self.pick
            .as_ref()
            .filter(|pick| pick.focus == current && pick.revision == revision)
    }

    /// Picks the frames in a row from the anchor of the pick in hold, or from `current` when
    /// there is none, to frame `to`, which becomes current: a run is corrected without being
    /// made again. Frames picked one by one give way to the run.
    pub fn extend(&mut self, current: usize, to: usize, revision: u64) {
        let anchor = self
            .held(current, revision)
            .map_or(current, |pick| pick.anchor);
        self.pick = Some(Pick {
            anchor,
            frames: (anchor.min(to)..=anchor.max(to)).collect(),
            focus: to,
            revision,
        });
    }

    /// Adds frame `frame` to the frames picked, or to the current one alone, or takes it out
    /// if it is picked, and returns the frame to make current: one added becomes current and
    /// the anchor of Shift; one taken out that was current gives its place to the nearest
    /// frame left, the earlier at equal distance. The last frame left stays picked.
    pub fn toggle(&mut self, current: usize, frame: usize, revision: u64) -> usize {
        let mut frames = self
            .held(current, revision)
            .map_or_else(|| vec![current], |pick| pick.frames.clone());
        let anchor = self
            .held(current, revision)
            .map_or(current, |pick| pick.anchor);
        let (focus, anchor) = match frames.binary_search(&frame) {
            Err(at) => {
                frames.insert(at, frame);
                (frame, frame)
            }
            Ok(_) if frames.len() == 1 => return current,
            Ok(at) => {
                frames.remove(at);
                if frame == current {
                    let nearest = *frames
                        .iter()
                        .min_by_key(|&&other| other.abs_diff(frame))
                        .expect("a frame is left");
                    (nearest, nearest)
                } else if frames.contains(&anchor) {
                    (current, anchor)
                } else {
                    (current, current)
                }
            }
        };
        self.pick = Some(Pick {
            anchor,
            frames,
            focus,
            revision,
        });
        focus
    }

    /// Picks `frames` after an action that changed them, `focus` being current. Shift + click
    /// then extends from the end farther from it.
    pub fn set(&mut self, mut frames: Vec<usize>, focus: usize, revision: u64) {
        frames.sort_unstable();
        frames.dedup();
        let (Some(&start), Some(&end)) = (frames.first(), frames.last()) else {
            self.pick = None;
            return;
        };
        let anchor = if focus.saturating_sub(start) >= end.saturating_sub(focus) {
            start
        } else {
            end
        };
        self.pick = Some(Pick {
            anchor,
            frames,
            focus,
            revision,
        });
    }

    /// Keeps the pick in hold through a change the timeline made to its own frames, from
    /// revision `from` to `to`, such as a new duration for all of them.
    pub fn carry(&mut self, from: u64, to: u64) {
        if let Some(pick) = &mut self.pick
            && pick.revision == from
        {
            pick.revision = to;
        }
    }

    /// The frames the timeline acts on, sorted, when `current` is the current frame of a
    /// drawing at `revision` that has `count` frames.
    pub fn frames(&self, current: usize, revision: u64, count: usize) -> Vec<usize> {
        match self.held(current, revision) {
            Some(pick)
                if pick.frames.last().is_some_and(|&last| last < count)
                    && pick.frames.binary_search(&current).is_ok() =>
            {
                pick.frames.clone()
            }
            _ => vec![current],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(frames: std::ops::RangeInclusive<usize>) -> Vec<usize> {
        frames.collect()
    }

    #[test]
    fn a_shift_range_keeps_its_anchor() {
        let r = 7;
        let mut selection = FrameSelection::single();
        selection.extend(3, 8, r);
        selection.extend(8, 6, r);
        assert_eq!(selection.frames(6, r, 10), run(3..=6));
        assert_eq!(selection.frames(5, r, 10), [5], "the current frame moved");
        assert_eq!(selection.frames(6, r + 1, 10), [6], "the drawing changed");
        selection.extend(9, 7, r);
        assert_eq!(
            selection.frames(7, r, 10),
            run(7..=9),
            "a run no longer in hold starts again from the current frame"
        );
        selection.set(run(3..=8), 4, r);
        assert_eq!(selection.frames(4, r, 10), run(3..=8));
        assert_eq!(selection.frames(4, r, 5), [4], "the run no longer fits");
    }

    #[test]
    fn a_run_holds_through_a_change_made_to_it() {
        let mut selection = FrameSelection::single();
        selection.extend(2, 5, 7);
        selection.carry(7, 8);
        assert_eq!(selection.frames(5, 8, 10), run(2..=5));
        selection.carry(6, 9);
        assert_eq!(
            selection.frames(5, 9, 10),
            [5],
            "a pick made before another change does not come back"
        );
    }

    #[test]
    fn ctrl_adds_and_takes_out_frames_one_by_one() {
        let r = 3;
        let mut selection = FrameSelection::single();
        assert_eq!(
            selection.toggle(1, 4, r),
            4,
            "an added frame becomes current"
        );
        assert_eq!(selection.toggle(4, 8, r), 8);
        assert_eq!(selection.frames(8, r, 10), [1, 4, 8]);
        assert_eq!(selection.toggle(8, 4, r), 8, "taking out another frame");
        assert_eq!(selection.frames(8, r, 10), [1, 8]);
        assert_eq!(
            selection.toggle(8, 8, r),
            1,
            "the current frame taken out gives its place to the nearest"
        );
        assert_eq!(selection.frames(1, r, 10), [1]);
        assert_eq!(selection.toggle(1, 1, r), 1, "the last frame stays");
        assert_eq!(selection.frames(1, r, 10), [1]);
        assert_eq!(
            selection.toggle(1, 6, r + 1),
            6,
            "a pick no longer in hold starts again from the current frame"
        );
        assert_eq!(selection.frames(6, r + 1, 10), [1, 6]);
    }

    #[test]
    fn shift_after_ctrl_extends_from_the_last_frame_added() {
        let r = 0;
        let mut selection = FrameSelection::single();
        selection.toggle(2, 6, r);
        selection.extend(6, 8, r);
        assert_eq!(selection.frames(8, r, 10), run(6..=8));
    }

    #[test]
    fn the_end_farther_from_the_focus_anchors_a_set_pick() {
        let mut selection = FrameSelection::single();
        selection.set(vec![5, 2, 9, 2], 9, 0);
        assert_eq!(selection.frames(9, 0, 10), [2, 5, 9], "sorted, each once");
        selection.extend(9, 4, 0);
        assert_eq!(selection.frames(4, 0, 10), run(2..=4));
    }
}
