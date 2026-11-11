//! ROLE: A set of cells of the canvas, free-form or rectangular: what a selection covers.
//! INVARIANTS: A region is never empty; its bounding box is tight (the first and last row and
//! column each hold a cell); a shape whose box is full carries no bits, so two regions that hold
//! the same cells are `==`; bits past the last cell of the box are zero.

use std::sync::Arc;

use crate::{CellRect, Turn};

/// A rectangle of cells that may reach past the canvas, e.g. a selection being moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl From<CellRect> for Outline {
    fn from(rect: CellRect) -> Self {
        Self {
            x: rect.x as i32,
            y: rect.y as i32,
            w: rect.w,
            h: rect.h,
        }
    }
}

/// A straight border between a taken cell and a cell that is not, in corner coordinates
/// relative to the origin of the region. Ends are exclusive on the far side: a segment from
/// `x0` to `x1` covers the cell columns `x0..x1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// A border along the corner row `y`, over the columns `x0..x1`.
    Horizontal { y: u32, x0: u32, x1: u32 },
    /// A border along the corner column `x`, over the rows `y0..y1`.
    Vertical { x: u32, y0: u32, y1: u32 },
}

/// A non-empty set of cells: an origin, a bounding box and, for a free-form shape, one bit per
/// cell of the box. A rectangle carries no bits, so selecting a whole picture costs nothing and
/// cloning a region (for the history) copies no cell.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Region {
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    /// Row by row, the bit `row * w + col` of the box; `None` is the full rectangle.
    bits: Option<Arc<[u64]>>,
}

/// Whether the bit `index` of `bits` is set.
pub(crate) fn bit(bits: &[u64], index: u64) -> bool {
    bits[(index >> 6) as usize] >> (index & 63) & 1 == 1
}

/// Sets the bit `index` of `bits`.
pub(crate) fn set(bits: &mut [u64], index: u64) {
    bits[(index >> 6) as usize] |= 1 << (index & 63);
}

/// How many words hold `count` bits.
pub(crate) fn words_for(count: u64) -> usize {
    count.div_ceil(64) as usize
}

impl Region {
    /// The full rectangle of `w` by `h` cells at `(x, y)`; `None` when it would be empty.
    pub fn rect(x: i32, y: i32, w: u32, h: u32) -> Option<Region> {
        (w > 0 && h > 0).then_some(Region {
            x,
            y,
            w,
            h,
            bits: None,
        })
    }

    /// The region that holds exactly `cells`, duplicates allowed; `None` when there is none.
    pub fn from_cells(cells: impl IntoIterator<Item = (i32, i32)>) -> Option<Region> {
        let cells: Vec<(i32, i32)> = cells.into_iter().collect();
        if cells.is_empty() {
            return None;
        }
        let (mut min_x, mut max_x) = (i32::MAX, i32::MIN);
        let (mut min_y, mut max_y) = (i32::MAX, i32::MIN);
        for &(x, y) in &cells {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let w = (i64::from(max_x) - i64::from(min_x) + 1) as u32;
        let h = (i64::from(max_y) - i64::from(min_y) + 1) as u32;
        let mut bits = vec![0u64; words_for(u64::from(w) * u64::from(h))];
        for (x, y) in cells {
            let col = (i64::from(x) - i64::from(min_x)) as u64;
            let row = (i64::from(y) - i64::from(min_y)) as u64;
            set(&mut bits, row * u64::from(w) + col);
        }
        Self::assemble(min_x, min_y, w, h, bits)
    }

    /// The region of the cells of the box `(x, y, w, h)` for which `taken` holds.
    pub(crate) fn from_predicate(
        x: i32,
        y: i32,
        w: u32,
        h: u32,
        taken: impl Fn(i32, i32) -> bool,
    ) -> Option<Region> {
        let mut bits = vec![0u64; words_for(u64::from(w) * u64::from(h))];
        let mut index = 0u64;
        for row in 0..h {
            for col in 0..w {
                if taken(x.wrapping_add(col as i32), y.wrapping_add(row as i32)) {
                    set(&mut bits, index);
                }
                index += 1;
            }
        }
        Self::assemble(x, y, w, h, bits)
    }

    /// The region of the cells of the box `(x, y, w, h)` whose bit is set in `bits`, row by row
    /// (bit `row * w + col`, `words_for(w * h)` words); `None` when no bit is.
    pub(crate) fn from_bits(x: i32, y: i32, w: u32, h: u32, bits: Vec<u64>) -> Option<Region> {
        debug_assert_eq!(bits.len(), words_for(u64::from(w) * u64::from(h)));
        Self::assemble(x, y, w, h, bits)
    }

    /// Tightens the box around the bits and drops them when the box is full.
    fn assemble(x: i32, y: i32, w: u32, h: u32, bits: Vec<u64>) -> Option<Region> {
        let (mut min_col, mut max_col) = (u32::MAX, 0);
        let (mut min_row, mut max_row) = (u32::MAX, 0);
        let mut count = 0u64;
        let mut index = 0u64;
        for row in 0..h {
            for col in 0..w {
                if bit(&bits, index) {
                    count += 1;
                    min_col = min_col.min(col);
                    max_col = max_col.max(col);
                    min_row = min_row.min(row);
                    max_row = max_row.max(row);
                }
                index += 1;
            }
        }
        if count == 0 {
            return None;
        }
        let (new_w, new_h) = (max_col - min_col + 1, max_row - min_row + 1);
        let (new_x, new_y) = (
            x.wrapping_add(min_col as i32),
            y.wrapping_add(min_row as i32),
        );
        if count == u64::from(new_w) * u64::from(new_h) {
            return Region::rect(new_x, new_y, new_w, new_h);
        }
        if (new_w, new_h) == (w, h) {
            return Some(Region {
                x,
                y,
                w,
                h,
                bits: Some(bits.into()),
            });
        }
        let mut packed = vec![0u64; words_for(u64::from(new_w) * u64::from(new_h))];
        let mut at = 0u64;
        for row in min_row..=max_row {
            for col in min_col..=max_col {
                if bit(&bits, u64::from(row) * u64::from(w) + u64::from(col)) {
                    set(&mut packed, at);
                }
                at += 1;
            }
        }
        Some(Region {
            x: new_x,
            y: new_y,
            w: new_w,
            h: new_h,
            bits: Some(packed.into()),
        })
    }

    /// The bounding box of the region.
    pub fn bounds(&self) -> Outline {
        Outline {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }

    /// Whether every cell of the bounding box is in the region.
    pub fn is_rect(&self) -> bool {
        self.bits.is_none()
    }

    /// Whether the cell `(x, y)` is in the region.
    pub fn contains(&self, (x, y): (i32, i32)) -> bool {
        let col = i64::from(x) - i64::from(self.x);
        let row = i64::from(y) - i64::from(self.y);
        self.taken_or_outside(col, row)
    }

    /// Whether the cell at `(col, row)` of the box, which must lie inside it, is in the region.
    fn taken(&self, col: u32, row: u32) -> bool {
        match &self.bits {
            None => true,
            Some(bits) => bit(bits, u64::from(row) * u64::from(self.w) + u64::from(col)),
        }
    }

    /// Like `taken`, but a cell outside the box is simply not in the region.
    fn taken_or_outside(&self, col: i64, row: i64) -> bool {
        col >= 0
            && row >= 0
            && col < i64::from(self.w)
            && row < i64::from(self.h)
            && self.taken(col as u32, row as u32)
    }

    /// The cells of the region, row by row, left to right.
    pub fn cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..self.h).flat_map(move |row| {
            (0..self.w)
                .filter(move |&col| self.taken(col, row))
                .map(move |col| {
                    (
                        self.x.wrapping_add(col as i32),
                        self.y.wrapping_add(row as i32),
                    )
                })
        })
    }

    /// How many cells the region holds.
    pub fn len(&self) -> u64 {
        match &self.bits {
            None => u64::from(self.w) * u64::from(self.h),
            Some(bits) => bits.iter().map(|word| u64::from(word.count_ones())).sum(),
        }
    }

    /// Never true: a region holds at least one cell.
    pub fn is_empty(&self) -> bool {
        false
    }

    /// The box that holds this region and `other`, as origin and sides.
    fn joint_box(&self, other: &Region) -> (i32, i32, u32, u32) {
        let left = self.x.min(other.x);
        let top = self.y.min(other.y);
        let right =
            (i64::from(self.x) + i64::from(self.w)).max(i64::from(other.x) + i64::from(other.w));
        let bottom =
            (i64::from(self.y) + i64::from(self.h)).max(i64::from(other.y) + i64::from(other.h));
        (
            left,
            top,
            (right - i64::from(left)) as u32,
            (bottom - i64::from(top)) as u32,
        )
    }

    /// The right and bottom ends of the box, exclusive.
    fn far_ends(&self) -> (i64, i64) {
        (
            i64::from(self.x) + i64::from(self.w),
            i64::from(self.y) + i64::from(self.h),
        )
    }

    /// Whether this region is a rectangle whose box holds the whole box of `other`.
    fn covers(&self, other: &Region) -> bool {
        let (right, bottom) = self.far_ends();
        let (other_right, other_bottom) = other.far_ends();
        self.is_rect()
            && self.x <= other.x
            && self.y <= other.y
            && other_right <= right
            && other_bottom <= bottom
    }

    /// Whether the boxes of the two regions share no cell.
    fn apart(&self, other: &Region) -> bool {
        let (right, bottom) = self.far_ends();
        let (other_right, other_bottom) = other.far_ends();
        right <= i64::from(other.x)
            || other_right <= i64::from(self.x)
            || bottom <= i64::from(other.y)
            || other_bottom <= i64::from(self.y)
    }

    /// The union of two rectangles when it is a rectangle itself (one holds the other, or they
    /// share their columns or their rows and overlap or touch), found without going through the
    /// cells; `None` when it is not, or when either region is not a rectangle.
    fn rect_union(&self, other: &Region) -> Option<Region> {
        if self.covers(other) {
            return Some(self.clone());
        }
        if other.covers(self) {
            return Some(other.clone());
        }
        if !self.is_rect() || !other.is_rect() {
            return None;
        }
        let (right, bottom) = self.far_ends();
        let (other_right, other_bottom) = other.far_ends();
        let same_columns = self.x == other.x && self.w == other.w;
        let same_rows = self.y == other.y && self.h == other.h;
        let rows_meet = i64::from(self.y) <= other_bottom && i64::from(other.y) <= bottom;
        let columns_meet = i64::from(self.x) <= other_right && i64::from(other.x) <= right;
        ((same_columns && rows_meet) || (same_rows && columns_meet)).then(|| {
            let (x, y, w, h) = self.joint_box(other);
            Region {
                x,
                y,
                w,
                h,
                bits: None,
            }
        })
    }

    /// What is left of a rectangle once `other` is taken away, when the answer needs no walk
    /// through the cells: all of it (the boxes are apart), nothing (`other` covers it), or a
    /// band of it (`other` is a rectangle taking a whole side). `None` when it is none of those.
    fn rect_minus(&self, other: &Region) -> Option<Option<Region>> {
        if self.apart(other) {
            return Some(Some(self.clone()));
        }
        if other.covers(self) {
            return Some(None);
        }
        if !self.is_rect() || !other.is_rect() {
            return None;
        }
        let (right, bottom) = self.far_ends();
        let (other_right, other_bottom) = other.far_ends();
        let (left, top) = (i64::from(self.x), i64::from(self.y));
        let (other_left, other_top) = (i64::from(other.x), i64::from(other.y));
        let band = |x0: i64, y0: i64, x1: i64, y1: i64| {
            Region::rect(x0 as i32, y0 as i32, (x1 - x0) as u32, (y1 - y0) as u32)
        };
        if other_left <= left && right <= other_right {
            // `other` crosses the whole width: what is left is above or below it.
            if other_top <= top {
                return Some(band(left, other_bottom, right, bottom));
            }
            if bottom <= other_bottom {
                return Some(band(left, top, right, other_top));
            }
        }
        if other_top <= top && bottom <= other_bottom {
            // `other` crosses the whole height: what is left is beside it.
            if other_left <= left {
                return Some(band(other_right, top, right, bottom));
            }
            if right <= other_right {
                return Some(band(left, top, other_left, bottom));
            }
        }
        None
    }

    /// The cells of this region and of `other`. Two rectangles whose union is a rectangle are
    /// joined without going through their cells.
    pub fn union(&self, other: &Region) -> Region {
        if let Some(joined) = self.rect_union(other) {
            return joined;
        }
        let (x, y, w, h) = self.joint_box(other);
        Region::from_predicate(x, y, w, h, |cx, cy| {
            self.contains((cx, cy)) || other.contains((cx, cy))
        })
        .expect("a union of two regions is not empty")
    }

    /// The cells of this region that `other` does not hold; `None` when nothing is left. Boxes
    /// apart, a rectangle covering this region, or a rectangle cutting a whole side off a
    /// rectangle are settled without going through the cells.
    pub fn minus(&self, other: &Region) -> Option<Region> {
        if let Some(left) = self.rect_minus(other) {
            return left;
        }
        Region::from_predicate(self.x, self.y, self.w, self.h, |cx, cy| {
            self.contains((cx, cy)) && !other.contains((cx, cy))
        })
    }

    /// The cells both this region and `other` hold; `None` when they share none.
    pub fn intersection(&self, other: &Region) -> Option<Region> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right =
            (i64::from(self.x) + i64::from(self.w)).min(i64::from(other.x) + i64::from(other.w));
        let bottom =
            (i64::from(self.y) + i64::from(self.h)).min(i64::from(other.y) + i64::from(other.h));
        if right <= i64::from(left) || bottom <= i64::from(top) {
            return None;
        }
        let (w, h) = (
            (right - i64::from(left)) as u32,
            (bottom - i64::from(top)) as u32,
        );
        if self.is_rect() && other.is_rect() {
            return Region::rect(left, top, w, h);
        }
        Region::from_predicate(left, top, w, h, |cx, cy| {
            self.contains((cx, cy)) && other.contains((cx, cy))
        })
    }

    /// The cells of the region inside the canvas `0..cols` by `0..rows`; `None` when none is.
    pub fn clipped(&self, cols: u32, rows: u32) -> Option<Region> {
        let left = i64::from(self.x).max(0);
        let top = i64::from(self.y).max(0);
        let right = (i64::from(self.x) + i64::from(self.w)).min(i64::from(cols));
        let bottom = (i64::from(self.y) + i64::from(self.h)).min(i64::from(rows));
        if right <= left || bottom <= top {
            return None;
        }
        let (w, h) = ((right - left) as u32, (bottom - top) as u32);
        if self.is_rect() {
            return Region::rect(left as i32, top as i32, w, h);
        }
        Region::from_predicate(left as i32, top as i32, w, h, |cx, cy| {
            self.contains((cx, cy))
        })
    }

    /// The same shape moved by `(dx, dy)`; the bits are shared.
    pub fn translated(&self, dx: i32, dy: i32) -> Region {
        self.at(self.x.saturating_add(dx), self.y.saturating_add(dy))
    }

    /// The same shape with its origin at `(x, y)`; the bits are shared.
    pub fn at(&self, x: i32, y: i32) -> Region {
        Region {
            x,
            y,
            ..self.clone()
        }
    }

    /// The shape flipped or turned by `turn` within its own box, the origin unchanged (a session
    /// places the origin itself). The cells follow the convention of a turned clip.
    pub fn turned(&self, turn: Turn) -> Region {
        let (new_w, new_h) = if turn.swaps_sides() {
            (self.h, self.w)
        } else {
            (self.w, self.h)
        };
        if self.is_rect() {
            return Region {
                w: new_w,
                h: new_h,
                ..self.clone()
            };
        }
        let (w, h) = (self.w, self.h);
        let mut bits = vec![0u64; words_for(u64::from(new_w) * u64::from(new_h))];
        let mut index = 0u64;
        for y in 0..new_h {
            for x in 0..new_w {
                let (from_x, from_y) = match turn {
                    Turn::FlipHorizontal => (w - 1 - x, y),
                    Turn::FlipVertical => (x, h - 1 - y),
                    Turn::RotateRight => (y, h - 1 - x),
                    Turn::RotateLeft => (w - 1 - y, x),
                };
                if self.taken(from_x, from_y) {
                    set(&mut bits, index);
                }
                index += 1;
            }
        }
        Self::assemble(self.x, self.y, new_w, new_h, bits).expect("a turned region is not empty")
    }

    /// The borders between a taken cell and one that is not (or the outside), merged into the
    /// longest straight segments, horizontal ones first by row then column, then vertical ones
    /// by column then row. A rectangle gives four. The cost is linear in the box.
    pub fn edges(&self) -> Vec<Edge> {
        if self.is_rect() {
            return vec![
                Edge::Horizontal {
                    y: 0,
                    x0: 0,
                    x1: self.w,
                },
                Edge::Horizontal {
                    y: self.h,
                    x0: 0,
                    x1: self.w,
                },
                Edge::Vertical {
                    x: 0,
                    y0: 0,
                    y1: self.h,
                },
                Edge::Vertical {
                    x: self.w,
                    y0: 0,
                    y1: self.h,
                },
            ];
        }
        let mut edges = Vec::new();
        for y in 0..=self.h {
            let mut start = None;
            for x in 0..=self.w {
                let border = x < self.w
                    && self.taken_or_outside(i64::from(x), i64::from(y) - 1)
                        != self.taken_or_outside(i64::from(x), i64::from(y));
                match (border, start) {
                    (true, None) => start = Some(x),
                    (false, Some(x0)) => {
                        edges.push(Edge::Horizontal { y, x0, x1: x });
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        for x in 0..=self.w {
            let mut start = None;
            for y in 0..=self.h {
                let border = y < self.h
                    && self.taken_or_outside(i64::from(x) - 1, i64::from(y))
                        != self.taken_or_outside(i64::from(x), i64::from(y));
                match (border, start) {
                    (true, None) => start = Some(y),
                    (false, Some(y0)) => {
                        edges.push(Edge::Vertical { x, y0, y1: y });
                        start = None;
                    }
                    _ => {}
                }
            }
        }
        edges
    }
}

impl From<CellRect> for Region {
    fn from(rect: CellRect) -> Self {
        debug_assert!(rect.w > 0 && rect.h > 0, "a selection is never empty");
        Region {
            x: rect.x as i32,
            y: rect.y as i32,
            w: rect.w.max(1),
            h: rect.h.max(1),
            bits: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: u32, h: u32) -> Region {
        Region::rect(x, y, w, h).unwrap()
    }

    /// An L: `X..` over `XXX`, at the origin `(0, 0)`.
    fn ell() -> Region {
        Region::from_cells([(0, 0), (0, 1), (1, 1), (2, 1)]).unwrap()
    }

    #[test]
    fn a_rectangle_has_no_bits_and_four_edges() {
        let r = rect(2, 3, 4, 2);
        assert!(r.is_rect());
        assert!(r.bits.is_none());
        assert_eq!(r.edges().len(), 4);
        assert_eq!(r.len(), 8);
        assert!(Region::rect(0, 0, 0, 3).is_none());
        assert!(Region::rect(0, 0, 3, 0).is_none());
    }

    #[test]
    fn from_cells_of_a_full_block_is_the_rectangle() {
        let cells = (1..4).flat_map(|y| (2..5).map(move |x| (x, y)));
        let block = Region::from_cells(cells.chain([(2, 1)])).unwrap();
        assert_eq!(block, rect(2, 1, 3, 3));
        assert!(block.is_rect());
        assert!(Region::from_cells([]).is_none());
        let from_rect = Region::from(CellRect {
            x: 2,
            y: 1,
            w: 3,
            h: 3,
        });
        assert_eq!(from_rect, block);
    }

    #[test]
    fn from_cells_keeps_a_tight_box() {
        let r = Region::from_cells([(5, 3), (7, 4)]).unwrap();
        assert_eq!(
            r.bounds(),
            Outline {
                x: 5,
                y: 3,
                w: 3,
                h: 2
            }
        );
        assert_eq!(r.len(), 2);
        assert!(!r.is_rect());
        assert!(r.contains((5, 3)) && r.contains((7, 4)));
        assert!(!r.contains((6, 3)));
        assert!(!r.contains((4, 3)) && !r.contains((8, 4)));
        assert_eq!(r.cells().collect::<Vec<_>>(), vec![(5, 3), (7, 4)]);
    }

    #[test]
    fn union_and_minus() {
        let a = rect(0, 0, 3, 3);
        let b = rect(2, 2, 3, 3);
        let both = a.union(&b);
        assert_eq!(both.len(), 9 + 9 - 1);
        assert_eq!(
            both.bounds(),
            Outline {
                x: 0,
                y: 0,
                w: 5,
                h: 5
            }
        );
        assert!(both.contains((2, 2)) && !both.contains((4, 0)));

        let centre = rect(1, 1, 1, 1);
        let ring = a.minus(&centre).unwrap();
        assert_eq!(ring.len(), 8);
        assert!(!ring.contains((1, 1)));
        assert_eq!(ring.edges().len(), 8);

        assert!(a.minus(&a).is_none());
        assert_eq!(ring.union(&centre), a);
        let shaved = a.minus(&rect(0, 0, 3, 1)).unwrap();
        assert_eq!(shaved, rect(0, 1, 3, 2));
    }

    /// `union` and `minus` cell by cell, without any shortcut.
    fn slow_union(a: &Region, b: &Region) -> Region {
        let (x, y, w, h) = a.joint_box(b);
        Region::from_predicate(x, y, w, h, |cx, cy| {
            a.contains((cx, cy)) || b.contains((cx, cy))
        })
        .unwrap()
    }

    fn slow_minus(a: &Region, b: &Region) -> Option<Region> {
        Region::from_predicate(a.x, a.y, a.w, a.h, |cx, cy| {
            a.contains((cx, cy)) && !b.contains((cx, cy))
        })
    }

    #[test]
    fn the_shortcuts_of_union_and_minus_agree_with_the_cells() {
        let base = rect(2, 2, 4, 3);
        let mut others = vec![ell().translated(1, 1), ell().translated(20, 20)];
        for x in -1..8 {
            for y in -1..7 {
                for (w, h) in [(1, 1), (2, 3), (4, 3), (6, 1), (1, 5), (8, 7)] {
                    others.push(rect(x, y, w, h));
                }
            }
        }
        for other in &others {
            for (a, b) in [(&base, other), (other, &base)] {
                assert_eq!(a.union(b), slow_union(a, b), "{a:?} with {b:?}");
                assert_eq!(a.minus(b), slow_minus(a, b), "{a:?} without {b:?}");
            }
        }
        // A rectangle side by side or within: no bits are walked, the answer is a rectangle.
        assert_eq!(base.union(&rect(6, 2, 3, 3)), rect(2, 2, 7, 3));
        assert_eq!(base.minus(&rect(0, 0, 9, 3)), Some(rect(2, 3, 4, 2)));
        assert_eq!(base.minus(&rect(4, 0, 9, 9)), Some(rect(2, 2, 2, 3)));
        let huge = rect(0, 0, 100_000, 100_000);
        assert_eq!(huge.union(&base), huge);
        assert_eq!(
            huge.minus(&rect(0, 0, 100_000, 50_000)),
            Some(rect(0, 50_000, 100_000, 50_000))
        );
        assert_eq!(base.minus(&huge), None);
    }

    #[test]
    fn turned_matches_the_clip_convention() {
        let l = ell();
        let (w, h) = (3u32, 2u32);
        for turn in [
            Turn::RotateRight,
            Turn::RotateLeft,
            Turn::FlipHorizontal,
            Turn::FlipVertical,
        ] {
            let turned = l.turned(turn);
            let (new_w, new_h) = if turn.swaps_sides() { (h, w) } else { (w, h) };
            assert_eq!(
                turned.bounds(),
                Outline {
                    x: 0,
                    y: 0,
                    w: new_w,
                    h: new_h
                }
            );
            for y in 0..new_h {
                for x in 0..new_w {
                    let (fx, fy) = match turn {
                        Turn::FlipHorizontal => (w - 1 - x, y),
                        Turn::FlipVertical => (x, h - 1 - y),
                        Turn::RotateRight => (y, h - 1 - x),
                        Turn::RotateLeft => (w - 1 - y, x),
                    };
                    assert_eq!(
                        turned.contains((x as i32, y as i32)),
                        l.contains((fx as i32, fy as i32)),
                        "{turn:?} at ({x}, {y})"
                    );
                }
            }
            assert_eq!(turned.len(), 4);
        }
        assert_eq!(l.turned(Turn::RotateRight).turned(Turn::RotateLeft), l);
        assert_eq!(rect(4, 5, 3, 2).turned(Turn::RotateLeft), rect(4, 5, 2, 3));
    }

    #[test]
    fn clipped_drops_what_is_outside() {
        let r = Region::from_cells([(-2, -1), (-1, -1), (0, 0), (1, 1), (3, 1)]).unwrap();
        let kept = r.clipped(10, 10).unwrap();
        assert_eq!(
            kept.cells().collect::<Vec<_>>(),
            vec![(0, 0), (1, 1), (3, 1)]
        );
        assert_eq!(
            kept.bounds(),
            Outline {
                x: 0,
                y: 0,
                w: 4,
                h: 2
            }
        );
        assert!(r.clipped(0, 10).is_none());
        let far = Region::from_cells([(-5, -5), (-4, -5)]).unwrap();
        assert!(far.clipped(10, 10).is_none());
        assert_eq!(rect(-2, -1, 5, 4).clipped(2, 2), Some(rect(0, 0, 2, 2)));
    }

    #[test]
    fn translated_shares_the_bits() {
        let l = ell();
        let moved = l.translated(10, -4);
        assert_eq!(
            moved.bounds(),
            Outline {
                x: 10,
                y: -4,
                w: 3,
                h: 2
            }
        );
        assert!(Arc::ptr_eq(
            l.bits.as_ref().unwrap(),
            moved.bits.as_ref().unwrap()
        ));
        assert_eq!(moved.at(0, 0), l);
        assert!(moved.contains((10, -3)) && moved.contains((12, -3)));
    }

    #[test]
    fn edges_of_a_staircase() {
        let r = Region::from_cells([(0, 0), (1, 1), (2, 2)]).unwrap();
        assert_eq!(
            r.edges(),
            vec![
                Edge::Horizontal { y: 0, x0: 0, x1: 1 },
                Edge::Horizontal { y: 1, x0: 0, x1: 2 },
                Edge::Horizontal { y: 2, x0: 1, x1: 3 },
                Edge::Horizontal { y: 3, x0: 2, x1: 3 },
                Edge::Vertical { x: 0, y0: 0, y1: 1 },
                Edge::Vertical { x: 1, y0: 0, y1: 2 },
                Edge::Vertical { x: 2, y0: 1, y1: 3 },
                Edge::Vertical { x: 3, y0: 2, y1: 3 },
            ]
        );
    }

    #[test]
    fn a_whole_large_picture_stays_cheap() {
        let whole = rect(0, 0, 10_000, 5_000);
        assert_eq!(whole.edges().len(), 4);
        assert_eq!(whole.len(), 50_000_000);
        assert!(whole.clone().bits.is_none());
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore = "timing only means something in release")]
    fn a_large_free_shape_has_linear_edges() {
        let side = 7_000;
        let whole = rect(0, 0, side, side);
        let free = whole.minus(&rect(3_000, 3_000, 1, 1)).unwrap();
        assert!(!free.is_rect());
        let start = std::time::Instant::now();
        let edges = free.edges();
        let elapsed = start.elapsed();
        eprintln!("edges of a 7000 x 7000 free shape: {elapsed:?}");
        assert_eq!(edges.len(), 8);
        assert!(elapsed.as_secs_f64() < 1.0, "took {elapsed:?}");
    }
}
