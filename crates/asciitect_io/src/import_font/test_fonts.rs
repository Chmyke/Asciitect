//! ROLE: Build tiny TrueType and OpenType fonts for the tests of the import.
//! WHY: The walk of ttf-parser is priced from the bytes of a font, so the tests need fonts whose
//! every byte they choose: a few hundred bytes, no outline but the ones a test writes.

pub(super) fn word(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

pub(super) fn long(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

/// A TrueType font of `glyphs` (glyph 0 is the missing one) where each `(character,
/// glyph)` pair is mapped one to one.
pub(super) fn font(glyphs: &[Vec<u8>], map: &[(char, u16)]) -> Vec<u8> {
    font_listed(glyphs, map, false)
}

/// The same font, its table directory sorted by tag or, when `reversed`, not.
pub(super) fn font_listed(glyphs: &[Vec<u8>], map: &[(char, u16)], reversed: bool) -> Vec<u8> {
    let outlines = glyf_tables(glyphs);
    sfnt(0x0001_0000, glyphs.len() as u16, map, outlines, reversed)
}

/// The `glyf` and `loca` tables of `glyphs`, glyph 0 first.
pub(super) fn glyf_tables(glyphs: &[Vec<u8>]) -> Vec<([u8; 4], Vec<u8>)> {
    let (mut glyf, mut loca) = (Vec::new(), Vec::new());
    for glyph in glyphs {
        long(&mut loca, glyf.len() as u32);
        glyf.extend_from_slice(glyph);
        glyf.resize(glyf.len().next_multiple_of(4), 0);
    }
    long(&mut loca, glyf.len() as u32);
    vec![(*b"glyf", glyf), (*b"loca", loca)]
}

/// A font of `count` glyphs drawn by the `outlines` tables, with the tables every font has.
pub(super) fn sfnt(
    version: u32,
    count: u16,
    map: &[(char, u16)],
    outlines: Vec<([u8; 4], Vec<u8>)>,
    reversed: bool,
) -> Vec<u8> {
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
    // A format 12 character map, one group per run of characters mapped to consecutive
    // glyphs.
    let mut groups: Vec<[u32; 3]> = Vec::new();
    for &(ch, glyph) in map {
        let (ch, glyph) = (ch as u32, u32::from(glyph));
        match groups.last_mut() {
            Some([first, last, start]) if *last + 1 == ch && *start + ch - *first == glyph => {
                *last = ch;
            }
            _ => groups.push([ch, ch, glyph]),
        }
    }
    let mut cmap = Vec::new();
    for value in [0, 1, 3, 10] {
        word(&mut cmap, value);
    }
    long(&mut cmap, 12);
    word(&mut cmap, 12);
    word(&mut cmap, 0);
    long(&mut cmap, 16 + 12 * groups.len() as u32);
    long(&mut cmap, 0);
    long(&mut cmap, groups.len() as u32);
    for group in groups {
        for value in group {
            long(&mut cmap, value);
        }
    }
    let mut tables = vec![
        (*b"cmap", cmap),
        (*b"head", head),
        (*b"hhea", hhea),
        (*b"hmtx", hmtx),
        (*b"maxp", maxp),
    ];
    tables.extend(outlines);
    tables.sort_by_key(|(tag, _)| *tag);
    if reversed {
        tables.reverse();
    }
    let mut out = Vec::new();
    long(&mut out, version);
    for value in [tables.len() as u16, 0, 0, 0] {
        word(&mut out, value);
    }
    let mut body = Vec::new();
    for (tag, data) in &tables {
        out.extend_from_slice(tag);
        long(&mut out, 0);
        long(&mut out, (12 + 16 * tables.len() + body.len()) as u32);
        long(&mut out, data.len() as u32);
        body.extend_from_slice(data);
        body.resize(body.len().next_multiple_of(4), 0);
    }
    out.extend(body);
    out
}

/// A number in a CFF charstring, from -1131 to 1131.
pub(super) fn number(out: &mut Vec<u8>, value: i32) {
    match value {
        -107..=107 => out.push((value + 139) as u8),
        108..=1131 => {
            out.extend_from_slice(&[((value - 108) / 256 + 247) as u8, (value - 108) as u8])
        }
        _ => out.extend_from_slice(&[((-value - 108) / 256 + 251) as u8, (-value - 108) as u8]),
    }
}

/// `values` as operands of a charstring, then the one-byte `operator`.
pub(super) fn op(values: &[i32], operator: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for &value in values {
        number(&mut out, value);
    }
    out.push(operator);
    out
}

/// The charstring operators that the tests write, by their codes.
pub(super) mod operator {
    pub const HSTEM: u8 = 1;
    pub const RLINETO: u8 = 5;
    pub const RRCURVETO: u8 = 8;
    pub const CALLSUBR: u8 = 10;
    pub const RETURN: u8 = 11;
    /// The first byte of a two-byte operator.
    pub const ESCAPE: u8 = 12;
    pub const ENDCHAR: u8 = 14;
    pub const HSTEMHM: u8 = 18;
    pub const HINTMASK: u8 = 19;
    pub const RMOVETO: u8 = 21;
    pub const VSTEMHM: u8 = 23;
    pub const CALLGSUBR: u8 = 29;
    /// The second byte of `ESCAPE FLEX`.
    pub const FLEX: u8 = 35;
}

/// An OpenType font whose CFF outlines are `charstrings`, glyph 0 first.
pub(super) fn cff_font(charstrings: &[Vec<u8>], map: &[(char, u16)]) -> Vec<u8> {
    let index = |items: &[Vec<u8>]| {
        let mut out = Vec::new();
        word(&mut out, items.len() as u16);
        if items.is_empty() {
            return out;
        }
        out.push(1); // one-byte offsets
        let mut offset = 1;
        out.push(offset);
        for item in items {
            offset += item.len() as u8;
            out.push(offset);
        }
        for item in items {
            out.extend_from_slice(item);
        }
        out
    };
    // Header, no names, a top DICT that only locates the charstrings, no strings, no
    // global subroutines: the charstrings start 17 bytes in.
    let mut cff = vec![1, 0, 4, 1];
    cff.extend(index(&[]));
    let mut top = Vec::new();
    number(&mut top, 17);
    top.push(17); // CharStrings
    cff.extend(index(&[top]));
    cff.extend(index(&[]));
    cff.extend(index(&[]));
    assert_eq!(cff.len(), 17);
    cff.extend(index(charstrings));
    sfnt(
        u32::from_be_bytes(*b"OTTO"),
        charstrings.len() as u16,
        map,
        vec![(*b"CFF ", cff)],
        false,
    )
}

/// How a CID-keyed font tells which Font DICT, and so which local subroutines, a glyph uses.
#[derive(Clone, Copy)]
pub(super) enum FdSelect {
    /// Format 0: one byte for each glyph.
    Format0,
    /// Format 3 with a range for each run of glyphs that use the same Font DICT: a single range
    /// when they all do.
    Format3,
    /// Format 3 with this many ranges of the same size, at least one and at most one for each
    /// glyph. A range uses the Font DICT of its first glyph.
    Format3Ranges(usize),
}

impl FdSelect {
    /// The FDSelect of a font of `glyphs` glyphs, where `fonts` tells the Font DICT of each glyph
    /// it lists: the others use the first.
    fn bytes(self, glyphs: usize, fonts: &[u8]) -> Vec<u8> {
        let font_of = |glyph: usize| fonts.get(glyph).copied().unwrap_or(0);
        let firsts: Vec<usize> = match self {
            Self::Format0 => {
                let mut out = vec![0];
                out.extend((0..glyphs).map(font_of));
                return out;
            }
            Self::Format3 => (0..glyphs)
                .filter(|&glyph| glyph == 0 || font_of(glyph) != font_of(glyph - 1))
                .collect(),
            Self::Format3Ranges(ranges) => {
                assert!((1..=glyphs).contains(&ranges));
                (0..ranges)
                    .map(|range| range * glyphs.div_ceil(ranges))
                    .collect()
            }
        };
        let mut out = vec![3];
        word(&mut out, firsts.len() as u16);
        for first in firsts {
            word(&mut out, first as u16);
            out.push(font_of(first));
        }
        // The sentinel that ends the last range.
        word(&mut out, glyphs as u16);
        out
    }
}

/// The parts of a CFF table, laid out by [`Cff::otf`]: the Top DICT holds every offset and size
/// as an operand of a fixed length (five bytes, whether an integer or a real number), so where
/// each part lies never depends on the values. The fields after `cid` only add to what the
/// plainest table has: some change how it is written (`offset_size`, `header_padding`,
/// `charset_format`, `real_operands`), the others what it holds (`predefined_charset`,
/// `top_dict_front`, `top_dict_back`, `more_local_subrs`, `fonts_of_glyphs`). Left at their
/// defaults they write the plainest table.
#[derive(Default)]
pub(super) struct Cff {
    /// The charstrings, glyph 0 (the missing glyph) first.
    pub charstrings: Vec<Vec<u8>>,
    pub global_subrs: Vec<Vec<u8>>,
    /// The local subroutines, in a Private DICT; none, and no Private DICT, when `None`. A
    /// CID-keyed font gives them to its first Font DICT.
    pub local_subrs: Option<Vec<Vec<u8>>>,
    /// Entries (operands, then operator) that the Private DICT holds in front of the one that
    /// locates the local subroutines: the parser passes over them.
    pub private_prefix: Vec<u8>,
    /// Entries that the Font DICTs of a CID-keyed font hold after their `Private` entry.
    pub font_dict_suffix: Vec<u8>,
    /// The string ID of each glyph but the first, in a charset of the format `charset_format`;
    /// the predefined ISO Adobe charset when `None`. A CID-keyed font has no predefined charset:
    /// it gets the identity (the glyph number is the CID) when this is `None`.
    pub charset: Option<Vec<u16>>,
    /// Makes the font CID-keyed: the FDSelect that it writes. Its first Font DICT holds the
    /// Private DICT, when there are local subroutines, and none otherwise.
    pub cid: Option<FdSelect>,
    /// The bytes of the offsets of every INDEX, from 1 to 4: 4 when `None`. An offset that does
    /// not fit them stops the test.
    pub offset_size: Option<u8>,
    /// The bytes that the header size tells the parser to pass over between the header and the
    /// Name INDEX.
    pub header_padding: usize,
    /// The format of the charset: 0 (a string ID for each glyph), 1 or 2 (ranges, with a count of
    /// one byte or of two).
    pub charset_format: u8,
    /// The number the Top DICT gives as charset instead of an offset: 0 (ISO Adobe), 1 (Expert)
    /// or 2 (Expert Subset). Not with a `charset`, and not in a CID-keyed font.
    pub predefined_charset: Option<u16>,
    /// Writes the operands of the DICTs as real numbers (operator 30, seven digits) instead of
    /// integers.
    pub real_operands: bool,
    /// Entries that the Top DICT holds first, and entries it holds last: when an operator is
    /// repeated, the parser keeps the last one.
    pub top_dict_front: Vec<u8>,
    pub top_dict_back: Vec<u8>,
    /// The local subroutines of the Font DICTs after the first, which a CID-keyed font has when
    /// this is not empty.
    pub more_local_subrs: Vec<Vec<Vec<u8>>>,
    /// The Font DICT of each glyph of a CID-keyed font, glyph 0 first; the first for the glyphs
    /// not listed.
    pub fonts_of_glyphs: Vec<u8>,
}

impl Cff {
    /// The `CFF ` table: header, no names, the Top DICT, no strings, the global subroutines, the
    /// charstrings and what follows them.
    pub(super) fn table(&self) -> Vec<u8> {
        match self.cid {
            Some(fd_select) => self.cid_table(fd_select),
            None => self.sid_table(),
        }
    }

    /// The header, and the bytes of padding that its size tells the parser to pass over.
    fn header(&self) -> Vec<u8> {
        let mut header = vec![1, 0, 4 + self.header_padding as u8, 1];
        header.resize(4 + self.header_padding, 0);
        header
    }

    /// An INDEX of `items`.
    fn index(&self, items: &[Vec<u8>]) -> Vec<u8> {
        let mut out = Vec::new();
        word(&mut out, items.len() as u16);
        if items.is_empty() {
            return out;
        }
        let size = usize::from(self.offset_size.unwrap_or(4));
        assert!((1..=4).contains(&size));
        out.push(size as u8);
        let put = |out: &mut Vec<u8>, offset: u64| {
            assert!(
                offset < 1 << (8 * size),
                "{offset} does not fit {size} bytes"
            );
            out.extend_from_slice(&(offset as u32).to_be_bytes()[4 - size..]);
        };
        let mut offset = 1;
        put(&mut out, offset);
        for item in items {
            offset += item.len() as u64;
            put(&mut out, offset);
        }
        for item in items {
            out.extend_from_slice(item);
        }
        out
    }

    /// A DICT entry: `operands` as five byte numbers, then the `operator`, of one byte or, from
    /// 1200, of two (12 and the byte that follows).
    fn entry(&self, operands: &[usize], operator: u16) -> Vec<u8> {
        let mut out = Vec::new();
        for &operand in operands {
            if self.real_operands {
                // Seven digits, two to a byte, then the nibble that ends the number.
                assert!(operand < 10_000_000);
                out.push(30);
                for digits in format!("{operand:07}").as_bytes().chunks(2) {
                    let low = digits.get(1).map_or(0xF, |digit| digit - b'0');
                    out.push((digits[0] - b'0') << 4 | low);
                }
            } else {
                out.push(29);
                long(&mut out, operand as u32);
            }
        }
        match operator {
            1200.. => out.extend([12, (operator - 1200) as u8]),
            _ => out.push(operator as u8),
        }
        out
    }

    /// A charset of the string IDs `sids`, in the format `charset_format`.
    fn charset_bytes(&self, sids: &[u16]) -> Vec<u8> {
        let mut out = vec![self.charset_format];
        if self.charset_format == 0 {
            for &sid in sids {
                word(&mut out, sid);
            }
            return out;
        }
        // A range for each run of consecutive string IDs: its first, and how many follow it.
        let longest = if self.charset_format == 1 {
            255
        } else {
            65_535
        };
        let mut ranges: Vec<(u16, u16)> = Vec::new();
        for &sid in sids {
            match ranges.last_mut() {
                Some((first, left))
                    if u32::from(*first) + u32::from(*left) + 1 == u32::from(sid)
                        && *left < longest =>
                {
                    *left += 1;
                }
                _ => ranges.push((sid, 0)),
            }
        }
        for (first, left) in ranges {
            word(&mut out, first);
            if self.charset_format == 1 {
                out.push(left as u8);
            } else {
                word(&mut out, left);
            }
        }
        out
    }

    fn sid_table(&self) -> Vec<u8> {
        let header = self.header();
        let global_subrs = self.index(&self.global_subrs);
        let charstrings = self.index(&self.charstrings);
        let charset = self.charset.as_deref().map(|sids| self.charset_bytes(sids));
        let private = self.local_subrs.is_some().then(|| self.private());
        let local_subrs = self.local_subrs.as_deref().map(|subrs| self.index(subrs));
        // The Top DICT, in an INDEX, with the places of the parts that follow it.
        let top = |charstrings_at, charset_at, private_at| {
            let mut top = self.top_dict_front.clone();
            top.extend(self.entry(&[charstrings_at], 17));
            match (&charset, self.predefined_charset) {
                (Some(_), None) => top.extend(self.entry(&[charset_at], 15)),
                (None, Some(number)) => top.extend(self.entry(&[usize::from(number)], 15)),
                (None, None) => {}
                (Some(_), Some(_)) => panic!("a charset and a predefined charset"),
            }
            if let Some(private) = &private {
                top.extend(self.entry(&[private.len(), private_at], 18));
            }
            top.extend(&self.top_dict_back);
            self.index(&[top])
        };
        // The fixed length of its operands means that measuring it with offsets of 0 is enough.
        let charstrings_at = header.len()
            + self.index(&[]).len()
            + top(0, 0, 0).len()
            + self.index(&[]).len()
            + global_subrs.len();
        let charset_at = charstrings_at + charstrings.len();
        let private_at = charset_at + charset.as_ref().map_or(0, Vec::len);
        let mut cff = header;
        cff.extend(self.index(&[]));
        cff.extend(top(charstrings_at, charset_at, private_at));
        cff.extend(self.index(&[]));
        cff.extend(global_subrs);
        assert_eq!(cff.len(), charstrings_at);
        cff.extend(charstrings);
        cff.extend(charset.into_iter().flatten());
        cff.extend(private.into_iter().flatten());
        cff.extend(local_subrs.into_iter().flatten());
        cff
    }

    /// A CID-keyed font: the Top DICT names the registry, the charset, the charstrings, the
    /// FDArray and the FDSelect; the Private DICTs and the local subroutines, for each Font DICT
    /// that has some, sit between the FDSelect and the FDArray.
    fn cid_table(&self, fd_select: FdSelect) -> Vec<u8> {
        assert!(self.predefined_charset.is_none());
        let glyphs = self.charstrings.len();
        let header = self.header();
        let global_subrs = self.index(&self.global_subrs);
        let charstrings = self.index(&self.charstrings);
        let identity: Vec<u16> = (1..glyphs as u16).collect();
        let charset = self.charset_bytes(self.charset.as_deref().unwrap_or(&identity));
        let fd_select = fd_select.bytes(glyphs, &self.fonts_of_glyphs);
        let top = |charset_at, charstrings_at, fd_array_at, fd_select_at| {
            let mut top = self.top_dict_front.clone();
            // The registry, the ordering and the supplement.
            top.extend(self.entry(&[391, 392, 0], 1230));
            top.extend(self.entry(&[charset_at], 15));
            top.extend(self.entry(&[charstrings_at], 17));
            top.extend(self.entry(&[fd_array_at], 1236));
            top.extend(self.entry(&[fd_select_at], 1237));
            top.extend(&self.top_dict_back);
            self.index(&[top])
        };
        let charstrings_at = header.len()
            + self.index(&[]).len()
            + top(0, 0, 0, 0).len()
            + self.index(&[]).len()
            + global_subrs.len();
        let charset_at = charstrings_at + charstrings.len();
        let fd_select_at = charset_at + charset.len();
        // Each Font DICT locates its Private DICT, which locates the local subroutines that
        // follow it.
        let mut after = fd_select_at + fd_select.len();
        let mut privates = Vec::new();
        let mut font_dicts = Vec::new();
        let local_subrs = std::iter::once(self.local_subrs.as_deref()).chain(
            self.more_local_subrs
                .iter()
                .map(|subrs| Some(subrs.as_slice())),
        );
        for subrs in local_subrs {
            let mut font_dict = Vec::new();
            if let Some(subrs) = subrs {
                let private = self.private();
                font_dict.extend(self.entry(&[private.len(), after], 18));
                let subrs = self.index(subrs);
                after += private.len() + subrs.len();
                privates.extend(private);
                privates.extend(subrs);
            }
            font_dict.extend(&self.font_dict_suffix);
            font_dicts.push(font_dict);
        }
        let fd_array_at = after;
        let mut cff = header;
        cff.extend(self.index(&[]));
        cff.extend(top(charset_at, charstrings_at, fd_array_at, fd_select_at));
        cff.extend(self.index(&[]));
        cff.extend(global_subrs);
        assert_eq!(cff.len(), charstrings_at);
        cff.extend(charstrings);
        cff.extend(charset);
        cff.extend(fd_select);
        cff.extend(privates);
        assert_eq!(cff.len(), fd_array_at);
        cff.extend(self.index(&font_dicts));
        cff
    }

    /// The Private DICT, which only locates the local subroutines, and they follow it at once.
    fn private(&self) -> Vec<u8> {
        let mut private = self.private_prefix.clone();
        private.extend(self.entry(&[self.private_prefix.len() + 6], 19));
        private
    }

    /// A complete OpenType font, `OTTO`, drawn by this table, where each `(character, glyph)`
    /// pair of `map` is mapped.
    pub(super) fn otf(&self, map: &[(char, u16)]) -> Vec<u8> {
        sfnt(
            u32::from_be_bytes(*b"OTTO"),
            self.charstrings.len() as u16,
            map,
            vec![(*b"CFF ", self.table())],
            false,
        )
    }
}

/// The number to push so that a call reaches subroutine `index` of an INDEX of `count`
/// subroutines: the parser adds a bias of 107, 1131 or 32768 according to that count.
pub(super) fn biased(index: usize, count: usize) -> i32 {
    let bias = match count {
        0..1240 => 107,
        1240..33900 => 1131,
        _ => 32768,
    };
    index as i32 - bias
}

/// The result of `work`, run on a thread of its own so that a test of a trap fails instead of
/// blocking when `work` does not answer within `seconds`. The thread of work that never answers
/// is left running: it ends with the test process.
pub(super) fn within<T: Send + 'static>(
    seconds: u64,
    work: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(std::time::Duration::from_secs(seconds)) {
        Ok(Ok(value)) => value,
        Ok(Err(panic)) => std::panic::resume_unwind(panic),
        Err(_) => panic!("did not finish within {seconds} s"),
    }
}
