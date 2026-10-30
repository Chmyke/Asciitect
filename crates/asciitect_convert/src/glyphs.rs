//! ROLE: The glyphs of a font as the masks of the cells they fill, at the cell pitch of a
//! drawing: lit pixels as bits, the amount of ink, the share of each quarter that is lit.
//! INVARIANTS: A mask is the cell the render draws, not the bare glyph: in a square cell the
//! padding is unlit, by `CellGeometry::glyph_pixel`, the very function of the render. A mask is
//! `cell_w * cell_h` bits, row by row, pixel `y * cell_w + x` in bit `i % 64` of word `i / 64`
//! (least significant first); the bits past the last pixel are 0. The table lists every glyph of
//! the font in the order of the font, and never changes after it is built.

use asciitect_core::{CellGeometry, CellShape, Font, GlyphId, density};

/// The block glyphs: the full block, the half blocks and the quadrants.
pub const BLOCK_CHARS: &str = "█▀▄▌▐▖▗▘▙▚▛▜▝▞▟";

/// What the table knows of a glyph besides its mask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlyphInfo {
    /// The glyph in the font.
    pub id: GlyphId,
    /// The character the glyph stands for, when it has one.
    pub ch: Option<char>,
    /// Lit pixels in the cell.
    pub ink: u32,
}

/// The masks of all the glyphs of a font in a cell of a given shape.
pub(crate) struct GlyphTable {
    cell_w: u32,
    cell_h: u32,
    /// Words in a mask.
    words: usize,
    infos: Vec<GlyphInfo>,
    /// The masks, `words` each, one after the other in the order of `infos`.
    masks: Vec<u64>,
    /// Per glyph, the share of each quarter that is lit.
    covers: Vec<[f32; 4]>,
    /// Per glyph, whether it stands for one of the `BLOCK_CHARS`.
    blocks: Vec<bool>,
}

impl GlyphTable {
    /// The table of every glyph of `font`, in the order of the font, in cells of `shape`.
    ///
    /// WHY: every cell pixel goes through `CellGeometry::glyph_pixel` rather than the table
    /// copying the glyph box to where it should be: the mask is then the render's, by the
    /// render's own function, and a change in how a square cell is padded changes both at once.
    pub fn new(font: &Font, shape: CellShape) -> Self {
        let geometry = CellGeometry::of(font, shape);
        let (cell_w, cell_h) = (geometry.cell_w, geometry.cell_h);
        // The cell is at most `MAX_CELL_SIZE` on a side, so these are small.
        let pixels = cell_w as usize * cell_h as usize;
        let words = pixels.div_ceil(64);
        let quarter_pixels = quarter_pixels(cell_w, cell_h);
        let glyphs = font.glyphs();

        let mut infos = Vec::with_capacity(glyphs.len());
        let mut masks = vec![0_u64; glyphs.len() * words];
        let mut covers = Vec::with_capacity(glyphs.len());
        let mut blocks = Vec::with_capacity(glyphs.len());
        // A cell has at least one pixel, so `words` is at least 1 and the chunks are not empty.
        for (glyph, mask) in glyphs.iter().zip(masks.chunks_exact_mut(words)) {
            let mut lit_in_quarter = [0_u32; 4];
            for y in 0..cell_h {
                for x in 0..cell_w {
                    let Some((glyph_x, glyph_y)) = geometry.glyph_pixel(x, y) else {
                        continue;
                    };
                    // The same index the render reads.
                    if !glyph.bits()[(glyph_y * geometry.glyph_w + glyph_x) as usize] {
                        continue;
                    }
                    let bit = (y * cell_w + x) as usize;
                    mask[bit / 64] |= 1 << (bit % 64);
                    lit_in_quarter[quarter_of(cell_w, cell_h, x, y)] += 1;
                }
            }
            infos.push(GlyphInfo {
                id: glyph.id(),
                ch: glyph.ch(),
                // The measure the gradient tool ranks by: the padding of a square cell is
                // unlit, so the lit pixels of the cell are those of the glyph.
                ink: density::ink(font, glyph.id()),
            });
            covers.push(std::array::from_fn(|quarter| {
                // An empty quarter (a cell one pixel wide or high) covers nothing.
                match quarter_pixels[quarter] {
                    0 => 0.0,
                    total => lit_in_quarter[quarter] as f32 / total as f32,
                }
            }));
            blocks.push(glyph.ch().is_some_and(|ch| BLOCK_CHARS.contains(ch)));
        }
        Self {
            cell_w,
            cell_h,
            words,
            infos,
            masks,
            covers,
            blocks,
        }
    }

    /// The size of a cell, in pixels.
    pub fn cell_size(&self) -> (u32, u32) {
        (self.cell_w, self.cell_h)
    }

    /// The glyphs, in the order of the font.
    pub fn infos(&self) -> &[GlyphInfo] {
        &self.infos
    }

    /// The mask of glyph `index` in `infos`: the cell, row by row, one bit a pixel (pixel
    /// `y * cell_w + x` is bit `i % 64` of word `i / 64`), lit pixels set.
    pub fn bits(&self, index: usize) -> &[u64] {
        &self.masks[index * self.words..][..self.words]
    }

    /// The share of each quarter of the cell that glyph `index` lights: top left, top right,
    /// bottom left, bottom right.
    pub fn quarter_cover(&self, index: usize) -> [f32; 4] {
        self.covers[index]
    }

    /// The number of pixels in each quarter, in the order of `quarter_cover`. The quarters split
    /// the columns at `cell_w / 2` and the rows at `cell_h / 2`, rounded down, so the right and
    /// bottom ones are the larger when a side is odd, and a side of one pixel leaves the left or
    /// top ones empty.
    #[cfg(test)]
    pub fn quarter_pixels(&self) -> [u32; 4] {
        quarter_pixels(self.cell_w, self.cell_h)
    }

    /// Whether glyph `index` stands for one of the `BLOCK_CHARS`.
    pub fn is_block(&self, index: usize) -> bool {
        self.blocks[index]
    }

    /// Whether glyph `index` can be a candidate of the Shape ranking: its mask is neither empty
    /// nor full in the cell, for then it draws the very pixels of a flat.
    pub fn is_usable(&self, index: usize) -> bool {
        let ink = self.infos[index].ink;
        ink != 0 && ink != self.cell_w * self.cell_h
    }

    /// Of the glyphs at `places`, the lowest-placed one of each distinct mask, in place order.
    ///
    /// WHY: a font holds many glyphs that draw the same cell (the Latin A and the Greek Alpha,
    /// the many spaces); each would take one of the few candidate slots of a cell and leave
    /// the selection nothing to choose among. The lowest place is kept so that the answer does
    /// not depend on the order of `places`; a list built after the glyphs a user forbade are
    /// taken out lets the next glyph of the same mask step in.
    pub fn distinct(&self, places: impl IntoIterator<Item = usize>) -> Vec<usize> {
        let mut places: Vec<usize> = places.into_iter().collect();
        // Glyphs of one mask end up side by side, the lowest place first; the first of each run
        // stays.
        places.sort_unstable_by(|&a, &b| self.bits(a).cmp(self.bits(b)).then(a.cmp(&b)));
        places.dedup_by(|&mut later, &mut earlier| self.bits(later) == self.bits(earlier));
        places.sort_unstable();
        places
    }

    /// The glyphs of `allowed` that can be candidates (`is_usable`), one for each distinct mask.
    pub fn usable_distinct(&self, allowed: &[usize]) -> Vec<usize> {
        self.distinct(
            allowed
                .iter()
                .copied()
                .filter(|&index| self.is_usable(index)),
        )
    }

    /// The block glyphs among `allowed` that can be candidates, one for each distinct mask.
    pub fn block_distinct(&self, allowed: &[usize]) -> Vec<usize> {
        self.distinct(
            allowed
                .iter()
                .copied()
                .filter(|&index| self.is_block(index) && self.is_usable(index)),
        )
    }

    /// Whether the font has a block glyph that can be a candidate: without one, the Blocks
    /// method has nothing to draw with.
    pub fn has_blocks(&self) -> bool {
        (0..self.infos.len()).any(|index| self.is_block(index) && self.is_usable(index))
    }
}

/// At most `count` glyphs of `font` that look most like glyph `of` in cells of `shape`, the
/// nearest first: those whose masks differ from its mask in the fewest pixels, a tie going to
/// the one placed first in the font. `None` stands for the flat, whose mask is empty. Only the
/// glyphs `permitted` says yes to are taken; never `of` itself, nor a glyph that draws the very
/// cell `of` draws, and of several glyphs that draw one cell only the first in the font.
///
/// WHY: what the quick replacement offers besides the ranking (spec 5.4, "les 8 glyphes les
/// plus ressemblants"): the ranking of a smooth area keeps few glyphs, since a glyph whose best
/// colours are one colour draws a flat. Read on the masks at the drawing's pitch, as the cells
/// show them, and only through integers, so the answer is the same everywhere.
pub fn nearest_shapes(
    font: &Font,
    shape: CellShape,
    of: Option<GlyphId>,
    count: usize,
    permitted: impl Fn(GlyphId) -> bool,
) -> Vec<GlyphId> {
    Shapes::new(font, shape).nearest(of, count, permitted)
}

/// The masks of the glyphs of a font at a drawing's pitch, made once for many `nearest` calls.
///
/// WHY: making them reads every pixel of every glyph, up to 65 536 glyphs of 64 by 64 pixels;
/// the font of an open workshop never changes, so each pick of a shade need not do it again.
pub struct Shapes(GlyphTable);

impl Shapes {
    /// The masks of every glyph of `font` in cells of `shape`.
    pub fn new(font: &Font, shape: CellShape) -> Self {
        Self(GlyphTable::new(font, shape))
    }

    /// `nearest_shapes` of the font these masks were made of.
    pub fn nearest(
        &self,
        of: Option<GlyphId>,
        count: usize,
        permitted: impl Fn(GlyphId) -> bool,
    ) -> Vec<GlyphId> {
        nearest_in(&self.0, of, count, permitted)
    }
}

/// `nearest_shapes` read on the masks of `table`.
fn nearest_in(
    table: &GlyphTable,
    of: Option<GlyphId>,
    count: usize,
    permitted: impl Fn(GlyphId) -> bool,
) -> Vec<GlyphId> {
    let infos = table.infos();
    let (cell_w, cell_h) = table.cell_size();
    let target: Vec<u64> = match of.and_then(|id| infos.iter().position(|info| info.id == id)) {
        Some(at) => table.bits(at).to_vec(),
        None => vec![0; (cell_w as usize * cell_h as usize).div_ceil(64)],
    };
    let places = table.distinct((0..infos.len()).filter(|&index| {
        let id = infos[index].id;
        Some(id) != of && permitted(id) && table.bits(index) != target.as_slice()
    }));
    let mut scored: Vec<(u32, usize)> = places
        .into_iter()
        .map(|index| {
            let differ = table
                .bits(index)
                .iter()
                .zip(&target)
                .map(|(a, b)| (a ^ b).count_ones())
                .sum();
            (differ, index)
        })
        .collect();
    scored.sort_unstable();
    scored
        .into_iter()
        .take(count)
        .map(|(_, index)| infos[index].id)
        .collect()
}

/// The quarter of a cell of `cell_w` by `cell_h` that pixel (`x`, `y`) is in, in the order
/// top left, top right, bottom left, bottom right.
pub(crate) fn quarter_of(cell_w: u32, cell_h: u32, x: u32, y: u32) -> usize {
    2 * usize::from(y >= cell_h / 2) + usize::from(x >= cell_w / 2)
}

/// The pixels in each quarter of a cell, in the order of `quarter_of`.
pub(crate) fn quarter_pixels(cell_w: u32, cell_h: u32) -> [u32; 4] {
    let (left, top) = (cell_w / 2, cell_h / 2);
    let (right, bottom) = (cell_w - left, cell_h - top);
    [left * top, right * top, left * bottom, right * bottom]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pixels of a glyph `width` by `height` that `lit` says are lit.
    fn shape(width: usize, height: usize, lit: impl Fn(usize, usize) -> bool) -> Vec<bool> {
        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| lit(x, y))
            .collect()
    }

    /// A font whose cells are `width` by `height` and whose glyphs are `glyphs`, in order,
    /// with the ids 0, 1, 2...
    fn font(width: u32, height: u32, glyphs: Vec<(Option<char>, Vec<bool>)>) -> Font {
        let mut font = Font::new(width, height).unwrap();
        for (ch, bits) in glyphs {
            font.push(ch, bits).unwrap();
        }
        font
    }

    /// Whether the mask of glyph `index` lights pixel (`x`, `y`) of the cell.
    fn lit(table: &GlyphTable, index: usize, x: u32, y: u32) -> bool {
        let (cell_w, cell_h) = table.cell_size();
        assert!(x < cell_w && y < cell_h, "pixel ({x}, {y}) is off the cell");
        let i = (y * cell_w + x) as usize;
        (table.bits(index)[i / 64] >> (i % 64)) & 1 == 1
    }

    #[test]
    fn a_native_mask_is_the_glyph() {
        // Ids that neither start at 0 nor rise: the table follows the font, not the ids.
        let mut small = Font::new(3, 2).unwrap();
        small
            .insert(
                GlyphId(91),
                Some('x'),
                vec![true, false, true, false, true, false],
            )
            .unwrap();
        small.insert(GlyphId(4), None, vec![false; 6]).unwrap();
        small.insert(GlyphId(70), Some('y'), vec![true; 6]).unwrap();
        let table = GlyphTable::new(&small, CellShape::Native);
        assert_eq!(table.cell_size(), (3, 2));
        assert_eq!(
            table.infos(),
            &[
                GlyphInfo {
                    id: GlyphId(91),
                    ch: Some('x'),
                    ink: 3
                },
                GlyphInfo {
                    id: GlyphId(4),
                    ch: None,
                    ink: 0
                },
                GlyphInfo {
                    id: GlyphId(70),
                    ch: Some('y'),
                    ink: 6
                },
            ]
        );
        // Pixel i of the cell is bit i: pixels 0, 2 and 4 are lit.
        assert_eq!(table.bits(0), &[0b01_0101]);
        assert_eq!(table.bits(1), &[0]);
        assert_eq!(table.bits(2), &[0b11_1111]);

        // A cell of several words: every pixel of the mask is the pixel of the glyph.
        let slash = shape(8, 16, |x, y| x == y / 2 || (x + y) % 11 == 0);
        let wide = font(
            8,
            16,
            vec![(Some('/'), slash.clone()), (None, vec![true; 128])],
        );
        let table = GlyphTable::new(&wide, CellShape::Native);
        assert_eq!(table.bits(0).len(), 2);
        for y in 0..16 {
            for x in 0..8 {
                assert_eq!(
                    lit(&table, 0, x, y),
                    slash[(y * 8 + x) as usize],
                    "({x}, {y})"
                );
            }
        }
        assert_eq!(
            table.infos()[0].ink,
            slash.iter().filter(|&&p| p).count() as u32
        );
        assert_eq!(table.infos()[1].ink, 128);

        // The bits past the last pixel stay off: 7 by 16 is 112 pixels of 128 bits.
        let odd = font(7, 16, vec![(None, vec![true; 112])]);
        let table = GlyphTable::new(&odd, CellShape::Native);
        assert_eq!(table.bits(0), &[u64::MAX, (1_u64 << 48) - 1]);
    }

    #[test]
    fn a_square_mask_is_padded_like_the_render() {
        let patterned = shape(7, 16, |x, y| x == 0 || y == 15 || (x * y) % 5 == 1);
        let font = font(
            7,
            16,
            vec![
                (Some('#'), vec![true; 7 * 16]),
                (Some('p'), patterned.clone()),
            ],
        );
        let table = GlyphTable::new(&font, CellShape::Square);
        assert_eq!(table.cell_size(), (16, 16));
        assert_eq!(table.bits(0).len(), 4);

        // A full glyph lights columns 4 to 10 of the 16: 0 to 3 and 11 to 15 are the padding.
        for y in 0..16 {
            for x in 0..16 {
                assert_eq!(lit(&table, 0, x, y), (4..11).contains(&x), "({x}, {y})");
            }
        }
        assert_eq!(table.infos()[0].ink, 7 * 16, "the padding is not ink");

        // Any glyph: pixel for pixel what the render shows, by the geometry of the render.
        let geometry = CellGeometry::of(&font, CellShape::Square);
        let id = table.infos()[1].id;
        let mut count = 0;
        for y in 0..16 {
            for x in 0..16 {
                let expected = geometry
                    .glyph_pixel(x, y)
                    .is_some_and(|(glyph_x, glyph_y)| font.pixel(id, glyph_x, glyph_y));
                assert_eq!(lit(&table, 1, x, y), expected, "({x}, {y})");
                count += u32::from(expected);
            }
        }
        assert_eq!(table.infos()[1].ink, count);
        assert_eq!(
            count,
            patterned.iter().filter(|&&p| p).count() as u32,
            "the whole glyph is shown once"
        );
    }

    #[test]
    fn quarters_cover_what_they_hold() {
        let glyphs = vec![
            (Some('▀'), shape(8, 16, |_, y| y < 8)),
            (Some('▄'), shape(8, 16, |_, y| y >= 8)),
            (Some('▌'), shape(8, 16, |x, _| x < 4)),
            (Some('▐'), shape(8, 16, |x, _| x >= 4)),
            (Some('█'), vec![true; 128]),
            (Some(' '), vec![false; 128]),
            // The top-left quarter is lit on its left half, nothing else is.
            (Some('l'), shape(8, 16, |x, y| x < 2 && y < 8)),
        ];
        let table = GlyphTable::new(&font(8, 16, glyphs), CellShape::Native);
        assert_eq!(table.quarter_pixels(), [32; 4]);
        let wanted = [
            [1.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 1.0],
            [1.0, 0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0, 1.0],
            [1.0; 4],
            [0.0; 4],
            [0.5, 0.0, 0.0, 0.0],
        ];
        for (index, want) in wanted.into_iter().enumerate() {
            assert_eq!(table.quarter_cover(index), want, "glyph {index}");
        }

        // In a square cell the quarters are those of the whole cell, padding included.
        let square = GlyphTable::new(
            &font(8, 16, vec![(Some('▀'), shape(8, 16, |_, y| y < 8))]),
            CellShape::Square,
        );
        assert_eq!(square.quarter_pixels(), [64; 4]);
        assert_eq!(square.quarter_cover(0), [0.5, 0.5, 0.0, 0.0]);
    }

    #[test]
    fn quarters_of_an_odd_cell_split_at_the_half_rounded_down() {
        // 7 by 5: columns 0..3 and 3..7, rows 0..2 and 2..5.
        let odd = font(7, 5, vec![(None, vec![true; 35]), (None, vec![false; 35])]);
        let table = GlyphTable::new(&odd, CellShape::Native);
        assert_eq!(table.quarter_pixels(), [6, 8, 9, 12]);
        assert_eq!(table.quarter_cover(0), [1.0; 4]);
        assert_eq!(table.quarter_cover(1), [0.0; 4]);
        assert_eq!(table.quarter_pixels().iter().sum::<u32>(), 35);

        // A one-pixel cell has three empty quarters: they cover nothing, not NaN.
        let dot = font(1, 1, vec![(None, vec![true]), (None, vec![false])]);
        let table = GlyphTable::new(&dot, CellShape::Native);
        assert_eq!(table.quarter_pixels(), [0, 0, 0, 1]);
        assert_eq!(table.quarter_cover(0), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(table.quarter_cover(1), [0.0; 4]);
    }

    #[test]
    fn block_glyphs_are_found_by_their_character() {
        assert_eq!(BLOCK_CHARS.chars().count(), 15);
        let mut glyphs: Vec<(Option<char>, Vec<bool>)> = ['A', 'a', ' ', '░', '■', '/']
            .into_iter()
            .map(|ch| (Some(ch), vec![true; 4]))
            .collect();
        glyphs.push((None, vec![true; 4]));
        let others = glyphs.len();
        glyphs.extend(BLOCK_CHARS.chars().map(|ch| (Some(ch), vec![true; 4])));
        let table = GlyphTable::new(&font(2, 2, glyphs), CellShape::Native);
        assert_eq!(table.infos().len(), others + 15);
        for index in 0..others {
            assert!(!table.is_block(index), "glyph {index} is not a block");
        }
        for index in others..others + 15 {
            assert!(table.is_block(index), "glyph {index} is a block");
        }
    }

    #[test]
    fn the_blocks_of_the_default_font_are_found() {
        let font = asciitect_io::default_font();
        let table = GlyphTable::new(&font, CellShape::Native);
        assert_eq!(table.infos().len(), font.glyphs().len());
        let blocks: Vec<char> = table
            .infos()
            .iter()
            .enumerate()
            .filter(|&(index, _)| table.is_block(index))
            .filter_map(|(_, info)| info.ch)
            .collect();
        for ch in ['█', '▀', '▄', '▌', '▐'] {
            assert!(blocks.contains(&ch), "the default font has {ch}");
        }
        assert!(blocks.iter().all(|&ch| BLOCK_CHARS.contains(ch)));
    }

    #[test]
    fn glyphs_that_draw_the_same_cell_take_one_place_the_lowest() {
        let diagonal = shape(4, 4, |x, y| x == y);
        let column = shape(4, 4, |x, _| x == 1);
        let empty = vec![false; 16];
        let table = GlyphTable::new(
            &font(
                4,
                4,
                vec![
                    (Some('A'), diagonal.clone()),
                    (Some('x'), column.clone()),
                    // A Greek Alpha drawn like the A.
                    (Some('Α'), diagonal.clone()),
                    (Some(' '), empty.clone()),
                    (None, empty),
                    (Some('Λ'), diagonal),
                    (Some('|'), column),
                    (Some('█'), vec![true; 16]),
                ],
            ),
            CellShape::Native,
        );
        let all: Vec<usize> = (0..8).collect();
        assert_eq!(table.distinct(0..8), vec![0, 1, 3, 7]);
        // The order the places come in changes nothing; a place listed twice counts once.
        assert_eq!(
            table.distinct([7, 6, 5, 4, 3, 2, 1, 0, 0, 5]),
            vec![0, 1, 3, 7]
        );
        // With the lowest of a mask left out, the next one of that mask steps in.
        assert_eq!(table.distinct([2, 5, 6, 1]), vec![1, 2]);
        assert_eq!(table.distinct([1, 1, 6]), vec![1]);
        assert!(table.distinct([]).is_empty());
        // Of the usable ones: the empty and the full glyph are not among them.
        assert_eq!(table.usable_distinct(&all), vec![0, 1]);
        assert_eq!(table.usable_distinct(&[5, 2, 4, 7]), vec![2]);
        assert!(table.usable_distinct(&[]).is_empty());
    }

    #[test]
    fn a_wide_mask_is_told_from_another_by_every_word() {
        // Two masks of 8 by 16 that differ only in their last pixel, in the second word.
        let base = shape(8, 16, |x, y| (x + y) % 3 == 0);
        let mut last = base.clone();
        last[8 * 16 - 1] = !last[8 * 16 - 1];
        let table = GlyphTable::new(
            &font(
                8,
                16,
                vec![(None, base.clone()), (None, last), (None, base)],
            ),
            CellShape::Native,
        );
        assert_eq!(table.distinct(0..3), vec![0, 1]);
    }

    #[test]
    fn the_distinct_glyphs_of_the_default_font_are_the_lowest_of_each_mask() {
        let font = asciitect_io::default_font();
        let table = GlyphTable::new(&font, CellShape::Native);
        let all: Vec<usize> = (0..table.infos().len()).collect();
        let usable: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&i| table.is_usable(i))
            .collect();
        let distinct = table.usable_distinct(&all);
        // The same by a plain quadratic search.
        let wanted: Vec<usize> = usable
            .iter()
            .copied()
            .filter(|&i| {
                usable
                    .iter()
                    .all(|&j| j >= i || table.bits(j) != table.bits(i))
            })
            .collect();
        assert_eq!(distinct, wanted);
        assert!(
            distinct.len() < usable.len(),
            "a real font draws some glyphs alike"
        );
        assert!(distinct.windows(2).all(|pair| pair[0] < pair[1]));
        // The same, for the blocks.
        let blocks = table.block_distinct(&all);
        assert!(!blocks.is_empty() && blocks.len() <= BLOCK_CHARS.chars().count());
        assert!(
            blocks
                .iter()
                .all(|&i| table.is_block(i) && table.is_usable(i))
        );
        assert!(table.has_blocks());
    }

    #[test]
    fn the_ink_of_the_table_is_the_lit_pixels_of_the_cell_on_every_font() {
        // The ink comes from the core, the masks from the cell: both count the same pixels.
        for builtin in asciitect_io::builtin_fonts() {
            for shape in [CellShape::Native, CellShape::Square] {
                let table = GlyphTable::new(&builtin.font, shape);
                for (index, info) in table.infos().iter().enumerate() {
                    let lit: u32 = table.bits(index).iter().map(|word| word.count_ones()).sum();
                    assert_eq!(info.ink, lit, "{} {shape:?} {:?}", builtin.name, info.ch);
                }
            }
        }
    }

    #[test]
    fn default_ramp_on_the_default_font() {
        // Measured on Font8x8 on 2026-10-30: the order the gradient tool draws the default list
        // in, from light to full. `-` lights fewer pixels than `:`, `%` fewer than `*`, and `@`
        // fewer than `#`: the font, not the list, decides.
        let font = asciitect_io::default_font();
        let ramp = density::ramp(&font, density::DEFAULT_RAMP);
        let order: String = ramp.steps.iter().map(|step| step.ch).collect();
        let inks: Vec<u32> = ramp.steps.iter().map(|step| step.ink).collect();
        assert_eq!(order, " .-:=+%*@#");
        assert_eq!(inks, [0, 4, 6, 8, 12, 14, 20, 24, 33, 34]);
        assert!(ramp.missing.is_empty());
    }

    #[test]
    fn blocks_are_counted_among_themselves_and_need_a_usable_one() {
        let top = shape(2, 2, |_, y| y == 0);
        let left = shape(2, 2, |x, _| x == 0);
        let table = GlyphTable::new(
            &font(
                2,
                2,
                vec![
                    // Not a block, and drawn like the block after it.
                    (Some('a'), top.clone()),
                    (Some('▀'), top.clone()),
                    (Some('▀'), top),
                    (Some('▌'), left),
                    // The full block is a block that cannot be a candidate.
                    (Some('█'), vec![true; 4]),
                ],
            ),
            CellShape::Native,
        );
        let all: Vec<usize> = (0..5).collect();
        // The 'a' does not hide the block drawn like it: only blocks are compared with blocks.
        assert_eq!(table.block_distinct(&all), vec![1, 3]);
        assert_eq!(table.usable_distinct(&all), vec![0, 3]);
        assert_eq!(table.block_distinct(&[2, 4, 0]), vec![2]);
        assert!(table.has_blocks());

        let only_full = GlyphTable::new(
            &font(2, 2, vec![(Some('█'), vec![true; 4])]),
            CellShape::Native,
        );
        assert!(!only_full.has_blocks(), "nothing to draw with");
        assert!(only_full.block_distinct(&[0]).is_empty());
        let none = GlyphTable::new(
            &font(2, 2, vec![(Some('x'), vec![true, false, false, false])]),
            CellShape::Native,
        );
        assert!(!none.has_blocks());
        assert!(!GlyphTable::new(&Font::new(2, 2).unwrap(), CellShape::Native).has_blocks());
    }

    #[test]
    fn the_nearest_shapes_differ_in_the_fewest_pixels() {
        // 4 by 4: a column, the column with one pixel more, the same column twice more under
        // other characters, a diagonal, an empty glyph and a full one.
        let column = shape(4, 4, |x, _| x == 1);
        let mut thicker = column.clone();
        thicker[0] = true;
        let font = font(
            4,
            4,
            vec![
                (Some('|'), column.clone()),
                (Some('a'), shape(4, 4, |x, y| x == y)),
                (Some('l'), thicker),
                (Some('I'), column.clone()),
                (Some(' '), vec![false; 16]),
                (Some('#'), vec![true; 16]),
                (Some('!'), shape(4, 4, |x, y| x == 1 && y < 2)),
            ],
        );
        let id = |ch: char| {
            font.glyphs()
                .iter()
                .find(|glyph| glyph.ch() == Some(ch))
                .unwrap()
                .id()
        };
        let all = |_: GlyphId| true;
        let near = nearest_shapes(&font, CellShape::Native, Some(id('|')), 10, all);
        // 'l' differs by 1, '!' by 2, ' ' by 4, 'a' by 6, '#' by 12; 'I' draws the same cell.
        assert_eq!(near, ['l', '!', ' ', 'a', '#'].map(id));
        assert_eq!(
            nearest_shapes(&font, CellShape::Native, Some(id('|')), 2, all),
            ['l', '!'].map(id)
        );
        // A glyph not permitted is left out, and the next steps in.
        let no_l = |glyph: GlyphId| glyph != id('l');
        assert_eq!(
            nearest_shapes(&font, CellShape::Native, Some(id('|')), 2, no_l),
            ['!', ' '].map(id)
        );
        // The flat is the empty mask: the space draws it, the fewest lit pixels come next.
        assert_eq!(
            nearest_shapes(&font, CellShape::Native, None, 3, all),
            ['!', '|', 'a'].map(id)
        );
        // A tie goes to the glyph placed first: '|' and 'I' are one cell, 'I' is never offered.
        let from_bang = nearest_shapes(&font, CellShape::Native, Some(id('!')), 3, all);
        assert_eq!(from_bang, ['|', ' ', 'l'].map(id));
        // The same answer each time, at either pitch.
        assert_eq!(
            nearest_shapes(&font, CellShape::Square, Some(id('|')), 10, all),
            near
        );
    }

    #[test]
    fn an_empty_font_gives_an_empty_table() {
        let table = GlyphTable::new(&Font::new(8, 16).unwrap(), CellShape::Square);
        assert!(table.infos().is_empty());
        assert_eq!(table.cell_size(), (16, 16));
        assert_eq!(table.quarter_pixels(), [64; 4]);
    }
}
