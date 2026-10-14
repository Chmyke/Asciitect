//! ROLE: Price the walk ttf-parser makes to outline a glyph, before it makes it.
//! WHY: ttf-parser bounds composite glyphs by nesting depth only. A tiny font whose
//! components point many times at the same glyphs costs fanout^depth glyph visits, and
//! leaves without contours, or components naming no glyph, emit no outline command that the
//! command budget would notice.

use std::collections::HashMap;
use std::num::NonZeroU16;

use ttf_parser::{Face, GlyphId, loca};

/// The nesting depth at which ttf-parser gives up on a composite glyph (its `MAX_COMPONENTS`).
const MAX_DEPTH: u8 = 32;

/// The `glyf` and `loca` tables, found and read the way ttf-parser finds and reads them.
pub(super) struct Components<'a> {
    loca: loca::Table<'a>,
    glyf: &'a [u8],
}

/// The work of one glyph visit and of everything below it, and whether the parser gives up on
/// the whole outline there.
#[derive(Clone, Copy)]
struct Walk {
    cost: usize,
    aborted: bool,
}

impl<'a> Components<'a> {
    /// `None` for a font without TrueType outlines, which has no composite glyphs.
    pub(super) fn new(face: &Face<'a>) -> Option<Self> {
        let glyphs = NonZeroU16::new(face.number_of_glyphs())?;
        let format = face.tables().head.index_to_location_format;
        let loca = loca::Table::parse(glyphs, format, table(face, b"loca")?)?;
        let glyf = table(face, b"glyf")?;
        Some(Self { loca, glyf })
    }

    /// The work of outlining `id`: one unit per glyph visited, per component record read and
    /// per point of a simple glyph, counted no further than just above `limit`.
    pub(super) fn cost(&self, id: GlyphId, limit: usize) -> usize {
        match self.data(id) {
            Some(data) => self.walk(data, 0, limit, &mut HashMap::new()).cost,
            None => 0,
        }
    }

    fn data(&self, id: GlyphId) -> Option<&'a [u8]> {
        self.glyf.get(self.loca.glyph_range(id)?)
    }

    /// The walk from the glyph `data` at `depth`, with the stops of ttf-parser's `outline_impl`
    /// and `CompositeGlyphIter`: it gives up at its depth limit, on a glyph too short to read
    /// and on a simple glyph whose contour ends it cannot read, and drops a component it cannot
    /// read whole with everything after it. A simple glyph whose points it fails to parse
    /// after that is counted in full, an overestimate. `known` keeps the walks already priced,
    /// by glyph and depth.
    fn walk(
        &self,
        data: &[u8],
        depth: u8,
        limit: usize,
        known: &mut HashMap<(u16, u8), Walk>,
    ) -> Walk {
        let abort = Walk {
            cost: 1,
            aborted: true,
        };
        let Some(&[high, low]) = data.get(..2) else {
            return abort;
        };
        if depth >= MAX_DEPTH {
            return abort;
        }
        let contours = i16::from_be_bytes([high, low]);
        if contours == 0 {
            return Walk {
                cost: 1,
                aborted: false,
            };
        }
        if contours > 0 {
            // The points of a simple glyph: the end of its last contour, plus one. The parser
            // gives up when it cannot read the contour ends or the count overflows.
            let last = 10 + 2 * (contours as usize - 1);
            return match data.get(last..last + 2) {
                Some(&[high, low]) if u16::from_be_bytes([high, low]) < u16::MAX => Walk {
                    cost: 2 + usize::from(u16::from_be_bytes([high, low])),
                    aborted: false,
                },
                _ => abort,
            };
        }
        let Some(mut rest) = data.get(10..) else {
            return abort;
        };
        let mut cost = 1;
        while let [f0, f1, g0, g1, tail @ ..] = rest {
            let flags = u16::from_be_bytes([*f0, *f1]);
            let child = u16::from_be_bytes([*g0, *g1]);
            let arguments = match (flags & 0x0002 != 0, flags & 0x0001 != 0) {
                (false, _) => 0,
                (true, true) => 4,
                (true, false) => 2,
            };
            let transform = if flags & 0x0080 != 0 {
                8
            } else if flags & 0x0040 != 0 {
                4
            } else if flags & 0x0008 != 0 {
                2
            } else {
                0
            };
            // The parser drops a component it cannot read whole, and everything after it.
            let Some(tail) = tail.get(arguments + transform..) else {
                break;
            };
            cost += 1;
            if let Some(child_data) = self.data(GlyphId(child)) {
                let key = (child, depth + 1);
                let below = match known.get(&key) {
                    Some(&below) => below,
                    None => {
                        let below = self.walk(child_data, depth + 1, limit, known);
                        known.insert(key, below);
                        below
                    }
                };
                cost += below.cost;
                if below.aborted {
                    return Walk {
                        cost,
                        aborted: true,
                    };
                }
            }
            if cost > limit {
                // Stopped early: the real walk costs at least this.
                return Walk {
                    cost,
                    aborted: false,
                };
            }
            if flags & 0x0020 == 0 {
                break;
            }
            rest = tail;
        }
        Walk {
            cost,
            aborted: false,
        }
    }
}

/// The table ttf-parser's `Face` keeps for `tag`: the last record with that tag wins, and one
/// whose end overflows is skipped.
fn table<'a>(face: &Face<'a>, tag: &[u8; 4]) -> Option<&'a [u8]> {
    let raw = face.raw_face();
    let mut found = None;
    for record in raw.table_records {
        if record.tag.to_bytes() != *tag {
            continue;
        }
        let start = record.offset as usize;
        let Some(end) = start.checked_add(record.length as usize) else {
            continue;
        };
        found = raw.data.get(start..end);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ImportError, ImportOptions, import_ttf};

    fn word(out: &mut Vec<u8>, value: u16) {
        out.extend_from_slice(&value.to_be_bytes());
    }

    fn long(out: &mut Vec<u8>, value: u32) {
        out.extend_from_slice(&value.to_be_bytes());
    }

    /// A TrueType font of `glyphs` (glyph 0 is the missing one) where each `(character,
    /// glyph)` pair is mapped one to one.
    fn font(glyphs: &[Vec<u8>], map: &[(char, u16)]) -> Vec<u8> {
        font_listed(glyphs, map, false)
    }

    /// The same font, its table directory sorted by tag or, when `reversed`, not.
    fn font_listed(glyphs: &[Vec<u8>], map: &[(char, u16)], reversed: bool) -> Vec<u8> {
        let count = glyphs.len() as u16;
        let mut head = Vec::new();
        for value in [0x0001_0000, 0x0001_0000, 0, 0x5F0F_3CF5] {
            long(&mut head, value);
        }
        word(&mut head, 0);
        word(&mut head, 1000); // units per em
        head.extend_from_slice(&[0; 24]);
        for value in [0, 8, 2, 1, 0] {
            word(&mut head, value); // ... long offsets in `loca`
        }
        let mut hhea = Vec::new();
        long(&mut hhea, 0x0001_0000);
        word(&mut hhea, 800);
        word(&mut hhea, (-200i16) as u16);
        hhea.extend_from_slice(&[0; 26]);
        word(&mut hhea, count);
        let mut maxp = Vec::new();
        long(&mut maxp, 0x0000_5000);
        word(&mut maxp, count);
        let mut hmtx = Vec::new();
        for _ in 0..count {
            word(&mut hmtx, 500);
            word(&mut hmtx, 0);
        }
        let (mut glyf, mut loca) = (Vec::new(), Vec::new());
        for glyph in glyphs {
            long(&mut loca, glyf.len() as u32);
            glyf.extend_from_slice(glyph);
            glyf.resize(glyf.len().next_multiple_of(4), 0);
        }
        long(&mut loca, glyf.len() as u32);
        // A format 12 character map, one group per character.
        let mut cmap = Vec::new();
        for value in [0, 1, 3, 10] {
            word(&mut cmap, value);
        }
        long(&mut cmap, 12);
        word(&mut cmap, 12);
        word(&mut cmap, 0);
        long(&mut cmap, 16 + 12 * map.len() as u32);
        long(&mut cmap, 0);
        long(&mut cmap, map.len() as u32);
        for &(ch, glyph) in map {
            for value in [ch as u32, ch as u32, u32::from(glyph)] {
                long(&mut cmap, value);
            }
        }
        let mut tables = [
            (b"cmap", cmap),
            (b"glyf", glyf),
            (b"head", head),
            (b"hhea", hhea),
            (b"hmtx", hmtx),
            (b"loca", loca),
            (b"maxp", maxp),
        ];
        if reversed {
            tables.reverse();
        }
        let mut out = Vec::new();
        long(&mut out, 0x0001_0000);
        for value in [tables.len() as u16, 0, 0, 0] {
            word(&mut out, value);
        }
        let mut body = Vec::new();
        for (tag, data) in &tables {
            out.extend_from_slice(*tag);
            long(&mut out, 0);
            long(&mut out, (12 + 16 * tables.len() + body.len()) as u32);
            long(&mut out, data.len() as u32);
            body.extend_from_slice(data);
            body.resize(body.len().next_multiple_of(4), 0);
        }
        out.extend(body);
        out
    }

    /// A triangle.
    fn drawn() -> Vec<u8> {
        let mut glyph = Vec::new();
        word(&mut glyph, 1);
        glyph.extend_from_slice(&[0; 8]);
        word(&mut glyph, 2); // last point of the contour
        word(&mut glyph, 0); // no instructions
        glyph.extend_from_slice(&[1, 1, 1]); // on-curve points with word coordinates
        for delta in [0i16, 500, -500, 0, 0, 500] {
            word(&mut glyph, delta as u16);
        }
        glyph
    }

    /// A glyph without contours: outlining it emits nothing.
    fn empty() -> Vec<u8> {
        let mut glyph = Vec::new();
        word(&mut glyph, 0);
        glyph.extend_from_slice(&[0; 8]);
        glyph
    }

    /// A composite glyph that places `child` `times` times, at the origin.
    fn composite(child: u16, times: usize) -> Vec<u8> {
        let mut glyph = Vec::new();
        word(&mut glyph, 0xFFFF);
        glyph.extend_from_slice(&[0; 8]);
        for index in 0..times {
            let more = if index + 1 < times { 0x0020 } else { 0 };
            word(&mut glyph, 0x0002 | more); // byte offsets, x and y
            word(&mut glyph, child);
            glyph.extend_from_slice(&[0, 0]);
        }
        glyph
    }

    /// Glyph 1 is `leaf`; glyph `n + 1` places glyph `n` `fanout` times, up to `depth`.
    fn tower(leaf: Vec<u8>, fanout: usize, depth: u16) -> Vec<Vec<u8>> {
        let mut glyphs = vec![Vec::new(), leaf];
        for level in 1..=depth {
            glyphs.push(composite(level, fanout));
        }
        glyphs
    }

    fn options() -> ImportOptions {
        ImportOptions {
            cell_w: 8,
            cell_h: 8,
            pixel_height: 8.0,
            threshold: 128,
        }
    }

    #[test]
    fn the_walk_counts_visits_records_and_points() {
        let bytes = font(&tower(drawn(), 3, 2), &[('A', 1), ('B', 3)]);
        let face = Face::parse(&bytes, 0).unwrap();
        let components = Components::new(&face).unwrap();
        // The triangle: one visit and three points.
        assert_eq!(components.cost(GlyphId(1), 1000), 4);
        // One visit, then three records that each lead to a triangle.
        assert_eq!(components.cost(GlyphId(2), 1000), 1 + 3 * (1 + 4));
        assert_eq!(components.cost(GlyphId(3), 1000), 1 + 3 * (1 + 16));
        // Counting stops just above the limit.
        assert!(components.cost(GlyphId(3), 5) > 5);
        assert_eq!(components.cost(GlyphId(0), 1000), 0, "glyph 0 has no data");
    }

    #[test]
    fn the_tables_are_found_whatever_the_order_of_the_directory() {
        let bytes = font_listed(&tower(empty(), 4, 10), &[('A', 11)], true);
        assert_eq!(
            import_ttf(&bytes, options()),
            Err(ImportError::ResourceLimit)
        );
    }

    #[test]
    fn components_naming_no_glyph_still_cost_their_reading() {
        // Glyph 1 holds 5000 records naming a glyph that does not exist; glyph 2 reads it 100
        // times, half a million records in all.
        let glyphs = [Vec::new(), composite(0xFFFE, 5000), composite(1, 100)];
        let bytes = font(&glyphs, &[('A', 2)]);
        assert_eq!(
            import_ttf(&bytes, options()),
            Err(ImportError::ResourceLimit)
        );
    }

    #[test]
    fn components_that_multiply_are_refused_although_they_draw_nothing() {
        // A million glyph visits per character from a file of a few hundred bytes.
        let bytes = font(&tower(empty(), 4, 10), &[('A', 11)]);
        assert!(bytes.len() < 1024);
        assert_eq!(
            import_ttf(&bytes, options()),
            Err(ImportError::ResourceLimit)
        );
    }

    #[test]
    fn ordinary_composite_glyphs_import_as_before() {
        let bytes = font(&tower(drawn(), 1, 2), &[('A', 1), ('B', 3)]);
        let font = import_ttf(&bytes, options()).unwrap();
        let bits = |ch| font.get(font.by_char(ch).unwrap()).unwrap().bits();
        assert!(bits('A').iter().any(|&on| on));
        assert_eq!(bits('B'), bits('A'));
    }

    #[test]
    fn a_tower_over_a_broken_simple_glyph_imports_blank_as_before() {
        // The parser gives up on the whole outline at the first leaf: one whose contour ends
        // are cut off, or whose point count overflows.
        let mut overflowing = Vec::new();
        word(&mut overflowing, 1);
        overflowing.extend_from_slice(&[0; 8]);
        word(&mut overflowing, u16::MAX);
        for leaf in [vec![0, 1], overflowing] {
            let bytes = font(&tower(leaf, 4, 10), &[('A', 11)]);
            let font = import_ttf(&bytes, options()).unwrap();
            let glyph = font.get(font.by_char('A').unwrap()).unwrap();
            assert!(glyph.bits().iter().all(|&on| !on));
        }
    }

    #[test]
    fn a_glyph_that_contains_itself_imports_blank_as_before() {
        // The parser gives up on the whole outline at its depth limit, after 32 visits whatever
        // the number of times the glyph names itself, and the glyph has no outline.
        let bytes = font(
            &[Vec::new(), composite(1, 2), drawn()],
            &[('A', 1), ('B', 2)],
        );
        let font = import_ttf(&bytes, options()).unwrap();
        let bits = |ch| font.get(font.by_char(ch).unwrap()).unwrap().bits();
        assert!(bits('A').iter().all(|&on| !on));
        assert!(bits('B').iter().any(|&on| on));
    }
}
