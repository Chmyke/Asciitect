//! Why a command did nothing, said in the status bar until the drawing changes.
//! WHY: The session notes the refusal and ends it with the next edit; this file only shows it, so
//! a new kind of refusal in `asciitect_core::Refused` needs no change here.

use asciitect_core::Session;
use eframe::egui::Ui;

use crate::theme;

/// Shows the last refusal of the session, after a separator, while the person is still owed it.
/// Shows nothing otherwise.
pub fn show(ui: &mut Ui, session: &Session) {
    if let Some(refused) = session.refused() {
        ui.separator();
        ui.colored_label(theme::RED, refused.to_string());
    }
}
