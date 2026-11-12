//! Free transformation of a block of cells: stretch, mirror and turn it, the characters keeping
//! their own orientation. Only the places of the cells change: each cell of the result takes the
//! cell of the source that falls under it, worked out in pixels so that a cell taller than wide
//! keeps its true proportions. Slopes come out as stairs along the cells, as in pixel art.
//!
//! A character is never turned or redrawn, with one exception decided on 2026-11-08: at a right
//! angle (a mirror, a quarter turn), a character that has a mirror image in the font may take it
//! (`/` and `\`), as the flip and turn commands do. `glyph_turns` says which.
//!
//! The work is pure: the caller hands the cells and gets the cells back, so that each preview
//! starts again from the source and a chain of gestures loses nothing.

use crate::Turn;

/// How a block is transformed about its middle: scaled along its own axes (a negative factor
/// mirrors), then turned clockwise by `angle` degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub scale_x: f64,
    pub scale_y: f64,
    /// Clockwise, in degrees.
    pub angle: f64,
}

/// The cells a transformation gives: a box `w` by `h` whose corner is `(x, y)` cells from the
/// corner of the source, row by row; `None` where the result holds nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct Transformed<T> {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub cells: Vec<Option<T>>,
}

/// The most cells a transformation may give, so that a wild stretch cannot exhaust the memory.
pub const MOST_CELLS: u64 = 1 << 24;

/// How many sample points per side a cell of the result reads at most when the block shrinks.
const MOST_SAMPLES: u32 = 8;

/// Slack for the points that fall on a border between cells.
const EPSILON: f64 = 1e-7;

impl Transform {
    pub const IDENTITY: Transform = Transform {
        scale_x: 1.0,
        scale_y: 1.0,
        angle: 0.0,
    };

    pub fn is_identity(&self) -> bool {
        *self == Self::IDENTITY
    }

    /// The angle brought into `0..360`.
    fn turned(&self) -> f64 {
        self.angle.rem_euclid(360.0)
    }

    /// The number of quarter turns, when the angle is a right angle.
    pub fn quarters(&self) -> Option<u8> {
        let angle = self.turned();
        let quarter = (angle / 90.0).round();
        ((angle - quarter * 90.0).abs() < 1e-9).then_some(quarter as u8 % 4)
    }

    /// The flips and quarter turns the characters take, in order, when the transformation is at
    /// a right angle: a mirror for each negative factor, then the quarter turns. `None` at any
    /// other angle, where every character stays as it is.
    pub fn glyph_turns(&self) -> Option<Vec<Turn>> {
        let quarters = self.quarters()?;
        let mut turns = Vec::new();
        if self.scale_x < 0.0 {
            turns.push(Turn::FlipHorizontal);
        }
        if self.scale_y < 0.0 {
            turns.push(Turn::FlipVertical);
        }
        turns.extend(std::iter::repeat_n(Turn::RotateRight, quarters as usize));
        Some(turns)
    }

    /// Where the point `p` of the source goes, about `pivot`, in pixels.
    fn forward(&self, (x, y): (f64, f64), pivot: (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.turned().to_radians().sin_cos();
        let (dx, dy) = ((x - pivot.0) * self.scale_x, (y - pivot.1) * self.scale_y);
        (pivot.0 + dx * cos - dy * sin, pivot.1 + dx * sin + dy * cos)
    }

    /// Where the point `q` of the result comes from, about `pivot`, in pixels.
    fn backward(&self, (x, y): (f64, f64), pivot: (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.turned().to_radians().sin_cos();
        let (dx, dy) = (x - pivot.0, y - pivot.1);
        let (rx, ry) = (dx * cos + dy * sin, -dx * sin + dy * cos);
        (pivot.0 + rx / self.scale_x, pivot.1 + ry / self.scale_y)
    }
}

/// Transforms the block `w` by `h` whose cell `(x, y)` is `source(x, y)`, `None` outside its
/// shape, for cells `cell` pixels wide and high. A cell of the result takes the source cell
/// under its middle; when the block shrinks, it reads several points and keeps the cell found
/// most often, a cell that holds something winning over an empty one (`is_empty`), so that a
/// thin line is not lost. `None` when nothing is left or the result would pass `MOST_CELLS`.
pub fn transform<T: Copy + PartialEq>(
    w: u32,
    h: u32,
    source: impl Fn(u32, u32) -> Option<T>,
    is_empty: impl Fn(&T) -> bool,
    cell: (u32, u32),
    t: Transform,
) -> Option<Transformed<T>> {
    let tiny = |scale: f64| scale.abs() < 1e-6 || !scale.is_finite();
    if w == 0 || h == 0 || tiny(t.scale_x) || tiny(t.scale_y) || !t.angle.is_finite() {
        return None;
    }
    let (cw, ch) = (f64::from(cell.0.max(1)), f64::from(cell.1.max(1)));
    let pivot = pivot(w, h, (cw, ch), &t);
    let corners = [
        (0.0, 0.0),
        (f64::from(w) * cw, 0.0),
        (0.0, f64::from(h) * ch),
    ]
    .into_iter()
    .chain([(f64::from(w) * cw, f64::from(h) * ch)])
    .map(|corner| t.forward(corner, pivot));
    let (mut left, mut top, mut right, mut bottom) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (x, y) in corners {
        (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
    }
    // The box of the result in whole cells, its corner on the cell nearest to the corner of the
    // transformed block: a quarter turn puts that corner on the grid exactly.
    let out_w = ((right - left) / cw).round().max(1.0);
    let out_h = ((bottom - top) / ch).round().max(1.0);
    if out_w * out_h > MOST_CELLS as f64 {
        return None;
    }
    // On a half cell, the corner goes up and left: a cell of the result takes the source cell
    // whose left or top border its middle lies on, so the box then covers the shape.
    let x0 = (left / cw - EPSILON).round();
    let y0 = (top / ch - EPSILON).round();
    let (out_w, out_h) = (out_w as u32, out_h as u32);
    let samples = (1.0 / t.scale_x.abs())
        .max(1.0 / t.scale_y.abs())
        .ceil()
        .clamp(1.0, f64::from(MOST_SAMPLES)) as u32;
    let read = |px: f64, py: f64| -> Option<T> {
        let (sx, sy) = ((px / cw + EPSILON).floor(), (py / ch + EPSILON).floor());
        if sx < 0.0 || sy < 0.0 || sx >= f64::from(w) || sy >= f64::from(h) {
            return None;
        }
        source(sx as u32, sy as u32)
    };
    let mut cells = Vec::with_capacity((out_w * out_h) as usize);
    let mut found: Vec<(T, u32)> = Vec::new();
    for row in 0..out_h {
        for col in 0..out_w {
            found.clear();
            let mut empty = None;
            for b in 0..samples {
                for a in 0..samples {
                    let qx = (x0 + f64::from(col) + (f64::from(a) + 0.5) / f64::from(samples)) * cw;
                    let qy = (y0 + f64::from(row) + (f64::from(b) + 0.5) / f64::from(samples)) * ch;
                    let (px, py) = t.backward((qx, qy), pivot);
                    let Some(value) = read(px, py) else { continue };
                    if is_empty(&value) {
                        empty.get_or_insert(value);
                    } else if let Some(entry) = found.iter_mut().find(|(seen, _)| *seen == value) {
                        entry.1 += 1;
                    } else {
                        found.push((value, 1));
                    }
                }
            }
            // The most frequent; on a tie, the first met.
            let best = found
                .iter()
                .fold(None::<(T, u32)>, |best, &(value, count)| match best {
                    Some((_, most)) if most >= count => best,
                    _ => Some((value, count)),
                })
                .map(|(value, _)| value);
            cells.push(best.or(empty));
        }
    }
    if cells.iter().all(Option::is_none) {
        return None;
    }
    Some(Transformed {
        x: x0 as i32,
        y: y0 as i32,
        w: out_w,
        h: out_h,
        cells,
    })
}

/// The point a block turns about, in pixels: its middle. A quarter turn of square cells keeps
/// the cells on the grid only when the middle and its image are both on cell centers or both on
/// corners: when the sides differ by an odd number of cells, the middle moves half a cell left.
fn pivot(w: u32, h: u32, (cw, ch): (f64, f64), t: &Transform) -> (f64, f64) {
    let mut x = f64::from(w) / 2.0;
    let y = f64::from(h) / 2.0;
    let odd_quarter = t.quarters().is_some_and(|quarters| quarters % 2 == 1);
    if odd_quarter && (cw - ch).abs() < f64::EPSILON && (w + h) % 2 == 1 {
        x -= 0.5;
    }
    (x * cw, y * ch)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block of letters, row by row, `.` an empty cell and ` ` a cell outside the shape.
    fn block(rows: &[&str]) -> (u32, u32, Vec<Option<char>>) {
        let h = rows.len() as u32;
        let w = rows[0].chars().count() as u32;
        let cells = rows
            .iter()
            .flat_map(|row| row.chars().map(|c| (c != ' ').then_some(c)))
            .collect();
        (w, h, cells)
    }

    fn run(rows: &[&str], cell: (u32, u32), t: Transform) -> Option<Transformed<char>> {
        let (w, h, cells) = block(rows);
        transform(
            w,
            h,
            |x, y| cells[(y * w + x) as usize],
            |c| *c == '.',
            cell,
            t,
        )
    }

    /// The rows of a result, as `block` reads them.
    fn rows(out: &Transformed<char>) -> Vec<String> {
        out.cells
            .chunks(out.w as usize)
            .map(|row| row.iter().map(|c| c.unwrap_or(' ')).collect())
            .collect()
    }

    fn scaled(scale_x: f64, scale_y: f64) -> Transform {
        Transform {
            scale_x,
            scale_y,
            angle: 0.0,
        }
    }

    fn turned(angle: f64) -> Transform {
        Transform {
            angle,
            ..Transform::IDENTITY
        }
    }

    #[test]
    fn the_identity_gives_the_block_back() {
        let out = run(&["ab.", "c d"], (8, 16), Transform::IDENTITY).unwrap();
        assert_eq!((out.x, out.y), (0, 0));
        assert_eq!(rows(&out), ["ab.", "c d"]);
    }

    #[test]
    fn a_negative_factor_mirrors_the_places_not_the_characters() {
        let out = run(&["ab", "cd"], (8, 16), scaled(-1.0, 1.0)).unwrap();
        assert_eq!((out.x, out.y), (0, 0), "it stays where it was");
        assert_eq!(rows(&out), ["ba", "dc"]);
        let out = run(&["ab", "cd"], (8, 16), scaled(1.0, -1.0)).unwrap();
        assert_eq!(rows(&out), ["cd", "ab"]);
    }

    #[test]
    fn a_quarter_turn_of_square_cells_moves_each_cell_as_the_turn_command_does() {
        // The turn command: the left column becomes the top row, read upward.
        let out = run(&["abc", "def"], (8, 8), turned(90.0)).unwrap();
        assert_eq!(rows(&out), ["da", "eb", "fc"]);
        let out = run(&["abc", "def"], (8, 8), turned(-90.0)).unwrap();
        assert_eq!(rows(&out), ["cf", "be", "ad"]);
        let out = run(&["abc", "def"], (8, 8), turned(180.0)).unwrap();
        assert_eq!(rows(&out), ["fed", "cba"]);
        let out = run(&["ab", "cd"], (8, 8), turned(90.0)).unwrap();
        assert_eq!((out.x, out.y), (0, 0), "a square block turns in place");
    }

    #[test]
    fn every_quarter_turn_of_every_small_block_moves_each_cell_once() {
        for w in 1..=5u32 {
            for h in 1..=5u32 {
                let letters: Vec<char> = (0..w * h).map(|i| char::from(b'a' + i as u8)).collect();
                let mut rows: Vec<String> = letters
                    .chunks(w as usize)
                    .map(|row| row.iter().collect())
                    .collect();
                for quarter in 1..=4 {
                    let refs: Vec<&str> = rows.iter().map(String::as_str).collect();
                    let out = run(&refs, (8, 8), turned(90.0)).unwrap();
                    let mut seen: Vec<char> = out.cells.iter().flatten().copied().collect();
                    seen.sort_unstable();
                    assert_eq!(seen, letters, "{w}x{h}, quarter {quarter}");
                    assert_eq!(out.w * out.h, w * h, "{w}x{h}: no empty cell");
                    rows = super::tests::rows(&out);
                }
                let back: Vec<char> = rows.concat().chars().collect();
                assert_eq!(back, letters, "{w}x{h}: four quarters give it back");
            }
        }
    }

    #[test]
    fn a_quarter_turn_of_tall_cells_keeps_the_proportions_on_screen() {
        // Four cells of 8 by 16 side by side: 32 by 16 pixels. Turned, 16 by 32 pixels: two
        // cells wide, two high.
        let out = run(&["abcd"], (8, 16), turned(90.0)).unwrap();
        assert_eq!((out.w, out.h), (2, 2));
    }

    #[test]
    fn stretching_repeats_the_cells() {
        let out = run(&["ab"], (8, 8), scaled(2.0, 1.0)).unwrap();
        assert_eq!(rows(&out), ["aabb"]);
        assert_eq!(out.x, -1, "about the middle");
    }

    #[test]
    fn shrinking_keeps_a_thin_line_and_the_most_present_character() {
        // A line of `#` one cell high in a field of empty cells, shrunk to a third.
        let out = run(
            &["......", "######", "......", "......", "......", "......"],
            (8, 8),
            scaled(1.0 / 3.0, 1.0 / 3.0),
        )
        .unwrap();
        assert_eq!(rows(&out), ["##", ".."]);
        // Three `a` and one `b` meet in one cell: `a` stays.
        let out = run(&["ab", "aa"], (8, 8), scaled(0.5, 0.5)).unwrap();
        assert_eq!(rows(&out), ["a"]);
    }

    #[test]
    fn a_slope_is_a_staircase_of_whole_cells() {
        let line = ["##########"];
        let out = run(&line, (8, 8), turned(30.0)).unwrap();
        // Every row the slope crosses holds a run of `#`, each run starting right of the last.
        let starts: Vec<usize> = rows(&out).iter().filter_map(|row| row.find('#')).collect();
        assert!(starts.len() >= 4, "{:?}", rows(&out));
        assert!(
            starts.windows(2).all(|pair| pair[0] <= pair[1]),
            "{:?}",
            rows(&out)
        );
        assert!(
            rows(&out)
                .iter()
                .all(|row| row.chars().all(|c| c == '#' || c == ' '))
        );
    }

    #[test]
    fn the_characters_turn_only_at_right_angles() {
        assert_eq!(Transform::IDENTITY.glyph_turns(), Some(vec![]));
        assert_eq!(
            scaled(-2.0, 1.0).glyph_turns(),
            Some(vec![Turn::FlipHorizontal]),
            "a stretched mirror is a mirror"
        );
        assert_eq!(
            turned(-90.0).glyph_turns(),
            Some(vec![Turn::RotateRight; 3])
        );
        assert_eq!(turned(45.0).glyph_turns(), None);
        assert_eq!(turned(15.0).quarters(), None);
    }

    #[test]
    fn nothing_comes_of_a_flat_or_huge_result() {
        assert_eq!(run(&["ab"], (8, 8), scaled(0.0, 1.0)), None);
        assert_eq!(run(&["ab"], (8, 8), scaled(1e6, 1e6)), None);
        assert_eq!(run(&["  "], (8, 8), Transform::IDENTITY), None);
    }
}
