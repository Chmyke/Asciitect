//! ROLE: Read a `CFF ` table the way ttf-parser 0.25.1 reads it: the INDEXes, the DICTs, the
//! charset and, for a CID-keyed font, the FDArray and the FDSelect, so that the walk of
//! `charstrings` finds the same subroutines and the same glyphs.
//! WHY: Where a glyph goes depends on the bytes of the table, not on its drawing operators: which
//! subroutine a number names, which glyph a `seac` code names. A reader that finds other
//! subroutines than ttf-parser walks another path and prices another glyph.
//! SOUNDNESS: The table is read in the order of `cff1::Table::parse` (`Cargo.toml` pins the
//! version with `=`), with the same limits. A table that ttf-parser cannot read is not read here
//! either, or is read further, which only makes the walk longer. What ttf-parser reads only to fail
//! the whole table (the encoding, the font matrix) is not read.
//! UNIT: A CID-keyed font finds the local subroutines of a glyph when the glyph first calls one,
//! by reading an FDSelect, a Font DICT and a Private DICT, and the work of reading them is
//! reported for the glyph to pay: one for each range of a format 3 FDSelect that is compared and
//! one for each byte of a DICT that is passed over, as `parse_next` and `parse_operands` pass over
//! them (a turn of their loops reads at least one).

use std::num::NonZeroU16;
use std::ops::Range;

/// The operands that the DICT reader of ttf-parser keeps for an operator.
const MAX_OPERANDS_LEN: usize = 48;

/// The parts of a `CFF ` table that decide which charstring a glyph has, which subroutines it can
/// call and which glyphs the codes of a `seac` name.
pub(super) struct Table<'a> {
    /// The whole table: a CID-keyed font finds its Private DICTs in it.
    pub(super) data: &'a [u8],
    pub(super) global_subrs: Index<'a>,
    pub(super) locals: Locals<'a>,
    pub(super) char_strings: Index<'a>,
    pub(super) charset: Charset<'a>,
}

/// Where the local subroutines of a glyph are.
pub(super) enum Locals<'a> {
    /// A font that names its glyphs with string IDs has one set of them for all its glyphs.
    Sid(Index<'a>),
    /// A CID-keyed font has a set for each Font DICT, and tells which Font DICT a glyph uses.
    Cid(Cid<'a>),
}

impl<'a> Table<'a> {
    /// The header, the indexes, the Top DICT, the charset and the Private DICT (or the FDArray
    /// and the FDSelect), read in the order of `cff1::Table::parse`.
    pub(super) fn parse(data: &'a [u8]) -> Option<Self> {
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
        let locals = if top.has_ros {
            Locals::Cid(parse_cid(data, &top, glyphs)?)
        } else {
            let mut local_subrs = EMPTY_INDEX;
            if let Some(range) = top.private_dict_range {
                let offset = parse_private_dict(data.get(range.clone())?).local_subrs_offset;
                if let Some(start) = offset.and_then(|offset| range.start.checked_add(offset)) {
                    local_subrs = parse_index(&mut Stream::new(data.get(start..)?))?;
                }
            }
            Locals::Sid(local_subrs)
        };
        Some(Self {
            data,
            global_subrs,
            locals,
            char_strings,
            charset,
        })
    }
}

/// `CIDMetadata`: what a CID-keyed font tells about the local subroutines of its glyphs.
#[derive(Clone, Copy)]
pub(super) struct Cid<'a> {
    fd_array: Index<'a>,
    fd_select: FdSelect<'a>,
}

/// The local subroutines of a glyph of a CID-keyed font, if they were found, and the work of
/// looking for them.
pub(super) struct Found<'a> {
    pub(super) local_subrs: Option<Index<'a>>,
    pub(super) work: usize,
}

impl<'a> Cid<'a> {
    /// `parse_cid_local_subrs`: the FDSelect gives the Font DICT of `glyph` in the FDArray, the
    /// Font DICT gives the Private DICT in `data`, and the Private DICT gives the INDEX of the
    /// local subroutines. One unit for the lookup itself.
    pub(super) fn find(&self, data: &'a [u8], glyph: u16) -> Found<'a> {
        let mut work = 1;
        let local_subrs = self.look_up(data, glyph, &mut work);
        Found { local_subrs, work }
    }

    fn look_up(&self, data: &'a [u8], glyph: u16, work: &mut usize) -> Option<Index<'a>> {
        let font_dict_index = self.fd_select.font_dict_index(glyph, work)?;
        let font_dict = parse_font_dict(self.fd_array.get(u32::from(font_dict_index))?);
        *work += font_dict.passed;
        let private_dict_range = font_dict.private_dict_range?;
        let private_dict = parse_private_dict(data.get(private_dict_range.clone())?);
        *work += private_dict.passed;
        // The offset is relative to the start of the Private DICT.
        let start = private_dict_range
            .start
            .checked_add(private_dict.local_subrs_offset?)?;
        parse_index(&mut Stream::new(data.get(start..)?))
    }
}

/// `parse_cid_metadata`: the charset, the FDArray and the FDSelect must all be there, and the
/// charset cannot be a predefined one.
fn parse_cid<'a>(data: &'a [u8], top: &TopDict, glyphs: NonZeroU16) -> Option<Cid<'a>> {
    let (Some(charset_offset), Some(fd_array_offset), Some(fd_select_offset)) = (
        top.charset_offset,
        top.fd_array_offset,
        top.fd_select_offset,
    ) else {
        return None;
    };
    if charset_offset <= 2 {
        return None;
    }
    let fd_array = parse_index(&mut Stream::new_at(data, fd_array_offset)?)?;
    let fd_select = parse_fd_select(glyphs.get(), &mut Stream::new_at(data, fd_select_offset)?)?;
    Some(Cid {
        fd_array,
        fd_select,
    })
}

/// `FDSelect`: the index in the FDArray of the Font DICT of each glyph.
#[derive(Clone, Copy)]
enum FdSelect<'a> {
    /// One byte for each glyph.
    Format0(&'a [u8]),
    /// Ranges, read in place: the number of ranges of two bytes, then for each range its first
    /// glyph of two bytes and its Font DICT of one byte, then a sentinel glyph of two bytes that
    /// ends the last range.
    Format3(&'a [u8]),
}

impl FdSelect<'_> {
    /// `FDSelect::font_dict_index`, and in `work` the ranges compared to find it.
    fn font_dict_index(&self, glyph: u16, work: &mut usize) -> Option<u8> {
        let ranges = match self {
            FdSelect::Format0(array) => return array.get(usize::from(glyph)).copied(),
            FdSelect::Format3(ranges) => ranges,
        };
        let mut s = Stream::new(ranges);
        let number_of_ranges = s.read_u16()?;
        if number_of_ranges == 0 {
            return None;
        }
        // The sentinel after the last range ends it, so there is one more to read.
        let number_of_ranges = number_of_ranges.checked_add(1)?;
        let mut previous_first = s.read_u16()?;
        let mut previous_index = s.read_u8()?;
        for _ in 1..number_of_ranges {
            *work += 1;
            let first = s.read_u16()?;
            if (previous_first..first).contains(&glyph) {
                return Some(previous_index);
            }
            previous_index = s.read_u8()?;
            previous_first = first;
        }
        None
    }
}

/// `parse_fd_select`: the format, then the array that the format describes.
fn parse_fd_select<'a>(glyphs: u16, s: &mut Stream<'a>) -> Option<FdSelect<'a>> {
    match s.read_u8()? {
        0 => Some(FdSelect::Format0(s.read_bytes(usize::from(glyphs))?)),
        3 => Some(FdSelect::Format3(s.tail()?)),
        _ => None,
    }
}

/// `parser::Stream`: a position in bytes, which `advance` moves without looking at the end.
#[derive(Clone)]
pub(super) struct Stream<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> Stream<'a> {
    pub(super) fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    fn new_at(data: &'a [u8], offset: usize) -> Option<Self> {
        (offset <= data.len()).then_some(Self { data, offset })
    }

    pub(super) fn at_end(&self) -> bool {
        self.offset >= self.data.len()
    }

    pub(super) fn advance(&mut self, len: usize) {
        self.offset = self.offset.saturating_add(len);
    }

    fn read_bytes(&mut self, len: usize) -> Option<&'a [u8]> {
        let end = self.offset.checked_add(len)?;
        let bytes = self.data.get(self.offset..end)?;
        self.offset = end;
        Some(bytes)
    }

    pub(super) fn read<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.read_bytes(N)?.try_into().ok()
    }

    pub(super) fn read_u8(&mut self) -> Option<u8> {
        self.read::<1>().map(|[byte]| byte)
    }

    fn read_u16(&mut self) -> Option<u16> {
        self.read().map(u16::from_be_bytes)
    }

    /// What follows the position, if the position is not past the end.
    fn tail(&self) -> Option<&'a [u8]> {
        self.data.get(self.offset..)
    }
}

/// An INDEX: the offsets, in `offset_size` bytes each and counted from 1, then the data.
#[derive(Clone, Copy)]
pub(super) struct Index<'a> {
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
    pub(super) fn len(&self) -> u32 {
        self.offsets_len().saturating_sub(1)
    }

    pub(super) fn get(&self, index: u32) -> Option<&'a [u8]> {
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
    fd_array_offset: Option<usize>,
    fd_select_offset: Option<usize>,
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
            1236 => top.fd_array_offset = dict.parse_offset(),
            1237 => top.fd_select_offset = dict.parse_offset(),
            _ => {}
        }
    }
    Some(top)
}

/// What `parse_private_dict` finds in a Private DICT.
struct PrivateDict {
    /// Where the local subroutines are, from the start of the Private DICT.
    local_subrs_offset: Option<usize>,
    /// The bytes of the DICT that were passed over.
    passed: usize,
}

/// `parse_private_dict`.
fn parse_private_dict(data: &[u8]) -> PrivateDict {
    let mut dict = Dict::new(data);
    let mut local_subrs_offset = None;
    while let Some(operator) = dict.parse_next() {
        match operator {
            19 => local_subrs_offset = dict.parse_offset(),
            // The widths are of no use here, but their operands are passed over again.
            20 | 21 => {
                let _ = dict.parse_operands();
            }
            _ => {}
        }
    }
    PrivateDict {
        local_subrs_offset,
        passed: dict.passed,
    }
}

/// What `parse_font_dict` finds in a Font DICT.
struct FontDict {
    private_dict_range: Option<Range<usize>>,
    /// The bytes of the DICT that were passed over.
    passed: usize,
}

/// `parse_font_dict`: where the Private DICT is, from the start of the table.
fn parse_font_dict(data: &[u8]) -> FontDict {
    let mut dict = Dict::new(data);
    let mut private_dict_range = None;
    while let Some(operator) = dict.parse_next() {
        if operator == 18 {
            private_dict_range = dict.parse_range();
            break;
        }
    }
    FontDict {
        private_dict_range,
        passed: dict.passed,
    }
}

/// `DictionaryParser`: the operators of a DICT in turn, and the operands before each.
struct Dict<'a> {
    data: &'a [u8],
    offset: usize,
    operands_offset: usize,
    operands: [f64; MAX_OPERANDS_LEN],
    operands_len: usize,
    /// The bytes passed over so far, by `parse_next` and `parse_operands`.
    passed: usize,
}

impl<'a> Dict<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            offset: 0,
            operands_offset: 0,
            operands: [0.0; MAX_OPERANDS_LEN],
            operands_len: 0,
            passed: 0,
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
        let operator = Self::find_operator(&mut s);
        self.passed += s.offset - self.operands_offset;
        if operator.is_some() {
            self.offset = s.offset;
        }
        operator
    }

    fn find_operator(s: &mut Stream<'_>) -> Option<u16> {
        while !s.at_end() {
            let byte = s.read_u8()?;
            if Self::is_operator(byte) {
                let mut operator = u16::from(byte);
                if byte == 12 {
                    operator = 1200 + u16::from(s.read_u8()?);
                }
                return Some(operator);
            }
            skip_number(byte, s);
        }
        None
    }

    /// Reads the operands of the operator `parse_next` found.
    fn parse_operands(&mut self) -> Option<()> {
        let mut s = Stream::new_at(self.data, self.operands_offset)?;
        self.operands_len = 0;
        let read = self.read_operands(&mut s);
        self.passed += s.offset - self.operands_offset;
        read
    }

    fn read_operands(&mut self, s: &mut Stream<'_>) -> Option<()> {
        while !s.at_end() {
            let byte = s.read_u8()?;
            if Self::is_operator(byte) {
                break;
            }
            self.operands[self.operands_len] = parse_number(byte, s)?;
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
pub(super) enum Charset<'a> {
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
    /// `seac_code_to_glyph_id`: the glyph that the standard encoding gives `code`, and the number
    /// of entries of the charset compared to find it.
    pub(super) fn seac_glyph(&self, code: u8) -> (Option<u16>, usize) {
        let sid = u16::from(STANDARD_ENCODING[usize::from(code)]);
        match self {
            // Only the string IDs up to 228 (zcaron) are in this charset, in order.
            Charset::IsoAdobe => ((code <= 228).then_some(sid), 0),
            Charset::Expert | Charset::ExpertSubset => (None, 0),
            charset => charset.sid_to_gid(sid),
        }
    }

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
