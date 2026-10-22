//! The tool buttons: a click picks the tool, a right-click makes it the right-click tool.

use eframe::egui::{self, Align2, Id, Rect, Sense, TextStyle, Ui, WidgetInfo, WidgetType, vec2};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};
use crate::theme;
use asciitect_core::Tool;

/// The accessible name of the badge that marks the right-click tool's button.
pub const RIGHT_BADGE: &str = "Right-click tool";
/// Tooltip line of a tool that a right-click can take.
pub const RIGHT_TIP_SET: &str = "Right-click: set as right-click tool";
/// Tooltip line of the button that already is the right-click tool.
pub const RIGHT_TIP_IS: &str = "This is the right-click tool";
/// Tooltip line of a tool the right button refuses: Select and Text need more than one click,
/// Reference writes no cell.
pub const RIGHT_TIP_NEVER: &str = "Select, Text and Reference cannot be the right-click tool";

/// The letter on the badge.
const BADGE_LETTER: &str = "R";

/// Diameter of the badge, in points.
const BADGE_SIZE: f32 = 12.0;
/// Distance from the badge's center to the right and bottom edges of its button, in points.
const BADGE_INSET: f32 = 7.0;

const TOOLS: [(Icon, Action); 10] = [
    (Icon::Pencil, Action::Pencil),
    (Icon::Eraser, Action::Eraser),
    (Icon::Line, Action::Line),
    (Icon::Rect, Action::Rect),
    (Icon::Ellipse, Action::Ellipse),
    (Icon::Fill, Action::Fill),
    (Icon::Picker, Action::Picker),
    (Icon::Select, Action::Select),
    (Icon::Text, Action::Text),
    (Icon::Reference, Action::ReferenceTool),
];

/// The tooltip of a tool button: its name and key, then what a right-click on it does.
pub fn tool_tip(keys: Keyboard, action: Action, right_tool: Tool) -> String {
    let line = match action.tool() {
        Some(Tool::Select | Tool::Text | Tool::Reference) => RIGHT_TIP_NEVER,
        tool if tool == Some(right_tool) => RIGHT_TIP_IS,
        _ => RIGHT_TIP_SET,
    };
    format!("{}\n{line}", keys.tip(action))
}

/// Where the badge sits on a tool button: a round mark in its bottom right corner.
pub fn badge_rect(button: Rect) -> Rect {
    let center = button.max - vec2(BADGE_INSET, BADGE_INSET);
    Rect::from_center_size(center, vec2(BADGE_SIZE, BADGE_SIZE))
}

/// Paints the badge and gives it an accessible name. It only senses hovering: a click on it
/// goes to the button below.
fn badge(ui: &mut Ui, button: Rect) {
    let rect = badge_rect(button);
    ui.interact(rect, Id::new("right-click-tool-badge"), Sense::hover())
        .widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, RIGHT_BADGE));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.circle_filled(rect.center(), BADGE_SIZE / 2.0, theme::AMBER);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            BADGE_LETTER,
            TextStyle::Small.resolve(ui.style()),
            theme::BG,
        );
    }
}

/// One column of tools; the current one is highlighted and the right-click tool wears a badge.
/// Returns the clicked tool's action; a right-click on a tool sets the right-click tool.
pub fn show(ui: &mut Ui, editor: &mut Editor) -> Option<Action> {
    let mut clicked = None;
    let keys = Keyboard::of(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for (icon, action) in TOOLS {
            let Some(tool) = action.tool() else { continue };
            let tip = tool_tip(keys, action, editor.session.right_tool());
            let selected = tool == editor.session.tool;
            let response = icons::button(ui, icon, &action.label(), &tip, selected, true);
            if response.clicked() {
                clicked = Some(action);
            }
            if response.secondary_clicked() {
                editor.session.set_right_tool(tool);
            }
            if tool == editor.session.right_tool() {
                badge(ui, response.rect);
            }
        }
    });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shortcuts::Keyboard;
    use asciitect_core::Tool;
    use eframe::egui::{Rect, pos2, vec2};

    #[test]
    fn the_tool_tips_say_what_a_right_click_does() {
        let tip = |action, right| tool_tip(Keyboard::DESKTOP, action, right);
        assert_eq!(
            tip(Action::Pencil, Tool::Eraser),
            "Pencil · B\nRight-click: set as right-click tool"
        );
        assert_eq!(
            tip(Action::Eraser, Tool::Eraser),
            "Eraser · E\nThis is the right-click tool"
        );
        for action in [Action::Select, Action::Text, Action::ReferenceTool] {
            assert!(
                tip(action, Tool::Eraser).ends_with(RIGHT_TIP_NEVER),
                "{action:?}"
            );
        }
        assert_eq!(
            tip(Action::ReferenceTool, Tool::Eraser),
            "Reference tool · P\nSelect, Text and Reference cannot be the right-click tool"
        );
        let (what, does) = &crate::dialogs::MOUSE_HELP[1];
        assert_eq!(what.to_string(), "Right-click on a tool");
        assert_eq!(
            does.to_string(),
            "Makes it the right-click tool (not Select, Text or Reference)"
        );
    }

    #[test]
    fn the_badge_sits_in_the_bottom_right_corner_of_its_button() {
        let button = Rect::from_min_size(pos2(10.0, 20.0), vec2(32.0, 32.0));
        let badge = badge_rect(button);
        assert!(button.contains_rect(badge));
        assert_eq!(badge.size(), vec2(12.0, 12.0));
        assert_eq!(badge.center(), pos2(42.0 - 7.0, 52.0 - 7.0));
        let quarter = Rect::from_min_max(button.center(), button.max);
        assert!(quarter.contains_rect(badge), "{badge:?} in {quarter:?}");
    }
}
