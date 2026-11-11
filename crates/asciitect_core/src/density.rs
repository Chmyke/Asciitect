//! ROLE: How dark each glyph of a font draws, the ramp of a list of characters ranked by it,
//! and the ordered (Bayer) pattern that mixes two neighbouring steps of a ramp: what the
//! gradient tool and the conversion of a picture share.
//! INVARIANTS: The ink of a glyph is the number of its lit pixels, read off the font alone, so
//! a glyph edited in the font changes its rank at once. A ramp holds each character once, the
//! first time it is typed, sorted by ink with ties in the order typed; a character the font
//! lacks is never a step. The swing of a cell depends on its place in the tile of 4 by 4 cells
//! alone, from -15/32 to 15/32.

use crate::{Font, GlyphId};

/// The characters of a gradient until the person types others, from light to full.
pub const DEFAULT_RAMP: &str = " .:-=+*#%@";

/// The most characters a ramp reads: the rest of a longer list is ignored.
pub const MAX_RAMP_CHARS: usize = 64;

/// The 4 by 4 Bayer matrix, row by row from the top: the level, from 0 to 15, of each cell of a
/// tile. Cells of near levels lie far apart, so the lightest and the darkest cells of a tile
/// alternate instead of forming a gradient of their own.
const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The lit pixels of glyph `id` of `font`; 0 for a glyph the font lacks.
///
/// WHY: the pixels of the glyph itself, not of the cell it sits in: the padding of a square
/// cell is never lit, so the count is the same whatever the shape of the cells.
pub fn ink(font: &Font, id: GlyphId) -> u32 {
    font.get(id).map_or(0, |glyph| {
        glyph.bits().iter().filter(|&&lit| lit).count() as u32
    })
}

/// One character of a ramp: the glyph the font draws it with and how dark it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RampStep {
    pub ch: char,
    pub glyph: GlyphId,
    pub ink: u32,
}

/// A list of characters as a font ranks them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ramp {
    /// The characters the font has, from the least ink to the most.
    pub steps: Vec<RampStep>,
    /// The characters the font lacks, in the order typed.
    pub missing: Vec<char>,
}

/// The ramp of `chars` in `font`: its first `MAX_RAMP_CHARS` characters, each once (the first
/// time it comes), those the font has sorted by ink, a tie keeping the order typed, and those
/// it lacks set apart.
pub fn ramp(font: &Font, chars: &str) -> Ramp {
    let mut seen = Vec::new();
    let mut ramp = Ramp::default();
    for ch in chars.chars().take(MAX_RAMP_CHARS) {
        if seen.contains(&ch) {
            continue;
        }
        seen.push(ch);
        match font.by_char(ch) {
            Some(glyph) => ramp.steps.push(RampStep {
                ch,
                glyph,
                ink: ink(font, glyph),
            }),
            None => ramp.missing.push(ch),
        }
    }
    // A stable sort: a tie of ink stays in the order typed.
    ramp.steps.sort_by_key(|step| step.ink);
    ramp
}

/// The Bayer level, from 0 to 15, of cell (`x`, `y`): its place in the tile of 4 by 4 cells.
pub fn bayer(x: u32, y: u32) -> u8 {
    BAYER[(y & 3) as usize][(x & 3) as usize]
}

/// Where cell (`x`, `y`) lies in the Bayer tile, from -15/32 to 15/32, as a share of a step:
/// the levels are read at their middle, `(level + 1/2) / 16 - 1/2`, so that the 16 cells of a
/// tile are symmetric about 0 and none reaches half a step.
pub fn swing(x: u32, y: u32) -> f32 {
    let level = f32::from(bayer(x, y));
    (level + 0.5) / 16.0 - 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3 by 3 font: `#` lights 5 pixels, `.` 1, `+` 3, `o` 1 (as many as `.`).
    fn font() -> Font {
        let mut font = Font::new(3, 3).unwrap();
        let lit = |count: usize| (0..9).map(|i| i < count).collect::<Vec<bool>>();
        font.insert(GlyphId(1), Some('#'), lit(5)).unwrap();
        font.insert(GlyphId(2), Some('.'), lit(1)).unwrap();
        font.insert(GlyphId(3), Some('+'), lit(3)).unwrap();
        font.insert(GlyphId(4), Some('o'), lit(1)).unwrap();
        font
    }

    fn chars(ramp: &Ramp) -> String {
        ramp.steps.iter().map(|step| step.ch).collect()
    }

    #[test]
    fn ink_counts_the_lit_pixels() {
        let font = font();
        assert_eq!(ink(&font, GlyphId(1)), 5);
        assert_eq!(ink(&font, GlyphId(2)), 1);
        assert_eq!(ink(&font, GlyphId(99)), 0, "a glyph the font lacks");
    }

    #[test]
    fn ramp_orders_by_ink() {
        let ramp = ramp(&font(), "#.+");
        assert_eq!(chars(&ramp), ".+#");
        let inks: Vec<u32> = ramp.steps.iter().map(|step| step.ink).collect();
        assert_eq!(inks, [1, 3, 5]);
        assert_eq!(ramp.steps[2].glyph, GlyphId(1));
        assert!(ramp.missing.is_empty());
    }

    #[test]
    fn ties_keep_typed_order() {
        assert_eq!(chars(&ramp(&font(), "#o.")), "o.#");
        assert_eq!(chars(&ramp(&font(), "#.o")), ".o#");
    }

    #[test]
    fn duplicates_and_missing() {
        let ramp = ramp(&font(), "#zx.#zy.");
        assert_eq!(chars(&ramp), ".#", "each character once");
        assert_eq!(
            ramp.missing,
            ['z', 'x', 'y'],
            "in the order typed, once each"
        );
    }

    #[test]
    fn a_long_list_is_read_up_to_its_limit() {
        let list: String = std::iter::repeat_n('z', MAX_RAMP_CHARS)
            .chain(['#'])
            .collect();
        let ramp = ramp(&font(), &list);
        assert!(ramp.steps.is_empty(), "the 65th character is not read");
        assert_eq!(ramp.missing, ['z']);
    }

    #[test]
    fn an_empty_list_is_an_empty_ramp() {
        assert_eq!(ramp(&font(), ""), Ramp::default());
    }

    #[test]
    fn edited_glyph_reorders() {
        let mut font = font();
        assert_eq!(chars(&ramp(&font, "#.+")), ".+#");
        // `.` now lights every pixel: it is the darkest.
        font.bits_mut(GlyphId(2)).unwrap().fill(true);
        assert_eq!(chars(&ramp(&font, "#.+")), "+#.");
    }

    #[test]
    fn bayer_reads_the_tile() {
        assert_eq!(
            [bayer(0, 0), bayer(1, 0), bayer(0, 1), bayer(3, 3)],
            [0, 8, 12, 5]
        );
        assert_eq!(bayer(4, 4), bayer(0, 0));
        assert_eq!(bayer(7, 5), bayer(3, 1));
    }

    #[test]
    fn swing_matches_the_old_matrix() {
        // The matrix the conversion dithered with, written out.
        const OLD: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        for y in 0..8_u32 {
            for x in 0..8_u32 {
                let level = f32::from(OLD[(y % 4) as usize][(x % 4) as usize]);
                assert_eq!(swing(x, y), (level + 0.5) / 16.0 - 0.5, "({x}, {y})");
            }
        }
        assert_eq!(swing(0, 0), -15.0 / 32.0);
        assert_eq!(swing(0, 3), 15.0 / 32.0);
        // A tile is centred on 0.
        let sum: f32 = (0..16).map(|i| swing(i % 4, i / 4)).sum();
        assert_eq!(sum, 0.0);
    }
}
