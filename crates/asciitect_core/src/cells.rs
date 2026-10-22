//! ROLE: How many cells a drawing may hold, and the count that tells.
//! WHY: A drawing is layers × frames × columns × rows cells of 20 bytes each, and each side has
//! its own bound but nothing bounded the product. A file or a command could ask for terabytes,
//! and on a 32-bit target (the browser) layers × frames could wrap around to 0 and slip past
//! every check. The count is made in 64 bits and saturates, so no input makes it look small.

use crate::DocError;

/// Most cells a drawing may hold on the desktop, layers × frames × columns × rows.
pub const DESKTOP_MAX_CELLS: u64 = 50_000_000;

/// Most cells a drawing may hold in the browser, where memory is scarcer.
pub const WEB_MAX_CELLS: u64 = 20_000_000;

/// Most cells a drawing may hold, layers × frames × columns × rows: 50 million on the desktop,
/// 20 million in the browser.
pub const MAX_CELLS: u64 = if cfg!(target_arch = "wasm32") {
    WEB_MAX_CELLS
} else {
    DESKTOP_MAX_CELLS
};

/// The number of cells of a drawing with these dimensions; `u64::MAX` when the product does not
/// fit, which is over every limit.
pub fn cell_count(layers: usize, frames: usize, cols: u32, rows: u32) -> u64 {
    (layers as u64)
        .saturating_mul(frames as u64)
        .saturating_mul(u64::from(cols))
        .saturating_mul(u64::from(rows))
}

/// Whether a drawing with these dimensions fits in `limit` cells; exactly `limit` fits.
pub fn check_cells(
    layers: usize,
    frames: usize,
    cols: u32,
    rows: u32,
    limit: u64,
) -> Result<(), DocError> {
    let cells = cell_count(layers, frames, cols, rows);
    if cells > limit {
        return Err(DocError::TooManyCells { cells, limit });
    }
    Ok(())
}

/// The limit of the desktop app, when `limit` is the browser one: the message that refuses a
/// drawing then also tells that the desktop app allows more.
pub(crate) fn desktop_hint(limit: u64) -> Option<u64> {
    (limit == WEB_MAX_CELLS).then_some(DESKTOP_MAX_CELLS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_browser_limit_points_at_the_desktop_one() {
        assert_eq!(desktop_hint(DESKTOP_MAX_CELLS), None);
        assert_eq!(desktop_hint(WEB_MAX_CELLS), Some(DESKTOP_MAX_CELLS));
        assert_eq!(desktop_hint(1), None);
    }
}
