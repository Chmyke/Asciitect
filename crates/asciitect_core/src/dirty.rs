//! ROLE: Bounded invalidation for sparse edits and whole-document changes.
//! INVARIANTS: Every changed cell is covered; collecting regions allocates nothing.

use crate::{CellRect, MAX_CANVAS};

const TILE_SIDE: u32 = 32;
const TILES_PER_SIDE: usize = MAX_CANVAS.div_ceil(TILE_SIDE) as usize;
const _: () = assert!(TILES_PER_SIDE <= u32::BITS as usize);

/// The part of the canvas an edit touched. Small edits keep their exact rectangle;
/// dispersed edits use a bounded bitmap rather than a mostly empty bounding rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirty {
    /// Nothing changed.
    None,
    /// Every change lies inside this rectangle.
    Cells(CellRect),
    /// Every change lies inside the marked tiles of 32 by 32 cells.
    Tiles(DirtyTiles),
    /// The whole canvas may have changed.
    All,
}

/// A bit per tile, with no allocation and no limit on the number of edits merged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DirtyTiles {
    rows: [u32; TILES_PER_SIDE],
}

impl DirtyTiles {
    fn insert(&mut self, rect: CellRect) {
        let right = rect
            .x
            .saturating_add(rect.w)
            .min(MAX_CANVAS)
            .div_ceil(TILE_SIDE);
        let bottom = rect
            .y
            .saturating_add(rect.h)
            .min(MAX_CANVAS)
            .div_ceil(TILE_SIDE);
        let left = rect.x / TILE_SIDE;
        let top = rect.y / TILE_SIDE;
        if rect.w == 0 || rect.h == 0 || left >= right || top >= bottom {
            return;
        }
        let mask = (u32::MAX >> (u32::BITS - (right - left))) << left;
        for row in &mut self.rows[top as usize..bottom as usize] {
            *row |= mask;
        }
    }
}

impl Dirty {
    /// Covers both; two rectangles whose bounding box exceeds 1024 cells become tiles.
    pub fn union(self, other: Dirty) -> Dirty {
        match (self, other) {
            (Dirty::None, dirty) | (dirty, Dirty::None) => dirty,
            (Dirty::All, _) | (_, Dirty::All) => Dirty::All,
            (Dirty::Cells(a), Dirty::Cells(b)) => {
                let x = a.x.min(b.x);
                let y = a.y.min(b.y);
                let right = a.x.saturating_add(a.w).max(b.x.saturating_add(b.w));
                let bottom = a.y.saturating_add(a.h).max(b.y.saturating_add(b.h));
                let rect = CellRect {
                    x,
                    y,
                    w: right - x,
                    h: bottom - y,
                };
                if u64::from(rect.w) * u64::from(rect.h) <= u64::from(TILE_SIDE * TILE_SIDE) {
                    Dirty::Cells(rect)
                } else {
                    let mut tiles = DirtyTiles::default();
                    tiles.insert(a);
                    tiles.insert(b);
                    Dirty::Tiles(tiles)
                }
            }
            (Dirty::Tiles(mut tiles), Dirty::Cells(rect))
            | (Dirty::Cells(rect), Dirty::Tiles(mut tiles)) => {
                tiles.insert(rect);
                Dirty::Tiles(tiles)
            }
            (Dirty::Tiles(mut a), Dirty::Tiles(b)) => {
                for (a, b) in a.rows.iter_mut().zip(b.rows) {
                    *a |= b;
                }
                Dirty::Tiles(a)
            }
        }
    }

    /// Non-overlapping rectangles clipped to the canvas. Adjacent tiles are coalesced,
    /// so a dense edit can be uploaded in one region rather than hundreds of tiles.
    pub fn regions(self, cols: u32, rows: u32) -> impl Iterator<Item = CellRect> {
        let (single, tiles) = match self {
            Dirty::None => (None, DirtyTiles::default()),
            Dirty::Cells(rect) => (Some(rect), DirtyTiles::default()),
            Dirty::Tiles(tiles) => (None, tiles),
            Dirty::All => (
                Some(CellRect {
                    x: 0,
                    y: 0,
                    w: cols,
                    h: rows,
                }),
                DirtyTiles::default(),
            ),
        };
        single
            .into_iter()
            .chain(TileRegions {
                rows: tiles.rows,
                row: 0,
            })
            .filter_map(move |rect| {
                let w = rect.w.min(cols.saturating_sub(rect.x));
                let h = rect.h.min(rows.saturating_sub(rect.y));
                (w > 0 && h > 0).then_some(CellRect { w, h, ..rect })
            })
    }
}

struct TileRegions {
    rows: [u32; TILES_PER_SIDE],
    row: usize,
}

impl Iterator for TileRegions {
    type Item = CellRect;

    fn next(&mut self) -> Option<Self::Item> {
        while self.row < self.rows.len() && self.rows[self.row] == 0 {
            self.row += 1;
        }
        let bits = *self.rows.get(self.row)?;
        let left = bits.trailing_zeros();
        let width = (bits >> left).trailing_ones();
        let mask = (u32::MAX >> (u32::BITS - width)) << left;
        self.rows[self.row] &= !mask;
        let mut bottom = self.row + 1;
        while bottom < self.rows.len() && self.rows[bottom] & mask == mask {
            self.rows[bottom] &= !mask;
            bottom += 1;
        }
        Some(CellRect {
            x: left * TILE_SIDE,
            y: self.row as u32 * TILE_SIDE,
            w: width * TILE_SIDE,
            h: (bottom - self.row) as u32 * TILE_SIDE,
        })
    }
}
