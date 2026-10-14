use asciitect_core::{Font, FontError, GlyphId, MAX_GLYPHS};

use crate::text::{FormatError, Lines};

/// Writes the `font` block shared by project and font files.
pub(crate) fn write_font(out: &mut String, font: &Font) {
    out.push_str(&format!(
        "font {} {} {}\n",
        font.cell_w(),
        font.cell_h(),
        font.glyphs().len()
    ));
    for glyph in font.glyphs() {
        match glyph.ch() {
            Some(ch) => out.push_str(&format!("glyph {} U+{:04X}\n", glyph.id().0, ch as u32)),
            None => out.push_str(&format!("glyph {} -\n", glyph.id().0)),
        }
        for row in glyph.bits().chunks(font.cell_w() as usize) {
            out.push_str("  ");
            out.extend(row.iter().map(|&lit| if lit { '#' } else { '.' }));
            out.push('\n');
        }
    }
}

pub(crate) fn read_font(lines: &mut Lines) -> Result<Font, FormatError> {
    let mut read = FontRead::begin(lines)?;
    read.glyphs(lines, usize::MAX)?;
    Ok(read.font)
}

/// A font block being read, a few glyphs at a time.
pub(crate) struct FontRead {
    pub(crate) font: Font,
    /// Glyphs still to read.
    left: usize,
}

impl FontRead {
    /// Reads the `font <width> <height> <count>` line.
    pub(crate) fn begin(lines: &mut Lines) -> Result<Self, FormatError> {
        let fields = lines.fields("font", 3)?;
        let cell_w: u32 = lines.number(fields[0])?;
        let cell_h: u32 = lines.number(fields[1])?;
        let count: usize = lines.number(fields[2])?;
        if count > MAX_GLYPHS {
            return Err(lines.error(FontError::TooManyGlyphs.to_string()));
        }
        let font = Font::new(cell_w, cell_h).map_err(|e| lines.error(e.to_string()))?;
        Ok(Self { font, left: count })
    }

    /// Reads glyphs until all are read, or the text up to byte `until` is. Returns whether
    /// all are read.
    pub(crate) fn glyphs(&mut self, lines: &mut Lines, until: usize) -> Result<bool, FormatError> {
        let (cell_w, cell_h) = (self.font.cell_w(), self.font.cell_h());
        while self.left > 0 && lines.offset() < until {
            let fields = lines.fields("glyph", 2)?;
            let id = GlyphId(lines.number(fields[0])?);
            if self.font.contains(id) {
                return Err(lines.error(format!("glyph {} is defined twice", id.0)));
            }
            let ch = match fields[1] {
                "-" => None,
                text => Some(
                    parse_char(text)
                        .ok_or_else(|| lines.error(format!("`{text}` is not a valid character")))?,
                ),
            };
            let mut bits = Vec::with_capacity((cell_w * cell_h) as usize);
            for _ in 0..cell_h {
                let row = lines.next_line()?.trim();
                if row.len() != cell_w as usize || !row.bytes().all(|b| b == b'.' || b == b'#') {
                    return Err(lines.error(format!(
                        "a glyph row must be {cell_w} characters of `.` or `#`"
                    )));
                }
                bits.extend(row.bytes().map(|b| b == b'#'));
            }
            self.font
                .insert(id, ch, bits)
                .map_err(|e| lines.error(e.to_string()))?;
            self.left -= 1;
        }
        Ok(self.left == 0)
    }
}

/// Parses `U+0041`.
fn parse_char(text: &str) -> Option<char> {
    char::from_u32(u32::from_str_radix(text.strip_prefix("U+")?, 16).ok()?)
}
