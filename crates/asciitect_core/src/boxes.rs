//! ROLE: The frame a box draws in characters of its style, and the character each of its cells
//! becomes once joined with the frame lines already there.
//! INVARIANTS: Every cell of a box's outline has arms toward its neighbours on the outline and
//! nowhere else; the box's arms win in their directions, the arms already there are kept in the
//! others; a joined character the font lacks gives way to the same arms all in the box's style,
//! which is in the style's set whenever the box has at least two arms.

use crate::turn::{ARCS, Arm, arms_of, char_of_arms, turned_arms};
use crate::{Font, Turn, rect_cells};

/// The characters a box is drawn with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BoxStyle {
    /// Light lines: `┌─┐`.
    #[default]
    Single,
    /// Double lines: `╔═╗`.
    Double,
    /// Heavy lines: `┏━┓`.
    Heavy,
    /// Light lines with round corners: `╭─╮`.
    Rounded,
    /// Plain ASCII: `+-+`.
    Ascii,
}

impl BoxStyle {
    /// Every style, in the order the interface offers them.
    pub const ALL: [BoxStyle; 5] = [
        BoxStyle::Single,
        BoxStyle::Double,
        BoxStyle::Heavy,
        BoxStyle::Rounded,
        BoxStyle::Ascii,
    ];

    /// The weight of the style's lines; `None` for ASCII, which draws no frame characters.
    fn weight(self) -> Option<Arm> {
        match self {
            BoxStyle::Single | BoxStyle::Rounded => Some(Arm::Light),
            BoxStyle::Heavy => Some(Arm::Heavy),
            BoxStyle::Double => Some(Arm::Double),
            BoxStyle::Ascii => None,
        }
    }
}

/// The characters of the light style.
const SINGLE: [char; 11] = ['─', '│', '┌', '┐', '└', '┘', '├', '┤', '┬', '┴', '┼'];
/// The characters of the double style.
const DOUBLE: [char; 11] = ['═', '║', '╔', '╗', '╚', '╝', '╠', '╣', '╦', '╩', '╬'];
/// The characters of the heavy style.
const HEAVY: [char; 11] = ['━', '┃', '┏', '┓', '┗', '┛', '┣', '┫', '┳', '┻', '╋'];
/// The characters of the rounded style: the light ones and the four arcs.
const ROUNDED: [char; 15] = [
    '─', '│', '┌', '┐', '└', '┘', '├', '┤', '┬', '┴', '┼', '╭', '╮', '╯', '╰',
];
/// The characters of the ASCII style.
const ASCII: [char; 3] = ['-', '|', '+'];

/// The characters a font must have for `style` to be offered: those its boxes and their
/// junctions are drawn with. The mixed characters (`╪`, `┝`…) are not required.
pub fn style_chars(style: BoxStyle) -> &'static [char] {
    match style {
        BoxStyle::Single => &SINGLE,
        BoxStyle::Double => &DOUBLE,
        BoxStyle::Heavy => &HEAVY,
        BoxStyle::Rounded => &ROUNDED,
        BoxStyle::Ascii => &ASCII,
    }
}

/// The characters of `style` that `font` has no glyph for, in the order of `style_chars`: the
/// style is offered when there are none.
pub fn missing_chars(style: BoxStyle, font: &Font) -> Vec<char> {
    style_chars(style)
        .iter()
        .copied()
        .filter(|&ch| font.by_char(ch).is_none())
        .collect()
}

/// The directions a cell of a box has arms toward.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sides {
    pub(crate) top: bool,
    pub(crate) right: bool,
    pub(crate) bottom: bool,
    pub(crate) left: bool,
}

impl Sides {
    /// Arms to the left and the right.
    pub(crate) const HORIZONTAL: Sides = Sides {
        top: false,
        right: true,
        bottom: false,
        left: true,
    };
    /// Arms up and down.
    pub(crate) const VERTICAL: Sides = Sides {
        top: true,
        right: false,
        bottom: true,
        left: false,
    };

    /// The sides as top, right, bottom, left: the order of the arms of `turn`.
    fn to_array(self) -> [bool; 4] {
        [self.top, self.right, self.bottom, self.left]
    }

    fn from_array([top, right, bottom, left]: [bool; 4]) -> Sides {
        Sides {
            top,
            right,
            bottom,
            left,
        }
    }

    /// The arms in either.
    pub(crate) fn union(self, other: Sides) -> Sides {
        let (a, b) = (self.to_array(), other.to_array());
        Sides::from_array(std::array::from_fn(|i| a[i] || b[i]))
    }
}

/// Each cell of the outline of the box spanned by two corners, with its arms: toward its
/// neighbours on the outline, so that a corner has two at a right angle and a side two in a line.
/// A box of one row is a horizontal line from end to end, one cell included; a box of one column
/// a vertical one. The cells come in the order of `rect_cells`.
pub(crate) fn box_arms(a: (i32, i32), b: (i32, i32)) -> Vec<((i32, i32), Sides)> {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    if y0 == y1 {
        return (x0..=x1).map(|x| ((x, y0), Sides::HORIZONTAL)).collect();
    }
    if x0 == x1 {
        return (y0..=y1).map(|y| ((x0, y), Sides::VERTICAL)).collect();
    }
    rect_cells(a, b)
        .into_iter()
        .map(|(x, y)| {
            let (column, row) = (x == x0 || x == x1, y == y0 || y == y1);
            let sides = Sides {
                top: column && y != y0,
                right: row && x != x1,
                bottom: column && y != y1,
                left: row && x != x0,
            };
            ((x, y), sides)
        })
        .collect()
}

/// `sides` as they stand once their cell is turned by each of `turns` in order.
pub(crate) fn mirrored_sides(sides: Sides, turns: &[Turn]) -> Sides {
    let arms = sides
        .to_array()
        .map(|on| if on { Arm::Light } else { Arm::None });
    let turned = turns
        .iter()
        .fold(arms, |arms, &turn| turned_arms(arms, turn));
    Sides::from_array(turned.map(|arm| arm != Arm::None))
}

/// The arms of a frame character already in a cell, an arc counting as the light corner it
/// stands for; `None` for any other character.
fn frame_arms(ch: char) -> Option<[Arm; 4]> {
    arms_of(ch).or_else(|| {
        ARCS.iter()
            .find(|&&(arc, _)| arc == ch)
            .and_then(|&(_, corner)| arms_of(corner))
    })
}

/// The character a cell of a box of `style` with arms `sides` becomes over the character
/// `existing` already there (`None` for a cell without a glyph), when the font has the
/// characters `has` says it has.
///
/// A frame character there keeps its arms where the box puts none; in the box's directions the
/// box's arms win. The character with exactly those arms is written if it exists and the font has
/// it; else every arm takes the box's style. Rounded draws its corners as arcs and its junctions
/// light. ASCII joins only with `-`, `|` and `+`, crossed at a right angle into `+`; it overwrites
/// frame characters, as the frame styles overwrite `-`, `|` and `+`, letters and blocks.
/// `style` is meant to be offered by the font (see `missing_chars`).
pub(crate) fn joined(
    existing: Option<char>,
    sides: Sides,
    style: BoxStyle,
    has: impl Fn(char) -> bool,
) -> char {
    let Some(weight) = style.weight() else {
        return ascii_joined(existing, sides);
    };
    let ch = frame_joined(existing, sides, weight, &has);
    if style != BoxStyle::Rounded {
        return ch;
    }
    ARCS.iter()
        .find(|&&(arc, corner)| corner == ch && has(arc))
        .map_or(ch, |&(arc, _)| arc)
}

/// `joined` for the frame styles, whose lines are of `weight`.
fn frame_joined(
    existing: Option<char>,
    sides: Sides,
    weight: Arm,
    has: &impl Fn(char) -> bool,
) -> char {
    let before = existing.and_then(frame_arms).unwrap_or([Arm::None; 4]);
    let wanted = sides.to_array();
    let arms: [Arm; 4] = std::array::from_fn(|i| if wanted[i] { weight } else { before[i] });
    if let Some(ch) = char_of_arms(arms).filter(|&ch| has(ch)) {
        return ch;
    }
    let restyled = arms.map(|arm| if arm == Arm::None { arm } else { weight });
    let own = wanted.map(|on| if on { weight } else { Arm::None });
    // With two arms or more the restyled character always exists; the last resorts only serve
    // sides of one arm or none, which no box makes.
    char_of_arms(restyled)
        .or_else(|| char_of_arms(own))
        .unwrap_or_else(|| {
            char_of_arms([Arm::None, weight, Arm::None, weight]).expect("a horizontal line")
        })
}

/// `joined` for the ASCII style.
fn ascii_joined(existing: Option<char>, sides: Sides) -> char {
    let before = match existing {
        Some('-') => Sides::HORIZONTAL,
        Some('|') => Sides::VERTICAL,
        Some('+') => Sides::HORIZONTAL.union(Sides::VERTICAL),
        _ => Sides::default(),
    };
    let arms = sides.union(before);
    match (arms.left || arms.right, arms.top || arms.bottom) {
        (true, true) => '+',
        (false, true) => '|',
        _ => '-',
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GlyphId;
    use std::collections::BTreeMap;

    const TOP_LEFT: Sides = Sides {
        top: false,
        right: true,
        bottom: true,
        left: false,
    };

    fn every(_: char) -> bool {
        true
    }

    /// The box's cells drawn in `style` on nothing, row by row over the box.
    fn frame(a: (i32, i32), b: (i32, i32), style: BoxStyle) -> Vec<String> {
        let cells: BTreeMap<(i32, i32), Sides> = box_arms(a, b).into_iter().collect();
        let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
        let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
        (y0..=y1)
            .map(|y| {
                (x0..=x1)
                    .map(|x| {
                        cells
                            .get(&(x, y))
                            .map_or('.', |&sides| joined(None, sides, style, every))
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn arms_of_a_box() {
        assert_eq!(
            frame((0, 0), (3, 2), BoxStyle::Single),
            ["┌──┐", "│..│", "└──┘"]
        );
        let arms: BTreeMap<_, _> = box_arms((3, 2), (0, 0)).into_iter().collect();
        assert_eq!(arms.len(), 10);
        assert_eq!(arms[&(0, 0)], TOP_LEFT);
        assert_eq!(arms[&(1, 0)], Sides::HORIZONTAL);
        assert_eq!(arms[&(0, 1)], Sides::VERTICAL);
        assert!(!arms.contains_key(&(1, 1)));
        assert!(
            box_arms((0, 0), (4, 0))
                .iter()
                .all(|&(_, sides)| sides == Sides::HORIZONTAL)
        );
        assert_eq!(box_arms((0, 0), (4, 0)).len(), 5);
        assert!(
            box_arms((2, 4), (2, 0))
                .iter()
                .all(|&(_, sides)| sides == Sides::VERTICAL)
        );
        assert_eq!(box_arms((2, 4), (2, 0)).len(), 5);
        assert_eq!(box_arms((1, 1), (1, 1)), vec![((1, 1), Sides::HORIZONTAL)]);
        assert_eq!(frame((0, 0), (1, 1), BoxStyle::Double), ["╔╗", "╚╝"]);
        assert_eq!(frame((0, 0), (2, 0), BoxStyle::Heavy), ["━━━"]);
        assert_eq!(frame((0, 0), (0, 2), BoxStyle::Ascii), ["|", "|", "|"]);
    }

    #[test]
    fn joined_on_empty() {
        let corners: Vec<char> = BoxStyle::ALL
            .iter()
            .map(|&style| joined(None, TOP_LEFT, style, every))
            .collect();
        assert_eq!(corners, ['┌', '╔', '┏', '╭', '+']);
        assert_eq!(joined(Some(' '), TOP_LEFT, BoxStyle::Single, every), '┌');
    }

    #[test]
    fn t_and_cross() {
        let single = BoxStyle::Single;
        assert_eq!(joined(Some('│'), Sides::HORIZONTAL, single, every), '┼');
        assert_eq!(joined(Some('─'), TOP_LEFT, single, every), '┬');
        assert_eq!(joined(Some('┐'), TOP_LEFT, single, every), '┬');
        assert_eq!(joined(Some('┘'), TOP_LEFT, single, every), '┼');
        assert_eq!(joined(Some('│'), TOP_LEFT, single, every), '├');
    }

    #[test]
    fn mixed_if_the_font_has_it() {
        let single = BoxStyle::Single;
        assert_eq!(joined(Some('║'), Sides::HORIZONTAL, single, every), '╫');
        assert_eq!(
            joined(Some('║'), Sides::HORIZONTAL, single, |ch| ch != '╫'),
            '┼'
        );
        assert_eq!(
            joined(Some('│'), Sides::HORIZONTAL, BoxStyle::Double, every),
            '╪'
        );
    }

    #[test]
    fn heavy_over_double_falls_back() {
        assert_eq!(
            joined(Some('═'), Sides::VERTICAL, BoxStyle::Heavy, every),
            '╋'
        );
        assert_eq!(
            joined(Some('╔'), Sides::HORIZONTAL, BoxStyle::Heavy, every),
            '┳'
        );
    }

    #[test]
    fn rounded_corner_and_join() {
        let rounded = BoxStyle::Rounded;
        assert_eq!(joined(None, TOP_LEFT, rounded, every), '╭');
        assert_eq!(joined(Some('│'), TOP_LEFT, rounded, every), '├');
        let left = Sides {
            left: true,
            ..Sides::default()
        };
        assert_eq!(joined(Some('╭'), left, rounded, every), '┬');
        assert_eq!(joined(Some('╭'), Sides::HORIZONTAL, rounded, every), '┬');
        // A single box over an arc sees the light corner it stands for.
        assert_eq!(
            joined(Some('╮'), Sides::VERTICAL, BoxStyle::Single, every),
            '┤'
        );
    }

    #[test]
    fn ascii_rules() {
        let ascii = BoxStyle::Ascii;
        assert_eq!(joined(None, TOP_LEFT, ascii, every), '+');
        assert_eq!(joined(Some('-'), Sides::VERTICAL, ascii, every), '+');
        assert_eq!(joined(Some('|'), Sides::VERTICAL, ascii, every), '|');
        assert_eq!(joined(Some('-'), Sides::HORIZONTAL, ascii, every), '-');
        assert_eq!(joined(Some('+'), Sides::HORIZONTAL, ascii, every), '+');
        assert_eq!(joined(Some('┼'), Sides::HORIZONTAL, ascii, every), '-');
        assert_eq!(
            joined(Some('+'), Sides::HORIZONTAL, BoxStyle::Single, every),
            '─'
        );
        assert_eq!(
            joined(Some('|'), Sides::HORIZONTAL, BoxStyle::Single, every),
            '─'
        );
    }

    #[test]
    fn letters_are_overwritten() {
        assert_eq!(joined(Some('A'), TOP_LEFT, BoxStyle::Single, every), '┌');
        assert_eq!(joined(Some('█'), TOP_LEFT, BoxStyle::Double, every), '╔');
        assert_eq!(joined(Some('A'), TOP_LEFT, BoxStyle::Ascii, every), '+');
    }

    #[test]
    fn mirrored_sides_follow_the_turns() {
        assert_eq!(
            mirrored_sides(TOP_LEFT, &[Turn::FlipHorizontal]),
            Sides {
                top: false,
                right: false,
                bottom: true,
                left: true,
            }
        );
        assert_eq!(
            mirrored_sides(TOP_LEFT, &[Turn::FlipHorizontal, Turn::FlipVertical]),
            Sides {
                top: true,
                right: false,
                bottom: false,
                left: true,
            }
        );
        assert_eq!(
            mirrored_sides(Sides::HORIZONTAL, &[Turn::FlipVertical]),
            Sides::HORIZONTAL
        );
        assert_eq!(mirrored_sides(TOP_LEFT, &[]), TOP_LEFT);
    }

    /// The 40 rules and 8 blocks of code page 437, as `asciitect_io::builtin` lists them.
    const PC_SET: &str = "─│┌┐└┘├┤┬┴┼═║╒╓╔╕╖╗╘╙╚╛╜╝╞╟╠╡╢╣╤╥╦╧╨╩╪╫╬▀▄█▌▐░▒▓";

    #[test]
    fn missing_chars_of_a_pc_font() {
        let mut font = Font::new(1, 1).unwrap();
        for ch in PC_SET.chars().chain("-|+ A".chars()) {
            font.insert(GlyphId(ch as u32), Some(ch), vec![true])
                .unwrap();
        }
        for style in [BoxStyle::Single, BoxStyle::Double, BoxStyle::Ascii] {
            assert_eq!(missing_chars(style, &font), Vec::<char>::new(), "{style:?}");
        }
        assert_eq!(missing_chars(BoxStyle::Heavy, &font), HEAVY.to_vec());
        assert_eq!(
            missing_chars(BoxStyle::Rounded, &font),
            ['╭', '╮', '╯', '╰']
        );
    }

    #[test]
    fn every_fallback_is_in_the_style_set() {
        let existing: Vec<Option<char>> = [None, Some('A'), Some('-'), Some('|'), Some('+')]
            .into_iter()
            .chain(('\u{2500}'..='\u{257F}').map(Some))
            .collect();
        for style in BoxStyle::ALL {
            let set = style_chars(style);
            let has = |ch: char| set.contains(&ch);
            for bits in 0..16u8 {
                if bits.count_ones() < 2 {
                    continue;
                }
                let sides = Sides::from_array(std::array::from_fn(|i| bits >> i & 1 == 1));
                for &before in &existing {
                    let ch = joined(before, sides, style, has);
                    assert!(
                        set.contains(&ch),
                        "{style:?} {sides:?} over {before:?}: {ch}"
                    );
                }
            }
        }
    }
}
