//! ROLE: A layer's whole stack of live effects at one frame, colour effects and motion effects
//! mixed, read top to bottom into the grid the layer shows (R5c). A stack without a motion effect
//! that moves anything is not read here: the composition keeps its chain per cell.
//! INVARIANTS: The result is the effects applied one after another to the whole grid, those
//! turned off skipped; consecutive colour effects fold into one `Chain`, which gives the same
//! cells because a colour effect does not look at positions. Trails at index `i` reads, for each
//! age `k`, the stack `stack[..i]` at frame `f - k` with its own Trails skipped, so two Trails
//! never feed each other in the past and one Trails costs at most `1 + Length` evaluations.
//! Nothing is cached between calls.

use crate::{Font, Grid, Palette};

use super::{Chain, Effect, LiveEffect, ParamValue, at, moved, stays, trailed};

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

/// `stack` read top to bottom over the drawing of `frame`; with `past`, the Trails are skipped.
fn evaluate<'a>(
    stack: &[&LiveEffect],
    frame: usize,
    cel_at: &dyn Fn(usize) -> Option<&'a Grid>,
    palette: &Palette,
    font: &Font,
    past: bool,
) -> Option<Grid> {
    #[cfg(any(test, feature = "testing"))]
    SHOWN.with(|count| count.set(count.get() + 1));
    let mut grid = cel_at(frame)?.clone();
    // The colour effects met since the last motion effect, folded into one chain when one comes.
    let mut colours: Vec<&LiveEffect> = Vec::new();
    for (i, &live) in stack.iter().enumerate() {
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
            let mut earlier = Vec::with_capacity(length.min(frame));
            for k in 1..=length.min(frame) {
                // A drawing missing or of another size ends the trail there.
                match evaluate(&stack[..i], frame - k, cel_at, palette, font, true) {
                    Some(old) if (old.cols(), old.rows()) == (grid.cols(), grid.rows()) => {
                        earlier.push(old);
                    }
                    _ => break,
                }
            }
            trailed(&grid, &earlier, &settings)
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
