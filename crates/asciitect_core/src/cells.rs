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

/// The end of the message that refuses a drawing of `cells` cells under `limit`, which the
/// error and the notice each start in their own way. In the browser the message also tells that
/// the desktop app allows more.
pub(crate) fn over_the_limit(cells: u64, limit: u64) -> String {
    let hint = if limit == WEB_MAX_CELLS {
        format!("; the desktop app allows {}", grouped(DESKTOP_MAX_CELLS))
    } else {
        String::new()
    };
    format!(
        "{} is over the limit of {} (layers × frames × width × height){hint}",
        grouped(cells),
        grouped(limit)
    )
}

/// `number` with a comma between each group of three digits: `52,428,800`.
fn grouped(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_grouped_by_thousands() {
        for (number, text) in [
            (0, "0"),
            (7, "7"),
            (999, "999"),
            (1_000, "1,000"),
            (20_000_000, "20,000,000"),
            (52_428_800, "52,428,800"),
            (u64::MAX, "18,446,744,073,709,551,615"),
        ] {
            assert_eq!(grouped(number), text);
        }
    }

    #[test]
    fn only_the_browser_limit_points_at_the_desktop_one() {
        let over = |limit| over_the_limit(52_428_800, limit);
        let desktop = over(DESKTOP_MAX_CELLS);
        assert!(
            desktop.ends_with("(layers × frames × width × height)"),
            "{desktop}"
        );
        let browser = over(WEB_MAX_CELLS);
        assert!(
            browser.ends_with("; the desktop app allows 50,000,000"),
            "{browser}"
        );
        assert!(!over(1).contains("desktop"));
    }
}
