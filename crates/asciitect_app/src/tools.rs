//! The tool buttons.

use eframe::egui::{self, Ui};

use crate::bars::action_button;
use crate::editor::Editor;
use crate::icons::Icon;
use crate::shortcuts::Action;

const TOOLS: [(Icon, Action); 8] = [
    (Icon::Pencil, Action::Pencil),
    (Icon::Eraser, Action::Eraser),
    (Icon::Line, Action::Line),
    (Icon::Rect, Action::Rect),
    (Icon::Fill, Action::Fill),
    (Icon::Picker, Action::Picker),
    (Icon::Select, Action::Select),
    (Icon::Text, Action::Text),
];

/// Four tools per row; the current one is highlighted. Returns the clicked tool's action.
pub fn show(ui: &mut Ui, editor: &Editor) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for (icon, action) in TOOLS {
            let selected = action.tool() == Some(editor.session.tool);
            if action_button(ui, icon, action, selected, true) {
                clicked = Some(action);
            }
        }
    });
    clicked
}
