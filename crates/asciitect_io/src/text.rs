use std::fmt;
use std::str::FromStr;

/// Why a file could not be read, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatError {
    /// One-based line number.
    pub line: usize,
    /// What is wrong, in plain words.
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for FormatError {}

/// A cursor over the lines of a file. Accepts a UTF-8 BOM and CRLF line endings,
/// which Windows tools add.
pub(crate) struct Lines<'a> {
    lines: Vec<&'a str>,
    next: usize,
}

impl<'a> Lines<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let lines = text
            .split('\n')
            .map(|line| line.strip_suffix('\r').unwrap_or(line))
            .collect();
        Self { lines, next: 0 }
    }

    pub(crate) fn next_line(&mut self) -> Result<&'a str, FormatError> {
        let line = self.lines.get(self.next).copied();
        self.next += 1;
        line.ok_or_else(|| self.error("unexpected end of file"))
    }

    /// An error located at the line most recently read.
    pub(crate) fn error(&self, message: impl Into<String>) -> FormatError {
        FormatError {
            line: self.next.max(1),
            message: message.into(),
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
            return Err(self.error(format!("expected `{keyword}`")));
        }
        let fields: Vec<&str> = parts.collect();
        if fields.len() != count {
            return Err(self.error(format!("`{keyword}` takes {count} value(s)")));
        }
        Ok(fields)
    }

    pub(crate) fn number<T: FromStr>(&self, text: &str) -> Result<T, FormatError> {
        text.parse()
            .map_err(|_| self.error(format!("`{text}` is not a valid number")))
    }

    /// Fails if anything but blank lines remains.
    pub(crate) fn expect_end(&mut self) -> Result<(), FormatError> {
        while self.next < self.lines.len() {
            let line = self.lines[self.next];
            self.next += 1;
            if !line.trim().is_empty() {
                return Err(self.error("unexpected content at the end of the file"));
            }
        }
        Ok(())
    }
}

/// Reads the `<magic> <version>` first line. Only format 1 exists so far.
pub(crate) fn header(lines: &mut Lines, magic: &str, kind: &str) -> Result<(), FormatError> {
    let line = lines.next_line()?;
    let mut parts = line.split_whitespace();
    let version = match (
        parts.next(),
        parts.next().and_then(|v| v.parse::<u32>().ok()),
    ) {
        (Some(found), Some(version)) if found == magic && version >= 1 => version,
        _ => return Err(lines.error(format!("not an Asciitect {kind} file"))),
    };
    if version > 1 {
        return Err(lines.error(format!(
            "this {kind} file needs a newer version of Asciitect (format {version})"
        )));
    }
    Ok(())
}
