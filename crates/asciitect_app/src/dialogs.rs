//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use std::path::PathBuf;

use asciitect_core::{Document, MAX_CANVAS};
use asciitect_io::DEFAULT_FONT_CREDIT;
use asciitect_render::MAX_SCALE;
use eframe::egui::{self, DragValue, Id, Ui};

use crate::editor::NEW_SIZE;
use crate::exchange::{file_name_problem, project_stem};
use crate::shortcuts::Keyboard;

mod export_preview;
mod gif_export;
mod gif_preview;
mod text_export;
use export_preview::ExportPreview;
pub use gif_export::GifExportDialog;
pub use text_export::TextExportDialog;

/// Height, in points, above which the list of shortcuts scrolls.
const HELP_LIST_HEIGHT: f32 = 320.0;

/// What to do once unsaved changes are saved or discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    New,
    Open,
    Close,
}

/// The file format chosen in the export dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Gif,
    Text,
}

/// What the export dialog opens with, remembered from one export to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSettings {
    pub format: ExportFormat,
    pub scale: u32,
    pub looping: bool,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            format: ExportFormat::Png,
            scale: 4,
            looping: true,
        }
    }
}

pub enum Dialog {
    NewDocument {
        cols: u32,
        rows: u32,
    },
    /// `frame_px` is the frame size in pixels at scale 1.
    Export {
        format: ExportFormat,
        scale: u32,
        frame_px: (u32, u32),
        preview: ExportPreview,
        gif: Box<GifExportDialog>,
        text: TextExportDialog,
    },
    Unsaved {
        name: String,
        then: Pending,
    },
    /// The browser version asks what to call the downloaded drawing. `then` is what goes on
    /// once it is downloaded.
    SaveDrawing {
        name: String,
        then: Option<Pending>,
        /// Not shown yet: the first frame selects the name and gives the field the focus.
        fresh: bool,
    },
    Error(String),
    /// Backups left by a run that ended before its work was saved, oldest first.
    Recover(Vec<PathBuf>),
    /// Every shortcut, and where the built-in font comes from.
    Help,
}

impl Dialog {
    pub fn new_document() -> Self {
        Self::NewDocument {
            cols: NEW_SIZE.0,
            rows: NEW_SIZE.1,
        }
    }

    pub fn export(doc: &Document) -> Self {
        Self::export_frame(doc, 0)
    }

    pub fn export_frame(doc: &Document, frame: usize) -> Self {
        Self::export_with(doc, frame, ExportSettings::default())
    }

    /// The export dialog opened on `settings` rather than the defaults.
    pub fn export_with(doc: &Document, frame: usize, settings: ExportSettings) -> Self {
        let mut gif = GifExportDialog::new(doc);
        gif.looping = settings.looping;
        Self::Export {
            format: settings.format,
            scale: settings.scale,
            frame_px: (
                doc.cols() * doc.font.cell_w(),
                doc.rows() * doc.font.cell_h(),
            ),
            preview: ExportPreview::new(doc, frame),
            gif: Box::new(gif),
            text: TextExportDialog::new(doc, frame),
        }
    }

    /// The window that asks for the name of the downloaded drawing, with `name` selected.
    pub fn save_drawing(name: String, then: Option<Pending>) -> Self {
        Self::SaveDrawing {
            name,
            then,
            fresh: true,
        }
    }

    /// Says whether the export dialog can hand its file over, by writing or downloading it. Where
    /// it cannot, Export stays greyed and a sentence says so. Any other dialog ignores it.
    pub fn set_saves_files(&mut self, saves_files: bool) {
        if let Self::Export { gif, text, .. } = self {
            gif.set_saves_files(saves_files);
            text.set_saves_files(saves_files);
        }
    }

    /// The export dialog's current choices; `None` for any other dialog.
    pub fn export_settings(&self) -> Option<ExportSettings> {
        match self {
            Self::Export {
                format, scale, gif, ..
            } => Some(ExportSettings {
                format: *format,
                scale: *scale,
                looping: gif.looping,
            }),
            _ => None,
        }
    }
}

/// What the person chose in a dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    Create {
        cols: u32,
        rows: u32,
    },
    Export {
        scale: u32,
    },
    ExportGif {
        bytes: std::sync::Arc<[u8]>,
    },
    ExportText {
        text: std::sync::Arc<str>,
    },
    Save(Pending),
    /// Downloads the drawing under this name, then goes on with `then`. The name is already
    /// what `exchange::project_stem` gives: no space around it, no `.asciitect` at its end.
    Download {
        name: String,
        then: Option<Pending>,
    },
    Discard(Pending),
    /// Opens this backup.
    Recover(PathBuf),
    DiscardBackups(Vec<PathBuf>),
}

/// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
    let mut answer = None;
    let response = egui::Modal::new(Id::new("dialog")).show(ctx, |ui| {
        answer = match dialog {
            Dialog::NewDocument { cols, rows } => new_document(ui, cols, rows),
            Dialog::Export {
                format,
                scale,
                frame_px,
                preview,
                gif,
                text,
            } => export(ui, format, scale, *frame_px, preview, gif, text),
            Dialog::Unsaved { name, then } => unsaved(ui, name, *then),
            Dialog::SaveDrawing { name, then, fresh } => save_drawing(ui, name, *then, fresh),
            Dialog::Error(message) => error(ui, message),
            Dialog::Recover(files) => recover(ui, files),
            Dialog::Help => help(ui, Keyboard::of(ctx)),
        };
    });
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// A row of buttons; returns the label of the one pressed.
fn buttons(ui: &mut Ui, labels: &[&'static str]) -> Option<&'static str> {
    let mut pressed = None;
    ui.horizontal(|ui| {
        for &label in labels {
            if ui.button(label).clicked() {
                pressed = Some(label);
            }
        }
    });
    pressed
}

/// A whole number from 1 to `max`, with its label as accessible name.
pub(crate) fn number(ui: &mut Ui, name: &str, value: &mut u32, max: u32) {
    ui.horizontal(|ui| {
        let label = ui.label(name);
        ui.add(DragValue::new(value).range(1..=max))
            .labelled_by(label.id);
    });
}

fn new_document(ui: &mut Ui, cols: &mut u32, rows: &mut u32) -> Option<Answer> {
    ui.heading("New document");
    number(ui, "Columns", cols, MAX_CANVAS);
    number(ui, "Rows", rows, MAX_CANVAS);
    match buttons(ui, &["Create", "Cancel"])? {
        "Create" => Some(Answer::Create {
            cols: *cols,
            rows: *rows,
        }),
        _ => Some(Answer::Cancel),
    }
}

fn export(
    ui: &mut Ui,
    format: &mut ExportFormat,
    scale: &mut u32,
    frame_px: (u32, u32),
    preview: &mut ExportPreview,
    gif: &mut GifExportDialog,
    text: &mut TextExportDialog,
) -> Option<Answer> {
    ui.heading(match *format {
        ExportFormat::Png => "Export PNG",
        ExportFormat::Gif => "Export GIF",
        ExportFormat::Text => "Export text",
    });
    ui.horizontal(|ui| {
        for (choice, label) in [
            (ExportFormat::Png, "PNG"),
            (ExportFormat::Gif, "GIF"),
            (ExportFormat::Text, "TXT"),
        ] {
            if ui.selectable_label(*format == choice, label).clicked() && *format != choice {
                if *format == ExportFormat::Gif {
                    gif.deactivate();
                }
                *format = choice;
            }
        }
    });
    let can_export = match *format {
        ExportFormat::Text => {
            text.show(ui);
            text.can_save()
        }
        ExportFormat::Png | ExportFormat::Gif => {
            number(ui, "Scale", scale, MAX_SCALE);
            let (width, height) = (
                u64::from(frame_px.0) * u64::from(*scale),
                u64::from(frame_px.1) * u64::from(*scale),
            );
            ui.weak(format!("{width} × {height} pixels"));
            if *format == ExportFormat::Gif {
                gif.show(ui, *scale);
                gif.can_save()
            } else {
                preview.show(ui, *scale);
                let fits = width * height <= asciitect_render::MAX_PIXELS;
                if !fits {
                    ui.label("This image is too large. Reduce the scale or canvas size.");
                }
                fits
            }
        }
    };
    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_export, egui::Button::new("Export"))
            .clicked()
        {
            match *format {
                ExportFormat::Png => Some(Answer::Export { scale: *scale }),
                ExportFormat::Gif => gif.bytes().map(|bytes| Answer::ExportGif { bytes }),
                ExportFormat::Text => text.text().map(|text| Answer::ExportText { text }),
            }
        } else if ui.button("Cancel").clicked() {
            Some(Answer::Cancel)
        } else {
            None
        }
    })
    .inner
}

fn unsaved(ui: &mut Ui, name: &str, then: Pending) -> Option<Answer> {
    ui.heading("Unsaved changes");
    ui.label(format!("Save the changes to \u{201c}{name}\u{201d} first?"));
    match buttons(ui, &["Save changes", "Discard changes", "Cancel"])? {
        "Save changes" => Some(Answer::Save(then)),
        "Discard changes" => Some(Answer::Discard(then)),
        _ => Some(Answer::Cancel),
    }
}

/// The small window of the browser version: a name, selected, and the way to download.
fn save_drawing(
    ui: &mut Ui,
    name: &mut String,
    then: Option<Pending>,
    fresh: &mut bool,
) -> Option<Answer> {
    ui.heading("Save drawing");
    let edit = ui
        .horizontal(|ui| {
            let label = ui.label("Name");
            egui::TextEdit::singleline(name)
                .show(ui)
                .response
                .response
                .labelled_by(label.id)
        })
        .inner;
    if std::mem::take(fresh) {
        let id = edit.id;
        if let Some(mut state) = egui::TextEdit::load_state(ui.ctx(), id) {
            let end = egui::text::CCursor::new(name.chars().count());
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), end);
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), id);
        }
        edit.request_focus();
    }
    let problem = file_name_problem(name);
    if let Some(reason) = problem {
        ui.label(reason);
    }
    // Enter in the field ends it; with a name that cannot be used, the field keeps the focus.
    let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    if entered && problem.is_some() {
        edit.request_focus();
    }
    let download = |name: &str| Answer::Download {
        name: project_stem(name).to_owned(),
        then,
    };
    ui.horizontal(|ui| {
        if ui
            .add_enabled(problem.is_none(), egui::Button::new("Download"))
            .clicked()
        {
            Some(download(name))
        } else if ui.button("Cancel").clicked() {
            Some(Answer::Cancel)
        } else if entered && problem.is_none() {
            Some(download(name))
        } else {
            None
        }
    })
    .inner
}

fn error(ui: &mut Ui, message: &str) -> Option<Answer> {
    ui.heading("Something went wrong");
    ui.label(message);
    buttons(ui, &["OK"]).map(|_| Answer::Cancel)
}

fn recover(ui: &mut Ui, files: &[PathBuf]) -> Option<Answer> {
    ui.heading("Recover unsaved work");
    ui.label("Asciitect closed before this work was saved.");
    if files.len() > 1 {
        ui.weak(format!(
            "{} backups were found; the most recent opens, the others wait.",
            files.len()
        ));
    }
    match buttons(ui, &["Recover", "Discard backups", "Later"])? {
        "Recover" => files.last().cloned().map(Answer::Recover),
        "Discard backups" => Some(Answer::DiscardBackups(files.to_vec())),
        _ => Some(Answer::Cancel),
    }
}

fn help(ui: &mut Ui, keys: Keyboard) -> Option<Answer> {
    ui.heading("Shortcuts");
    // The list scrolls so the credits and the Close button stay in a small window.
    egui::ScrollArea::vertical()
        .max_height(HELP_LIST_HEIGHT)
        .show(ui, |ui| {
            egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
                for action in keys.actions() {
                    ui.label(action.label());
                    ui.weak(
                        keys.binding(action)
                            .map(|binding| keys.describe(binding))
                            .unwrap_or_default(),
                    );
                    ui.end_row();
                }
            });
        });
    ui.separator();
    ui.heading("Credits");
    ui.label(DEFAULT_FONT_CREDIT);
    ui.label(asciitect_core::DEFAULT_PALETTE_CREDIT);
    buttons(ui, &["Close"]).map(|_| Answer::Cancel)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::work::Pilot;
    use asciitect_core::{Cell, ColorId, Font, Palette, Rgb};
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    const SENTENCE: &str = "File export is available in the desktop app.";

    fn animation() -> Document {
        let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.add_frame(125);
        doc.cel_mut(0, 0).unwrap().set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(1)),
            },
        );
        doc
    }

    /// More colors than a GIF image can hold exactly: the preparation fails in the middle.
    fn too_many_colors() -> Document {
        let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.palette = Palette::from_colors(
            (0..257u16)
                .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
                .collect(),
        );
        for x in 0..257 {
            doc.cel_mut(0, 0).unwrap().set(
                x,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(x as u32)),
                },
            );
        }
        doc
    }

    /// The GIF page of the export dialog on a build that writes files or not, one unit a frame.
    fn gif_page(doc: &Document, saves_files: bool) -> Harness<'static, Dialog> {
        let mut dialog = Dialog::export_with(
            doc,
            0,
            ExportSettings {
                format: ExportFormat::Gif,
                scale: 4,
                looping: true,
            },
        );
        if let Dialog::Export { gif, .. } = &mut dialog {
            gif.set_pilot(Pilot::InFrame { budget: 1 });
            gif.set_saves_files(saves_files);
        }
        Harness::builder()
            .with_size(egui::vec2(800.0, 700.0))
            .build_ui_state(
                |ui, dialog: &mut Dialog| {
                    show(ui.ctx(), dialog);
                },
                dialog,
            )
    }

    fn gif<'a>(page: &'a Harness<'static, Dialog>) -> &'a GifExportDialog {
        match page.state() {
            Dialog::Export { gif, .. } => gif,
            _ => panic!("the export dialog is closed"),
        }
    }

    fn export_is_greyed(page: &Harness<'static, Dialog>) -> bool {
        page.get_by_label("Export").accesskit_node().is_disabled()
    }

    /// Frames until `done` holds, with the state of the page as it is then.
    fn until(page: &mut Harness<'static, Dialog>, done: impl Fn(&GifExportDialog) -> bool) {
        for _ in 0..60 {
            if done(gif(page)) {
                return;
            }
            page.step();
        }
        panic!("the dialog did not get there in 60 frames");
    }

    #[test]
    fn where_files_cannot_be_saved_the_sentence_shows_from_the_first_frame_and_export_stays_greyed()
    {
        // Running: the sentence is there at the very first frame, while the work goes on.
        let mut page = gif_page(&animation(), false);
        assert!(page.query_by_label(SENTENCE).is_some(), "first frame");
        for _ in 0..60 {
            if page.query_by_label_contains("Preparing GIF…").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("Preparing GIF…").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "while it runs");
        assert!(export_is_greyed(&page));
        // Ready: the preview is shown and the sentence stays, Export is still greyed.
        until(&mut page, |gif| gif.prepared_bytes().is_some());
        page.step();
        assert!(page.query_by_label_contains(" bytes").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "when ready");
        assert!(!gif(&page).can_save() && export_is_greyed(&page));
        // Failed: the error and the sentence, Export greyed.
        let mut page = gif_page(&too_many_colors(), false);
        for _ in 0..60 {
            if page.query_by_label_contains("too many colors").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("too many colors").is_some());
        assert!(page.query_by_label(SENTENCE).is_some(), "when it failed");
        assert!(export_is_greyed(&page));
    }

    #[test]
    fn where_files_can_be_saved_there_is_no_sentence_and_export_opens_when_ready() {
        let mut page = gif_page(&animation(), true);
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(export_is_greyed(&page), "nothing to save before the end");
        until(&mut page, |gif| gif.prepared_bytes().is_some());
        page.step();
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(gif(&page).can_save() && !export_is_greyed(&page));
        let mut page = gif_page(&too_many_colors(), true);
        for _ in 0..60 {
            if page.query_by_label_contains("too many colors").is_some() {
                break;
            }
            page.step();
        }
        assert!(page.query_by_label_contains("too many colors").is_some());
        assert!(page.query_by_label(SENTENCE).is_none());
        assert!(export_is_greyed(&page));
    }
}
