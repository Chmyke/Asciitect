//! ROLE: Trails: where a grid is empty, the cell of the nearest earlier frame that has one, as a
//! pure function of the grid, the earlier grids and the settings.
//! INVARIANTS: Integer arithmetic only. The output has the size of the input. Only a cell that
//! is exactly `Cell::EMPTY` is filled; a cell with only a background is not empty, in the grid
//! and in an earlier frame alike. Thin out looks only at the first non-empty earlier cell: if
//! the pattern drops it, the cell stays empty (older ones would be dropped too).

use std::borrow::Borrow;

use crate::density::bayer;
use crate::{Cell, Grid};

use super::{ParamValue, Settings, at};

/// The Fade choice that thins the trail out with the Bayer pattern (0 is Solid).
const THIN_OUT: u8 = 1;

/// `now` with its empty cells filled from `earlier`: `earlier[0]` is the previous frame and
/// `earlier[k - 1]` the frame of age `k`. The slice may be shorter than Length (the start of the
/// animation) or empty. Every grid has the size of `now`.
pub fn trailed(now: &Grid, earlier: &[Grid], settings: &Settings) -> Grid {
    trailed_over(now, earlier, settings)
}

/// `trailed` over earlier grids owned or shared (a stack reads them from a `MotionCache`).
pub(super) fn trailed_over<G: Borrow<Grid>>(
    now: &Grid,
    earlier: &[G],
    settings: &Settings,
) -> Grid {
    let length = match settings.get(at::trails::LENGTH) {
        Some(ParamValue::Number(n)) => n.max(0) as usize,
        _ => 0,
    };
    let thin = matches!(
        settings.get(at::trails::FADE),
        Some(ParamValue::Choice(THIN_OUT))
    );
    let reach = length.min(earlier.len());
    debug_assert!(
        earlier
            .iter()
            .map(Borrow::borrow)
            .all(|g: &Grid| g.cols() == now.cols() && g.rows() == now.rows())
    );

    let mut out = now.clone();
    for y in 0..now.rows() as i32 {
        for x in 0..now.cols() as i32 {
            if now.get(x, y).unwrap_or(Cell::EMPTY) != Cell::EMPTY {
                continue;
            }
            let found = earlier[..reach].iter().enumerate().find_map(|(i, g)| {
                g.borrow()
                    .get(x, y)
                    .filter(|c| *c != Cell::EMPTY)
                    .map(|c| (i + 1, c))
            });
            if let Some((age, cell)) = found {
                let shown = !thin
                    || u32::from(bayer(x as u32, y as u32)) * (length as u32 + 1)
                        >= 16 * age as u32;
                if shown {
                    out.set(x, y, cell);
                }
            }
        }
    }
    out
}
