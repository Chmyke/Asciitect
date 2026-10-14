//! Where the existing drawing stays when the canvas changes size.

/// A position along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Left or top edge.
    Start,
    /// Middle.
    #[default]
    Center,
    /// Right or bottom edge.
    End,
}

/// The part of the drawing that does not move: one of nine positions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Anchor {
    /// Horizontal position.
    pub h: Align,
    /// Vertical position.
    pub v: Align,
}

impl Anchor {
    /// Keeps the middle of the drawing in place; also the default.
    pub const CENTER: Anchor = Anchor {
        h: Align::Center,
        v: Align::Center,
    };
    /// Keeps the top-left corner in place, so the canvas grows or shrinks on the right and bottom.
    #[cfg(any(test, feature = "testing"))]
    pub const TOP_LEFT: Anchor = Anchor {
        h: Align::Start,
        v: Align::Start,
    };

    /// Where the old top-left cell lands in a canvas resized from `old` to `new`,
    /// both in columns and rows. Negative when that side is cut.
    pub fn offsets(self, old: (u32, u32), new: (u32, u32)) -> (i32, i32) {
        (offset(self.h, old.0, new.0), offset(self.v, old.1, new.1))
    }
}

fn offset(align: Align, old: u32, new: u32) -> i32 {
    let grow = new as i32 - old as i32;
    match align {
        Align::Start => 0,
        Align::Center => grow.div_euclid(2),
        Align::End => grow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_follow_the_anchor() {
        let at = |h, v| Anchor { h, v }.offsets((4, 3), (8, 7));
        assert_eq!(at(Align::Start, Align::Start), (0, 0));
        assert_eq!(at(Align::Center, Align::Center), (2, 2));
        assert_eq!(at(Align::End, Align::End), (4, 4));
        let cut = Anchor::CENTER.offsets((8, 7), (5, 2));
        assert_eq!(
            cut,
            (-2, -3),
            "an odd cut takes the extra cell from the start"
        );
    }
}
