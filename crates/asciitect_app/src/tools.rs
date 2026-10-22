//! The tool buttons: a click picks the tool, a right-click makes it the right-click tool.

use eframe::egui::{self, Align2, Id, Rect, Sense, TextStyle, Ui, WidgetInfo, WidgetType, vec2};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};
use crate::theme;
use asciitect_core::Tool;
use asciitect_text::{Phrase, ToolText};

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
        Some(Tool::Select | Tool::Text | Tool::Reference) => ToolText::RightTipNever,
        tool if tool == Some(right_tool) => ToolText::RightTipIs,
        _ => ToolText::RightTipSet,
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
        .widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, ToolText::RightBadge.show()));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.circle_filled(rect.center(), BADGE_SIZE / 2.0, theme::AMBER);
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            ToolText::RightBadgeLetter.show(),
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
                tip(action, Tool::Eraser).ends_with(&ToolText::RightTipNever.to_string()),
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
