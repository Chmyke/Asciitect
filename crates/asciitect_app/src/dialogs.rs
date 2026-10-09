//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use std::path::PathBuf;

use asciitect_core::{Document, MAX_CANVAS};
use asciitect_io::DEFAULT_FONT_CREDIT;
use asciitect_render::MAX_SCALE;
use eframe::egui::{self, DragValue, Id, Ui};

use crate::editor::NEW_SIZE;
use crate::shortcuts::{Action, describe};

mod export_preview;
mod gif_export;
mod gif_preview;
use export_preview::ExportPreview;
pub use gif_export::GifExportDialog;

/// Height, in points, above which the list of shortcuts scrolls.
const HELP_LIST_HEIGHT: f32 = 320.0;

/// What to do once unsaved changes are saved or discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    New,
    Open,
    Close,
}

pub enum Dialog {
    NewDocument {
        cols: u32,
        rows: u32,
    },
    /// `frame_px` is the frame size in pixels at scale 1.
    Export {
        scale: u32,
        frame_px: (u32, u32),
        preview: ExportPreview,
        gif: Box<GifExportDialog>,
    },
    Unsaved {
        name: String,
        then: Pending,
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
        Self::Export {
            scale: 4,
            frame_px: (
                doc.cols() * doc.font.cell_w(),
                doc.rows() * doc.font.cell_h(),
            ),
            preview: ExportPreview::new(doc, frame),
            gif: Box::new(GifExportDialog::new(doc)),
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
    Save(Pending),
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
                scale,
                frame_px,
                preview,
                gif,
            } => export(ui, scale, *frame_px, preview, gif),
            Dialog::Unsaved { name, then } => unsaved(ui, name, *then),
            Dialog::Error(message) => error(ui, message),
            Dialog::Recover(files) => recover(ui, files),
            Dialog::Help => help(ui),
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
    scale: &mut u32,
    frame_px: (u32, u32),
    preview: &mut ExportPreview,
    gif: &mut GifExportDialog,
) -> Option<Answer> {
    ui.heading(if gif.enabled {
        "Export GIF"
    } else {
        "Export PNG"
    });
    ui.horizontal(|ui| {
        if ui.selectable_label(!gif.enabled, "PNG").clicked() {
            gif.enabled = false;
            gif.deactivate();
        }
        if ui.selectable_label(gif.enabled, "GIF").clicked() {
            gif.enabled = true;
        }
    });
    number(ui, "Scale", scale, MAX_SCALE);
    let (width, height) = (
        u64::from(frame_px.0) * u64::from(*scale),
        u64::from(frame_px.1) * u64::from(*scale),
    );
    ui.weak(format!("{width} × {height} pixels"));
    if gif.enabled {
        gif.show(ui, *scale);
    } else {
        preview.show(ui, *scale);
    }
    let can_export = if gif.enabled {
        gif.prepared_bytes().is_some()
    } else {
        width * height <= asciitect_render::MAX_PIXELS
    };
    if !can_export && !gif.enabled {
        ui.label("This image is too large. Reduce the scale or canvas size.");
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_export, egui::Button::new("Export"))
            .clicked()
        {
            if gif.enabled {
                gif.bytes().map(|bytes| Answer::ExportGif { bytes })
            } else {
                Some(Answer::Export { scale: *scale })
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

fn help(ui: &mut Ui) -> Option<Answer> {
    ui.heading("Shortcuts");
    // The list scrolls so the credits and the Close button stay in a small window.
    egui::ScrollArea::vertical()
        .max_height(HELP_LIST_HEIGHT)
        .show(ui, |ui| {
            egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
                for action in Action::ALL {
                    ui.label(action.label());
                    ui.weak(action.binding().map(describe).unwrap_or_default());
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
