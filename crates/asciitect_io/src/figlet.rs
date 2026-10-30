//! ROLE: reads FIGlet (`flf2a`) and TOIlet (`tlf2a`) fonts, the format of `figfont.txt`, and
//! holds the eighteen free fonts the program ships; `render` sets text in a font.
//! INVARIANTS: a font holds the 102 required characters, each of `height` rows; a file that does
//! not, or whose header or character codes are not valid, is refused with a `FigError`, never a
//! panic. Rows are read as figlet 2.2.5 reads them (trailing white space, then every trailing
//! copy of the end mark, removed). The bundled files are the bytes of their sources:
//! `assets/CREDITS.md` notes the address and the SHA-256 of each, and a test holds them to it.

mod layout;

use std::collections::HashMap;
use std::fmt;

use asciitect_text::ErrorText;

pub use layout::render;

/// Full_Layout bit: fitting (kerning) by default.
const KERN: u32 = 64;
/// Full_Layout bit: smushing by default; with no rule bit, universal smushing.
const SMUSH: u32 = 128;

/// The required characters after the 95 of ASCII, in the order of the file.
const DEUTSCH: [char; 7] = ['Ä', 'Ö', 'Ü', 'ä', 'ö', 'ü', 'ß'];

/// A FIGlet or TOIlet font, read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FigFont {
    hardblank: char,
    height: usize,
    baseline: usize,
    right_to_left: bool,
    /// The horizontal bits of Full_Layout: rules 1 to 6, `KERN`, `SMUSH`.
    smush_mode: u32,
    /// Each character's rows, end marks removed; rows may differ in length, as figlet allows.
    glyphs: HashMap<char, Vec<Vec<char>>>,
}

/// Why a font file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FigError {
    /// The file does not start with `flf2a` or `tlf2a`.
    NotFont,
    /// The file is a ZIP archive, which figlet accepts and this reader does not.
    Compressed,
    /// A TOIlet font that is not UTF-8.
    NotUtf8,
    /// The first line is not a valid header.
    BadHeader,
    /// The file ends where the line numbered `line` (from 1) should be.
    EndsEarly { line: usize },
    /// The row on that line is empty once its trailing white space is removed.
    NoEndMark { line: usize },
    /// The code tag on that line does not start with a valid character code.
    BadCode { line: usize, text: String },
}

impl FigError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        let at = |line: usize, message: ErrorText| ErrorText::FormatLine {
            line,
            message: Box::new(message),
        };
        match self {
            FigError::NotFont => ErrorText::FigNotFont,
            FigError::Compressed => ErrorText::FigCompressed,
            FigError::NotUtf8 => ErrorText::FigNotUtf8,
            FigError::BadHeader => at(1, ErrorText::FigBadHeader),
            FigError::EndsEarly { line } => at(*line, ErrorText::FileUnexpectedEnd),
            FigError::NoEndMark { line } => at(*line, ErrorText::FigNoEndMark),
            FigError::BadCode { line, text } => {
                at(*line, ErrorText::FigBadCode { text: text.clone() })
            }
        }
    }
}

impl fmt::Display for FigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for FigError {}

/// The header fields this reader keeps.
struct Header {
    hardblank: char,
    height: usize,
    baseline: usize,
    comment_lines: usize,
    right_to_left: bool,
    smush_mode: u32,
}

impl FigFont {
    /// Reads a `.flf` or `.tlf` file. A `.flf` file is read as UTF-8 when it is valid UTF-8,
    /// and as Latin-1 otherwise (the official fonts are Latin-1); a `.tlf` file must be UTF-8.
    pub fn parse(bytes: &[u8]) -> Result<FigFont, FigError> {
        let toilet = if bytes.starts_with(b"flf2a") {
            false
        } else if bytes.starts_with(b"tlf2a") {
            true
        } else if bytes.starts_with(b"PK\x03\x04") {
            return Err(FigError::Compressed);
        } else {
            return Err(FigError::NotFont);
        };
        let text = match std::str::from_utf8(bytes) {
            Ok(text) => text.to_owned(),
            Err(_) if toilet => return Err(FigError::NotUtf8),
            Err(_) => bytes.iter().map(|&b| char::from(b)).collect(),
        };
        let mut lines: Vec<&str> = text.split('\n').collect();
        if lines.last() == Some(&"") {
            lines.pop();
        }
        let header = read_header(lines[0])?;
        let mut reader = Reader {
            lines: &lines,
            next: 1,
            height: header.height,
        };
        for _ in 0..header.comment_lines {
            reader.line()?;
        }
        let mut glyphs = HashMap::new();
        for ch in (' '..='~').chain(DEUTSCH) {
            glyphs.insert(ch, reader.glyph()?);
        }
        while let Some(code) = reader.code_tag()? {
            let rows = reader.glyph()?;
            if let Some(ch) = code {
                glyphs.insert(ch, rows);
            }
        }
        Ok(FigFont {
            hardblank: header.hardblank,
            height: header.height,
            baseline: header.baseline,
            right_to_left: header.right_to_left,
            smush_mode: header.smush_mode,
            glyphs,
        })
    }

    /// The number of rows of every character.
    pub fn height(&self) -> usize {
        self.height
    }

    /// The rows from the top down to the baseline.
    pub fn baseline(&self) -> usize {
        self.baseline
    }

    /// The character that shows as a space but stops the characters from moving together.
    pub fn hardblank(&self) -> char {
        self.hardblank
    }

    /// Whether the font is written from right to left.
    pub fn right_to_left(&self) -> bool {
        self.right_to_left
    }

    /// Whether the font draws `ch`.
    pub fn has(&self, ch: char) -> bool {
        self.glyphs.contains_key(&ch)
    }
}

/// Reads the first line: the signature and its hardblank, then Height, Baseline, Max_Length,
/// Old_Layout and Comment_Lines, then Print_Direction, Full_Layout and Codetag_Count if present.
fn read_header(line: &str) -> Result<Header, FigError> {
    let mut chars = line.chars().skip(5);
    let hardblank = chars.next().ok_or(FigError::BadHeader)?;
    let rest: String = chars.collect();
    let mut fields = rest.split_whitespace();
    let mut number = |required: bool| -> Result<Option<i64>, FigError> {
        match fields.next() {
            Some(field) => field.parse().map(Some).map_err(|_| FigError::BadHeader),
            None if required => Err(FigError::BadHeader),
            None => Ok(None),
        }
    };
    let height = number(true)?.unwrap_or_default();
    let baseline = number(true)?.unwrap_or_default();
    number(true)?; // Max_Length: figlet only sizes a buffer with it.
    let old_layout = number(true)?.unwrap_or_default();
    let comment_lines = number(true)?.unwrap_or_default();
    let direction = number(false)?.unwrap_or(0);
    let full_layout = number(false)?;
    number(false)?; // Codetag_Count: the tags are read until the file ends.
    let valid = height >= 1
        && (1..=height).contains(&baseline)
        && (-1..=63).contains(&old_layout)
        && comment_lines >= 0
        && (0..=1).contains(&direction)
        && full_layout.is_none_or(|full| (0..=32767).contains(&full));
    if !valid {
        return Err(FigError::BadHeader);
    }
    let smush_mode = match full_layout {
        Some(full) => (full & 255) as u32,
        // As figlet 2.2.5 decodes an old font (`readfont`): it keeps rules 1 to 5 only.
        None if old_layout == 0 => KERN,
        None if old_layout < 0 => 0,
        None => (old_layout & 31) as u32 | SMUSH,
    };
    let size = |value: i64| usize::try_from(value).map_err(|_| FigError::BadHeader);
    Ok(Header {
        hardblank,
        height: size(height)?,
        baseline: size(baseline)?,
        comment_lines: size(comment_lines)?,
        right_to_left: direction == 1,
        smush_mode,
    })
}

/// A cursor over the lines of a font file.
struct Reader<'a> {
    lines: &'a [&'a str],
    /// The index, from 0, of the next line.
    next: usize,
    height: usize,
}

impl<'a> Reader<'a> {
    /// The next line, or `EndsEarly` naming it.
    fn line(&mut self) -> Result<&'a str, FigError> {
        let line = self.lines.get(self.next).ok_or(FigError::EndsEarly {
            line: self.next + 1,
        })?;
        self.next += 1;
        Ok(line)
    }

    /// The rows of one character, as figlet's `readfontchar` reads them.
    fn glyph(&mut self) -> Result<Vec<Vec<char>>, FigError> {
        let mut rows = Vec::new();
        for _ in 0..self.height {
            let number = self.next + 1;
            let line = self.line()?;
            // A NUL ends a C string: figlet never sees what follows it.
            let line = line.split('\0').next().unwrap_or_default();
            let mut row: Vec<char> = line.chars().collect();
            while row.last().is_some_and(|c| is_space(*c)) {
                row.pop();
            }
            let Some(&end_mark) = row.last() else {
                return Err(FigError::NoEndMark { line: number });
            };
            while row.last() == Some(&end_mark) {
                row.pop();
            }
            rows.push(row);
        }
        Ok(rows)
    }

    /// Reads the code tag that starts a coded character: `None` once only blank lines are
    /// left, `Some(None)` for a negative code (a character no one can type).
    fn code_tag(&mut self) -> Result<Option<Option<char>>, FigError> {
        let Some(line) = self.lines.get(self.next) else {
            return Ok(None);
        };
        let number = self.next + 1;
        let Some(token) = line.split_whitespace().next() else {
            if self.lines[self.next..].iter().all(|l| l.trim().is_empty()) {
                self.next = self.lines.len();
                return Ok(None);
            }
            return Err(FigError::BadCode {
                line: number,
                text: String::new(),
            });
        };
        self.next += 1;
        let bad = || FigError::BadCode {
            line: number,
            text: token.to_owned(),
        };
        let code = parse_code(token).ok_or_else(bad)?;
        if code == -1 {
            return Err(bad());
        }
        if code < 0 {
            return Ok(Some(None));
        }
        let ch = u32::try_from(code)
            .ok()
            .and_then(char::from_u32)
            .ok_or_else(bad)?;
        Ok(Some(Some(ch)))
    }
}

/// The white space of C's `isspace`.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c')
}

/// A whole token read as C's `strtol` with base 0 reads it: a sign, then `0x` and hexadecimal,
/// `0` and octal, or decimal.
fn parse_code(token: &str) -> Option<i64> {
    let (negative, digits) = match token.as_bytes().first()? {
        b'-' => (true, &token[1..]),
        b'+' => (false, &token[1..]),
        _ => (false, token),
    };
    let (radix, digits) = if let Some(hex) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        (16, hex)
    } else if digits.len() > 1 && digits.starts_with('0') {
        (8, &digits[1..])
    } else {
        (10, digits)
    };
    if digits.is_empty() || !digits.chars().all(|c| c.is_digit(radix)) {
        return None;
    }
    let value = i64::from_str_radix(digits, radix).ok()?;
    Some(if negative { -value } else { value })
}

/// A font the program ships: the name the list shows, its file, its bytes and its credit.
#[derive(Debug)]
pub struct BundledFig {
    pub name: &'static str,
    pub file: &'static str,
    pub bytes: &'static [u8],
    pub credit: &'static str,
}

impl BundledFig {
    /// The font, read. A test reads every bundled font, so this never fails in a build.
    pub fn font(&self) -> FigFont {
        FigFont::parse(self.bytes)
            .unwrap_or_else(|error| panic!("the bundled font {} is invalid: {error}", self.name))
    }
}

/// The credit of the fifteen fonts of the FIGlet distribution, also in `library/NOTICES.txt`.
pub const FIGLET_CREDIT: &str = "Standard, Big, Slant, Small, Block, Banner, Lean, Shadow, Small Slant, Small Shadow, Script, Small Script, Mini, Bubble and Digital come from FIGlet 2.2.5 (fonts by Glenn Chappell, Ian Chai, John Cowan and Ryan Youck), under the BSD 3-Clause license.";
/// The credit of the three TOIlet fonts, also in `library/NOTICES.txt`.
pub const TOILET_CREDIT: &str = "Future, Pagga and Small Block come from TOIlet (fonts by Sam Hocevar, Pagga with pagga), under the WTFPL.";

macro_rules! bundled {
    ($( $name:literal, $file:literal, $credit:ident; )*) => {
        [$(BundledFig {
            name: $name,
            file: $file,
            bytes: include_bytes!(concat!("../assets/figlet/", $file)),
            credit: $credit,
        },)*]
    };
}

/// The bundled fonts, the best known first.
static BUNDLED: [BundledFig; 18] = bundled! {
    "Standard", "standard.flf", FIGLET_CREDIT;
    "Big", "big.flf", FIGLET_CREDIT;
    "Slant", "slant.flf", FIGLET_CREDIT;
    "Small", "small.flf", FIGLET_CREDIT;
    "Block", "block.flf", FIGLET_CREDIT;
    "Banner", "banner.flf", FIGLET_CREDIT;
    "Lean", "lean.flf", FIGLET_CREDIT;
    "Shadow", "shadow.flf", FIGLET_CREDIT;
    "Small Slant", "smslant.flf", FIGLET_CREDIT;
    "Small Shadow", "smshadow.flf", FIGLET_CREDIT;
    "Script", "script.flf", FIGLET_CREDIT;
    "Small Script", "smscript.flf", FIGLET_CREDIT;
    "Mini", "mini.flf", FIGLET_CREDIT;
    "Bubble", "bubble.flf", FIGLET_CREDIT;
    "Digital", "digital.flf", FIGLET_CREDIT;
    "Future", "future.tlf", TOILET_CREDIT;
    "Pagga", "pagga.tlf", TOILET_CREDIT;
    "Small Block", "smblock.tlf", TOILET_CREDIT;
};

/// The fonts offered for big letters, in the order of the list: Standard, Big, Slant, Small,
/// Block, Banner, then the others.
pub fn bundled() -> &'static [BundledFig] {
    &BUNDLED
}
