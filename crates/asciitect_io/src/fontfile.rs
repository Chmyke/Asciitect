use asciitect_core::Font;
use asciitect_text::FormatKind;

use crate::fontblock::{read_font, write_font};
use crate::text::{FormatError, LineIndex, Lines, header};

/// Serializes a font as a standalone `.asciifont` file.
pub fn write_font_file(font: &Font) -> String {
    let mut out = String::from("asciifont 1\n");
    write_font(&mut out, font);
    out
}

/// Parses a standalone `.asciifont` file, the format `write_font_file` writes.
pub fn read_font_file(text: &str) -> Result<Font, FormatError> {
    let index = LineIndex::new(text);
    let mut lines = Lines::at(text, &index, 0);
    header(&mut lines, "asciifont", FormatKind::Font, 1)?;
    let font = read_font(&mut lines)?;
    lines.expect_end()?;
    Ok(font)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::GlyphId;

    const SAMPLE: &str =
        "asciifont 1\nfont 2 2 2\nglyph 35 U+0023\n  #.\n  .#\nglyph 300 -\n  ..\n  ##\n";

    fn sample() -> Font {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true, false, false, true])
            .unwrap();
        font.insert(GlyphId(300), None, vec![false, false, true, true])
            .unwrap();
        font
    }

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(write_font_file(&sample()), SAMPLE);
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(read_font_file(SAMPLE), Ok(sample()));
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", SAMPLE.replace('\n', "\r\n"));
        assert_eq!(read_font_file(&windows), Ok(sample()));
    }

    #[test]
    fn rejects_bad_files_with_the_line_number() {
        let cases = [
            ("", 1, "not an Asciitect font file"),
            ("asciitect 1\n", 1, "not an Asciitect font file"),
            ("asciifont 2\n", 1, "newer version"),
            ("asciifont 1\nfont 0 2 0\n", 2, "cell size"),
            (
                "asciifont 1\nfont 2 2 1\nglyph 1 -\n  #.",
                5,
                "unexpected end of file",
            ),
            (
                "asciifont 1\nfont 2 2 1\nglyph 1 -\n  #x\n  ..\n",
                4,
                "glyph row",
            ),
            (
                "asciifont 1\nfont 2 2 1\nglyph 1 -\n  #\n  ..\n",
                4,
                "glyph row",
            ),
            (
                "asciifont 1\nfont 2 2 2\nglyph 1 -\n  ..\n  ..\nglyph 1 -\n  ..\n  ..\n",
                6,
                "defined twice",
            ),
            (
                "asciifont 1\nfont 2 2 1\nglyph 1 U+110000\n  ..\n  ..\n",
                3,
                "not a valid character",
            ),
            (
                "asciifont 1\nfont 2 2 1\nglyph x -\n  ..\n  ..\n",
                3,
                "not a valid number",
            ),
            ("asciifont 1\nfont 2 2 0\nextra\n", 3, "unexpected content"),
            (
                "asciifont 1\nfont 1 1 65537\n",
                2,
                "a font holds at most 65536 glyphs",
            ),
        ];
        for (text, line, needle) in cases {
            let error = read_font_file(text).unwrap_err();
            assert_eq!(error.line, line, "{text:?}");
            assert!(
                error.message.to_string().contains(needle),
                "{text:?} gave {error}"
            );
        }
    }
}
