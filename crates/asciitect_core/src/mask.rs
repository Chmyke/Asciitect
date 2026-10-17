//! The write rule of the channel masks: what a painting tool writes into a cell, channel by
//! channel. Pure and generic over the color type, so the real write (palette indices) and the
//! previews (screen colors) share one rule.

use crate::{Brush, Cell, ColorId, GlyphId, Ink};

/// One of the three things a cell holds, as a mask switch controls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// The glyph of the cell.
    Glyph,
    /// The color of the glyph.
    Color,
    /// The background of the cell.
    Background,
}

/// The channels a painting tool writes. Never empty: at least one channel is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mask {
    glyph: bool,
    color: bool,
    background: bool,
}

/// A cell seen through its channels, generic over the color type `C`: the glyph with its
/// color, and the background.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look<C> {
    /// The glyph and the color that tints it; `None` shows only the background.
    pub ink: Option<(GlyphId, C)>,
    /// `None` is a transparent background.
    pub bg: Option<C>,
}

impl From<Cell> for Look<ColorId> {
    fn from(cell: Cell) -> Self {
        Self {
            ink: cell.ink.map(|ink| (ink.glyph, ink.fg)),
            bg: cell.bg,
        }
    }
}

impl From<Look<ColorId>> for Cell {
    fn from(look: Look<ColorId>) -> Self {
        Self {
            ink: look.ink.map(|(glyph, fg)| Ink { glyph, fg }),
            bg: look.bg,
        }
    }
}

impl Mask {
    /// Every channel on, as at launch.
    pub const ALL: Mask = Mask {
        glyph: true,
        color: true,
        background: true,
    };

    /// The mask with these channels on; `None` when all are off, since a mask is never empty.
    pub fn new(glyph: bool, color: bool, background: bool) -> Option<Mask> {
        (glyph || color || background).then_some(Mask {
            glyph,
            color,
            background,
        })
    }

    /// Whether the channel is on.
    pub fn has(self, channel: Channel) -> bool {
        match channel {
            Channel::Glyph => self.glyph,
            Channel::Color => self.color,
            Channel::Background => self.background,
        }
    }

    /// The mask with the channel flipped; `None` when nothing would stay on.
    pub fn toggled(self, channel: Channel) -> Option<Mask> {
        let flip = |on: bool, this: Channel| on != (this == channel);
        Mask::new(
            flip(self.glyph, Channel::Glyph),
            flip(self.color, Channel::Color),
            flip(self.background, Channel::Background),
        )
    }

    /// Whether the eraser does nothing under this mask: a color cannot exist without a glyph,
    /// so Color alone has nothing to erase.
    pub fn erases_nothing(self) -> bool {
        !self.glyph && !self.background
    }

    /// What painting `brush` over `target` writes, channel by channel.
    pub fn paint<C: Copy>(self, target: Look<C>, brush: Brush<C>) -> Look<C> {
        let ink = match (self.glyph, self.color) {
            // The brush glyph and color, or no glyph at all with "No glyph".
            (true, true) => brush.glyph.map(|glyph| (glyph, brush.fg)),
            // The brush glyph keeps the color already there; a bare cell takes the brush color.
            (true, false) => brush
                .glyph
                .map(|glyph| (glyph, target.ink.map_or(brush.fg, |(_, fg)| fg))),
            // Only a glyph already there can be recolored.
            (false, true) => target.ink.map(|(glyph, _)| (glyph, brush.fg)),
            (false, false) => target.ink,
        };
        Look {
            ink,
            bg: if self.background { brush.bg } else { target.bg },
        }
    }

    /// What erasing `target` leaves: the glyph and its color go with Glyph, the background with
    /// Background; Color alone leaves the cell as it is.
    pub fn erase<C: Copy>(self, target: Look<C>) -> Look<C> {
        Look {
            ink: if self.glyph { None } else { target.ink },
            bg: if self.background { None } else { target.bg },
        }
    }

    /// Whether two cells are equal on the channels this mask has on. Two cells without a glyph
    /// are equal on Glyph and on Color; two cells without a background are equal on Background.
    pub fn same(self, a: Cell, b: Cell) -> bool {
        (!self.glyph || a.ink.map(|ink| ink.glyph) == b.ink.map(|ink| ink.glyph))
            && (!self.color || a.ink.map(|ink| ink.fg) == b.ink.map(|ink| ink.fg))
            && (!self.background || a.bg == b.bg)
    }

    /// Whether the cell `paint` writes over `target` carries the brush's glyph color, given
    /// whether the brush has a glyph.
    pub fn takes_brush_fg(self, target: Cell, brush_glyph: bool) -> bool {
        let has_ink = target.ink.is_some();
        (self.color && if self.glyph { brush_glyph } else { has_ink })
            || (self.glyph && !self.color && brush_glyph && !has_ink)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb;

    const A: GlyphId = GlyphId(1);
    const B: GlyphId = GlyphId(2);
    const RED: ColorId = ColorId(1);
    const GREEN: ColorId = ColorId(2);
    const TEAL: ColorId = ColorId(3);
    const BLUE: ColorId = ColorId(4);

    fn mask(glyph: bool, color: bool, background: bool) -> Mask {
        Mask::new(glyph, color, background).expect("a non-empty mask")
    }

    /// The seven non-empty masks.
    fn masks() -> Vec<Mask> {
        let mut all = Vec::new();
        for bits in 1..8u8 {
            all.push(mask(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0));
        }
        all
    }

    /// A glyph with its color, or none.
    type TestInk = Option<(GlyphId, ColorId)>;

    fn cell(ink: TestInk, bg: Option<ColorId>) -> Cell {
        Cell {
            ink: ink.map(|(glyph, fg)| Ink { glyph, fg }),
            bg,
        }
    }

    /// A small set of cells: no glyph or three inks, each over three backgrounds.
    fn cells() -> Vec<Cell> {
        let mut all = Vec::new();
        for ink in [None, Some((A, RED)), Some((A, GREEN)), Some((B, RED))] {
            for bg in [None, Some(TEAL), Some(BLUE)] {
                all.push(cell(ink, bg));
            }
        }
        all
    }

    /// A small set of brushes: three glyph choices, two colors, three backgrounds.
    fn brushes() -> Vec<Brush> {
        let mut all = Vec::new();
        for glyph in [Some(A), Some(B), None] {
            for fg in [RED, GREEN] {
                for bg in [None, Some(TEAL), Some(BLUE)] {
                    all.push(Brush { glyph, fg, bg });
                }
            }
        }
        all
    }

    fn paint(m: Mask, target: Cell, brush: Brush) -> Cell {
        m.paint(Look::from(target), brush).into()
    }

    #[test]
    fn the_write_rule_follows_its_truth_table() {
        // glyph, color, target has a glyph, brush has a glyph -> expected ink, written out.
        #[rustfmt::skip]
        let rows: [(bool, bool, bool, bool, TestInk); 16] = [
            (true,  true,  true,  true,  Some((B, GREEN))),
            (true,  true,  false, true,  Some((B, GREEN))),
            (true,  true,  true,  false, None),
            (true,  true,  false, false, None),
            (true,  false, true,  true,  Some((B, RED))),
            (true,  false, false, true,  Some((B, GREEN))),
            (true,  false, true,  false, None),
            (true,  false, false, false, None),
            (false, true,  true,  true,  Some((A, GREEN))),
            (false, true,  true,  false, Some((A, GREEN))),
            (false, true,  false, true,  None),
            (false, true,  false, false, None),
            (false, false, true,  true,  Some((A, RED))),
            (false, false, true,  false, Some((A, RED))),
            (false, false, false, true,  None),
            (false, false, false, false, None),
        ];
        let mut checked = 0;
        for (glyph, color, target_has, brush_has, expected_ink) in rows {
            for background in [false, true] {
                let Some(m) = Mask::new(glyph, color, background) else {
                    continue;
                };
                for brush_bg in [Some(BLUE), None] {
                    let target = cell(target_has.then_some((A, RED)), Some(TEAL));
                    let brush = Brush {
                        glyph: brush_has.then_some(B),
                        fg: GREEN,
                        bg: brush_bg,
                    };
                    let expected =
                        cell(expected_ink, if background { brush_bg } else { Some(TEAL) });
                    assert_eq!(
                        paint(m, target, brush),
                        expected,
                        "glyph {glyph} color {color} background {background}, target glyph \
                         {target_has}, brush glyph {brush_has}, brush bg {brush_bg:?}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 56);
    }

    #[test]
    fn the_eraser_rule_clears_only_the_masked_channels() {
        let target = Look::from(cell(Some((A, RED)), Some(TEAL)));
        for m in masks() {
            let erased: Cell = m.erase(target).into();
            let ink = if m.has(Channel::Glyph) {
                None
            } else {
                Some((A, RED))
            };
            let bg = if m.has(Channel::Background) {
                None
            } else {
                Some(TEAL)
            };
            assert_eq!(erased, cell(ink, bg), "{m:?}");
        }
        let color_alone = mask(false, true, false);
        assert_eq!(color_alone.erase(target), target);
    }

    #[test]
    fn painting_twice_changes_nothing_more() {
        for m in masks() {
            for target in cells() {
                for brush in brushes() {
                    let once = m.paint(Look::from(target), brush);
                    assert_eq!(m.paint(once, brush), once, "{m:?} {target:?} {brush:?}");
                }
            }
        }
    }

    #[test]
    fn same_compares_only_the_masked_channels() {
        for a in cells() {
            for b in cells() {
                assert_eq!(Mask::ALL.same(a, b), a == b, "{a:?} {b:?}");
            }
        }
        let glyph = mask(true, false, false);
        let color = mask(false, true, false);
        let background = mask(false, false, true);

        let teal_a = cell(Some((A, RED)), Some(TEAL));
        assert!(glyph.same(teal_a, cell(Some((A, GREEN)), None)));
        assert!(!glyph.same(teal_a, cell(Some((B, RED)), Some(TEAL))));
        assert!(!glyph.same(teal_a, cell(None, Some(TEAL))));

        assert!(color.same(cell(None, Some(TEAL)), cell(None, Some(BLUE))));
        assert!(color.same(cell(Some((A, RED)), None), cell(Some((B, RED)), None)));
        assert!(!color.same(cell(Some((A, RED)), None), cell(None, None)));

        assert!(background.same(cell(Some((A, RED)), None), cell(None, None)));
        assert!(!background.same(cell(None, Some(TEAL)), cell(None, Some(BLUE))));
    }

    #[test]
    fn an_unchanged_cell_means_every_same_cell_is_unchanged() {
        for m in masks() {
            for t1 in cells() {
                for t2 in cells() {
                    if !m.same(t1, t2) {
                        continue;
                    }
                    for brush in brushes() {
                        assert_eq!(
                            paint(m, t1, brush) == t1,
                            paint(m, t2, brush) == t2,
                            "{m:?} {t1:?} {t2:?} {brush:?}"
                        );
                    }
                    for brush_glyph in [false, true] {
                        assert_eq!(
                            m.takes_brush_fg(t1, brush_glyph),
                            m.takes_brush_fg(t2, brush_glyph),
                            "{m:?} {t1:?} {t2:?} {brush_glyph}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn takes_brush_fg_says_when_the_brush_color_is_written() {
        for m in masks() {
            for target in cells() {
                for brush in brushes() {
                    let result_fg = paint(m, target, brush).ink.map(|ink| ink.fg);
                    let says = m.takes_brush_fg(target, brush.glyph.is_some());
                    if says {
                        assert_eq!(result_fg, Some(brush.fg), "{m:?} {target:?} {brush:?}");
                    } else if target.ink.is_some_and(|ink| ink.fg != brush.fg) {
                        assert_ne!(result_fg, Some(brush.fg), "{m:?} {target:?} {brush:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_mask_is_never_empty() {
        assert_eq!(Mask::new(false, false, false), None);
        assert_eq!(mask(false, true, false).toggled(Channel::Color), None);
        let without_glyph = Mask::ALL
            .toggled(Channel::Glyph)
            .expect("two channels stay");
        assert!(!without_glyph.has(Channel::Glyph));
        assert!(without_glyph.has(Channel::Color) && without_glyph.has(Channel::Background));
        for m in masks() {
            let alone_color = m == mask(false, true, false);
            assert_eq!(m.erases_nothing(), alone_color, "{m:?}");
        }
    }

    #[test]
    fn the_rule_works_on_screen_colors() {
        let red = Rgb::new(255, 0, 0);
        let green = Rgb::new(0, 255, 0);
        let teal = Rgb::new(0, 128, 128);
        let blue = Rgb::new(0, 0, 255);
        let target = Look {
            ink: Some((A, red)),
            bg: Some(teal),
        };
        let brush = Brush {
            glyph: Some(B),
            fg: green,
            bg: Some(blue),
        };
        let color_alone = mask(false, true, false);
        assert_eq!(
            color_alone.paint(target, brush),
            Look {
                ink: Some((A, green)),
                bg: Some(teal),
            }
        );
        let glyph_and_background = mask(true, false, true);
        assert_eq!(
            glyph_and_background.paint(target, brush),
            Look {
                ink: Some((B, red)),
                bg: Some(blue),
            }
        );
    }
}
