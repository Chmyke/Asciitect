//! The tool buttons: a click picks the tool, a right-click makes it the right-click tool. The
//! Select button holds variants: it shows the one in force, and a click on it while it is the
//! tool opens a menu of all of them.

use eframe::egui::{
    self, Align2, Id, Popup, PopupCloseBehavior, Pos2, Rect, RectAlign, Sense, SetOpenCommand,
    TextStyle, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};
use crate::{theme, widgets};
use asciitect_core::{Session, Tool};
use asciitect_text::{Phrase, ToolText};

/// Diameter of the badge, in points.
const BADGE_SIZE: f32 = 12.0;
/// Distance from the badge's center to the right and bottom edges of its button, in points.
const BADGE_INSET: f32 = 7.0;

const TOOLS: [(Icon, Action); 11] = [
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
    (Icon::MoveTool, Action::MoveLayerTool),
];

/// The variants of the Select button, in the order of its menu, with their icons.
const SELECT_VARIANTS: [(Icon, Action); 3] = [
    (Icon::Select, Action::Select),
    (Icon::Lasso, Action::Lasso),
    (Icon::Wand, Action::Wand),
];

/// The side of the triangle that marks a button with variants, in points.
const MARK_SIZE: f32 = 5.0;
/// Distance from the right angle of that triangle to the left and bottom edges of its button.
const MARK_INSET: f32 = 3.0;

/// The height of a row of the menu of variants, in points.
const MENU_ROW: f32 = 30.0;
/// The room between the name and the key of a row of that menu, in points.
const MENU_KEY_GAP: f32 = 16.0;
/// The room between the button and its menu, in points.
const MENU_OFFSET: f32 = 4.0;

/// The variants that share the button of `action`, with their icons, when it has some: only
/// the Select button holds variants.
pub fn variants(action: Action) -> Option<&'static [(Icon, Action)]> {
    SELECT_VARIANTS
        .iter()
        .any(|(_, variant)| *variant == action)
        .then_some(&SELECT_VARIANTS[..])
}

/// The variant the button of `action` shows in `session`, with its icon: the variant in force
/// for a button that holds some, else the button's own.
fn shown(icon: Icon, action: Action, session: &Session) -> (Icon, Action) {
    let Some(variants) = variants(action) else {
        return (icon, action);
    };
    let current = Action::of_select_shape(session.select_shape());
    variants
        .iter()
        .copied()
        .find(|(_, variant)| *variant == current)
        .unwrap_or((icon, action))
}

/// The tooltip of a tool button: its name and key, then the variants a second click offers
/// when it holds some, then what a right-click on it does.
pub fn tool_tip(keys: Keyboard, action: Action, right_tool: Tool) -> String {
    let line = match action.tool() {
        Some(Tool::Select | Tool::Text | Tool::Reference | Tool::MoveLayer) => {
            ToolText::RightTipNever
        }
        tool if tool == Some(right_tool) => ToolText::RightTipIs,
        _ => ToolText::RightTipSet,
    };
    let mut tip = keys.tip(action);
    let others: Vec<String> = variants(action)
        .unwrap_or_default()
        .iter()
        .filter(|(_, variant)| *variant != action)
        .map(|(_, variant)| keys.tip(*variant))
        .collect();
    // The button that holds variants holds three: the line names the two others.
    if let [first, second] = others.as_slice() {
        let again = ToolText::ClickAgain {
            first: first.clone(),
            second: second.clone(),
        };
        tip = format!("{tip}\n{again}");
    }
    format!("{tip}\n{line}")
}

/// What the menu of the Select button keeps between frames.
#[derive(Default)]
pub struct VariantMenu {
    open: bool,
}

impl VariantMenu {
    /// Whether the menu was open in the last frame: Escape then closes it and does nothing else.
    pub fn is_open(&self) -> bool {
        self.open
    }
}

/// The corners of the triangle that marks a button with variants: a small one, filled, in its
/// bottom left corner, away from the badge of the right-click tool at the bottom right.
pub fn variants_mark(button: Rect) -> [Pos2; 3] {
    let corner = pos2(button.left() + MARK_INSET, button.bottom() - MARK_INSET);
    [
        corner,
        corner + vec2(MARK_SIZE, 0.0),
        corner - vec2(0.0, MARK_SIZE),
    ]
}

/// Where the badge sits on a tool button: a round mark in its bottom right corner.
pub fn badge_rect(button: Rect) -> Rect {
    let center = button.max - vec2(BADGE_INSET, BADGE_INSET);
    Rect::from_center_size(center, vec2(BADGE_SIZE, BADGE_SIZE))
}

/// The menu of a button with variants, beside it: a row for each, with its icon, its name and
/// its key, the one in force (`current`) lit. Escape or a click outside closes it. Returns the
/// variant chosen in it, which closes it too. It belongs to the tool in force: a click on the
/// button opens it only when `selected`, and it goes when another tool is chosen.
fn variant_menu(
    ui: &Ui,
    button: &egui::Response,
    variants: &[(Icon, Action)],
    current: Action,
    selected: bool,
    keys: Keyboard,
    menu: &mut VariantMenu,
) -> Option<Action> {
    let command = match (button.clicked(), selected) {
        (true, true) => Some(SetOpenCommand::Toggle),
        (_, false) => Some(SetOpenCommand::Bool(false)),
        (false, true) => None,
    };
    let popup = Popup::from_response(button)
        .open_memory(command)
        .align(RectAlign::RIGHT_START)
        .gap(MENU_OFFSET)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside);
    let id = popup.get_id();
    let names: Vec<String> = variants
        .iter()
        .map(|(_, variant)| variant.label())
        .collect();
    let bindings: Vec<String> = variants
        .iter()
        .map(|(_, variant)| {
            keys.binding(*variant)
                .map(|binding| keys.describe(binding))
                .unwrap_or_default()
        })
        .collect();
    let width = MENU_ROW
        + icons::MENU_GAP
        + widgets::widest(ui, &names, TextStyle::Body).x
        + MENU_KEY_GAP
        + widgets::widest(ui, &bindings, TextStyle::Body).x
        + icons::MENU_PAD;
    let mut chosen = None;
    let shown = popup.show(|ui| {
        for (((icon, variant), name), key) in variants.iter().zip(&names).zip(&bindings) {
            let key = (!key.is_empty()).then_some(key.as_str());
            let size = vec2(width, MENU_ROW);
            if icons::menu_row(ui, size, *icon, name, key, *variant == current) {
                chosen = Some(*variant);
            }
        }
    });
    if chosen.is_some() {
        Popup::close_id(ui.ctx(), id);
    }
    menu.open = shown.is_some() && chosen.is_none();
    chosen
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
/// Returns the action of the clicked tool, or of the variant chosen in the menu of the Select
/// button; a right-click on a tool sets the right-click tool.
pub fn show(ui: &mut Ui, editor: &mut Editor, menu: &mut VariantMenu) -> Option<Action> {
    let mut clicked = None;
    let keys = Keyboard::of(ui.ctx());
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for (icon, action) in TOOLS {
            let Some(tool) = action.tool() else { continue };
            let (icon, action) = shown(icon, action, &editor.session);
            let tip = tool_tip(keys, action, editor.session.right_tool());
            let selected = tool == editor.session.tool;
            let response = icons::button(ui, icon, &action.label(), &tip, selected, true);
            if let Some(variants) = variants(action) {
                let ink = icons::ink(selected || response.hovered(), true);
                ui.painter().add(egui::Shape::convex_polygon(
                    variants_mark(response.rect).to_vec(),
                    ink,
                    egui::Stroke::NONE,
                ));
                // A click on the tool in force opens or closes its menu; a click on it while
                // another tool is in force only chooses it.
                if let Some(chosen) =
                    variant_menu(ui, &response, variants, action, selected, keys, menu)
                {
                    clicked = Some(chosen);
                } else if response.clicked() && !selected {
                    clicked = Some(action);
                }
            } else if response.clicked() {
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
    use asciitect_core::{SelectShape, Tool};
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
        for action in [
            Action::Select,
            Action::Text,
            Action::ReferenceTool,
            Action::MoveLayerTool,
        ] {
            assert!(
                tip(action, Tool::Eraser).ends_with(&ToolText::RightTipNever.to_string()),
                "{action:?}"
            );
        }
        assert_eq!(
            tip(Action::ReferenceTool, Tool::Eraser),
            "Reference tool · P\nSelect, Text, Reference and Move layer cannot be the right-click tool"
        );
        let (what, does) = &crate::dialogs::MOUSE_HELP[1];
        assert_eq!(what.to_string(), "Right-click on a tool");
        assert_eq!(
            does.to_string(),
            "Makes it the right-click tool (not Select, Text, Reference or Move layer)"
        );
    }

    #[test]
    fn the_mark_of_variants_sits_in_the_bottom_left_corner_away_from_the_badge() {
        let button = Rect::from_min_size(pos2(10.0, 20.0), vec2(32.0, 32.0));
        let mark = variants_mark(button);
        let around = Rect::from_points(&mark);
        assert!(button.contains_rect(around), "{around:?}");
        assert!(!around.intersects(badge_rect(button)), "{around:?}");
        let quarter = Rect::from_min_max(
            pos2(button.left(), button.center().y),
            pos2(button.center().x, button.bottom()),
        );
        assert!(quarter.contains_rect(around), "{around:?} in {quarter:?}");
        assert!(around.width() >= 4.0 && around.height() >= 4.0, "visible");
    }

    #[test]
    fn only_select_holds_variants_and_its_button_shows_the_current_one() {
        for (_, action) in TOOLS {
            assert_eq!(
                variants(action).is_some(),
                action == Action::Select,
                "{action:?}"
            );
        }
        assert_eq!(
            variants(Action::Select),
            Some(
                &[
                    (Icon::Select, Action::Select),
                    (Icon::Lasso, Action::Lasso),
                    (Icon::Wand, Action::Wand)
                ][..]
            )
        );
        let doc = asciitect_core::Document::new(4, 4, asciitect_io::default_font()).unwrap();
        let mut session = Session::new(doc);
        for (shape, look) in [
            (SelectShape::Rect, (Icon::Select, Action::Select)),
            (SelectShape::Lasso, (Icon::Lasso, Action::Lasso)),
            (SelectShape::Wand, (Icon::Wand, Action::Wand)),
        ] {
            session.set_select_shape(shape);
            assert_eq!(shown(Icon::Select, Action::Select, &session), look);
            assert_eq!(
                shown(Icon::Pencil, Action::Pencil, &session),
                (Icon::Pencil, Action::Pencil)
            );
        }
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
