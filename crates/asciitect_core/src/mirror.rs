//! Where a drawing's mirror axes are, the copies a gesture makes, and which copy writes each cell.

use std::collections::{BTreeSet, HashMap};

use crate::Turn;

/// Where a drawing's mirror axes are, in half cells from the left or top edge; `None` is off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mirror {
    /// The left-right axis: a vertical line, in half cells from the left edge.
    pub vertical: Option<u32>,
    /// The top-bottom axis: a horizontal line, in half cells from the top edge.
    pub horizontal: Option<u32>,
}

/// One copy of a gesture under the drawing's mirror.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Reflection {
    /// The gesture itself.
    Itself,
    /// Its reflection across the vertical axis.
    LeftRight,
    /// Its reflection across the horizontal axis.
    TopBottom,
    /// Its reflection across both axes, the diagonal one.
    Both,
}

impl Reflection {
    /// The four copies, in their order: bit 0 of the place flips left-right, bit 1 top-bottom.
    pub(crate) const ALL: [Reflection; 4] = [
        Reflection::Itself,
        Reflection::LeftRight,
        Reflection::TopBottom,
        Reflection::Both,
    ];

    /// The flips that turn the brush glyph for this copy.
    pub fn turns(self) -> &'static [Turn] {
        match self {
            Reflection::Itself => &[],
            Reflection::LeftRight => &[Turn::FlipHorizontal],
            Reflection::TopBottom => &[Turn::FlipVertical],
            Reflection::Both => &[Turn::FlipHorizontal, Turn::FlipVertical],
        }
    }

    /// The copy's place in `ALL`.
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// The copy made of the flips of this one and of `other`, a flip done twice undoing itself.
    fn then(self, other: Reflection) -> Reflection {
        Reflection::ALL[self.index() ^ other.index()]
    }

    /// Whether the copy flips left-right.
    fn flips_columns(self) -> bool {
        self.index() & 1 != 0
    }

    /// Whether the copy flips top-bottom.
    fn flips_rows(self) -> bool {
        self.index() & 2 != 0
    }
}

/// Where column (or row) `place` lies from `axis`: `Some(true)` past it, on the right (or at the
/// bottom), `Some(false)` before it, `None` on it.
fn past(axis: u32, place: i32) -> Option<bool> {
    match (2 * i64::from(place) + 1).cmp(&i64::from(axis)) {
        std::cmp::Ordering::Less => Some(false),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(true),
    }
}

/// Column (or row) `place` reflected across `axis`.
fn across(axis: u32, place: i32) -> i32 {
    let reflected = i64::from(axis) - 1 - i64::from(place);
    reflected.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Whether `cell` lies on the other side of `axis` than `press`: a press on the axis counts
/// before it, a cell on the axis on the side of the press.
fn other_side(axis: Option<u32>, press: i32, cell: i32) -> bool {
    let Some(axis) = axis else {
        return false;
    };
    let pressed = past(axis, press).unwrap_or(false);
    past(axis, cell).is_some_and(|side| side != pressed)
}

impl Mirror {
    /// Both axes off.
    pub const OFF: Mirror = Mirror {
        vertical: None,
        horizontal: None,
    };

    /// Whether at least one axis is on.
    pub fn is_on(self) -> bool {
        self.vertical.is_some() || self.horizontal.is_some()
    }

    /// Whether each axis that is on lies within 1 ..= 2 × side − 1.
    pub fn fits(self, cols: u32, rows: u32) -> bool {
        let inside = |axis: Option<u32>, side: u32| {
            axis.is_none_or(|place| {
                (1..=(2 * u64::from(side)).saturating_sub(1)).contains(&u64::from(place))
            })
        };
        inside(self.vertical, cols) && inside(self.horizontal, rows)
    }

    /// Each axis that is on, back in the middle of a canvas of this size.
    pub fn centered(self, cols: u32, rows: u32) -> Mirror {
        Mirror {
            vertical: self.vertical.map(|_| cols),
            horizontal: self.horizontal.map(|_| rows),
        }
    }

    /// The vertical axis on in the middle (`cols`), or off; the other axis unchanged.
    pub fn with_vertical(self, on: bool, cols: u32) -> Mirror {
        Mirror {
            vertical: on.then_some(cols),
            ..self
        }
    }

    /// The horizontal axis on in the middle (`rows`), or off; the other axis unchanged.
    pub fn with_horizontal(self, on: bool, rows: u32) -> Mirror {
        Mirror {
            horizontal: on.then_some(rows),
            ..self
        }
    }

    /// The copies a gesture makes, `Itself` first, in the order of `Reflection`.
    pub fn reflections(self) -> Vec<Reflection> {
        Reflection::ALL
            .into_iter()
            .filter(|r| {
                (!r.flips_columns() || self.vertical.is_some())
                    && (!r.flips_rows() || self.horizontal.is_some())
            })
            .collect()
    }

    /// Where `point` lands in the copy `reflection`; an axis that is off reflects nothing.
    pub fn reflect(self, reflection: Reflection, point: (i32, i32)) -> (i32, i32) {
        let (mut x, mut y) = point;
        if reflection.flips_columns()
            && let Some(axis) = self.vertical
        {
            x = across(axis, x);
        }
        if reflection.flips_rows()
            && let Some(axis) = self.horizontal
        {
            y = across(axis, y);
        }
        (x, y)
    }

    /// The copy that owns `cell` for a gesture pressed at `press`.
    pub fn owner(self, press: (i32, i32), cell: (i32, i32)) -> Reflection {
        let columns = usize::from(other_side(self.vertical, press.0, cell.0));
        let rows = usize::from(other_side(self.horizontal, press.1, cell.1));
        Reflection::ALL[columns | rows << 1]
    }

    /// The copy that writes `cell` for a one-shot gesture pressed at `press`, `writes` telling
    /// which copies reach it: its owner when it does, else the first that does in the order of
    /// `Reflection` counted from the owner (see `mirrored_writes`). `None` when no copy does.
    pub(crate) fn writer(
        self,
        press: (i32, i32),
        cell: (i32, i32),
        writes: impl Fn(Reflection) -> bool,
    ) -> Option<Reflection> {
        let owner = self.owner(press, cell);
        Reflection::ALL
            .into_iter()
            .map(|relative| owner.then(relative))
            .find(|&r| writes(r))
    }

    /// The copies of `cells`, one per reflection, `Itself` first.
    pub(crate) fn copies(self, cells: &[(i32, i32)]) -> Vec<(Reflection, Vec<(i32, i32)>)> {
        self.reflections()
            .into_iter()
            .map(|r| (r, cells.iter().map(|&cell| self.reflect(r, cell)).collect()))
            .collect()
    }
}

/// The shared-cell rule: which copy writes each cell. `copies` gives each copy's cells;
/// `owned` holds the cells their owner already wrote earlier in the same stroke, and gains
/// the ones it writes now. Empty for a one-shot gesture.
///
/// The owner of a cell writes it when it can. Otherwise the first copy that writes it wins, in
/// the order of `Reflection` counted from the owner (the owner's flips undone first), so that
/// two axes keep the drawing symmetric; with one axis that is the plain order. A cell its owner
/// wrote earlier in the stroke is left alone by the others. Cells come out once each, in the
/// order they first appear in `copies`.
pub fn mirrored_writes(
    mirror: Mirror,
    press: (i32, i32),
    copies: &[(Reflection, Vec<(i32, i32)>)],
    owned: &mut BTreeSet<(i32, i32)>,
) -> Vec<((i32, i32), Reflection)> {
    // For each cell, the copies that write it, one bit per place in `Reflection::ALL`.
    let mut writers: HashMap<(i32, i32), u8> = HashMap::new();
    let mut order = Vec::new();
    for (reflection, cells) in copies {
        for &cell in cells {
            let bits = writers.entry(cell).or_insert_with(|| {
                order.push(cell);
                0
            });
            *bits |= 1 << reflection.index();
        }
    }
    let mut writes = Vec::with_capacity(order.len());
    for cell in order {
        let bits = writers[&cell];
        let owner = mirror.owner(press, cell);
        if bits & 1 << owner.index() != 0 {
            owned.insert(cell);
            writes.push((cell, owner));
        } else if !owned.contains(&cell) {
            let writer = mirror
                .writer(press, cell, |r| bits & 1 << r.index() != 0)
                .expect("a cell comes from at least one copy");
            writes.push((cell, writer));
        }
    }
    writes
}
