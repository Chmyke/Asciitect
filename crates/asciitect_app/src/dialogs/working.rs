//! ROLE: The dialog of a long piece of work the window waits for: its progress, and Cancel.
//! INVARIANTS: The work is polled once a frame while the dialog shows, an image's only from the
//! frame after the one that first painted the dialog whole (laid out, faded in); Cancel wins over
//! work that ends in the same frame; closing the dialog drops the runner, which cancels the work.

use std::borrow::Cow;
use std::sync::Arc;

use asciitect_io::{PngJob, ProjectJob};
use asciitect_text::{CommonText, DialogText, Phrase, ToolText};
use eframe::egui::{self, Ui};

use super::Answer;
#[cfg(not(target_arch = "wasm32"))]
use crate::disk_stamp::DiskStamp;
use crate::reference_panel::{ImageRead, ImportPictureJob, import_failure};
use crate::work::{Poll, Runner};

/// Where a finished export goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Destination {
    /// Written at this path, on the desktop.
    #[cfg(not(target_arch = "wasm32"))]
    File(std::path::PathBuf),
    /// Downloaded under this file name, in a page.
    Download(String),
}

/// What is being waited for.
pub enum Work {
    Png {
        /// Boxed: the encoder it holds is far larger than a reader.
        runner: Box<Runner<PngJob>>,
        to: Destination,
    },
    /// A project being read; `name` starts its error messages, and the drawing takes `path`,
    /// the file as it was when its text was read (`disk`).
    Open {
        runner: Runner<ProjectJob>,
        name: String,
        path: std::path::PathBuf,
        #[cfg(not(target_arch = "wasm32"))]
        disk: DiskStamp,
    },
    /// An image being read into the reference, or for the conversion workshop, in one step;
    /// `name`, the file's, starts its error messages, and a pasted image has none.
    Picture {
        runner: Runner<ImportPictureJob>,
        name: Option<String>,
        /// The frame that first painted the dialog whole. WHY: the job is asked for its result
        /// only in a later frame, so that the dialog shows before the image is read; in a page,
        /// reading it holds the frame it runs in, and the screen keeps the frame before.
        painted_in: Option<u64>,
    },
}

impl Work {
    fn title(&self) -> Cow<'static, str> {
        match self {
            Self::Png { .. } => DialogText::ExportingPng.show(),
            Self::Open { .. } => DialogText::OpeningProject.show(),
            Self::Picture { .. } => ToolText::ImportingImage.show(),
        }
    }

    fn progress(&self) -> asciitect_io::Progress {
        match self {
            Self::Png { runner, .. } => runner.progress(),
            Self::Open { runner, .. } => runner.progress(),
            Self::Picture { runner, .. } => runner.progress(),
        }
    }
}

pub(super) fn show(ui: &mut Ui, work: &mut Work) -> Option<Answer> {
    ui.heading(work.title());
    let progress = work.progress();
    let fraction = progress.done as f32 / progress.total.max(1) as f32;
    ui.add(egui::ProgressBar::new(fraction).show_percentage());
    // WHY: read before the work is polled, so that a Cancel pressed wins even in the frame in
    // which the work ends: nothing it made is then used.
    if ui.button(CommonText::Cancel.show()).clicked() {
        return Some(Answer::Cancel);
    }
    match work {
        Work::Png { runner, to } => match runner.poll(ui.ctx()) {
            Poll::Running => None,
            Poll::Done(bytes) => Some(Answer::PngReady {
                bytes: Arc::from(bytes),
                to: to.clone(),
            }),
            Poll::Failed(error) => Some(Answer::Failed(error.to_string())),
            Poll::Lost => Some(Answer::Cancel),
        },
        Work::Open {
            runner,
            name,
            path,
            #[cfg(not(target_arch = "wasm32"))]
            disk,
        } => match runner.poll(ui.ctx()) {
            Poll::Running => None,
            Poll::Done(doc) => Some(Answer::Opened {
                doc: Box::new(doc),
                path: path.clone(),
                #[cfg(not(target_arch = "wasm32"))]
                disk: *disk,
            }),
            Poll::Failed(error) => Some(Answer::Failed(format!("{name}: {error}"))),
            Poll::Lost => Some(Answer::Cancel),
        },
        Work::Picture {
            runner,
            name,
            painted_in,
        } => {
            let frame = ui.ctx().cumulative_frame_nr();
            match *painted_in {
                Some(painted) if frame > painted => match runner.poll(ui.ctx()) {
                    Poll::Running => None,
                    Poll::Done(ImageRead::Reference(imported)) => Some(Answer::Imported(imported)),
                    Poll::Done(ImageRead::Frames(frames)) => Some(Answer::Decoded {
                        frames,
                        name: name.clone(),
                    }),
                    Poll::Failed(error) => {
                        Some(Answer::Failed(import_failure(name.as_deref(), &error)))
                    }
                    Poll::Lost => Some(Answer::Cancel),
                },
                _ => {
                    // A sizing pass lays the dialog out without painting it, and a dialog fades
                    // in: until it is opaque, the frame would show it barely there.
                    let whole = ui.is_visible() && !ui.is_sizing_pass() && ui.opacity() >= 1.0;
                    if painted_in.is_none() && whole {
                        *painted_in = Some(frame);
                    }
                    ui.ctx().request_repaint();
                    None
                }
            }
        }
    }
}
