use std::fmt;
use std::str::FromStr;

use asciitect_text::{ErrorText, FormatKind};

/// Why a file could not be read, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct FormatError {
    /// One-based line number.
    pub line: usize,
    /// What is wrong.
    pub message: ErrorText,
}

impl FormatError {
    /// The message of this error.
    pub fn text(&self) -> ErrorText {
        ErrorText::FormatLine {
            line: self.line,
            message: Box::new(self.message.clone()),
        }
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text(), f)
    }
}

impl std::error::Error for FormatError {}

/// Where each line of a file starts and ends, without its line ending, past a UTF-8 BOM:
/// computed once, so that a reader can stop at any line and go on from it later.
pub(crate) struct LineIndex(Vec<(usize, usize)>);

impl LineIndex {
    /// Accepts a UTF-8 BOM and CRLF line endings, which Windows tools add.
    pub(crate) fn new(text: &str) -> Self {
        let start = if text.starts_with('\u{feff}') { 3 } else { 0 };
        let mut spans = Vec::new();
        let mut from = start;
        for (at, _) in text[start..].match_indices('\n') {
            let end = start + at;
            spans.push((from, end));
            from = end + 1;
        }
        spans.push((from, text.len()));
        for span in &mut spans {
            if text[span.0..span.1].ends_with('\r') {
                span.1 -= 1;
            }
        }
        Self(spans)
    }
}

/// A cursor over the lines of a file.
pub(crate) struct Lines<'a> {
    text: &'a str,
    lines: &'a [(usize, usize)],
    next: usize,
}

impl<'a> Lines<'a> {
    /// The lines of `text`, as `index` found them, from the line numbered `next` from 0.
    pub(crate) fn at(text: &'a str, index: &'a LineIndex, next: usize) -> Self {
        Self {
            text,
            lines: &index.0,
            next,
        }
    }

    /// The number, from 0, of the next line to read.
    pub(crate) fn position(&self) -> usize {
        self.next
    }

    /// Where the next line starts in the text, or its length once every line is read.
    pub(crate) fn offset(&self) -> usize {
        self.lines
            .get(self.next)
            .map_or(self.text.len(), |line| line.0)
    }

    pub(crate) fn next_line(&mut self) -> Result<&'a str, FormatError> {
        let line = self
            .lines
            .get(self.next)
            .map(|&(from, to)| &self.text[from..to]);
        self.next += 1;
        line.ok_or_else(|| self.error(ErrorText::FileUnexpectedEnd))
    }

    /// An error located at the line most recently read.
    pub(crate) fn error(&self, message: ErrorText) -> FormatError {
        FormatError {
            line: self.next.max(1),
            message,
        }
    }

    /// Reads `keyword a b c` and returns exactly `count` values.
    pub(crate) fn fields(
        &mut self,
        keyword: &str,
        count: usize,
    ) -> Result<Vec<&'a str>, FormatError> {
        let line = self.next_line()?;
        let mut parts = line.split_whitespace();
        if parts.next() != Some(keyword) {
            return Err(self.error(ErrorText::FileExpected {
                keyword: keyword.to_owned(),
            }));
        }
        let fields: Vec<&str> = parts.collect();
        if fields.len() != count {
            return Err(self.error(ErrorText::FileValueCount {
                keyword: keyword.to_owned(),
                count,
            }));
        }
        Ok(fields)
    }

    pub(crate) fn number<T: FromStr>(&self, text: &str) -> Result<T, FormatError> {
        text.parse().map_err(|_| {
            self.error(ErrorText::FileBadNumber {
                text: text.to_owned(),
            })
        })
    }

    /// The next line, without reading it, or `None` past the last.
    pub(crate) fn peek_line(&self) -> Option<&'a str> {
        self.lines
            .get(self.next)
            .map(|&(from, to)| &self.text[from..to])
    }

    /// Whether nothing but blank lines remains.
    pub(crate) fn at_end(&self) -> bool {
        self.lines[self.next.min(self.lines.len())..]
            .iter()
            .all(|&(from, to)| self.text[from..to].trim().is_empty())
    }

    /// Fails if anything but blank lines remains.
    pub(crate) fn expect_end(&mut self) -> Result<(), FormatError> {
        while self.next < self.lines.len() {
            let (from, to) = self.lines[self.next];
            let line = &self.text[from..to];
            self.next += 1;
            if !line.trim().is_empty() {
                return Err(self.error(ErrorText::FileTrailing));
            }
        }
        Ok(())
    }
}

/// Reads the `<magic> <version>` first line and returns the version, which is at most `newest`,
/// the latest format this kind of file has: a later one is refused.
pub(crate) fn header(
    lines: &mut Lines,
    magic: &str,
    kind: FormatKind,
    newest: u32,
) -> Result<u32, FormatError> {
    let line = lines.next_line()?;
    let mut parts = line.split_whitespace();
    let version = match (
        parts.next(),
        parts.next().and_then(|v| v.parse::<u32>().ok()),
    ) {
        (Some(found), Some(version)) if found == magic && version >= 1 => version,
        _ => return Err(lines.error(ErrorText::FileNotOfKind { kind })),
    };
    if version > newest {
        return Err(lines.error(ErrorText::FileNeedsNewer { kind, version }));
    }
    Ok(version)
}
