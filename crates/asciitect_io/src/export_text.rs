//! One frame as plain text: characters only, without colors or glyph drawings.

use asciitect_core::{Document, NO_CHARACTER, cell_char};

use crate::ExportError;

/// The text of a frame, and how much of the drawing it could not carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextExport {
    /// The rows up to the last one that is not blank, `\n` after every line; empty when every
    /// row is blank.
    pub text: String,
    /// Cells whose glyph has no usable character, written as `NO_CHARACTER`.
    pub without_character: usize,
}

/// Writes one frame, visible layers merged, as lines of characters.
///
/// Spaces at the end of a line and empty lines at the end are dropped; those at the
/// start stay, since they place the drawing.
pub fn export_text(doc: &Document, frame: usize) -> Result<TextExport, ExportError> {
    let grid = doc.flatten(frame).ok_or(ExportError::NoSuchFrame)?;
    let mut without_character = 0;
    let mut lines: Vec<String> = grid
        .cells()
        .chunks(grid.cols() as usize)
        .map(|row| {
            let line: String = row
                .iter()
                .map(|&cell| {
                    cell_char(&doc.font, cell).unwrap_or_else(|| {
                        without_character += 1;
                        NO_CHARACTER
                    })
                })
                .collect();
            line.trim_end_matches(' ').to_owned()
        })
        .collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    Ok(TextExport {
        text,
        without_character,
    })
}
