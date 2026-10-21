//! Where a drawing's mirror axes are.

/// Where a drawing's mirror axes are, in half cells from the left or top edge; `None` is off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Mirror {
    /// The left-right axis: a vertical line, in half cells from the left edge.
    pub vertical: Option<u32>,
    /// The top-bottom axis: a horizontal line, in half cells from the top edge.
    pub horizontal: Option<u32>,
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
}
