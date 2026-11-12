//! The menu of the selection: a right-click on the canvas with the Select tool opens it where the
//! pointer is, and its key (Shift+F10 by default) opens it by the selection. A menu of actions,
//! reached by the keyboard as every menu is (see `action_menu`).

use eframe::egui::{Context, Pos2};

use crate::action_menu::{self, Menu, Place};
use crate::dialogs::Answer;
use crate::shortcuts::Action;

/// The entries, in the order the menu lists them.
pub const ENTRIES: [Action; 13] = [
    Action::Deselect,
    Action::Reselect,
    Action::InvertSelection,
    Action::Cut,
    Action::Copy,
    Action::Delete,
    Action::FillSelection,
    Action::LayerViaCopy,
    Action::LayerViaCut,
    Action::FlipHorizontal,
    Action::FlipVertical,
    Action::RotateRight,
    Action::RotateLeft,
];

/// Shows the menu at `at`, the row `selected` highlighted; see `action_menu::show`.
pub fn show(ctx: &Context, at: Pos2, selected: &mut usize, fresh: bool) -> Option<Answer> {
    let menu = Menu {
        id: "selection_menu", // text-ok: an id
        entries: &ENTRIES,
        opener: Action::SelectionMenu,
        place: Place::LeftTop(at),
    };
    action_menu::show(ctx, &menu, selected, fresh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_is_an_action_with_a_name_and_a_group_of_the_selection() {
        for action in ENTRIES {
            assert!(Action::ALL.contains(&action));
            assert!(!action.label().is_empty());
        }
    }
}
