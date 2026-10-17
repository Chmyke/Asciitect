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
#[expect(dead_code, reason = "no CID-keyed font is written yet")]
pub(super) enum FdSelect {
    Format0,
    Format3,
}

/// The parts of a CFF table, laid out by [`Cff::otf`]: the Top DICT holds every offset and size
/// as a five byte integer, so where each part lies never depends on the values.
#[derive(Default)]
pub(super) struct Cff {
    /// The charstrings, glyph 0 (the missing glyph) first.
    pub charstrings: Vec<Vec<u8>>,
    pub global_subrs: Vec<Vec<u8>>,
    /// The local subroutines, in a Private DICT; none, and no Private DICT, when `None`.
    pub local_subrs: Option<Vec<Vec<u8>>>,
    /// The string ID of each glyph but the first, in a format 0 charset; the predefined ISO
    /// Adobe charset when `None`.
    pub charset: Option<Vec<u16>>,
    pub cid: Option<FdSelect>,
}

/// An INDEX of `items` with four byte offsets.
fn index(items: &[Vec<u8>]) -> Vec<u8> {
    let mut out = Vec::new();
    word(&mut out, items.len() as u16);
    if items.is_empty() {
        return out;
    }
    out.push(4);
    let mut offset = 1;
    long(&mut out, offset);
    for item in items {
        offset += item.len() as u32;
        long(&mut out, offset);
    }
    for item in items {
        out.extend_from_slice(item);
    }
    out
}

/// A DICT entry: `operands` as five byte integers, then the one-byte `operator`.
fn entry(operands: &[usize], operator: u8) -> Vec<u8> {
    let mut out = Vec::new();
    for &operand in operands {
        out.push(29);
        long(&mut out, operand as u32);
    }
    out.push(operator);
    out
}

impl Cff {
    /// The `CFF ` table: header, no names, the Top DICT, no strings, the global subroutines, the
    /// charstrings and what follows them.
    pub(super) fn table(&self) -> Vec<u8> {
        assert!(self.cid.is_none(), "no CID-keyed font is written yet");
        // After the header: no names, the Top DICT, no strings, the global subroutines. The
        // Top DICT holds the charstrings, the charset when there is one and the Private DICT
        // when there are local subroutines, each entry of a fixed length.
        let top_len = 6
            + 6 * usize::from(self.charset.is_some())
            + 11 * usize::from(self.local_subrs.is_some());
        let global_subrs = index(&self.global_subrs);
        let charstrings = index(&self.charstrings);
        let charset = self.charset.as_ref().map(|sids| {
            let mut out = vec![0]; // format 0
            for &sid in sids {
                word(&mut out, sid);
            }
            out
        });
        // The Private DICT only locates the local subroutines, which follow it at once.
        let private = self.local_subrs.as_ref().map(|_| entry(&[6], 19));
        let charstrings_at =
            4 + index(&[]).len() + (3 + 8 + top_len) + index(&[]).len() + global_subrs.len();
        let charset_at = charstrings_at + charstrings.len();
        let private_at = charset_at + charset.as_ref().map_or(0, Vec::len);
        let mut top = entry(&[charstrings_at], 17);
        if charset.is_some() {
            top.extend(entry(&[charset_at], 15));
        }
        if let Some(private) = &private {
            top.extend(entry(&[private.len(), private_at], 18));
        }
        assert_eq!(top.len(), top_len);
        let mut cff = vec![1, 0, 4, 1];
        cff.extend(index(&[]));
        cff.extend(index(&[top]));
        cff.extend(index(&[]));
        cff.extend(global_subrs);
        assert_eq!(cff.len(), charstrings_at);
        cff.extend(charstrings);
        cff.extend(charset.into_iter().flatten());
        if let (Some(private), Some(local_subrs)) = (private, &self.local_subrs) {
            cff.extend(private);
            cff.extend(index(local_subrs));
        }
        cff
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
