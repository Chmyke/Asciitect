//! ROLE: Damaged TrueType and OpenType fonts, made from sound ones by a generator with fixed
//! seeds: the import answers with an error or a font, never with a panic, and the walk of
//! `charstrings` stays above what ttf-parser really does.
//! WHY: The other readers have their fuzz in `tests/fuzz.rs`. This one is a module of unit tests
//! because its differential property needs the mirror of `charstrings`, which is private: it
//! compares, on each damaged font, what the mirror counts with what ttf-parser draws.
//! INVARIANTS: For a damaged OpenType font that ttf-parser outlines from its `CFF ` table, the
//! mirror reads the same table; a glyph that ttf-parser draws is a walk that `Finished`, and
//! counts at least one unit for each outline command. A walk over the limit is not given to
//! ttf-parser: that is what the limit is for.

use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};

use ttf_parser::{Face, GlyphId};

use super::charstrings::{Charstrings, End, Walk};
use super::outline::Outline;
use super::test_fonts::operator::*;
use super::test_fonts::{Cff, FdSelect, biased, op, sfnt, within};
use super::{
    Budget, MAX_CFF_GLYPH_WALK, MAX_RASTER_PIXELS, MAX_TOTAL_COMMANDS, Outlines, Pricing, rasterize,
};
use crate::{ImportError, ImportOptions, import_ttf};

/// The most glyphs of a damaged font that a case draws.
const GLYPHS_PER_CASE: u16 = 300;

/// Xorshift, as in `tests/fuzz.rs`: the same seed gives the same cases everywhere.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}

/// A change to a sound file.
#[derive(Clone, Copy, Debug)]
enum Edit {
    Flip { at: usize, bit: u8 },
    Set { at: usize, byte: u8 },
}

/// How a sound file is damaged. A failing test shows it, which is enough to make the same copy
/// again.
#[derive(Clone, Debug)]
enum Damage {
    /// The file cut after this many bytes.
    Cut(usize),
    Edits(Vec<Edit>),
}

impl Damage {
    /// One to four edits of a file of `len` bytes: a bit flipped or, when `bytes` is not empty
    /// and for one edit in two, a byte replaced by one of them.
    fn random(len: usize, bytes: &[u8], rng: &mut Rng) -> Self {
        let edits = (0..1 + rng.below(4)).map(|_| {
            let at = rng.below(len);
            if !bytes.is_empty() && rng.below(2) == 1 {
                let byte = bytes[rng.below(bytes.len())];
                Edit::Set { at, byte }
            } else {
                let bit = rng.below(8) as u8;
                Edit::Flip { at, bit }
            }
        });
        Self::Edits(edits.collect())
    }

    fn apply(&self, sound: &[u8]) -> Vec<u8> {
        match self {
            Self::Cut(len) => sound[..*len].to_vec(),
            Self::Edits(edits) => {
                let mut damaged = sound.to_vec();
                for edit in edits {
                    match *edit {
                        Edit::Flip { at, bit } => damaged[at] ^= 1 << bit,
                        Edit::Set { at, byte } => damaged[at] = byte,
                    }
                }
                damaged
            }
        }
    }
}

/// What a failing test shows: the font that was damaged, and how.
struct Case {
    font: &'static str,
    /// Whether the damage is to the whole file or only to its `CFF ` table.
    whole_file: bool,
    damage: Damage,
}

impl fmt::Display for Case {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let target = if self.whole_file {
            "the file"
        } else {
            "the CFF table"
        };
        write!(f, "{:?}, {target} damaged: {:?}", self.font, self.damage)
    }
}

/// Runs `check` and fails, showing `case`, if it panics or reports a violation. A panic shows its
/// text.
fn judge<T>(case: &Case, check: impl FnOnce() -> Result<T, String>) -> T {
    match catch_unwind(AssertUnwindSafe(check)) {
        Ok(Ok(value)) => value,
        Ok(Err(violation)) => panic!("{violation}\n  case: {case}"),
        Err(panic) => {
            let text = match (panic.downcast_ref::<&str>(), panic.downcast_ref::<String>()) {
                (Some(text), _) => (*text).to_owned(),
                (None, Some(text)) => text.clone(),
                (None, None) => "(no text)".to_owned(),
            };
            panic!("a panic: {text}\n  case: {case}")
        }
    }
}

/// What `rasterize` makes of each of the first glyphs of the font in `bytes`, with a budget of
/// its own for each, as an import gives them: whether it has ink, or why it was refused. `None`
/// when the parser refuses the font.
fn draw_glyphs(bytes: &[u8]) -> Option<Vec<Result<bool, ImportError>>> {
    let face = Face::parse(bytes, 0).ok()?;
    let options = ImportOptions::default();
    // As in `FontImportJob`.
    let scale = options.pixel_height / f32::from(face.units_per_em());
    let ascent = f32::from(face.ascender()) * scale;
    let descent = f32::from(face.descender()) * scale;
    let baseline = (options.cell_h as f32 - (ascent - descent)) / 2.0 + ascent;
    let pricing = Pricing::new(&face);
    let drawn = (0..face.number_of_glyphs().min(GLYPHS_PER_CASE)).map(|id| {
        let mut budget = Budget {
            pixels: MAX_RASTER_PIXELS,
            commands: MAX_TOTAL_COMMANDS,
            walk: Outlines::of(&face).total_walk(),
        };
        let bits = rasterize(
            &face,
            &pricing,
            GlyphId(id),
            scale,
            baseline,
            options,
            &mut budget,
        );
        bits.map(|bits| bits.contains(&true))
    });
    Some(drawn.collect())
}

const ABEL: &[u8] = include_bytes!("../../assets/Abel-Regular.ttf");
/// The number of cuts of the TrueType font.
const CUTS: usize = 64;

#[test]
fn damaged_truetype_fonts_are_refused_or_drawn_without_panicking() {
    within(120, || {
        // Cuts evenly spaced, then files with one to four bits flipped.
        let mut damages: Vec<Damage> = (0..CUTS)
            .map(|n| Damage::Cut(ABEL.len() * n / CUTS))
            .collect();
        let mut rng = Rng(0x5eed_0004);
        damages.extend((0..300).map(|_| Damage::random(ABEL.len(), &[], &mut rng)));
        let (mut parsed, mut glyphs, mut inked, mut refused) = (0, 0, 0, 0);
        for damage in &damages {
            let case = Case {
                font: "Abel-Regular",
                whole_file: true,
                damage: damage.clone(),
            };
            let damaged = damage.apply(ABEL);
            let drawn = judge(&case, || Ok(draw_glyphs(&damaged)));
            let Some(drawn) = drawn else { continue };
            parsed += 1;
            glyphs += drawn.len();
            inked += drawn.iter().filter(|glyph| **glyph == Ok(true)).count();
            refused += drawn.iter().filter(|glyph| glyph.is_err()).count();
        }
        // The whole import, on eight of the files with flipped bits: it looks up every Unicode
        // scalar, which takes about a second in debug, and `rasterize` above has drawn every
        // glyph of every file.
        let flipped = &damages[CUTS..];
        for damage in flipped.iter().step_by(flipped.len().div_ceil(8)) {
            let case = Case {
                font: "Abel-Regular",
                whole_file: true,
                damage: damage.clone(),
            };
            let damaged = damage.apply(ABEL);
            let _ = judge(&case, || Ok(import_ttf(&damaged, ImportOptions::default())));
        }
        // The cases reach the drawing: most files are still fonts, and most of what they hold is
        // drawn.
        assert!(parsed > 200, "{parsed} files parsed");
        assert!(
            inked > glyphs * 9 / 10,
            "{inked} glyphs with ink of {glyphs}"
        );
        assert!(
            refused < glyphs / 100,
            "{refused} glyphs refused of {glyphs}"
        );
    });
}

/// The layout of the glyphs of the sound OpenType fonts.
#[derive(Clone, Copy, PartialEq)]
enum Layout {
    /// Glyphs 1 to 5 draw, and a charset gives their string IDs.
    Compact,
    /// A glyph has the number of its string ID, as the predefined ISO Adobe charset says, and the
    /// `seac` glyph names its accent by the code 194, string ID 125: the glyphs that draw are
    /// among 129.
    IsoAdobe,
    /// The same, with the `seac` glyph naming its accent by the code 66, string ID 35: 39
    /// glyphs, which a case walks faster.
    IsoAdobeShort,
}

/// The glyphs of a sound font, and what the characters it maps are.
struct Glyphs {
    charstrings: Vec<Vec<u8>>,
    /// The string ID of each glyph but the first, for a font that names them.
    charset: Vec<u16>,
    map: Vec<(char, u16)>,
    /// The glyphs that draw, in this order: a base, an accent, the two together by `seac`, one
    /// with a width and a local subroutine, one with curves and a local subroutine.
    ink: [u16; 5],
}

/// Two global subroutines: the second calls the first, which draws the accent.
fn global_subrs() -> Vec<Vec<u8>> {
    vec![
        [
            op(&[250, 600], RMOVETO),
            op(&[200, 0, -100, 150], RLINETO),
            vec![RETURN],
        ]
        .concat(),
        [op(&[biased(0, 2)], CALLGSUBR), vec![RETURN]].concat(),
    ]
}

/// A subroutine that ttf-parser cannot walk: it stops at the reserved operator 0.
fn poison() -> Vec<u8> {
    vec![0, RETURN]
}

/// The local subroutines of a font with string IDs, or of the first Font DICT of a CID-keyed
/// one: 0 draws a triangle and calls 1, which draws a line. 2 draws two lines, except in a
/// CID-keyed font, where it is `poison`: the second Font DICT has a 2 that draws, so that a glyph
/// which takes the wrong Font DICT fails.
fn local_subrs(cid: bool) -> Vec<Vec<u8>> {
    let triangle = [
        op(&[100, 100], RMOVETO),
        op(&[500, 0, -250, 500], RLINETO),
        op(&[biased(1, 3)], CALLSUBR),
        vec![RETURN],
    ]
    .concat();
    let line = [op(&[0, -100], RLINETO), vec![RETURN]].concat();
    let two_lines = [op(&[0, -100, 100, 0], RLINETO), vec![RETURN]].concat();
    vec![triangle, line, if cid { poison() } else { two_lines }]
}

/// The local subroutines of the second Font DICT: 0 draws, 1 is `poison` where the first Font
/// DICT has a line, 2 draws and calls 3, which the first Font DICT does not have.
fn other_local_subrs() -> Vec<Vec<u8>> {
    let polyline = [
        op(&[100, 100], RMOVETO),
        op(&[600, 0, 0, 300, -600, 0], RLINETO),
        vec![RETURN],
    ]
    .concat();
    let deep = [
        op(&[0, -100], RLINETO),
        op(&[biased(3, 4)], CALLSUBR),
        vec![RETURN],
    ]
    .concat();
    let line = [op(&[100, 0], RLINETO), vec![RETURN]].concat();
    vec![polyline, poison(), deep, line]
}

fn sound_glyphs(layout: Layout) -> Glyphs {
    // One stem, a mask of one byte (here the code of `return`: read as an operator, it would end
    // the glyph), then the two local subroutines that draw a triangle and a line.
    let plain = [
        op(&[0, 100], HSTEM),
        vec![HINTMASK, RETURN],
        op(&[biased(0, 3)], CALLSUBR),
        op(&[biased(1, 3)], CALLSUBR),
        vec![ENDCHAR],
    ]
    .concat();
    // A call of a global subroutine that calls another one.
    let accent = [op(&[biased(1, 2)], CALLGSUBR), vec![ENDCHAR]].concat();
    // `adx ady bchar achar endchar`: the codes 65, 194 and 66 of the standard encoding are the
    // string IDs 34, 125 and 35.
    let accent_code = if layout == Layout::IsoAdobeShort {
        66
    } else {
        194
    };
    let seac = op(&[0, 0, 65, accent_code], ENDCHAR);
    // A width in front of the move.
    let local = [
        op(&[450, 50, 50], RMOVETO),
        op(&[biased(2, 3)], CALLSUBR),
        vec![ENDCHAR],
    ]
    .concat();
    // A curve, a flex and a call.
    let curve = [
        op(&[100, 100], RMOVETO),
        op(&[100, 0, 100, 100, 0, 100], RRCURVETO),
        op(&[50, 0, 50, 50, 50, 0, 50, 0, 50, -50, 50, 0, 50], ESCAPE),
        vec![FLEX],
        op(&[biased(2, 3)], CALLSUBR),
        vec![ENDCHAR],
    ]
    .concat();
    let drawing = [plain, accent, seac, local, curve];
    let (charstrings, ink) = match layout {
        Layout::Compact => {
            let missing = vec![vec![ENDCHAR]];
            ([missing, drawing.to_vec()].concat(), [1, 2, 3, 4, 5])
        }
        Layout::IsoAdobe | Layout::IsoAdobeShort => {
            let (ink, count) = if layout == Layout::IsoAdobe {
                ([34, 125, 126, 127, 128], 129)
            } else {
                ([34, 35, 36, 37, 38], 39)
            };
            let mut charstrings = vec![vec![ENDCHAR]; count];
            for (id, glyph) in ink.into_iter().zip(drawing) {
                charstrings[usize::from(id)] = glyph;
            }
            (charstrings, ink)
        }
    };
    Glyphs {
        charstrings,
        charset: vec![34, 125, 35, 36, 37],
        map: ink
            .into_iter()
            .zip('A'..='E')
            .map(|(id, ch)| (ch, id))
            .collect(),
        ink,
    }
}

/// A sound OpenType font, and what its glyphs do while it is sound.
struct Base {
    name: &'static str,
    /// The `CFF ` table, and the whole file around it.
    table: Vec<u8>,
    file: Vec<u8>,
    map: Vec<(char, u16)>,
    glyphs: u16,
    /// The glyphs that ttf-parser draws, and the glyphs on which it fails. The others are blank.
    drawn: Vec<u16>,
    failing: Vec<u16>,
    /// The glyphs among the drawn ones that have ink at 14 pixels per em: the others draw lines.
    inked: Vec<u16>,
}

impl Base {
    /// The font drawn by `cff`, where each `(character, glyph)` pair of `map` is mapped.
    fn new(
        name: &'static str,
        cff: &Cff,
        map: Vec<(char, u16)>,
        drawn: Vec<u16>,
        failing: Vec<u16>,
        inked: Vec<u16>,
    ) -> Self {
        let mut base = Self {
            name,
            table: cff.table(),
            file: Vec::new(),
            map,
            glyphs: cff.charstrings.len() as u16,
            drawn,
            failing,
            inked,
        };
        base.file = base.font_around(base.table.clone());
        base
    }

    /// A font of the glyphs of this one, around another `CFF ` table.
    fn font_around(&self, table: Vec<u8>) -> Vec<u8> {
        let tables = vec![(*b"CFF ", table)];
        sfnt(
            u32::from_be_bytes(*b"OTTO"),
            self.glyphs,
            &self.map,
            tables,
            false,
        )
    }
}

/// A font of the glyphs of `layout`, string-keyed or, with `cid`, CID-keyed with two Font DICTs
/// that `cid` tells the glyphs how to choose from. `set` lays the table out. `seac_draws` tells
/// whether the `seac` glyph finds its base and its accent: not with an Expert charset.
fn base(
    name: &'static str,
    layout: Layout,
    cid: Option<FdSelect>,
    seac_draws: bool,
    set: impl FnOnce(&mut Cff),
) -> Base {
    let glyphs = sound_glyphs(layout);
    let mut cff = Cff {
        charstrings: glyphs.charstrings,
        global_subrs: global_subrs(),
        local_subrs: Some(local_subrs(cid.is_some())),
        charset: (layout == Layout::Compact).then_some(glyphs.charset),
        cid,
        ..Cff::default()
    };
    if cid.is_some() {
        cff.more_local_subrs = vec![other_local_subrs()];
        // The first Font DICT has the glyphs up to the one with the width, the second the others.
        cff.fonts_of_glyphs = vec![0, 0, 0, 0, 1, 1];
    }
    set(&mut cff);
    let mut drawn = glyphs.ink.to_vec();
    let mut failing = Vec::new();
    if !seac_draws {
        drawn.retain(|&id| id != glyphs.ink[2]);
        failing.push(glyphs.ink[2]);
    }
    let inked = (glyphs.ink[..3].iter().copied())
        .filter(|id| drawn.contains(id))
        .collect();
    Base::new(name, &cff, glyphs.map, drawn, failing, inked)
}

/// A glyph that calls the local subroutine `call`, among 14, then ends with `end`: 0 draws a line;
/// 1 and 2 are the tops of two towers, where each subroutine calls the next one several times and
/// the last draws a line. A call of 1 is a long walk (243 lines, about 2 000 units), a call of 2
/// is a walk over the limit (46 656 lines). The font calls 0 and nothing else: a change of one bit
/// in the number of the call is enough to send the glyph up a tower. With an `end` other than
/// `ENDCHAR` the glyph fails once it has drawn.
fn tower(call: usize, end: u8) -> Base {
    const COUNT: usize = 14;
    let mut subrs = vec![vec![RETURN]; COUNT];
    subrs[0] = [op(&[10, 0], RLINETO), vec![RETURN]].concat();
    let short = [1, 3, 4, 5, 6, 7].as_slice();
    let long = [2, 8, 9, 10, 11, 12, 13].as_slice();
    for (tower, fan_out) in [(short, 3), (long, 6)] {
        for (level, &index) in tower.iter().enumerate() {
            subrs[index] = match tower.get(level + 1) {
                Some(&next) => {
                    let call = op(&[biased(next, COUNT)], CALLSUBR);
                    [call.repeat(fan_out), vec![RETURN]].concat()
                }
                None => subrs[0].clone(),
            };
        }
    }
    let glyph = [
        op(&[100, 100], RMOVETO),
        op(&[biased(call, COUNT)], CALLSUBR),
        vec![end],
    ]
    .concat();
    let cff = Cff {
        local_subrs: Some(subrs),
        charstrings: vec![vec![ENDCHAR], glyph],
        ..Cff::default()
    };
    let name = "string IDs, glyph that calls a subroutine, towers of subroutines it does not call";
    let (drawn, failing) = if end == ENDCHAR {
        (vec![1], vec![])
    } else {
        (vec![], vec![1])
    };
    Base::new(name, &cff, vec![('A', 1)], drawn, failing, vec![])
}

/// The sound fonts, laid out in the ways that the damage alone would rarely reach. The comments
/// name the code of the mirror that each one is there for.
fn bases() -> Vec<Base> {
    use FdSelect::*;
    use Layout::*;
    vec![
        base(
            "string IDs, charset of format 0",
            Compact,
            None,
            true,
            |_| {},
        ),
        // INDEX offsets of one byte, and a charset of ranges of a count of one byte.
        base(
            "string IDs, 1 byte offsets, charset of format 1",
            Compact,
            None,
            true,
            |cff| {
                cff.offset_size = Some(1);
                cff.charset_format = 1;
            },
        ),
        // Offsets of two bytes, ranges of a count of two bytes, and real numbers in the DICTs.
        base(
            "string IDs, 2 byte offsets, charset of format 2, real numbers",
            Compact,
            None,
            true,
            |cff| {
                cff.offset_size = Some(2);
                cff.charset_format = 2;
                cff.real_operands = true;
            },
        ),
        // Offsets of three bytes, no charset operator (the ISO Adobe charset), a header size
        // above 4.
        base(
            "string IDs, 3 byte offsets, ISO Adobe charset left out, header of 8 bytes",
            IsoAdobe,
            None,
            true,
            |cff| {
                cff.offset_size = Some(3);
                cff.header_padding = 4;
            },
        ),
        base(
            "string IDs, ISO Adobe charset",
            IsoAdobeShort,
            None,
            true,
            |cff| {
                cff.offset_size = Some(2);
                cff.predefined_charset = Some(0);
            },
        ),
        // The predefined charsets that name no glyph for a `seac`; operators repeated in the Top
        // DICT, the last one standing.
        base(
            "string IDs, Expert charset, operators repeated before",
            IsoAdobeShort,
            None,
            false,
            |cff| {
                cff.predefined_charset = Some(1);
                // A CharStrings offset of 1, a charset at 3, a Private DICT of nothing.
                cff.top_dict_front = [vec![140, 17], vec![142, 15], vec![139, 139, 18]].concat();
            },
        ),
        base(
            "string IDs, Expert Subset charset",
            IsoAdobeShort,
            None,
            false,
            |cff| {
                cff.predefined_charset = Some(2);
            },
        ),
        base(
            "string IDs, Expert Subset charset replaced by ISO Adobe after",
            IsoAdobeShort,
            None,
            true,
            |cff| {
                cff.predefined_charset = Some(2);
                cff.top_dict_back = vec![139, 15];
            },
        ),
        base(
            "CID, FDSelect of format 0, charset of format 0",
            Compact,
            Some(Format0),
            true,
            |_| {},
        ),
        base(
            "CID, 2 byte offsets, FDSelect of format 3, charset of format 1",
            Compact,
            Some(Format3),
            true,
            |cff| {
                cff.offset_size = Some(2);
                cff.charset_format = 1;
            },
        ),
        base(
            "CID, 3 byte offsets, FDSelect of 3 ranges, charset of format 2, real numbers, header of 6 bytes",
            Compact,
            Some(Format3Ranges(3)),
            true,
            |cff| {
                cff.offset_size = Some(3);
                cff.charset_format = 2;
                cff.real_operands = true;
                cff.header_padding = 2;
            },
        ),
        // Widths in the Private DICT (the first one a real number), and an entry after the
        // `Private` entry of the Font DICTs.
        base(
            "CID, 1 byte offsets, widths in the Private DICT, entry after Private",
            Compact,
            Some(Format0),
            true,
            |cff| {
                cff.offset_size = Some(1);
                cff.private_prefix = vec![30, 0x1A, 0x5F, 20, 142, 21];
                cff.font_dict_suffix = vec![139, 139, 18];
            },
        ),
        // A walk long enough that damage brings it over the limit.
        tower(0, ENDCHAR),
    ]
}

/// What the mirror and ttf-parser were seen to do.
#[derive(Default)]
struct Seen {
    /// Fonts that ttf-parser accepts.
    parsed: usize,
    /// Fonts outlined from a `CFF ` table that both read.
    read: usize,
    /// Glyphs whose walk is over the limit, so that ttf-parser is not asked.
    over_limit: usize,
    /// Glyphs ttf-parser draws.
    drawn: usize,
}

impl Seen {
    fn add(&mut self, other: &Seen) {
        self.parsed += other.parsed;
        self.read += other.read;
        self.over_limit += other.over_limit;
        self.drawn += other.drawn;
    }
}

/// The property of the module, for the font in `bytes`; an error says how it fails.
fn check_font(bytes: &[u8]) -> Result<Seen, String> {
    let mut seen = Seen::default();
    let Ok(face) = Face::parse(bytes, 0) else {
        return Ok(seen);
    };
    seen.parsed = 1;
    if face.tables().glyf.is_some() {
        return Ok(seen);
    }
    let mirror = Charstrings::new(&face);
    if mirror.is_some() != face.tables().cff.is_some() {
        return Err("the mirror does not read the table that ttf-parser reads".to_owned());
    }
    let Some(mirror) = mirror else {
        return Ok(seen);
    };
    seen.read = 1;
    for id in (0..face.number_of_glyphs().min(GLYPHS_PER_CASE)).map(GlyphId) {
        let walk = mirror.walk(id, MAX_CFF_GLYPH_WALK);
        if walk.end == End::OverLimit {
            // The count stops just above the limit, so that it cannot grow without end.
            if walk.cost != MAX_CFF_GLYPH_WALK + 1 {
                return Err(format!(
                    "glyph {}: over the limit, the walk is {walk:?}",
                    id.0
                ));
            }
            seen.over_limit += 1;
            continue;
        }
        // The limit only cuts a walk short: the least limit that lets it end changes nothing, and
        // one unit less stops it just above, as the limit of an import would. A glyph without a
        // charstring costs nothing, and there is nothing to cut.
        let cut = Walk {
            cost: walk.cost,
            end: End::OverLimit,
        };
        let least = mirror.walk(id, walk.cost);
        if least != walk || (walk.cost > 0 && mirror.walk(id, walk.cost - 1) != cut) {
            return Err(format!(
                "glyph {}: the limit changes the walk {walk:?}",
                id.0
            ));
        }
        let mut outline = Outline::default();
        let drawn = face.outline_glyph(id, &mut outline).is_some();
        // ttf-parser hands its commands to the builder as it goes, so a glyph it fails on has
        // them too, up to the failure; the walk stops there or later.
        if outline.command_count() > walk.cost {
            return Err(format!(
                "glyph {}: {} outline commands, the walk is {walk:?}",
                id.0,
                outline.command_count()
            ));
        }
        if !drawn {
            continue;
        }
        seen.drawn += 1;
        if walk.end != End::Finished {
            return Err(format!(
                "glyph {}: ttf-parser draws it, the walk is {walk:?}",
                id.0
            ));
        }
    }
    Ok(seen)
}

#[test]
fn the_sound_opentype_fonts_are_drawn_as_they_are_built_to_be() {
    for base in bases() {
        let name = base.name;
        let seen = check_font(&base.file).unwrap_or_else(|violation| panic!("{name}: {violation}"));
        assert_eq!((seen.parsed, seen.read), (1, 1), "{name}");
        assert_eq!(seen.drawn, base.drawn.len(), "{name}");
        let face = Face::parse(&base.file, 0).unwrap();
        let mirror = Charstrings::new(&face).unwrap();
        for id in 0..base.glyphs {
            let walk = mirror.walk(GlyphId(id), MAX_CFF_GLYPH_WALK);
            let drawn = face.outline_glyph(GlyphId(id), &mut Outline::default());
            let (is_drawn, end) = match id {
                _ if base.drawn.contains(&id) => (true, End::Finished),
                _ if base.failing.contains(&id) => (false, End::Failed),
                _ => (false, End::Finished),
            };
            assert_eq!(
                (drawn.is_some(), walk.end),
                (is_drawn, end),
                "{name}, glyph {id}"
            );
        }
        // The base, the accent and the two together have ink.
        let ink = draw_glyphs(&base.file).unwrap();
        for id in &base.inked {
            assert_eq!(ink[usize::from(*id)], Ok(true), "{name}, glyph {id}");
        }
    }
}

/// The bytes that replace one in a damaged table: operators of charstrings and of DICTs, and
/// the first bytes of numbers.
const REPLACEMENTS: [u8; 10] = [10, 11, 12, 14, 19, 20, 28, 29, 139, 255];

#[test]
fn damaged_opentype_fonts_are_refused_or_drawn_as_the_walk_predicts() {
    within(120, || {
        let bases = bases();
        let mut seen = Seen::default();
        let mut run = |base: &Base, whole_file: bool, damage: Damage| {
            let sound = if whole_file { &base.file } else { &base.table };
            let damaged = damage.apply(sound);
            let font = if whole_file {
                damaged
            } else {
                base.font_around(damaged)
            };
            let case = Case {
                font: base.name,
                whole_file,
                damage,
            };
            seen.add(&judge(&case, || check_font(&font)));
        };
        // Every cut of the table, 48 cuts of the file, and every edit alone of every byte of the
        // table: each of its bits flipped, and the byte replaced by each of the replacements.
        for base in &bases {
            for len in 0..base.table.len() {
                run(base, false, Damage::Cut(len));
            }
            for n in 0..48 {
                run(base, true, Damage::Cut(base.file.len() * n / 48));
            }
            for at in 0..base.table.len() {
                let flips = (0..8).map(|bit| Edit::Flip { at, bit });
                let sets = REPLACEMENTS.iter().map(|&byte| Edit::Set { at, byte });
                for edit in flips.chain(sets) {
                    run(base, false, Damage::Edits(vec![edit]));
                }
            }
        }
        // 3 000 copies, spread over the fonts, with one to four edits: mostly in the table, where
        // the mirror reads, and one in four in the file.
        let mut rng = Rng(0x5eed_0005);
        for n in 0..3000 {
            let base = &bases[n % bases.len()];
            let whole_file = rng.below(4) == 0;
            let len = if whole_file {
                base.file.len()
            } else {
                base.table.len()
            };
            run(
                base,
                whole_file,
                Damage::random(len, &REPLACEMENTS, &mut rng),
            );
        }
        // The cases reach what they are there for: the mirror reads many of the damaged tables,
        // ttf-parser draws glyphs of them, and a few walks go over the limit.
        assert!(seen.read > 50_000, "{} fonts read by the mirror", seen.read);
        assert!(seen.drawn > 200_000, "{} glyphs drawn", seen.drawn);
        assert!(seen.over_limit > 0, "no walk over the limit");
    });
}

#[test]
fn the_towers_are_long_walks_that_only_damage_reaches() {
    let walk = |call| {
        let base = tower(call, ENDCHAR);
        let face = Face::parse(&base.file, 0).unwrap();
        let mirror = Charstrings::new(&face).unwrap();
        mirror.walk(GlyphId(1), MAX_CFF_GLYPH_WALK)
    };
    let (line, short, long) = (walk(0), walk(1), walk(2));
    assert_eq!(line.end, End::Finished);
    assert!(line.cost < 20, "{line:?}");
    assert_eq!(short.end, End::Finished);
    assert!((1000..5000).contains(&short.cost), "{short:?}");
    assert_eq!(long.end, End::OverLimit);
    // ttf-parser draws the lines of the short tower, and the mirror counts more units than it.
    let seen = check_font(&tower(1, ENDCHAR).file).unwrap();
    assert_eq!(seen.drawn, 1);
}

#[test]
fn a_glyph_that_fails_after_it_drew_has_cost_what_it_drew() {
    // The glyph of the short tower ends with a reserved operator. ttf-parser has handed its
    // commands to the builder when it fails, and draws nothing: the walk, which fails at the same
    // operator, has counted at least as many units.
    let base = tower(1, 0);
    let face = Face::parse(&base.file, 0).unwrap();
    let mut outline = Outline::default();
    assert!(face.outline_glyph(GlyphId(1), &mut outline).is_none());
    assert!(outline.command_count() > 240, "{}", outline.command_count());
    let walk = Charstrings::new(&face)
        .unwrap()
        .walk(GlyphId(1), MAX_CFF_GLYPH_WALK);
    assert_eq!(walk.end, End::Failed);
    assert!(walk.cost >= outline.command_count(), "{walk:?}");
    // The property of the module holds for it, and for the sound glyph of the same font.
    check_font(&base.file).unwrap();
}
