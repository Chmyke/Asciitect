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
//! fail the whole table (the encoding, the font matrix) is not read. The table is found, and its
//! indexes, DICTs and charset are read, the way ttf-parser does it, because the same bytes must
//! give the same subroutines.
//! UNIT: One for each turn of the loop (an operator or an operand read), one for each charstring
//! entered (the glyph, a subroutine, the base and the accent of a `seac`) and one for each entry
//! of the charset that a `seac` compares, as ttf-parser compares them one by one.

use std::num::NonZeroU16;
use std::ops::Range;

use ttf_parser::{Face, GlyphId};

use super::components::table;

/// The nesting depth at which ttf-parser refuses another subroutine or `seac` glyph.
const STACK_LIMIT: u8 = 10;
/// The length of the argument stack of ttf-parser: a push on a full stack fails.
const MAX_STACK_LEN: usize = 48;
/// The operands that the DICT reader of ttf-parser keeps for an operator.
const MAX_OPERANDS_LEN: usize = 48;

/// The `CFF ` table of a font ttf-parser outlines from its charstrings, found and read the way
/// ttf-parser finds and reads it. Only a font that names its glyphs with string IDs is read: a
/// CID-keyed font gives none.
pub(super) struct Charstrings<'a> {
    global_subrs: Index<'a>,
    local_subrs: Index<'a>,
    char_strings: Index<'a>,
    charset: Charset<'a>,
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
        if face.tables().glyf.is_some() || face.tables().cff.is_none() {
            return None;
        }
        Self::parse(table(face, b"CFF ")?)
    }

    /// The header, the indexes, the Top DICT, the charset and the Private DICT, read in the
    /// order of `cff1::Table::parse`.
    fn parse(data: &'a [u8]) -> Option<Self> {
        let mut s = Stream::new(data);
        let major = s.read_u8()?;
        s.advance(1); // the minor version
        let header_size = s.read_u8()?;
        s.advance(1); // the size of the offsets
        if major != 1 {
            return None;
        }
        if header_size > 4 {
            s.advance(usize::from(header_size) - 4);
        }
        skip_index(&mut s)?; // the names
        let top = parse_top_dict(&mut s)?;
        if top.char_strings_offset == 0 {
            return None;
        }
        parse_index(&mut s)?; // the strings
        let global_subrs = parse_index(&mut s)?;
        let char_strings = parse_index(&mut Stream::new_at(data, top.char_strings_offset)?)?;
        let glyphs = u16::try_from(char_strings.len())
            .ok()
            .and_then(NonZeroU16::new)?;
        let charset = match top.charset_offset {
            Some(0) | None => Charset::IsoAdobe,
            Some(1) => Charset::Expert,
            Some(2) => Charset::ExpertSubset,
            Some(offset) => parse_charset(glyphs, &mut Stream::new_at(data, offset)?)?,
        };
        if top.has_ros {
            // A CID-keyed font finds its local subroutines glyph by glyph: not read here.
            return None;
        }
        let mut local_subrs = EMPTY_INDEX;
        if let Some(range) = top.private_dict_range {
            let offset = parse_private_dict(data.get(range.clone())?);
            if let Some(start) = offset.and_then(|offset| range.start.checked_add(offset)) {
                local_subrs = parse_index(&mut Stream::new(data.get(start..)?))?;
            }
        }
        Some(Self {
            global_subrs,
            local_subrs,
            char_strings,
            charset,
        })
    }

    /// The work of outlining `id`, counted no further than just above `limit`.
    pub(super) fn walk(&self, id: GlyphId, limit: usize) -> Walk {
        let Some(char_string) = self.char_strings.get(u32::from(id.0)) else {
            return Walk {
                cost: 0,
                end: End::Failed,
            };
        };
        let mut walker = Walker {
            charstrings: self,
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
    charstrings: &'c Charstrings<'a>,
    limit: usize,
    cost: usize,
    stack: [f32; MAX_STACK_LEN],
    len: usize,
    width_seen: bool,
    stems_len: u32,
    has_endchar: bool,
    has_seac: bool,
}

impl Walker<'_, '_> {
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
                    let subrs = if op == 10 {
                        self.charstrings.local_subrs
                    } else {
                        self.charstrings.global_subrs
                    };
                    self.call(subrs, depth)?;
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

    /// `callsubr` and `callgsubr`: the walk of the subroutine that the top of the stack names.
    fn call(&mut self, subrs: Index<'_>, depth: u8) -> Result<(), Stop> {
        if self.len == 0 || depth == STACK_LIMIT {
            return Err(Stop::Failed);
        }
        let bias = calc_subroutine_bias(subrs.len());
        let index = conv_subroutine_index(self.pop(), bias).ok_or(Stop::Failed)?;
        let char_string = subrs.get(index).ok_or(Stop::Failed)?;
        self.charstring(char_string, depth + 1)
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
        let char_strings = self.charstrings.char_strings;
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
        let sid = u16::from(STANDARD_ENCODING[usize::from(code)]);
        let (glyph, scanned) = match &self.charstrings.charset {
            // Only the string IDs up to 228 (zcaron) are in this charset, in order.
            Charset::IsoAdobe => ((code <= 228).then_some(sid), 0),
            Charset::Expert | Charset::ExpertSubset => (None, 0),
            charset => charset.sid_to_gid(sid),
        };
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

/// `parser::Stream`: a position in bytes, which `advance` moves without looking at the end.
#[derive(Clone)]
struct Stream<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Stream<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn new_at(data: &'a [u8], offset: usize) -> Option<Self> {
        (offset <= data.len()).then_some(Self { data, offset })
    }

    fn at_end(&self) -> bool {
        self.offset >= self.data.len()
    }

    fn advance(&mut self, len: usize) {
        self.offset = self.offset.saturating_add(len);
    }

    fn read_bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.offset.checked_add(len)?;
        let bytes = self.data.get(self.offset..end)?;
        self.offset = end;
        Some(bytes)
    }

    fn read<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.read_bytes(N)?.try_into().ok()
    }

    fn read_u8(&mut self) -> Option<u8> {
        self.read::<1>().map(|[byte]| byte)
    }

    fn read_u16(&mut self) -> Option<u16> {
        self.read().map(u16::from_be_bytes)
    }
}

/// An INDEX: the offsets, in `offset_size` bytes each and counted from 1, then the data.
#[derive(Clone, Copy)]
struct Index<'a> {
    data: &'a [u8],
    offsets: &'a [u8],
    offset_size: usize,
}

const EMPTY_INDEX: Index<'static> = Index {
    data: &[],
    offsets: &[],
    offset_size: 1,
};

impl<'a> Index<'a> {
    fn offsets_len(&self) -> u32 {
        (self.offsets.len() / self.offset_size) as u32
    }

    /// `VarOffsets::get`.
    fn offset(&self, index: u32) -> Option<u32> {
        if index >= self.offsets_len() {
            return None;
        }
        let mut s = Stream::new_at(self.offsets, index as usize * self.offset_size)?;
        let offset = match self.offset_size {
            1 => u32::from(s.read_u8()?),
            2 => u32::from(s.read_u16()?),
            3 => {
                let [high, middle, low] = s.read()?;
                u32::from_be_bytes([0, high, middle, low])
            }
            _ => u32::from_be_bytes(s.read()?),
        };
        // The offsets of the font start from 1.
        offset.checked_sub(1)
    }

    /// The number of objects.
    fn len(&self) -> u32 {
        self.offsets_len().saturating_sub(1)
    }

    fn get(&self, index: u32) -> Option<&'a [u8]> {
        let next = index.checked_add(1)?;
        let start = self.offset(index)? as usize;
        let end = self.offset(next)? as usize;
        self.data.get(start..end)
    }
}

/// The count and the offsets of the INDEX at `s`, and the length of its data. `None` inside
/// when the INDEX is empty.
fn index_head<'a>(s: &mut Stream<'a>) -> Option<Option<(Index<'a>, usize)>> {
    let count = usize::from(s.read_u16()?);
    if count == 0 {
        return Some(None);
    }
    let offset_size = match s.read_u8()? {
        size @ 1..=4 => usize::from(size),
        _ => return None,
    };
    let offsets = s.read_bytes((count + 1) * offset_size)?;
    let head = Index {
        data: &[],
        offsets,
        offset_size,
    };
    // The last offset gives the length of the data; one that cannot be read, or that is 0, makes
    // an empty INDEX, not a failure.
    Some(
        head.offset(head.offsets_len() - 1)
            .map(|last| (head, last as usize)),
    )
}

/// `parse_index`. An INDEX whose last offset is 0 is read as an empty one.
fn parse_index<'a>(s: &mut Stream<'a>) -> Option<Index<'a>> {
    match index_head(s)? {
        Some((head, len)) => Some(Index {
            data: s.read_bytes(len)?,
            ..head
        }),
        None => Some(EMPTY_INDEX),
    }
}

/// `skip_index`: past the data, wherever that is.
fn skip_index(s: &mut Stream<'_>) -> Option<()> {
    if let Some((_, len)) = index_head(s)? {
        s.advance(len);
    }
    Some(())
}

/// The operators of the Top DICT that decide which glyphs there are and how to draw them.
#[derive(Default)]
struct TopDict {
    charset_offset: Option<usize>,
    char_strings_offset: usize,
    private_dict_range: Option<Range<usize>>,
    has_ros: bool,
}

/// `parse_top_dict`, for the operators of `TopDict`: the encoding and the font matrix are not
/// read, as ttf-parser only fails the table on them.
fn parse_top_dict(s: &mut Stream<'_>) -> Option<TopDict> {
    let mut top = TopDict::default();
    let index = parse_index(s)?;
    // The Top DICT INDEX holds one dictionary.
    let mut dict = Dict::new(index.get(0)?);
    while let Some(operator) = dict.parse_next() {
        match operator {
            15 => top.charset_offset = dict.parse_offset(),
            17 => top.char_strings_offset = dict.parse_offset()?,
            18 => top.private_dict_range = dict.parse_range(),
            1230 => top.has_ros = true,
            _ => {}
        }
    }
    Some(top)
}

/// `parse_private_dict`: where the local subroutines are, from the start of the Private DICT.
fn parse_private_dict(data: &[u8]) -> Option<usize> {
    let mut dict = Dict::new(data);
    let mut local_subrs_offset = None;
    while let Some(operator) = dict.parse_next() {
        if operator == 19 {
            local_subrs_offset = dict.parse_offset();
        }
    }
    local_subrs_offset
}

/// `DictionaryParser`: the operators of a DICT in turn, and the operands before each.
struct Dict<'a> {
    data: &'a [u8],
    offset: usize,
    operands_offset: usize,
    operands: [f64; MAX_OPERANDS_LEN],
    operands_len: usize,
}

impl<'a> Dict<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            offset: 0,
            operands_offset: 0,
            operands: [0.0; MAX_OPERANDS_LEN],
            operands_len: 0,
        }
    }

    /// Whether `byte` is an operator, not the start of a number.
    fn is_operator(byte: u8) -> bool {
        matches!(byte, 0..=27 | 31 | 255)
    }

    /// The next operator, two-byte ones as 1200 plus the second byte.
    fn parse_next(&mut self) -> Option<u16> {
        let mut s = Stream::new_at(self.data, self.offset)?;
        self.operands_offset = self.offset;
        while !s.at_end() {
            let byte = s.read_u8()?;
            if Self::is_operator(byte) {
                let mut operator = u16::from(byte);
                if byte == 12 {
                    operator = 1200 + u16::from(s.read_u8()?);
                }
                self.offset = s.offset;
                return Some(operator);
            }
            skip_number(byte, &mut s);
        }
        None
    }

    /// Reads the operands of the operator `parse_next` found.
    fn parse_operands(&mut self) -> Option<()> {
        let mut s = Stream::new_at(self.data, self.operands_offset)?;
        self.operands_len = 0;
        while !s.at_end() {
            let byte = s.read_u8()?;
            if Self::is_operator(byte) {
                break;
            }
            self.operands[self.operands_len] = parse_number(byte, &mut s)?;
            self.operands_len += 1;
            if self.operands_len >= MAX_OPERANDS_LEN {
                break;
            }
        }
        Some(())
    }

    fn operands(&self) -> &[f64] {
        &self.operands[..self.operands_len]
    }

    fn parse_offset(&mut self) -> Option<usize> {
        self.parse_operands()?;
        match self.operands() {
            &[offset] => usize::try_from(offset as i32).ok(),
            _ => None,
        }
    }

    /// A size, then an offset.
    fn parse_range(&mut self) -> Option<Range<usize>> {
        self.parse_operands()?;
        let &[len, start] = self.operands() else {
            return None;
        };
        let len = usize::try_from(len as i32).ok()?;
        let start = usize::try_from(start as i32).ok()?;
        Some(start..start.checked_add(len)?)
    }
}

/// `parse_number` of a DICT.
fn parse_number(first: u8, s: &mut Stream<'_>) -> Option<f64> {
    match first {
        28 => Some(f64::from(i16::from_be_bytes(s.read()?))),
        29 => Some(f64::from(i32::from_be_bytes(s.read()?))),
        30 => parse_float(s),
        32..=246 => Some(f64::from(i32::from(first) - 139)),
        247..=250 => {
            let second = i32::from(s.read_u8()?);
            Some(f64::from((i32::from(first) - 247) * 256 + second + 108))
        }
        251..=254 => {
            let second = i32::from(s.read_u8()?);
            Some(f64::from(-(i32::from(first) - 251) * 256 - second - 108))
        }
        _ => None,
    }
}

/// `skip_number`: a number of a DICT, passed without being read.
fn skip_number(first: u8, s: &mut Stream<'_>) {
    match first {
        28 => s.advance(2),
        29 => s.advance(4),
        30 => {
            while let Some(byte) = s.read_u8() {
                if byte >> 4 == 0xF || byte & 0xF == 0xF {
                    break;
                }
            }
        }
        247..=254 => s.advance(1),
        _ => {}
    }
}

/// `parse_float`: nibbles of digits, signs and exponents, up to a nibble 0xF.
fn parse_float(s: &mut Stream<'_>) -> Option<f64> {
    let mut text = Vec::new();
    'bytes: loop {
        let byte = s.read_u8()?;
        for nibble in [byte >> 4, byte & 0xF] {
            match nibble {
                0..=9 => text.push(b'0' + nibble),
                10 => text.push(b'.'),
                11 => text.push(b'E'),
                12 => text.extend(b"E-"),
                14 => text.push(b'-'),
                15 => break 'bytes,
                _ => return None,
            }
            // ttf-parser reads at most 64 characters.
            if text.len() > 64 {
                return None;
            }
        }
    }
    std::str::from_utf8(&text).ok()?.parse().ok()
}

/// The charset: the string ID of each glyph after the first.
#[derive(Clone, Copy)]
enum Charset<'a> {
    IsoAdobe,
    Expert,
    ExpertSubset,
    /// A string ID of two bytes for each glyph.
    Format0(&'a [[u8; 2]]),
    /// Ranges of a first string ID of two bytes and a count of one byte.
    Format1(&'a [[u8; 3]]),
    /// Ranges of a first string ID and a count of two bytes each.
    Format2(&'a [[u8; 4]]),
}

impl Charset<'_> {
    /// `Charset::sid_to_gid`, and the number of entries it compared.
    fn sid_to_gid(&self, sid: u16) -> (Option<u16>, usize) {
        if sid == 0 {
            return (Some(0), 0);
        }
        match self {
            Charset::IsoAdobe | Charset::Expert | Charset::ExpertSubset => (None, 0),
            Charset::Format0(array) => {
                // The first glyph is not in the array.
                match array.iter().position(|&id| u16::from_be_bytes(id) == sid) {
                    Some(position) => (Some(position as u16 + 1), position + 1),
                    None => (None, array.len()),
                }
            }
            Charset::Format1(array) => Self::sid_in_ranges(
                array
                    .iter()
                    .map(|&[a, b, left]| (u16::from_be_bytes([a, b]), u16::from(left))),
                sid,
            ),
            Charset::Format2(array) => Self::sid_in_ranges(
                array
                    .iter()
                    .map(|&[a, b, c, d]| (u16::from_be_bytes([a, b]), u16::from_be_bytes([c, d]))),
                sid,
            ),
        }
    }

    /// The glyph of `sid` in ranges, each a first string ID and how many more follow it, and
    /// the number of ranges compared.
    fn sid_in_ranges(ranges: impl Iterator<Item = (u16, u16)>, sid: u16) -> (Option<u16>, usize) {
        let mut glyph = 1u16;
        let mut scanned = 0;
        for (first, left) in ranges {
            scanned += 1;
            if first <= sid && u32::from(sid) <= u32::from(first) + u32::from(left) {
                return (Some(glyph.wrapping_add(sid - first)), scanned);
            }
            glyph = glyph.wrapping_add(left).wrapping_add(1);
        }
        (None, scanned)
    }
}

/// `parse_charset`: the format, then the array that the format describes.
fn parse_charset<'a>(glyphs: NonZeroU16, s: &mut Stream<'a>) -> Option<Charset<'a>> {
    // The first glyph is not in the charset.
    let others = glyphs.get() - 1;
    match s.read_u8()? {
        0 => {
            let array = s.read_bytes(usize::from(others) * 2)?;
            Some(Charset::Format0(array.as_chunks().0))
        }
        1 => {
            // The number of ranges is not given: read until every glyph has one.
            let (mut count, mut total_left) = (0, others);
            let mut ahead = s.clone();
            while total_left > 0 {
                ahead.advance(2);
                let left = ahead.read_u8()?;
                total_left = total_left.checked_sub(u16::from(left) + 1)?;
                count += 1;
            }
            let array = s.read_bytes(count * 3)?;
            Some(Charset::Format1(array.as_chunks().0))
        }
        2 => {
            let (mut count, mut total_left) = (0, others);
            let mut ahead = s.clone();
            while total_left > 0 {
                ahead.advance(2);
                let left = ahead.read::<2>().map(u16::from_be_bytes)?.checked_add(1)?;
                total_left = total_left.checked_sub(left)?;
                count += 1;
            }
            let array = s.read_bytes(count * 4)?;
            Some(Charset::Format2(array.as_chunks().0))
        }
        _ => None,
    }
}

/// The Standard Encoding of the Adobe Technical Note #5176, appendix B: the string ID of each
/// code.
#[rustfmt::skip]
const STANDARD_ENCODING: [u8; 256] = [
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
      1,   2,   3,   4,   5,   6,   7,   8,   9,  10,  11,  12,  13,  14,  15,  16,
     17,  18,  19,  20,  21,  22,  23,  24,  25,  26,  27,  28,  29,  30,  31,  32,
     33,  34,  35,  36,  37,  38,  39,  40,  41,  42,  43,  44,  45,  46,  47,  48,
     49,  50,  51,  52,  53,  54,  55,  56,  57,  58,  59,  60,  61,  62,  63,  64,
     65,  66,  67,  68,  69,  70,  71,  72,  73,  74,  75,  76,  77,  78,  79,  80,
     81,  82,  83,  84,  85,  86,  87,  88,  89,  90,  91,  92,  93,  94,  95,   0,
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
      0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
      0,  96,  97,  98,  99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110,
      0, 111, 112, 113, 114,   0, 115, 116, 117, 118, 119, 120, 121, 122,   0, 123,
      0, 124, 125, 126, 127, 128, 129, 130, 131,   0, 132, 133,   0, 134, 135, 136,
    137,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
      0, 138,   0, 139,   0,   0,   0,   0, 140, 141, 142, 143,   0,   0,   0,   0,
      0, 144,   0,   0,   0, 145,   0,   0, 146, 147, 148, 149,   0,   0,   0,   0,
];

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::import_font::test_fonts::{Cff, biased, font, number, sfnt, within};
    use crate::import_font::{
        Budget, FontImportJob, MAX_CFF_GLYPH_WALK, MAX_TOTAL_COMMANDS, Pricing, rasterize,
    };
    use crate::{ImportError, ImportOptions, import_ttf};

    const HSTEM: u8 = 1;
    const RLINETO: u8 = 5;
    const CALLSUBR: u8 = 10;
    const RETURN: u8 = 11;
    const ENDCHAR: u8 = 14;
    const HSTEMHM: u8 = 18;
    const HINTMASK: u8 = 19;
    const RMOVETO: u8 = 21;
    const VSTEMHM: u8 = 23;
    const CALLGSUBR: u8 = 29;

    fn options() -> ImportOptions {
        ImportOptions {
            cell_w: 8,
            cell_h: 8,
            pixel_height: 8.0,
            threshold: 128,
        }
    }

    /// `values` as operands, then the one-byte `operator`.
    fn op(values: &[i32], operator: u8) -> Vec<u8> {
        let mut out = Vec::new();
        for &value in values {
            number(&mut out, value);
        }
        out.push(operator);
        out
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
