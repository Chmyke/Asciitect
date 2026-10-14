//! ROLE: Hold the plain text of one export dialog and show it as it will be written.
//! INVARIANTS: The text is prepared once; Export saves these same bytes.

use std::ops::Range;
use std::sync::Arc;

use asciitect_core::{Document, NO_CHARACTER};
use asciitect_io::export_text;
use eframe::egui::{Color32, Label, RichText, ScrollArea, TextStyle, TextWrapMode, Ui, Vec2};

/// Width, in points, of the scrolling preview, and the height it may take.
const PREVIEW: (f32, f32) = (420.0, 200.0);

pub struct TextExportDialog {
    prepared: Result<Prepared, String>,
    /// Whether the window can hand the file over; it says so when it opens the dialog.
    saves_files: bool,
    /// True until the preview is first drawn: the scroll position is kept by egui from one
    /// dialog to the next, so a new dialog sets it to the top left itself.
    never_shown: bool,
}

struct Prepared {
    text: Arc<str>,
    /// Where each line sits in `text`, without its line break.
    lines: Vec<Range<usize>>,
    /// The line with the most characters: it sets how far the preview scrolls sideways.
    widest: Range<usize>,
    without_character: usize,
}

impl TextExportDialog {
    pub(super) fn new(doc: &Document, frame: usize) -> Self {
        let prepared = export_text(doc, frame)
            .map(|export| {
                let lines = line_ranges(&export.text);
                let widest = lines
                    .iter()
                    .max_by_key(|line| export.text[(*line).clone()].chars().count())
                    .cloned()
                    .unwrap_or_default();
                Prepared {
                    text: Arc::from(export.text),
                    lines,
                    widest,
                    without_character: export.without_character,
                }
            })
            .map_err(|error| error.to_string());
        Self {
            prepared,
            saves_files: false,
            never_shown: true,
        }
    }

    /// The text Export saves, when it could be prepared.
    pub fn prepared_text(&self) -> Option<&str> {
        self.prepared.as_ref().ok().map(|ready| ready.text.as_ref())
    }

    pub(super) fn text(&self) -> Option<Arc<str>> {
        self.prepared.as_ref().ok().map(|ready| ready.text.clone())
    }

    /// Says whether the file can be handed over (written, or downloaded).
    pub(super) fn set_saves_files(&mut self, saves_files: bool) {
        self.saves_files = saves_files;
    }

    /// The Export button is enabled once the text is prepared, where the file can be handed
    /// over.
    pub(super) fn can_save(&self) -> bool {
        self.prepared.is_ok() && self.saves_files
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        let ready = match &self.prepared {
            Ok(ready) => ready,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        ui.label("Characters only: colors and glyph drawings are not exported.");
        ui.label("Readers see it in their own font.");
        if ready.without_character > 0 {
            ui.label(format!(
                "Glyphs without a character: {} cell(s), written as {NO_CHARACTER}",
                ready.without_character
            ));
        }
        if ready.lines.is_empty() {
            ui.weak("No characters: the file will be empty.");
        } else {
            let row_height = ui.text_style_height(&TextStyle::Monospace);
            // Only the visible rows are built, so the scrolling range comes from the widest line.
            let widest = ui
                .painter()
                .layout_no_wrap(
                    ready.text[ready.widest.clone()].to_owned(),
                    TextStyle::Monospace.resolve(ui.style()),
                    Color32::PLACEHOLDER,
                )
                .size()
                .x;
            let mut area = ScrollArea::both()
                .id_salt("text-export-preview")
                .max_width(PREVIEW.0)
                .max_height(PREVIEW.1)
                // The box keeps its width whichever rows are in view, even when the dialog,
                // which egui sizes from its previous content, is narrower.
                .min_scrolled_width(PREVIEW.0)
                .auto_shrink([false, true]);
            if self.never_shown {
                area = area.scroll_offset(Vec2::ZERO);
            }
            area.show_rows(ui, row_height, ready.lines.len(), |ui, rows| {
                ui.set_min_width(widest);
                for row in rows {
                    let line = &ready.text[ready.lines[row].clone()];
                    // An empty label has no height: a space keeps every row the same.
                    let shown = if line.is_empty() { " " } else { line };
                    ui.add(
                        Label::new(RichText::new(shown).monospace())
                            .wrap_mode(TextWrapMode::Extend),
                    );
                }
            });
            self.never_shown = false;
        }
        ui.label(format!("{} bytes", ready.text.len()));
        if !self.saves_files {
            ui.label("File export is available in the desktop app.");
        }
    }
}

/// Where each line sits in `text`, without its line break.
///
/// Lines end at the line feed only, so each line break is exactly one byte long.
fn line_ranges(text: &str) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let mut start = 0;
    for line in text.split_terminator('\n') {
        lines.push(start..start + line.len());
        start += line.len() + 1;
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::line_ranges;
    use crate::dialogs::Dialog;
    use asciitect_core::{Cell, ColorId, Document, Font, Ink};

    #[test]
    fn lines_are_located_by_their_line_feed_alone() {
        let text = "a\r\n\nbc\n";
        let found: Vec<&str> = line_ranges(text).into_iter().map(|r| &text[r]).collect();
        assert_eq!(found, ["a\r", "", "bc"]);
        assert!(line_ranges("").is_empty());
        let blank = line_ranges("\n");
        assert_eq!(blank.len(), 1);
        assert!(blank[0].is_empty());
    }

    #[test]
    fn the_dialog_prepares_the_text_of_the_requested_frame() {
        let mut font = Font::new(1, 1).unwrap();
        let a = font.push(Some('A'), vec![true]).unwrap();
        let b = font.push(Some('B'), vec![true]).unwrap();
        let mut doc = Document::new(1, 1, font).unwrap();
        doc.add_frame(100);
        for (frame, glyph) in [(0, a), (1, b)] {
            let cell = Cell {
                ink: Some(Ink {
                    glyph,
                    fg: ColorId(0),
                }),
                bg: None,
            };
            doc.cel_mut(0, frame).unwrap().set(0, 0, cell);
        }
        let Dialog::Export { text, .. } = Dialog::export_frame(&doc, 1) else {
            panic!("export dialog missing");
        };
        assert_eq!(text.prepared_text(), Some("B\n"));
        let Dialog::Export { text, .. } = Dialog::export(&doc) else {
            panic!("export dialog missing");
        };
        assert_eq!(text.prepared_text(), Some("A\n"));
    }
}
