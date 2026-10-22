//! ROLE: The dialog shown while the system's file dialog is open beside the window. It has no
//! button: the file dialog is the one to answer, and the window behind keeps drawing.
//! INVARIANTS: The answer is looked for once a frame while the dialog shows. A thread that ends
//! without answering counts as a dialog closed without a choice. Nothing dismisses this dialog
//! but the answer (see `Dialog::is_choosing`): dropped early, it would leave the file dialog open
//! with nobody to hear it.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use asciitect_text::{DialogText, Phrase};
use eframe::egui::Ui;

use super::{Answer, Purpose};

/// How often the window looks for the answer: too short a time for a person to notice, and
/// nothing else wakes the window while the person chooses.
const POLL: Duration = Duration::from_millis(50);

/// A question put to a file dialog beside the window, and what the answer is for.
pub struct Choosing {
    purpose: Purpose,
    answer: Receiver<Option<PathBuf>>,
}

impl Choosing {
    pub fn new(purpose: Purpose, answer: Receiver<Option<PathBuf>>) -> Self {
        Self { purpose, answer }
    }

    /// The choice, once it has arrived; `Some(None)` is a dialog closed without one.
    fn poll(&self) -> Option<Option<PathBuf>> {
        match self.answer.try_recv() {
            Ok(path) => Some(path),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(None),
        }
    }
}

pub(super) fn show(ui: &mut Ui, choosing: &mut Choosing) -> Option<Answer> {
    ui.heading(DialogText::WaitingForFileDialog.show());
    let Some(path) = choosing.poll() else {
        ui.ctx().request_repaint_after(POLL);
        return None;
    };
    // The answer is no input event: the window shows what it leads to at once, not at the next
    // poll.
    ui.ctx().request_repaint();
    Some(Answer::Chosen {
        purpose: choosing.purpose.clone(),
        path,
    })
}
