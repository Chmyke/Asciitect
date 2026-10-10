//! The bar above the canvas and the status line below it.

use eframe::egui::{self, Ui};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::resize::{self, ResizePanel};
use crate::shortcuts::{Action, describe};
use crate::theme;

/// An icon button for an action: named by the action's label, with its shortcut in the tooltip.
pub fn action_button(
    ui: &mut Ui,
    icon: Icon,
    action: Action,
    selected: bool,
    enabled: bool,
) -> bool {
    icons::button(ui, icon, action.label(), &action.tip(), selected, enabled).clicked()
}

/// File buttons; the browser build only creates documents until the web release (lot 5).
const FILES: &[(Icon, Action)] = if cfg!(target_arch = "wasm32") {
    &[(Icon::New, Action::New)]
} else {
    &[
        (Icon::New, Action::New),
        (Icon::Open, Action::Open),
        (Icon::Save, Action::Save),
        (Icon::Export, Action::Export),
    ]
};

/// Files, undo and redo, the document name and size, then the zoom on the right.
/// Returns the clicked action.
pub fn top(ui: &mut Ui, editor: &mut Editor, panel: &mut ResizePanel) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for &(icon, action) in FILES {
            if action_button(ui, icon, action, false, true) {
                clicked = Some(action);
            }
        }
        ui.separator();
        let session = &editor.session;
        for (icon, action, enabled) in [
            (Icon::Undo, Action::Undo, session.can_undo()),
            (Icon::Redo, Action::Redo, session.can_redo()),
        ] {
            if action_button(ui, icon, action, false, enabled) {
                clicked = Some(action);
            }
        }
        ui.separator();
        ui.label(egui::RichText::new(editor.title()).strong());
        resize::size_button(ui, editor, panel);
        // Right to left: the first button added is the rightmost.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (icon, action) in [
                (Icon::Keyboard, Action::Help),
                (Icon::Fit, Action::ZoomFit),
                (Icon::ZoomIn, Action::ZoomIn),
            ] {
                if action_button(ui, icon, action, false, true) {
                    clicked = Some(action);
                }
            }
            ui.label(crate::view::zoom_label(editor.view.zoom));
            if action_button(ui, Icon::ZoomOut, Action::ZoomOut, false, true) {
                clicked = Some(Action::ZoomOut);
            }
        });
    });
    clicked
}

/// Canvas size, the cell under the pointer, and a problem worth knowing, if any.
pub fn status(ui: &mut Ui, editor: &Editor, notice: Option<&str>) {
    ui.horizontal(|ui| {
        let doc = editor.session.doc();
        ui.weak(format!("{} × {} cells", doc.cols(), doc.rows()));
        if editor.crop_notice() {
            ui.separator();
            let undo = Action::Undo.binding().map(describe).unwrap_or_default();
            ui.weak(format!("Cropped · {undo} restores"));
        }
        if let Some((x, y)) = editor.hover {
            ui.separator();
            ui.weak(format!("{x}, {y}"));
        }
        if let Some(notice) = notice {
            ui.separator();
            ui.colored_label(theme::RED, notice);
        }
    });
}
