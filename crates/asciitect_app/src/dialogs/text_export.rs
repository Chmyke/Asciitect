//! ROLE: Hold the plain text of one export dialog and show it as it will be written.
//! INVARIANTS: The text is prepared once; Export saves these same bytes.

use std::ops::Range;
use std::sync::Arc;

use asciitect_core::{Document, NO_CHARACTER};
use asciitect_io::export_text;
use eframe::egui::{Label, RichText, ScrollArea, TextStyle, TextWrapMode, Ui};

/// Size, in points, the scrolling preview may take.
const PREVIEW: (f32, f32) = (420.0, 200.0);

pub struct TextExportDialog {
    prepared: Result<Prepared, String>,
}

struct Prepared {
    text: Arc<str>,
    /// Where each line sits in `text`, without its line break.
    lines: Vec<Range<usize>>,
    without_character: usize,
}

impl TextExportDialog {
    pub(super) fn new(doc: &Document, frame: usize) -> Self {
        let prepared = export_text(doc, frame)
            .map(|export| {
                let mut lines = Vec::new();
                let mut start = 0;
                for line in export.text.lines() {
                    lines.push(start..start + line.len());
                    start += line.len() + 1;
                }
                Prepared {
                    text: Arc::from(export.text),
                    lines,
                    without_character: export.without_character,
                }
            })
            .map_err(|error| error.to_string());
        Self { prepared }
    }

    /// The text Export saves, when it could be prepared.
    pub fn prepared_text(&self) -> Option<&str> {
        self.prepared.as_ref().ok().map(|ready| ready.text.as_ref())
    }

    pub(super) fn text(&self) -> Option<Arc<str>> {
        self.prepared.as_ref().ok().map(|ready| ready.text.clone())
    }

    /// Files are written by the desktop app only (lot 5 brings them to the browser).
    pub(super) fn can_save(&self) -> bool {
        self.prepared.is_ok() && cfg!(not(target_arch = "wasm32"))
    }

    pub(super) fn show(&self, ui: &mut Ui) {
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
            ui.weak("The frame is empty: the file will be empty.");
        } else {
            let row_height = ui.text_style_height(&TextStyle::Monospace);
            ScrollArea::both()
                .id_salt("text-export-preview")
                .max_width(PREVIEW.0)
                .max_height(PREVIEW.1)
                .show_rows(ui, row_height, ready.lines.len(), |ui, rows| {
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
        }
        ui.label(format!("{} bytes", ready.text.len()));
        if cfg!(target_arch = "wasm32") {
            ui.label("File export is available in the desktop app.");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::dialogs::Dialog;
    use asciitect_core::{Cell, ColorId, Document, Font, Ink};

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
