//! ROLE: The dialog of a long piece of work the window waits for: its progress, and Cancel.
//! INVARIANTS: The work is polled once a frame while the dialog shows; closing the dialog drops
//! the runner, which cancels the work.

use std::sync::Arc;

use asciitect_io::PngJob;
use eframe::egui::{self, Ui};

use super::Answer;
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
        runner: Runner<PngJob>,
        to: Destination,
    },
}

impl Work {
    fn title(&self) -> &'static str {
        match self {
            Self::Png { .. } => "Exporting PNG",
        }
    }
}

pub(super) fn show(ui: &mut Ui, work: &mut Work) -> Option<Answer> {
    ui.heading(work.title());
    let answer = match work {
        Work::Png { runner, to } => {
            let progress = runner.progress();
            let fraction = progress.done as f32 / progress.total.max(1) as f32;
            ui.add(egui::ProgressBar::new(fraction).show_percentage());
            match runner.poll(ui.ctx()) {
                Poll::Running => None,
                Poll::Done(bytes) => Some(Answer::PngReady {
                    bytes: Arc::from(bytes),
                    to: to.clone(),
                }),
                Poll::Failed(error) => Some(Answer::Failed(error.to_string())),
                Poll::Lost => Some(Answer::Cancel),
            }
        }
    };
    if answer.is_some() {
        return answer;
    }
    ui.button("Cancel").clicked().then_some(Answer::Cancel)
}
