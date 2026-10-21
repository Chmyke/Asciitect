//! ROLE: The dialog of a long piece of work the window waits for: its progress, and Cancel.
//! INVARIANTS: The work is polled once a frame while the dialog shows; closing the dialog drops
//! the runner, which cancels the work.

use std::sync::Arc;

use asciitect_io::{PngJob, ProjectJob};
use eframe::egui::{self, Ui};

use super::Answer;
#[cfg(not(target_arch = "wasm32"))]
use crate::disk_stamp::DiskStamp;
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
}

impl Work {
    fn title(&self) -> &'static str {
        match self {
            Self::Png { .. } => "Exporting PNG",
            Self::Open { .. } => "Opening project",
        }
    }

    fn progress(&self) -> asciitect_io::Progress {
        match self {
            Self::Png { runner, .. } => runner.progress(),
            Self::Open { runner, .. } => runner.progress(),
        }
    }
}

pub(super) fn show(ui: &mut Ui, work: &mut Work) -> Option<Answer> {
    ui.heading(work.title());
    let progress = work.progress();
    let fraction = progress.done as f32 / progress.total.max(1) as f32;
    ui.add(egui::ProgressBar::new(fraction).show_percentage());
    let answer = match work {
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
    };
    if answer.is_some() {
        return answer;
    }
    ui.button("Cancel").clicked().then_some(Answer::Cancel)
}
