//! ROLE: The motion effects that move the cells of a grid (Wave, Jitter, Scatter): a pure
//! function of the grid, the settings, the frame and the wave's travelled path.
//! INVARIANTS: Integer arithmetic only (i64 where a product can grow), so the same file gives the
//! same cells everywhere. The output has the size of the input. Nothing wraps: a cell sent
//! outside the grid is dropped for that frame. An empty cell never moves and never overwrites;
//! a cell with only a background is not empty and moves. Cells are written forward, origins
//! scanned row by row from the top and left to right, a later write replacing an earlier one:
//! of two cells landing on one, the lower then righter origin wins.

use crate::noise::{draw, scaled, sine};
use crate::{Cell, Grid};

use super::{Effect, ParamValue, Settings, at};

/// Setting `index` as a number, 0 when it is not one.
fn number(settings: &Settings, index: usize) -> i64 {
    match settings.get(index) {
        Some(ParamValue::Number(n)) => i64::from(n),
        _ => 0,
    }
}

/// Setting `index` as a choice, 0 when it is not one.
fn choice(settings: &Settings, index: usize) -> u8 {
    match settings.get(index) {
        Some(ParamValue::Choice(c)) => c,
        _ => 0,
    }
}

/// Whether the effect moves nothing whatever the drawing: Wave without amplitude, Jitter and
/// Scatter without amount. Any other effect is left to its own rules and gives `false`.
pub fn stays(effect: Effect, settings: &Settings) -> bool {
    match effect {
        Effect::Wave => number(settings, at::wave::AMPLITUDE) == 0,
        Effect::Jitter => number(settings, at::jitter::AMOUNT) == 0,
        Effect::Scatter => number(settings, at::scatter::AMOUNT) == 0,
        _ => false,
    }
}

/// `grid` as Wave, Jitter or Scatter moves it at `frame` (from 0); `travel` is the path the
/// wave has run (`LiveEffect::travel`). Any other effect gives a copy.
pub fn moved(effect: Effect, settings: &Settings, frame: usize, travel: i64, grid: &Grid) -> Grid {
    if !matches!(effect, Effect::Wave | Effect::Jitter | Effect::Scatter) || stays(effect, settings)
    {
        return grid.clone();
    }
    let mut out = Grid::new(grid.cols(), grid.rows());
    for y in 0..grid.rows() as i32 {
        for x in 0..grid.cols() as i32 {
            let cell = grid.get(x, y).unwrap_or(Cell::EMPTY);
            if cell.is_empty() {
                continue;
            }
            let (dx, dy) = match effect {
                Effect::Wave => wave_shift(settings, travel, x, y),
                Effect::Jitter => jitter_shift(settings, frame, x, y),
                _ => scatter_shift(settings, x, y),
            };
            // `set` drops a destination outside the grid.
            out.set(x.saturating_add(dx), y.saturating_add(dy), cell);
        }
    }
    out
}

fn wave_shift(settings: &Settings, travel: i64, x: i32, y: i32) -> (i32, i32) {
    let amplitude = number(settings, at::wave::AMPLITUDE);
    let wavelength = number(settings, at::wave::WAVELENGTH).max(1);
    let columns = choice(settings, at::wave::DIRECTION) == 1;
    let along = i64::from(if columns { x } else { y });
    let phase = (((along * 100 - travel) * 256).div_euclid(100 * wavelength)).rem_euclid(256);
    let shift = scaled(amplitude * i64::from(sine(phase as u8)), 1024);
    if columns { (0, shift) } else { (shift, 0) }
}

fn jitter_shift(settings: &Settings, frame: usize, x: i32, y: i32) -> (i32, i32) {
    let amount = number(settings, at::jitter::AMOUNT);
    let hold = number(settings, at::jitter::HOLD).max(1) as usize;
    let seed = number(settings, at::jitter::SEED) as u32;
    let step = (frame / hold) as u32;
    let unit = choice(settings, at::jitter::UNIT);
    let (px, py) = match unit {
        0 => (0, 0),
        1 => (0, y),
        _ => (x, y),
    };
    let dx = scaled(i64::from(draw(seed, px, py, step, 0)) * amount, 1000);
    let dy = if unit == 1 {
        0
    } else {
        scaled(i64::from(draw(seed, px, py, step, 1)) * amount, 1000)
    };
    (dx, dy)
}

/// The draw channels of Scatter. WHY not Jitter's 0 and 1: Jitter by cells at step 0 draws at
/// the same positions, so with one seed the two effects would push every cell the same way.
const SCATTER_X: u8 = 2;
const SCATTER_Y: u8 = 3;

fn scatter_shift(settings: &Settings, x: i32, y: i32) -> (i32, i32) {
    let amount = number(settings, at::scatter::AMOUNT);
    let distance = number(settings, at::scatter::DISTANCE);
    let seed = number(settings, at::scatter::SEED) as u32;
    let fx = i64::from(draw(seed, x, y, 0, SCATTER_X));
    let fy = i64::from(draw(seed, x, y, 0, SCATTER_Y));
    // One fraction from 1 to 1000 thousandths, along one axis, in the chosen direction.
    let along = |f: i64, sign: i64| {
        // Equal to `max(|f|, 1)` in integers (|f| <= 1000); kept in the spec's form.
        let m = 1 + f.abs() * 999 / 1000;
        scaled(sign * m * distance * amount, 100_000)
    };
    match choice(settings, at::scatter::DIRECTION) {
        1 => (0, along(fy, -1)),
        2 => (0, along(fy, 1)),
        3 => (along(fx, -1), 0),
        4 => (along(fx, 1), 0),
        _ => (
            scaled(fx * distance * amount, 100_000),
            scaled(fy * distance * amount, 100_000),
        ),
    }
}
