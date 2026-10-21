//! ROLE: Price the walk ttf-parser makes through the charstrings of a CFF glyph, before it makes
//! it.
//! WHY: ttf-parser bounds the nesting of subroutines (10 levels), not the number of calls. A font
//! of a few hundred bytes whose subroutines each call the next one a hundred times costs 100^10
//! steps and draws nothing, so the outline commands that the command budget counts never show it.
//! SOUNDNESS: This is a mirror of the walk of ttf-parser 0.25.1 (`cff1.rs`, `_parse_char_string`;
//! `Cargo.toml` pins the version with `=`) that keeps what decides where the walk goes: the
//! argument stack (its length, and the values that pick a subroutine or a `seac` glyph), the
//! "width seen" flag, the number of stems, the `endchar` and `seac` flags and the depth. For every
//! byte that ttf-parser reads without failing, the mirror makes the same step, so its path begins
//! with the path of ttf-parser. Where ttf-parser fails, the mirror may stop or go on, but it never
//! stops before ttf-parser does on a step that ttf-parser completes: an early stop under-counts,
//! and an under-count lets a trap through. The drawing operators are not checked. When they
//! succeed they leave the stack empty, so the mirror empties it and goes on, even where ttf-parser
//! would have failed on them, which only makes the count larger. What ttf-parser reads only to
//! fail the whole table (the encoding, the font matrix) is not read. The table is found, and read
//! by `cff_table`, the way ttf-parser does it, because the same bytes must give the same
//! subroutines.
//! UNIT: One for each turn of the loop (an operator or an operand read), one for each charstring
//! entered (the glyph, a subroutine, the base and the accent of a `seac`), one for each entry
//! of the charset that a `seac` compares, as ttf-parser compares them one by one, and, for a
//! CID-keyed font, the work of finding the local subroutines of the glyph at its first
//! `callsubr`, which `cff_table` counts.

use ttf_parser::{Face, GlyphId};

use super::Outlines;
use super::cff_table::{Index, Locals, Stream, Table};
use super::components::table;

/// The nesting depth at which ttf-parser refuses another subroutine or `seac` glyph.
const STACK_LIMIT: u8 = 10;
/// The length of the argument stack of ttf-parser: a push on a full stack fails.
const MAX_STACK_LEN: usize = 48;

/// The `CFF ` table of a font ttf-parser outlines from its charstrings, found and read the way
/// ttf-parser finds and reads it.
pub(super) struct Charstrings<'a> {
    table: Table<'a>,
}

/// The work of walking one glyph, and how the walk ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Walk {
    pub cost: usize,
    pub end: End,
}

/// How a walk ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// The charstring of the glyph ends without an error of control that ttf-parser would
    /// raise. Drawing errors are not looked for: the walk may be `Finished` for a glyph that
    /// ttf-parser fails to draw.
    Finished,
    /// ttf-parser stops on an error.
    Failed,
    /// The count went above the limit, and stopped there.
    OverLimit,
}

impl<'a> Charstrings<'a> {
    /// `None` for a font that ttf-parser outlines from `glyf`, or that has no `CFF ` table it
    /// reads, or that this module cannot read as ttf-parser does.
    pub(super) fn new(face: &Face<'a>) -> Option<Self> {
        if Outlines::of(face) != Outlines::Cff {
            return None;
        }
        Some(Self {
            table: Table::parse(table(face, b"CFF ")?)?,
        })
    }

    /// The work of outlining `id`, counted no further than just above `limit`.
    pub(super) fn walk(&self, id: GlyphId, limit: usize) -> Walk {
        let Some(char_string) = self.table.char_strings.get(u32::from(id.0)) else {
            return Walk {
                cost: 0,
                end: End::Failed,
            };
        };
        let mut walker = Walker {
            table: &self.table,
            glyph: id.0,
            // A font with string IDs has its local subroutines from the start.
            local_subrs: match self.table.locals {
                Locals::Sid(local_subrs) => Some(local_subrs),
                Locals::Cid(_) => None,
            },
            limit,
            cost: 0,
            stack: [0.0; MAX_STACK_LEN],
            len: 0,
            width_seen: false,
            stems_len: 0,
            has_endchar: false,
            has_seac: false,
        };
        let end = match walker.charstring(char_string, 0) {
            Err(Stop::OverLimit) => End::OverLimit,
            Err(Stop::Failed) => End::Failed,
            // ttf-parser fails a glyph that does not end: `MissingEndChar`.
            Ok(()) if !walker.has_endchar => End::Failed,
            Ok(()) => End::Finished,
        };
        Walk {
            cost: walker.cost,
            end,
        }
    }
}

/// Why a charstring stops being walked.
enum Stop {
    Failed,
    OverLimit,
}

/// The context that ttf-parser keeps while it walks a glyph (`CharStringParserContext`), its
/// argument stack, and the count.
struct Walker<'c, 'a> {
    table: &'c Table<'a>,
    /// The glyph walked: a CID-keyed font tells its local subroutines from it.
    glyph: u16,
    local_subrs: Option<Index<'a>>,
    limit: usize,
    cost: usize,
    stack: [f32; MAX_STACK_LEN],
    len: usize,
    width_seen: bool,
    stems_len: u32,
    has_endchar: bool,
    has_seac: bool,
}

impl<'a> Walker<'_, 'a> {
    /// Counts `units`, and stops above the limit with the count just above it.
    fn charge(&mut self, units: usize) -> Result<(), Stop> {
        self.cost = self
            .cost
            .saturating_add(units)
            .min(self.limit.saturating_add(1));
        if self.cost > self.limit {
            return Err(Stop::OverLimit);
        }
        Ok(())
    }

    fn push(&mut self, value: f32) -> Result<(), Stop> {
        if self.len == MAX_STACK_LEN {
            return Err(Stop::Failed);
        }
        self.stack[self.len] = value;
        self.len += 1;
        Ok(())
    }

    /// The top of the stack; the callers check that there is one.
    fn pop(&mut self) -> f32 {
        self.len = self.len.saturating_sub(1);
        self.stack[self.len]
    }

    /// `_parse_char_string`: the walk of `char_string`, entered at `depth`.
    fn charstring(&mut self, char_string: &[u8], depth: u8) -> Result<(), Stop> {
        self.charge(1)?;
        let mut s = Stream::new(char_string);
        while !s.at_end() {
            self.charge(1)?;
            let op = s.read_u8().ok_or(Stop::Failed)?;
            match op {
                // Reserved.
                0 | 2 | 9 | 13 | 15 | 16 | 17 => return Err(Stop::Failed),
                // hstem, vstem, hstemhm, vstemhm: with an odd number of operands, the first is
                // the width.
                1 | 3 | 18 | 23 => {
                    let len = if self.len % 2 == 1 && !self.width_seen {
                        self.width_seen = true;
                        self.len - 1
                    } else {
                        self.len
                    };
                    self.stems_len = self.stems_len.wrapping_add(len as u32 >> 1);
                    self.len = 0;
                }
                // vmoveto, hmoveto and rmoveto: with one operand more than they need, the first
                // is the width. ttf-parser fails when the count is neither; this walk does not.
                4 | 22 => {
                    self.width_seen |= self.len == 2;
                    self.len = 0;
                }
                21 => {
                    self.width_seen |= self.len == 3;
                    self.len = 0;
                }
                // The other operators that draw, flex included: they leave the stack empty.
                5..=8 | 24..=27 | 30 | 31 => self.len = 0,
                10 | 29 => {
                    self.call(op == 10, depth)?;
                    if self.has_endchar && !self.has_seac {
                        if !s.at_end() {
                            return Err(Stop::Failed);
                        }
                        break;
                    }
                }
                11 => break,
                12 => {
                    // flex, hflex, hflex1, flex1.
                    match s.read_u8().ok_or(Stop::Failed)? {
                        34..=37 => self.len = 0,
                        _ => return Err(Stop::Failed),
                    }
                }
                14 => {
                    if self.len == 4 || (!self.width_seen && self.len == 5) {
                        self.seac(depth)?;
                    } else if self.len == 1 && !self.width_seen {
                        self.len = 0;
                        self.width_seen = true;
                    }
                    if !s.at_end() {
                        return Err(Stop::Failed);
                    }
                    self.has_endchar = true;
                    break;
                }
                // hintmask and cntrmask: the stems announced by the operands before them, then
                // a mask of one bit per stem, which `advance` skips, even past the end.
                19 | 20 => {
                    let mut len = self.len;
                    self.len = 0;
                    if len % 2 == 1 {
                        len -= 1;
                        self.width_seen = true;
                    }
                    self.stems_len = self.stems_len.wrapping_add(len as u32 >> 1);
                    s.advance((self.stems_len.wrapping_add(7) >> 3) as usize);
                }
                28 => {
                    let n = i16::from_be_bytes(s.read().ok_or(Stop::Failed)?);
                    self.push(f32::from(n))?;
                }
                32..=246 => self.push(f32::from(i16::from(op) - 139))?,
                247..=250 => {
                    let b1 = s.read_u8().ok_or(Stop::Failed)?;
                    let n = (i16::from(op) - 247) * 256 + i16::from(b1) + 108;
                    self.push(f32::from(n))?;
                }
                251..=254 => {
                    let b1 = s.read_u8().ok_or(Stop::Failed)?;
                    let n = -(i16::from(op) - 251) * 256 - i16::from(b1) - 108;
                    self.push(f32::from(n))?;
                }
                255 => {
                    let n = i32::from_be_bytes(s.read().ok_or(Stop::Failed)?);
                    self.push(n as f32 / 65536.0)?;
                }
            }
        }
        Ok(())
    }

    /// `callsubr` (`local`) and `callgsubr`: the walk of the subroutine that the top of the stack
    /// names.
    fn call(&mut self, local: bool, depth: u8) -> Result<(), Stop> {
        if self.len == 0 || depth == STACK_LIMIT {
            return Err(Stop::Failed);
        }
        let subrs = if local {
            self.local_subrs()?
        } else {
            self.table.global_subrs
        };
        let bias = calc_subroutine_bias(subrs.len());
        let index = conv_subroutine_index(self.pop(), bias).ok_or(Stop::Failed)?;
        let char_string = subrs.get(index).ok_or(Stop::Failed)?;
        self.charstring(char_string, depth + 1)
    }

    /// The local subroutines of the glyph. A CID-keyed font does not have them until the glyph
    /// first calls one. ttf-parser looks at each call until it has found them
    /// (`CharStringParserContext::local_subrs`), and so does this walk; but a call that does not
    /// find them ends the glyph, so a glyph is looked for once at most. Looking costs what
    /// `cff_table` reports.
    fn local_subrs(&mut self) -> Result<Index<'a>, Stop> {
        let table = self.table;
        if self.local_subrs.is_none()
            && let Locals::Cid(cid) = &table.locals
        {
            let found = cid.find(table.data, self.glyph);
            self.charge(found.work)?;
            self.local_subrs = found.local_subrs;
        }
        // ttf-parser fails the glyph with `NoLocalSubroutines`.
        self.local_subrs.ok_or(Stop::Failed)
    }

    /// The `endchar` of a glyph made of two others: `dx dy base accent endchar`, the base and
    /// the accent being codes of the standard encoding that the charset turns into glyphs.
    fn seac(&mut self, depth: u8) -> Result<(), Stop> {
        let accent = self.seac_glyph()?;
        let base = self.seac_glyph()?;
        // dy and dx, then the width when none was seen.
        self.len = self.len.saturating_sub(2);
        if !self.width_seen && self.len != 0 {
            self.len -= 1;
            self.width_seen = true;
        }
        self.has_seac = true;
        if depth == STACK_LIMIT {
            return Err(Stop::Failed);
        }
        let char_strings = self.table.char_strings;
        let base = char_strings.get(u32::from(base)).ok_or(Stop::Failed)?;
        self.charstring(base, depth + 1)?;
        let accent = char_strings.get(u32::from(accent)).ok_or(Stop::Failed)?;
        self.charstring(accent, depth + 1)
    }

    /// `seac_code_to_glyph_id` for the code on top of the stack, and the scan it makes.
    fn seac_glyph(&mut self) -> Result<u16, Stop> {
        let code = self.pop();
        let Some(code) = to_i32(code).and_then(|code| u8::try_from(code).ok()) else {
            return Err(Stop::Failed);
        };
        let (glyph, scanned) = self.table.charset.seac_glyph(code);
        self.charge(scanned)?;
        glyph.ok_or(Stop::Failed)
    }
}

/// `TryNumFrom<f32> for i32`: the integer part of `value`, when it fits.
fn to_i32(value: f32) -> Option<i32> {
    (i32::MIN as f32..i32::MAX as f32)
        .contains(&value)
        .then_some(value as i32)
}

/// `conv_subroutine_index`: the number on the stack plus the bias, as an index.
fn conv_subroutine_index(value: f32, bias: u16) -> Option<u32> {
    let index = to_i32(value)?.checked_add(i32::from(bias))?;
    u32::try_from(index).ok()
}

/// `calc_subroutine_bias`.
fn calc_subroutine_bias(len: u32) -> u16 {
    if len < 1240 {
        107
    } else if len < 33900 {
        1131
    } else {
        32768
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::import_font::test_fonts::operator::*;
    use crate::import_font::test_fonts::{Cff, FdSelect, biased, font, number, op, sfnt, within};
    use crate::import_font::{
        Budget, FontImportJob, MAX_CFF_GLYPH_WALK, MAX_TOTAL_COMMANDS, Outlines, Pricing, rasterize,
    };
    use crate::{ImportError, ImportOptions, import_ttf};

    fn options() -> ImportOptions {
        ImportOptions {
            cell_w: 8,
            cell_h: 8,
            pixel_height: 8.0,
            threshold: 128,
        }
    }

    /// Glyph 0, the missing glyph: it only ends.
    fn missing() -> Vec<u8> {
        vec![ENDCHAR]
    }

    /// The path of a triangle: a move to (100, 100), then two lines.
    fn triangle() -> Vec<u8> {
        [op(&[100, 100], RMOVETO), op(&[500, 0, -250, 500], RLINETO)].concat()
    }

    /// Subroutine `level` of `height` calls the next one a hundred times, with `call`, then
    /// returns; the last one only returns: 100^(height - 1) calls from the first, none of which
    /// draws.
    fn tower(call: u8, height: usize) -> Vec<Vec<u8>> {
        (0..height)
            .map(|level| {
                let mut subroutine = Vec::new();
                if level + 1 < height {
                    for _ in 0..100 {
                        subroutine.extend(op(&[biased(level + 1, height)], call));
                    }
                }
                subroutine.push(RETURN);
                subroutine
            })
            .collect()
    }

    /// A font whose glyph 1, `A`, is drawn by `cff`.
    fn bytes_of(cff: &Cff) -> Vec<u8> {
        cff.otf(&[('A', 1)])
    }

    /// The walk of glyph 1 of the font drawn by `cff`.
    fn walk_of(cff: &Cff, limit: usize) -> Walk {
        let bytes = bytes_of(cff);
        let face = Face::parse(&bytes, 0).unwrap();
        Charstrings::new(&face).unwrap().walk(GlyphId(1), limit)
    }

    /// The pixels of `ch` once `bytes` is imported.
    fn bits_of(bytes: &[u8], ch: char) -> Vec<bool> {
        let font = import_ttf(bytes, options()).unwrap();
        font.get(font.by_char(ch).unwrap()).unwrap().bits().to_vec()
    }

    fn has_ink(bits: &[bool]) -> bool {
        bits.iter().any(|&on| on)
    }

    #[test]
    fn global_subroutines_that_multiply_are_refused_although_they_draw_nothing() {
        // Global subroutine k (k < 9) calls subroutine k + 1 a hundred times, then returns;
        // subroutine 9 only returns. The glyph calls subroutine 0 and ends: 100^9 calls.
        let glyph = [op(&[biased(0, 10)], CALLGSUBR), vec![ENDCHAR]].concat();
        let bytes = bytes_of(&Cff {
            global_subrs: tower(CALLGSUBR, 10),
            charstrings: vec![missing(), glyph],
            ..Cff::default()
        });
        assert!(bytes.len() < 4096);
        let result = within(10, move || import_ttf(&bytes, options()));
        assert_eq!(result, Err(ImportError::ResourceLimit));
    }

    #[test]
    fn local_subroutines_that_multiply_are_refused_although_they_draw_nothing() {
        let glyph = [op(&[biased(0, 10)], CALLSUBR), vec![ENDCHAR]].concat();
        let bytes = bytes_of(&Cff {
            local_subrs: Some(tower(CALLSUBR, 10)),
            charstrings: vec![missing(), glyph],
            ..Cff::default()
        });
        assert!(bytes.len() < 4096);
        let result = within(10, move || import_ttf(&bytes, options()));
        assert_eq!(result, Err(ImportError::ResourceLimit));
    }

    /// A glyph that moves, calls a global subroutine that draws two sides of a triangle, and
    /// ends.
    fn subroutine_triangle() -> Cff {
        let subroutine = [op(&[500, 0, -250, 500], RLINETO), vec![RETURN]].concat();
        let glyph = [
            op(&[100, 100], RMOVETO),
            op(&[biased(0, 1)], CALLGSUBR),
            vec![ENDCHAR],
        ]
        .concat();
        Cff {
            global_subrs: vec![subroutine],
            charstrings: vec![missing(), glyph],
            ..Cff::default()
        }
    }

    #[test]
    fn the_walk_counts_every_operation_of_the_glyph_and_its_subroutines() {
        let cff = subroutine_triangle();
        // The glyph (1), `100 100 rmoveto` (3), the number and `callgsubr` (2), the subroutine
        // (1), `500 0 -250 500 rlineto` and `return` (6), `endchar` (1).
        assert_eq!(
            walk_of(&cff, 1000),
            Walk {
                cost: 14,
                end: End::Finished
            }
        );
        // Counting stops just above the limit.
        assert_eq!(
            walk_of(&cff, 5),
            Walk {
                cost: 6,
                end: End::OverLimit
            }
        );
        // The parser draws the triangle.
        assert!(has_ink(&bits_of(&bytes_of(&cff), 'A')));
    }

    #[test]
    fn a_hint_mask_skips_the_bytes_ttf_parser_skips_even_inside_a_subroutine() {
        // Two stems make a mask of one byte. Here it is 10, the code of `callsubr`: read as an
        // operator it would fail with nothing on the stack.
        let subroutine = [vec![HINTMASK, CALLSUBR], triangle(), vec![RETURN]].concat();
        let glyph = [
            op(&[0, 100, 200, 100], HSTEM),
            op(&[biased(0, 1)], CALLSUBR),
            vec![ENDCHAR],
        ]
        .concat();
        let cff = Cff {
            local_subrs: Some(vec![subroutine]),
            charstrings: vec![missing(), glyph],
            ..Cff::default()
        };
        // The glyph (1), `hstem` and its operands (5), the call (2), the subroutine (1),
        // `hintmask` (1), the triangle (3 + 5), `return` (1), `endchar` (1).
        assert_eq!(
            walk_of(&cff, 1000),
            Walk {
                cost: 20,
                end: End::Finished
            }
        );
        assert!(has_ink(&bits_of(&bytes_of(&cff), 'A')));
    }

    /// Glyph `fillers + 1` is a triangle, the base, and the next one a smaller triangle, the
    /// accent, whose string IDs are the ones the standard encoding gives the codes 65 and 194;
    /// the last glyph places the accent over the base by `seac`. The `fillers` glyphs in front
    /// of them, which draw nothing, make the charset long.
    fn seac_font(fillers: usize) -> Cff {
        let base = [
            op(&[0, 0], RMOVETO),
            op(&[500, 0, -250, 500], RLINETO),
            vec![ENDCHAR],
        ]
        .concat();
        let accent = [
            op(&[250, 600], RMOVETO),
            op(&[200, 0, -100, 150], RLINETO),
            vec![ENDCHAR],
        ]
        .concat();
        let seac = op(&[0, 0, 65, 194], ENDCHAR);
        let mut charstrings = vec![missing()];
        let mut charset = Vec::new();
        for filler in 0..fillers {
            charstrings.push(missing());
            charset.push(400 + filler as u16);
        }
        charstrings.extend([base, accent, seac]);
        charset.extend([34, 125, 35]);
        Cff {
            charstrings,
            charset: Some(charset),
            ..Cff::default()
        }
    }

    #[test]
    fn the_walk_of_a_seac_glyph_counts_its_base_and_its_accent() {
        let bytes = seac_font(0).otf(&[('A', 1), ('B', 2), ('C', 3)]);
        let face = Face::parse(&bytes, 0).unwrap();
        let charstrings = Charstrings::new(&face).unwrap();
        let walks: Vec<_> = (1..=3)
            .map(|glyph| charstrings.walk(GlyphId(glyph), 1000))
            .collect();
        assert!(walks.iter().all(|walk| walk.end == End::Finished));
        assert!(walks[2].cost >= walks[0].cost + walks[1].cost);
        // The parser draws the base and the accent, one above the other.
        let [base, accent, both] = ['A', 'B', 'C'].map(|ch| bits_of(&bytes, ch));
        assert!(has_ink(&base) && has_ink(&accent));
        let union: Vec<_> = base.iter().zip(&accent).map(|(&a, &b)| a || b).collect();
        assert_eq!(both, union);
    }

    #[test]
    fn a_seac_glyph_carries_the_width_only_when_none_was_seen() {
        // Glyph 4 gives its width in front of the four numbers of the `seac`. Glyph 5 has given
        // it, with a stem hint, so five numbers are not a `seac`: it ends there, and draws
        // nothing.
        let mut cff = seac_font(0);
        cff.charstrings.push(op(&[500, 0, 0, 65, 194], ENDCHAR));
        cff.charstrings.push(
            [
                op(&[500, 0, 100], HSTEM),
                op(&[500, 0, 0, 65, 194], ENDCHAR),
            ]
            .concat(),
        );
        cff.charset.as_mut().unwrap().extend([36, 37]);
        let bytes = cff.otf(&[('A', 1), ('B', 2), ('C', 3), ('D', 4), ('E', 5)]);
        let face = Face::parse(&bytes, 0).unwrap();
        let charstrings = Charstrings::new(&face).unwrap();
        let walks: Vec<_> = (3..=5)
            .map(|glyph| charstrings.walk(GlyphId(glyph), 1000))
            .collect();
        assert!(walks.iter().all(|walk| walk.end == End::Finished));
        // Without and with the width, the same glyphs: one more number to read.
        assert_eq!(walks[1].cost, walks[0].cost + 1);
        // Without the `seac`: the glyph, the hint (4), the five numbers and `endchar`.
        assert_eq!(walks[2].cost, 1 + 4 + 5 + 1);
        let [seac, with_width, no_seac] = ['C', 'D', 'E'].map(|ch| bits_of(&bytes, ch));
        assert!(has_ink(&seac));
        assert_eq!(with_width, seac);
        assert!(!has_ink(&no_seac));
    }

    #[test]
    fn a_seac_glyph_pays_for_the_charset_entries_it_scans() {
        // The parser compares string IDs one by one: the base is the 600th entry of the
        // charset, the accent the 601st.
        let bytes = seac_font(599).otf(&[('A', 600)]);
        let face = Face::parse(&bytes, 0).unwrap();
        let charstrings = Charstrings::new(&face).unwrap();
        let [base, accent, seac] =
            [600, 601, 602].map(|glyph| charstrings.walk(GlyphId(glyph), 100_000));
        assert!(
            [base, accent, seac]
                .iter()
                .all(|walk| walk.end == End::Finished)
        );
        // The glyph (1), its four numbers and `endchar` (5), the base, the accent and the two
        // scans.
        assert_eq!(seac.cost, 1 + 5 + base.cost + accent.cost + 600 + 601);
    }

    #[test]
    fn a_walk_ends_failed_where_the_parser_fails() {
        let local_call = op(&[biased(0, 1)], CALLSUBR);
        for (name, glyph, cost) in [
            ("no endchar", op(&[100, 100], RMOVETO), 4),
            ("a reserved operator", vec![0], 2),
            ("a call with nothing to call", vec![CALLSUBR], 2),
            (
                "a subroutine that does not exist",
                op(&[biased(5, 1)], CALLSUBR),
                3,
            ),
            ("data after endchar", vec![ENDCHAR, ENDCHAR], 2),
            ("a full stack", vec![139; 49], 50),
            ("a number cut short", vec![28, 0], 2),
            ("an operator the parser does not know", vec![12, 0], 2),
            // The glyph and ten subroutines of three turns each, the last call refused.
            ("subroutines nested too deep", local_call.clone(), 33),
        ] {
            let cff = Cff {
                local_subrs: Some(vec![local_call.clone()]),
                charstrings: vec![missing(), glyph],
                ..Cff::default()
            };
            assert_eq!(
                walk_of(&cff, 1000),
                Walk {
                    cost,
                    end: End::Failed
                },
                "{name}"
            );
        }
        // A glyph that has no charstring.
        let bytes = bytes_of(&subroutine_triangle());
        let face = Face::parse(&bytes, 0).unwrap();
        let walk = Charstrings::new(&face).unwrap().walk(GlyphId(9), 1000);
        assert_eq!(
            walk,
            Walk {
                cost: 0,
                end: End::Failed
            }
        );
    }

    #[test]
    fn the_walk_goes_on_past_a_drawing_operator_that_the_parser_fails_on() {
        // The mirror does not check the drawing operators (see SOUNDNESS): it empties the stack
        // and goes on, so it counts what comes after, as the parser would not. Each glyph here
        // fails in the parser at its first operator, before it calls a global subroutine that
        // draws a triangle; the walk counts that subroutine all the same.
        let subroutine = [triangle(), vec![RETURN]].concat();
        let call = op(&[biased(0, 1)], CALLGSUBR);
        for (name, refused, turns) in [
            ("a line before any move", op(&[500, 0], RLINETO), 3),
            ("a move of four numbers", op(&[1, 2, 3, 4], RMOVETO), 5),
            (
                "a line of an odd number of numbers",
                [op(&[10, 10], RMOVETO), op(&[500], RLINETO)].concat(),
                5,
            ),
        ] {
            let glyph = [refused, call.clone(), vec![ENDCHAR]].concat();
            let cff = Cff {
                global_subrs: vec![subroutine.clone()],
                charstrings: vec![missing(), glyph],
                ..Cff::default()
            };
            // The glyph (1), the operator that the parser refuses (`turns`), the call (2), the
            // subroutine (1), the triangle (3 + 5), its `return` (1) and `endchar` (1).
            assert_eq!(
                walk_of(&cff, 1000),
                Walk {
                    cost: 1 + turns + 2 + 1 + 8 + 1 + 1,
                    end: End::Finished
                },
                "{name}"
            );
            // The parser draws nothing.
            assert!(!has_ink(&bits_of(&bytes_of(&cff), 'A')), "{name}");
        }
    }

    #[test]
    fn a_return_ends_a_subroutine_and_an_endchar_in_one_ends_the_glyph() {
        let walk = |subroutine: Vec<u8>, after: Vec<u8>| {
            let glyph = [op(&[biased(0, 1)], CALLSUBR), after].concat();
            walk_of(
                &Cff {
                    local_subrs: Some(vec![subroutine]),
                    charstrings: vec![missing(), glyph],
                    ..Cff::default()
                },
                1000,
            )
        };
        // The glyph (1), the call (2), the subroutine (1) and its `return` (1), then `endchar`
        // (1): the reserved operator after the `return` is never read.
        assert_eq!(
            walk(vec![RETURN, 0], vec![ENDCHAR]),
            Walk {
                cost: 6,
                end: End::Finished
            }
        );
        // The subroutine ends the glyph, so nothing may follow the call.
        assert_eq!(
            walk(vec![ENDCHAR], vec![]),
            Walk {
                cost: 5,
                end: End::Finished
            }
        );
        assert_eq!(
            walk(vec![ENDCHAR], vec![ENDCHAR]),
            Walk {
                cost: 5,
                end: End::Failed
            }
        );
    }

    /// `value` as an operand in one of three ways: its shortest form, a 16 bit integer or a
    /// 16.16 fixed point number.
    fn operand(value: i32, way: usize) -> Vec<u8> {
        let short = || [vec![28], (value as i16).to_be_bytes().to_vec()].concat();
        match way % 3 {
            1 => short(),
            2 => [vec![255], (value << 16).to_be_bytes().to_vec()].concat(),
            _ if (-1131..=1131).contains(&value) => {
                let mut out = Vec::new();
                number(&mut out, value);
                out
            }
            _ => short(),
        }
    }

    #[test]
    fn subroutine_numbers_are_decoded_and_biased_as_the_parser_does() {
        // The levels of a tower sit among subroutines that only return, and each calls the
        // next one with another encoding of its number. Misread one number, or the bias of one
        // count of subroutines, and the walk goes into a subroutine that returns: the trap is
        // not seen, and the parser walks it.
        let fonts: Vec<_> = [1239, 1240, 33_899, 33_900]
            .into_iter()
            .map(|count| {
                let at = |level: usize| level * count / 10 + 1;
                let mut subrs = vec![vec![RETURN]; count];
                for level in 0..9 {
                    let next = biased(at(level + 1), count);
                    let mut subroutine = Vec::new();
                    for _ in 0..100 {
                        subroutine.extend(operand(next, level));
                        subroutine.push(CALLGSUBR);
                    }
                    subroutine.push(RETURN);
                    subrs[at(level)] = subroutine;
                }
                let glyph = [operand(biased(at(0), count), 0), vec![CALLGSUBR, ENDCHAR]].concat();
                bytes_of(&Cff {
                    global_subrs: subrs,
                    charstrings: vec![missing(), glyph],
                    ..Cff::default()
                })
            })
            .collect();
        let results = within(10, move || {
            fonts
                .iter()
                .map(|bytes| import_ttf(bytes, options()))
                .collect::<Vec<_>>()
        });
        assert_eq!(results, vec![Err(ImportError::ResourceLimit); 4]);
    }

    #[test]
    fn ordinary_cff_glyphs_import_as_before() {
        // A width, hints and a mask, then the triangle: written in line, and drawn through a
        // local subroutine that calls a global one. The two fonts import the same glyph. (The
        // cubic outline of `components` imports as before too, through the same code.)
        let hints = [
            op(&[500, 0, 100, 200, 100], HSTEMHM), // the first operand is the width
            op(&[0, 500], VSTEMHM),
        ]
        .concat();
        let mask = vec![HINTMASK, 0b1110_0000]; // three stems make one byte
        let inline = [hints.clone(), mask.clone(), triangle(), vec![ENDCHAR]].concat();
        let global = [triangle(), vec![RETURN]].concat();
        let local = [mask, op(&[biased(0, 1)], CALLGSUBR), vec![RETURN]].concat();
        let split = [hints, op(&[biased(0, 1)], CALLSUBR), vec![ENDCHAR]].concat();
        let inline = Cff {
            charstrings: vec![missing(), inline],
            ..Cff::default()
        };
        let split = Cff {
            global_subrs: vec![global],
            local_subrs: Some(vec![local]),
            charstrings: vec![missing(), split],
            ..Cff::default()
        };
        for cff in [&inline, &split] {
            assert_eq!(walk_of(cff, 1000).end, End::Finished);
        }
        let drawn = bits_of(&bytes_of(&inline), 'A');
        assert!(has_ink(&drawn));
        assert_eq!(bits_of(&bytes_of(&split), 'A'), drawn);
    }

    /// The three ways a CID-keyed font tells which Font DICT a glyph uses.
    const FD_SELECTS: [FdSelect; 3] = [
        FdSelect::Format0,
        FdSelect::Format3,
        FdSelect::Format3Ranges(2),
    ];

    /// `local_triangle` in a font that names its glyphs with string IDs, or in a CID-keyed one: a
    /// glyph that moves, calls its local subroutine, which draws two sides of a triangle, and
    /// ends.
    fn local_triangle(cid: Option<FdSelect>) -> Cff {
        let subroutine = [op(&[500, 0, -250, 500], RLINETO), vec![RETURN]].concat();
        let glyph = [
            op(&[100, 100], RMOVETO),
            op(&[biased(0, 1)], CALLSUBR),
            vec![ENDCHAR],
        ]
        .concat();
        Cff {
            local_subrs: Some(vec![subroutine]),
            charstrings: vec![missing(), glyph],
            cid,
            ..Cff::default()
        }
    }

    /// Glyph 1 calls local subroutine 0 `calls` times; the subroutine only returns.
    fn local_calls(calls: usize, cid: Option<FdSelect>, private_prefix: Vec<u8>) -> Cff {
        let glyph = [op(&[biased(0, 1)], CALLSUBR).repeat(calls), vec![ENDCHAR]].concat();
        Cff {
            local_subrs: Some(vec![vec![RETURN]]),
            private_prefix,
            charstrings: vec![missing(), glyph],
            cid,
            ..Cff::default()
        }
    }

    #[test]
    fn cid_local_subroutines_that_multiply_are_refused_although_they_draw_nothing() {
        for fd_select in [FdSelect::Format0, FdSelect::Format3] {
            let glyph = [op(&[biased(0, 10)], CALLSUBR), vec![ENDCHAR]].concat();
            let cff = Cff {
                local_subrs: Some(tower(CALLSUBR, 10)),
                charstrings: vec![missing(), glyph],
                cid: Some(fd_select),
                ..Cff::default()
            };
            let bytes = bytes_of(&cff);
            assert!(bytes.len() < 4096);
            // The walk goes into the subroutines, which it can only do after it found them: the
            // font is priced, not refused for a table that the walk cannot read.
            let face = Face::parse(&bytes, 0).unwrap();
            let walk = Charstrings::new(&face)
                .unwrap()
                .walk(GlyphId(1), MAX_CFF_GLYPH_WALK);
            assert_eq!(walk.end, End::OverLimit);
            let result = within(10, move || import_ttf(&bytes, options()));
            assert_eq!(result, Err(ImportError::ResourceLimit));
        }
    }

    #[test]
    fn an_ordinary_cid_glyph_that_calls_a_local_subroutine_imports_with_ink() {
        // The glyph is drawn as the same glyph of a font with string IDs, whichever way the
        // FDSelect is written.
        let drawn = bits_of(&bytes_of(&local_triangle(None)), 'A');
        assert!(has_ink(&drawn));
        for fd_select in FD_SELECTS {
            let cff = local_triangle(Some(fd_select));
            assert_eq!(walk_of(&cff, 1000).end, End::Finished);
            assert_eq!(bits_of(&bytes_of(&cff), 'A'), drawn);
        }
    }

    #[test]
    fn the_parser_takes_the_first_private_entry_of_a_font_dict_and_reads_no_further() {
        // A second `Private` entry, of nothing, follows the first: the parser has returned.
        let drawn = bits_of(&bytes_of(&local_triangle(None)), 'A');
        for fd_select in FD_SELECTS {
            let cff = Cff {
                font_dict_suffix: vec![139, 139, 18],
                ..local_triangle(Some(fd_select))
            };
            assert_eq!(walk_of(&cff, 1000).end, End::Finished);
            assert_eq!(bits_of(&bytes_of(&cff), 'A'), drawn);
        }
    }

    #[test]
    fn a_cid_font_pays_once_a_glyph_for_finding_its_local_subroutines() {
        // The glyph (1), a number and `callsubr` (2), the subroutine (1) and its `return` (1),
        // `endchar` (1): 6, once for each call but the first, 4 more.
        let finding = |fd_select, prefix: &[u8]| {
            let one = walk_of(&local_calls(1, Some(fd_select), prefix.to_vec()), 100_000);
            let two = walk_of(&local_calls(2, Some(fd_select), prefix.to_vec()), 100_000);
            assert_eq!((one.end, two.end), (End::Finished, End::Finished));
            // The second call finds them already.
            assert_eq!(two.cost, one.cost + 4);
            one.cost - 6
        };
        // Finding them takes one unit, and one for each byte passed over: the 11 bytes of the
        // Font DICT up to its `Private` entry and again its operands, and the Private DICT up to
        // its `Subrs` entry (what comes before it, and 6 bytes) and again the operands of that
        // entry.
        let found = 1 + 2 * 11 + 6 + 6;
        // What the Private DICT holds before: seven operators, passed over once; the default and
        // the nominal width, whose operands (a number and the operator) are passed over again.
        let prefixes: [(&[u8], usize); 3] =
            [(&[], 0), (&[0; 7], 7), (&[139, 20, 139, 21], 4 + 2 * 2)];
        // The FDSelect: none of the ranges of format 0, and one for each range that format 3
        // compares to find the glyph.
        for (fd_select, ranges) in FD_SELECTS.into_iter().zip([0, 1, 2]) {
            for (prefix, passed) in prefixes {
                assert_eq!(
                    finding(fd_select, prefix),
                    found + ranges + passed,
                    "{ranges} ranges, {prefix:?}"
                );
            }
        }
        // A font with string IDs has them from the start, whatever its Private DICT holds.
        for (prefix, _) in prefixes {
            let sid = walk_of(&local_calls(1, None, prefix.to_vec()), 100_000);
            assert_eq!(sid.cost, 6);
        }
    }

    #[test]
    fn a_cid_glyph_that_calls_no_local_subroutine_does_not_look_for_them() {
        // The font has none to find, and the glyph asks for none.
        let glyph = [op(&[biased(0, 1)], CALLGSUBR), vec![ENDCHAR]].concat();
        for fd_select in FD_SELECTS {
            let cff = Cff {
                global_subrs: vec![vec![RETURN]],
                charstrings: vec![missing(), glyph.clone()],
                cid: Some(fd_select),
                ..Cff::default()
            };
            // The glyph (1), a number and `callgsubr` (2), the subroutine (1) and its `return`
            // (1), `endchar` (1).
            assert_eq!(
                walk_of(&cff, 1000),
                Walk {
                    cost: 6,
                    end: End::Finished
                }
            );
        }
    }

    #[test]
    fn a_cid_glyph_whose_local_subroutines_cannot_be_found_fails_at_its_first_call() {
        // The Font DICT names no Private DICT. The parser fails the glyph when it calls: the
        // glyph is blank.
        let glyph = [op(&[100, 100], RMOVETO), op(&[biased(0, 1)], CALLSUBR)].concat();
        for (fd_select, ranges) in FD_SELECTS.into_iter().zip([0, 1, 2]) {
            let cff = Cff {
                charstrings: vec![missing(), [glyph.clone(), vec![ENDCHAR]].concat()],
                cid: Some(fd_select),
                ..Cff::default()
            };
            // The glyph (1), `rmoveto` and its operands (3), a number and `callsubr` (2), then
            // what finding the subroutines costs before it fails: 1, and the steps of the
            // FDSelect. The empty Font DICT has nothing to pass over.
            assert_eq!(
                walk_of(&cff, 1000),
                Walk {
                    cost: 1 + 3 + 2 + 1 + ranges,
                    end: End::Failed
                }
            );
            assert!(!has_ink(&bits_of(&bytes_of(&cff), 'A')));
        }
    }

    #[test]
    fn the_ranges_of_the_fdselect_are_paid_for_by_each_glyph_that_looks_for_them() {
        // A thousand glyphs, each in a range of its own: the thousandth is found after a
        // thousand ranges, the first after one.
        let glyph = [op(&[biased(0, 1)], CALLSUBR), vec![ENDCHAR]].concat();
        let mut charstrings = vec![missing()];
        charstrings.resize(1001, glyph);
        let cff = Cff {
            local_subrs: Some(vec![vec![RETURN]]),
            charstrings,
            cid: Some(FdSelect::Format3Ranges(1001)),
            ..Cff::default()
        };
        let bytes = cff.otf(&[('A', 1)]);
        let face = Face::parse(&bytes, 0).unwrap();
        let charstrings = Charstrings::new(&face).unwrap();
        let [first, last] = [1, 1000].map(|glyph| charstrings.walk(GlyphId(glyph), 100_000));
        assert_eq!((first.end, last.end), (End::Finished, End::Finished));
        assert_eq!(last.cost - first.cost, 999);
    }

    #[test]
    fn a_private_dict_too_long_to_pass_over_for_each_glyph_is_refused() {
        // Passing over the Private DICT costs one unit for each byte, each time a glyph looks
        // for its local subroutines, which no glyph of a font with string IDs does.
        let prefix = vec![0; MAX_CFF_GLYPH_WALK];
        let sid = bytes_of(&local_calls(1, None, prefix.clone()));
        assert!(import_ttf(&sid, options()).is_ok());
        let cid = bytes_of(&local_calls(1, Some(FdSelect::Format0), prefix));
        let face = Face::parse(&cid, 0).unwrap();
        let walk = Charstrings::new(&face)
            .unwrap()
            .walk(GlyphId(1), MAX_CFF_GLYPH_WALK);
        assert_eq!(walk.end, End::OverLimit);
        assert_eq!(import_ttf(&cid, options()), Err(ImportError::ResourceLimit));
    }

    #[test]
    fn a_font_of_many_cid_glyphs_pays_for_finding_the_local_subroutines_of_each() {
        // Each glyph passes over a Private DICT of 60 000 bytes, which is within what one glyph
        // may take; 600 of them are not within what an import may take.
        let glyph = [op(&[biased(0, 1)], CALLSUBR), vec![ENDCHAR]].concat();
        let mut charstrings = vec![missing()];
        charstrings.resize(601, glyph);
        let cff = Cff {
            local_subrs: Some(vec![vec![RETURN]]),
            private_prefix: vec![0; 60_000],
            charstrings,
            cid: Some(FdSelect::Format0),
            ..Cff::default()
        };
        let map: Vec<_> = (1..=600u16)
            .map(|glyph| (char::from_u32(0x4E00 + u32::from(glyph)).unwrap(), glyph))
            .collect();
        let bytes = cff.otf(&map);
        let result = within(30, move || import_ttf(&bytes, options()));
        assert_eq!(result, Err(ImportError::ResourceLimit));
    }

    #[test]
    fn a_glyph_of_more_operations_than_allowed_is_refused() {
        // A stem hint is three operations that draw nothing: with the triangle (8), `endchar`
        // and the glyph itself, 21 842 of them make exactly the 65 536 allowed.
        assert_eq!(3 * 21_842 + 10, MAX_CFF_GLYPH_WALK);
        for (stems, imported) in [(21_842, true), (21_843, false)] {
            let mut glyph = op(&[0, 1], HSTEM).repeat(stems);
            glyph.extend(triangle());
            glyph.push(ENDCHAR);
            let bytes = bytes_of(&Cff {
                charstrings: vec![missing(), glyph],
                ..Cff::default()
            });
            let result = import_ttf(&bytes, options());
            assert_eq!(result.is_ok(), imported, "{stems} stems");
            if !imported {
                assert_eq!(result, Err(ImportError::ResourceLimit));
            }
        }
    }

    #[test]
    fn the_walk_of_a_glyph_is_taken_from_the_budget() {
        let bytes = bytes_of(&subroutine_triangle());
        let face = Face::parse(&bytes, 0).unwrap();
        let pricing = Pricing::new(&face);
        let draw = |walk| {
            let mut budget = Budget {
                pixels: 1 << 20,
                commands: MAX_TOTAL_COMMANDS,
                walk,
            };
            let result = rasterize(
                &face,
                &pricing,
                GlyphId(1),
                0.008,
                6.4,
                options(),
                &mut budget,
            );
            (result, budget.walk)
        };
        // The walk of the glyph is 14.
        assert_eq!(draw(13).0, Err(ImportError::ResourceLimit));
        let (result, left) = draw(15);
        assert!(has_ink(&result.unwrap()));
        assert_eq!(left, 1);
    }

    #[test]
    fn a_cff_font_that_cannot_be_priced_is_refused_before_the_parser_outlines_it() {
        let bytes = bytes_of(&subroutine_triangle());
        let face = Face::parse(&bytes, 0).unwrap();
        let pricing = Pricing {
            outlines: Outlines::Cff,
            components: None,
            charstrings: None,
        };
        let mut budget = Budget {
            pixels: 1 << 20,
            commands: MAX_TOTAL_COMMANDS,
            walk: usize::MAX,
        };
        let result = rasterize(
            &face,
            &pricing,
            GlyphId(1),
            0.008,
            6.4,
            options(),
            &mut budget,
        );
        assert_eq!(result, Err(ImportError::ResourceLimit));
    }

    #[test]
    fn a_truetype_font_has_no_charstrings_to_price() {
        let bytes = font(&[Vec::new(), vec![0; 10]], &[('A', 1)]);
        let face = Face::parse(&bytes, 0).unwrap();
        assert!(face.tables().glyf.is_some());
        assert!(Charstrings::new(&face).is_none());
    }

    #[test]
    fn a_font_with_only_cff2_outlines_is_refused_before_the_first_step() {
        // ttf-parser, without its `variable-fonts` feature, never reads a `CFF2` table: the
        // font has no outline it can draw, and none to price.
        let table = vec![(*b"CFF2", vec![2, 0, 5, 0, 0, 0, 0, 0])];
        let bytes = sfnt(u32::from_be_bytes(*b"OTTO"), 2, &[('A', 1)], table, false);
        let face = Face::parse(&bytes, 0).unwrap();
        assert!(face.tables().glyf.is_none() && face.tables().cff.is_none());
        assert!(Charstrings::new(&face).is_none());
        assert!(matches!(
            FontImportJob::new(Arc::from(bytes), options()),
            Err(ImportError::InvalidFont)
        ));
    }
}
