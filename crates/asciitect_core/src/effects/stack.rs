//! ROLE: A layer's whole stack of live effects at one frame, colour effects and motion effects
//! mixed, read top to bottom into the grid the layer shows (R5c). A stack without a motion effect
//! that moves anything is not read here: the composition keeps its chain per cell.
//! INVARIANTS: The result is the effects applied one after another to the whole grid, those
//! turned off skipped; consecutive colour effects fold into one `Chain`, which gives the same
//! cells because a colour effect does not look at positions. Trails at index `i` reads, for each
//! age `k`, the stack `stack[..i]` at frame `f - k` with its own Trails skipped, so two Trails
//! never feed each other in the past and one Trails costs at most `1 + Length` evaluations.
//! Nothing is cached between calls, unless the caller hands a `MotionCache` (`shown_cached`):
//! then those earlier grids come from it, so frames read in order cost one evaluation each.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use crate::{Font, Grid, Palette};

use super::trails::trailed_over;
use super::{Chain, Effect, LiveEffect, ParamValue, at, moved, stays};

#[cfg(any(test, feature = "testing"))]
thread_local! {
    static SHOWN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many grids this thread has evaluated through a stack, earlier frames of Trails included:
/// what a test counts to keep a composition from evaluating a layer more than once.
#[cfg(any(test, feature = "testing"))]
pub fn shown_builds() -> usize {
    SHOWN.with(std::cell::Cell::get)
}

/// Whether `live`, on, moves something at `frame`: Trails always may, Wave, Jitter and Scatter
/// unless their settings there move nothing (`stays`).
fn moving(live: &LiveEffect, frame: usize) -> bool {
    live.on
        && live.effect.moves()
        && (live.effect == Effect::Trails || !stays(live.effect, &live.settings_at(frame)))
}

/// The grid of a layer at `frame` after its whole `stack` (the layer's effects, then its
/// groups', innermost first, each top first), colour effects included; `cel_at` gives the
/// layer's drawing at a frame. `None` when no motion effect switched on moves anything there,
/// or the drawing is missing: the caller then keeps the cell path.
pub fn shown<'a>(
    stack: &[&LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
) -> Option<Grid> {
    if !stack.iter().any(|live| moving(live, frame)) {
        return None;
    }
    evaluate(stack, frame, cel_at, palette, font, false)
}

/// The longest trail a Trails reads, in frames.
const LONGEST_TRAIL: usize = 8;

/// The most frames an onion skin shows on either side of the current one: the program's
/// `OnionSpan::MAX` is this number, so that a `MotionCache` keeps what its frames read.
pub const MAX_ONION_SPAN: usize = 5;

/// How far from the last frame asked a `MotionCache` keeps grids, on either side: what the
/// Trails of a frame read, from any of the frames the onion skin shows around it, so that the
/// canvas and its onion skin, read back and forth, find them again.
const REACH: usize = LONGEST_TRAIL + MAX_ONION_SPAN;

/// Which stack a grid of a `MotionCache` was read through: the caller's name for it (the
/// composition names it by the layer and the group it stops under), the length of the part of
/// it read (the effects before a Trails) and the frame.
type CacheKey = ((usize, Option<usize>), usize, usize);

/// The grids that the effects before a Trails showed at recent frames, kept between calls to
/// `shown_cached` by whoever reads a drawing frame after frame (an export), so that a Trails
/// reads each earlier frame from here instead of evaluating it again. It holds the frames within
/// `REACH` of the last one asked, nothing farther.
/// INVARIANT: one cache serves one drawing as it is; the caller drops it when the drawing
/// changes. It is never kept in `Document`.
#[derive(Debug, Default)]
pub struct MotionCache {
    grids: RefCell<HashMap<CacheKey, Arc<Grid>>>,
}

impl MotionCache {
    /// How many grids are kept.
    pub fn len(&self) -> usize {
        self.grids.borrow().len()
    }

    /// Whether no grid is kept.
    pub fn is_empty(&self) -> bool {
        self.grids.borrow().is_empty()
    }
}

/// `shown`, the earlier frames of its Trails read from and kept in `cache` under the name `id`
/// the caller gives this stack (the same stack over the same drawings for the same `id`).
pub fn shown_cached<'a>(
    stack: &[&LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
    cache: &MotionCache,
    id: (usize, Option<usize>),
) -> Option<Grid> {
    if !stack.iter().any(|live| moving(live, frame)) {
        return None;
    }
    cache
        .grids
        .borrow_mut()
        .retain(|&(_, _, at), _| at.abs_diff(frame) <= REACH);
    evaluate_with(
        stack,
        frame,
        cel_at,
        palette,
        font,
        false,
        Some((cache, id)),
    )
}

/// `stack` read top to bottom over the drawing of `frame`; with `past`, the Trails are skipped.
fn evaluate<'a>(
    stack: &[&LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
    past: bool,
) -> Option<Grid> {
    evaluate_with(stack, frame, cel_at, palette, font, past, None)
}

/// What a Trails reads of frame `at`: `stack` (the effects before it) at that frame, its
/// Trails skipped, from `cache` when it holds it (and kept there once read).
fn earlier<'a>(
    stack: &[&LiveEffect],
    at: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
    cache: Option<(&MotionCache, (usize, Option<usize>))>,
) -> Option<Arc<Grid>> {
    let Some((cache, id)) = cache else {
        return evaluate(stack, at, cel_at, palette, font, true).map(Arc::new);
    };
    let key = (id, stack.len(), at);
    if let Some(grid) = cache.grids.borrow().get(&key) {
        return Some(Arc::clone(grid));
    }
    let grid = Arc::new(evaluate(stack, at, cel_at, palette, font, true)?);
    cache.grids.borrow_mut().insert(key, Arc::clone(&grid));
    Some(grid)
}

/// `evaluate`, the earlier frames of its Trails read through `cache` when there is one.
#[allow(clippy::too_many_arguments)]
fn evaluate_with<'a>(
    stack: &[&LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
    past: bool,
    cache: Option<(&MotionCache, (usize, Option<usize>))>,
) -> Option<Grid> {
    // What the first Trails reads of this frame, when the cache kept it: the effects before it
    // are not evaluated again (a frame read twice, by the canvas then by its onion skin).
    let kept = cache.filter(|_| !past).and_then(|(cache, id)| {
        let first = stack
            .iter()
            .position(|l| l.on && l.effect == Effect::Trails)?;
        let grid = cache.grids.borrow().get(&(id, first, frame)).cloned()?;
        Some((first, grid))
    });
    let (start, mut grid) = match kept {
        Some((first, grid)) => (first, (*grid).clone()),
        None => {
            #[cfg(any(test, feature = "testing"))]
            SHOWN.with(|count| count.set(count.get() + 1));
            (0, cel_at(frame)?.clone())
        }
    };
    // The colour effects met since the last motion effect, folded into one chain when one comes.
    let mut colours: Vec<&LiveEffect> = Vec::new();
    for (i, &live) in stack.iter().enumerate().skip(start) {
        if !live.on || (past && live.effect == Effect::Trails) {
            continue;
        }
        if !live.effect.moves() {
            colours.push(live);
            continue;
        }
        let settings = live.settings_at(frame);
        if live.effect != Effect::Trails && stays(live.effect, &settings) {
            continue;
        }
        grid = coloured(grid, &mut colours, frame, palette, font);
        grid = if live.effect == Effect::Trails {
            let length = match settings.get(at::trails::LENGTH) {
                Some(ParamValue::Number(n)) => n.max(0) as usize,
                _ => 0,
            };
            // The grid so far is what the past reads of this frame when no Trails made it:
            // kept, the next frame's Trails read it instead of evaluating it again.
            if let Some((cache, id)) = cache
                && !past
                && !stack[..i]
                    .iter()
                    .any(|l| l.on && l.effect == Effect::Trails)
            {
                cache
                    .grids
                    .borrow_mut()
                    .insert((id, i, frame), Arc::new(grid.clone()));
            }
            let mut before: Vec<Arc<Grid>> = Vec::with_capacity(length.min(frame));
            for k in 1..=length.min(frame) {
                // A drawing missing or of another size ends the trail there.
                match earlier(&stack[..i], frame - k, cel_at, palette, font, cache) {
                    Some(old) if (old.cols(), old.rows()) == (grid.cols(), grid.rows()) => {
                        before.push(old);
                    }
                    _ => break,
                }
            }
            trailed_over(&grid, &before, &settings)
        } else {
            moved(live.effect, &settings, frame, live.travel(frame), &grid)
        };
    }
    Some(coloured(grid, &mut colours, frame, palette, font))
}

/// `grid` through the colour effects of `colours`, which are then forgotten.
fn coloured(
    grid: Grid,
    colours: &mut Vec<&LiveEffect>,
    frame: usize,
    palette: &Palette,
    font: &Font,
) -> Grid {
    if colours.is_empty() {
        return grid;
    }
    let chain = Chain::of(colours.drain(..), frame, palette, font);
    if chain.is_identity() {
        return grid;
    }
    let cells = grid.cells().iter().map(|&cell| chain.apply(cell)).collect();
    Grid::from_cells(grid.cols(), grid.rows(), cells)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Param;

    #[test]
    fn the_cache_reaches_as_far_back_as_the_longest_trail() {
        let Param::Number { max, .. } = Effect::Trails.decl().params[at::trails::LENGTH] else {
            panic!("Length is a number");
        };
        assert_eq!(max as usize, LONGEST_TRAIL);
    }
}
