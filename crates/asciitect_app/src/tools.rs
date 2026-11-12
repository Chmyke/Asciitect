//! The tool buttons: a click picks the tool, a right-click makes it the right-click tool. The
//! Select, Shapes and Text buttons hold variants: each shows the one in force, and a click on it
//! while it is the tool opens a menu of all of them. The variants of Shapes are the rectangle,
//! the ellipse and the five styles of box, each box row showing a small frame in the drawing's
//! font, greyed when that font lacks some of the style's characters. Straight lines have no
//! button: Shift draws them with the pencil and the eraser.

use eframe::egui::{
    self, Align2, Color32, CursorIcon, Id, Popup, PopupCloseBehavior, Pos2, Rect, RectAlign, Sense,
    SetOpenCommand, TextStyle, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};
use crate::{theme, widgets};
use asciitect_core::{BoxStyle, Font, RectShape, Session, Tool};
use asciitect_text::{Phrase, ToolText};

/// Diameter of the badge, in points.
const BADGE_SIZE: f32 = 12.0;
/// Distance from the badge's center to the right and bottom edges of its button, in points.
const BADGE_INSET: f32 = 7.0;

const TOOLS: [(Icon, Action); 10] = [
    (Icon::Pencil, Action::Pencil),
    (Icon::Eraser, Action::Eraser),
    (Icon::Rect, Action::Rect),
    (Icon::Fill, Action::Fill),
    (Icon::Gradient, Action::Gradient),
    (Icon::Picker, Action::Picker),
    (Icon::Select, Action::Select),
    (Icon::Text, Action::Text),
    (Icon::Reference, Action::ReferenceTool),
    (Icon::MoveTool, Action::MoveLayerTool),
];

/// A variant of a button that holds some: one row of its menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    /// A variant an action of its own chooses, shown with its icon: the three of Select, the
    /// rectangle and the ellipse of Shapes, and the three of Text.
    Action(Icon, Action),
    /// A style of box: the Box action chooses it, in the last style chosen.
    Box(BoxStyle),
}

impl Variant {
    /// The action that chooses the variant.
    pub fn action(self) -> Action {
        match self {
            Self::Action(_, action) => action,
            Self::Box(_) => Action::BoxTool,
        }
    }

    /// The name of the variant's row.
    pub fn name(self) -> String {
        match self {
            Self::Action(_, action) => action.label(),
            Self::Box(style) => style_name(style).to_string(),
        }
    }
}

/// The variants of the Select button, in the order of its menu, with their icons.
const SELECT_VARIANTS: [Variant; 3] = [
    Variant::Action(Icon::Select, Action::Select),
    Variant::Action(Icon::Lasso, Action::Lasso),
    Variant::Action(Icon::Wand, Action::Wand),
];

/// The variants of the Shapes button, in the order of its menu: the rectangle, the ellipse,
/// then the styles of box.
const SHAPE_VARIANTS: [Variant; 7] = [
    Variant::Action(Icon::Rect, Action::Rect),
    Variant::Action(Icon::Ellipse, Action::Ellipse),
    Variant::Box(BoxStyle::Single),
    Variant::Box(BoxStyle::Double),
    Variant::Box(BoxStyle::Heavy),
    Variant::Box(BoxStyle::Rounded),
    Variant::Box(BoxStyle::Ascii),
];

/// The variants of the Text button, in the order of its menu: one cell per character, big
/// letters of a FIGlet font, the drawing's font made big.
const TEXT_VARIANTS: [Variant; 3] = [
    Variant::Action(Icon::Text, Action::Text),
    Variant::Action(Icon::BigLetters, Action::BigLetters),
    Variant::Action(Icon::BigPixels, Action::BigPixels),
];

/// The name of a style of box, as its row of the menu reads it.
pub fn style_name(style: BoxStyle) -> ToolText {
    match style {
        BoxStyle::Single => ToolText::BoxSingle,
        BoxStyle::Double => ToolText::BoxDouble,
        BoxStyle::Heavy => ToolText::BoxHeavy,
        BoxStyle::Rounded => ToolText::BoxRounded,
        BoxStyle::Ascii => ToolText::BoxAscii,
    }
}

/// The small frame a row of the menu shows for `style`: three cells on two lines, row by row.
fn frame_chars(style: BoxStyle) -> [char; 6] {
    match style {
        BoxStyle::Single => ['┌', '─', '┐', '└', '─', '┘'],
        BoxStyle::Double => ['╔', '═', '╗', '╚', '═', '╝'],
        BoxStyle::Heavy => ['┏', '━', '┓', '┗', '━', '┛'],
        BoxStyle::Rounded => ['╭', '─', '╮', '╰', '─', '╯'],
        BoxStyle::Ascii => ['+', '-', '+', '+', '-', '+'],
    }
}

/// The columns and lines of that frame.
const FRAME_COLS: u32 = 3;
const FRAME_ROWS: u32 = 2;
/// The room between the frame and the edges of the square it sits in, in points.
const FRAME_MARGIN: f32 = 4.0;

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

/// The variants that share the button of `action`, when it has some: the Select, Shapes and
/// Text buttons hold variants.
pub fn variants(action: Action) -> Option<&'static [Variant]> {
    [
        &SELECT_VARIANTS[..],
        &SHAPE_VARIANTS[..],
        &TEXT_VARIANTS[..],
    ]
    .into_iter()
    .find(|variants| variants.iter().any(|variant| variant.action() == action))
}

/// Whether `tool` is one of the Shapes button: Rectangle (with its boxes) or Ellipse.
fn is_shape(tool: Tool) -> bool {
    matches!(tool, Tool::Rect | Tool::Ellipse)
}

/// The shape tool the Shapes button stands for: the left tool when it is one, else the right
/// tool when it is one, else `last`, the one it stood for before.
fn shape_in_force(session: &Session, last: Tool) -> Tool {
    [session.tool, session.right_tool()]
        .into_iter()
        .find(|&tool| is_shape(tool))
        .unwrap_or(last)
}

/// The variant in force on the button of `action` in `session`, when it holds some; `shape` is
/// the shape tool the Shapes button stands for (see `shape_in_force`).
fn in_force(action: Action, session: &Session, shape: Tool) -> Option<Variant> {
    let variants = variants(action)?;
    let wanted = match action.tool() {
        Some(tool) if is_shape(tool) && shape == Tool::Ellipse => Action::Ellipse,
        Some(tool) if is_shape(tool) && session.rect_shape() == RectShape::Box => {
            return Some(Variant::Box(session.box_style()));
        }
        Some(tool) if is_shape(tool) => Action::Rect,
        Some(Tool::Text) => Action::of_text_shape(session.text_shape()),
        _ => Action::of_select_shape(session.select_shape()),
    };
    variants
        .iter()
        .copied()
        .find(|variant| variant.action() == wanted)
}

/// What the button of `action` shows, with its icon: the variant in force (`current`) for a
/// button that holds some, a box showing the box, else the button's own.
fn shown(icon: Icon, action: Action, current: Option<Variant>) -> (Icon, Action) {
    match current {
        Some(Variant::Action(icon, action)) => (icon, action),
        Some(Variant::Box(_)) => (Icon::Box, Action::BoxTool),
        None => (icon, action),
    }
}

/// The tooltip of a tool button: its name and key, then the variants a second click offers
/// when it holds some (all but `current`, the one in force), then what a right-click on it does.
pub fn tool_tip(
    keys: Keyboard,
    action: Action,
    current: Option<Variant>,
    right_tool: Tool,
) -> String {
    let line = match action.tool() {
        Some(Tool::Select | Tool::Text | Tool::Reference | Tool::MoveLayer) => {
            ToolText::RightTipNever
        }
        tool if tool == Some(right_tool) => ToolText::RightTipIs,
        _ => ToolText::RightTipSet,
    };
    let mut tip = keys.tip(action);
    if matches!(action.tool(), Some(Tool::Pencil | Tool::Eraser)) {
        tip = format!("{tip}\n{}", ToolText::StraightTip);
    }
    let others: Vec<String> = variants(action)
        .unwrap_or_default()
        .iter()
        .filter(|variant| Some(**variant) != current)
        .map(|variant| match variant {
            Variant::Action(_, action) => keys.named(*action),
            Variant::Box(style) => ToolText::BoxStyleNamed {
                name: style_name(*style).to_string(),
            }
            .to_string(),
        })
        .collect();
    if !others.is_empty() {
        tip = format!("{tip}\n{}", ToolText::ClickAgain { others });
    }
    format!("{tip}\n{line}")
}

/// What the menus of the buttons with variants keep between frames.
pub struct VariantMenu {
    open: bool,
    /// The glyphs of the drawing's font that the frames of the box styles are drawn with.
    sheet: GlyphSheet,
    /// The shape tool the Shapes button stood for last: it keeps showing it while neither
    /// button holds a shape tool.
    shape: Tool,
}

impl Default for VariantMenu {
    fn default() -> Self {
        Self {
            open: false,
            sheet: GlyphSheet::default(),
            shape: Tool::Rect,
        }
    }
}

impl VariantMenu {
    /// Whether a menu was open in the last frame: Escape then closes it and does nothing else.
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

/// The menu of a button with variants, beside it: a row for each, with its icon (or the frame of
/// a box style), its name and its key, the one in force (`current`) lit. Escape or a click
/// outside closes it. Returns the variant chosen in it, which closes it too. It belongs to the
/// tool in force: a click on the button opens it only when `selected`, and it goes when another
/// tool is chosen.
#[allow(clippy::too_many_arguments)]
fn variant_menu(
    ui: &Ui,
    button: &egui::Response,
    variants: &[Variant],
    current: Option<Variant>,
    selected: bool,
    keys: Keyboard,
    menu: &mut VariantMenu,
    session: &Session,
) -> Option<Variant> {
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
    let names: Vec<String> = variants.iter().map(|variant| variant.name()).collect();
    // The Box action takes the box in its last style: its key stands on that style's row.
    let bindings: Vec<String> = variants
        .iter()
        .map(|variant| match variant {
            Variant::Box(style) if *style != session.box_style() => None,
            variant => keys.first_key(variant.action()),
        })
        .map(|binding| {
            binding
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
    let font = session.drawing_font();
    let sheet = &mut menu.sheet;
    let shown = popup.show(|ui| {
        for ((variant, name), key) in variants.iter().zip(&names).zip(&bindings) {
            let key = (!key.is_empty()).then_some(key.as_str());
            let size = vec2(width, MENU_ROW);
            let lit = Some(*variant) == current;
            let clicked = match variant {
                Variant::Action(icon, _) => icons::menu_row(ui, size, *icon, name, key, lit),
                Variant::Box(style) => {
                    let row = BoxRow {
                        style: *style,
                        name,
                        key,
                        current: lit,
                        missing: session.box_offered(*style).err(),
                    };
                    box_row(ui, size, &row, font, sheet)
                }
            };
            if clicked {
                chosen = Some(*variant);
            }
        }
    });
    if chosen.is_some() {
        Popup::close_id(ui.ctx(), id);
    }
    menu.open |= shown.is_some() && chosen.is_none();
    chosen
}

/// What a row of a box style shows.
struct BoxRow<'a> {
    style: BoxStyle,
    name: &'a str,
    key: Option<&'a str>,
    /// The style is the one in force.
    current: bool,
    /// The characters of the style the drawing's font lacks, which grey the row.
    missing: Option<Vec<char>>,
}

/// A row of the menu of the Rectangle button for a box style, in the look of `icons::menu_row`:
/// a small frame of the style drawn with the glyphs of `font`, its name and the key. A style the
/// font cannot draw whole is greyed, and its tooltip names the characters it lacks. Returns
/// whether it was clicked.
fn box_row(
    ui: &mut Ui,
    size: egui::Vec2,
    row: &BoxRow,
    font: &Font,
    sheet: &mut GlyphSheet,
) -> bool {
    ui.scope(|ui| {
        if row.missing.is_some() {
            ui.disable();
        }
        let enabled = ui.is_enabled();
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::Button, enabled, row.current, row.name)
        });
        if ui.is_rect_visible(rect) {
            let lit = enabled && (row.current || response.hovered());
            if lit {
                ui.painter().rect_filled(rect, 3.0, theme::CARD2);
            }
            let color = if !enabled {
                icons::ink(false, false)
            } else if lit {
                theme::TEXT
            } else {
                theme::DIM
            };
            let square = Rect::from_min_size(rect.min, vec2(rect.height(), rect.height()));
            paint_frame(ui, sheet, font, row.style, square, color);
            let text = TextStyle::Body.resolve(ui.style());
            ui.painter().text(
                pos2(square.right() + icons::MENU_GAP, rect.center().y),
                Align2::LEFT_CENTER,
                row.name,
                text.clone(),
                color,
            );
            if let Some(key) = row.key {
                ui.painter().text(
                    pos2(rect.right() - icons::MENU_PAD, rect.center().y),
                    Align2::RIGHT_CENTER,
                    key,
                    text,
                    theme::DIM,
                );
            }
        }
        match &row.missing {
            Some(chars) => response
                .on_disabled_hover_text(
                    ToolText::FontLacks {
                        chars: chars.clone(),
                    }
                    .show(),
                )
                .clicked(),
            None => response.on_hover_cursor(CursorIcon::PointingHand).clicked(),
        }
    })
    .inner
}

/// The cells of the small frame of a box style in `square`, row by row: as large as the square
/// allows with its margin, in the proportions of the cells of `font`, centered.
pub fn frame_cells(font: &Font, square: Rect) -> Vec<Rect> {
    let room = square.shrink(FRAME_MARGIN).size();
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let scale = (room.x / (FRAME_COLS as f32 * cell_w)).min(room.y / (FRAME_ROWS as f32 * cell_h));
    let cell = vec2(cell_w, cell_h) * scale;
    let frame = Rect::from_center_size(
        square.center(),
        vec2(FRAME_COLS as f32 * cell.x, FRAME_ROWS as f32 * cell.y),
    );
    (0..FRAME_ROWS * FRAME_COLS)
        .map(|index| {
            let (col, line) = ((index % FRAME_COLS) as f32, (index / FRAME_COLS) as f32);
            Rect::from_min_size(frame.min + vec2(col * cell.x, line * cell.y), cell)
        })
        .collect()
}

/// Paints the small frame of `style` in `square` with the glyphs of `font`, tinted `color`. A
/// character the font lacks leaves its cell empty.
fn paint_frame(
    ui: &Ui,
    sheet: &mut GlyphSheet,
    font: &Font,
    style: BoxStyle,
    square: Rect,
    color: Color32,
) {
    for (ch, cell) in frame_chars(style)
        .into_iter()
        .zip(frame_cells(font, square))
    {
        if let Some(id) = font.by_char(ch) {
            glyphs::paint_glyph(ui, sheet, font, id, cell, color);
        }
    }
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
/// Returns the action of the clicked tool, or of the variant chosen in the menu of a button
/// with variants (a box style chosen there is set at once); a right-click on a tool sets the
/// right-click tool.
pub fn show(ui: &mut Ui, editor: &mut Editor, menu: &mut VariantMenu) -> Option<Action> {
    let mut clicked = None;
    let keys = Keyboard::of(ui.ctx());
    menu.open = false;
    menu.shape = shape_in_force(&editor.session, menu.shape);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for (icon, action) in TOOLS {
            let current = in_force(action, &editor.session, menu.shape);
            let (icon, action) = shown(icon, action, current);
            let Some(tool) = action.tool() else { continue };
            let tip = tool_tip(keys, action, current, editor.session.right_tool());
            let selected = tool == editor.session.tool;
            let response = icons::button(ui, icon, &action.label(), &tip, selected, true);
            // A click on the Select tool in force drops the selection when there is one; with
            // none, it opens the menu of its variants as for the other buttons.
            let deselects = selected
                && tool == Tool::Select
                && response.clicked()
                && editor.session.has_selection();
            if deselects {
                editor.session.deselect();
            }
            if deselects {
                // Done: the click neither opens the menu nor chooses the tool again.
            } else if let Some(variants) = variants(action) {
                let ink = icons::ink(selected || response.hovered(), true);
                ui.painter().add(egui::Shape::convex_polygon(
                    variants_mark(response.rect).to_vec(),
                    ink,
                    egui::Stroke::NONE,
                ));
                // A click on the tool in force opens or closes its menu; a click on it while
                // another tool is in force only chooses it.
                if let Some(chosen) = variant_menu(
                    ui,
                    &response,
                    variants,
                    current,
                    selected,
                    keys,
                    menu,
                    &editor.session,
                ) {
                    if let Variant::Box(style) = chosen {
                        editor.session.set_box_style(style);
                    }
                    clicked = Some(chosen.action());
                } else if response.clicked() && !selected {
                    clicked = Some(action);
                }
            } else if response.clicked() {
                clicked = Some(action);
            }
            if response.secondary_clicked() {
                editor.session.set_right_tool(tool);
            }
            let right = editor.session.right_tool();
            if tool == right || (is_shape(tool) && is_shape(right)) {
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
    use asciitect_core::{SelectShape, TextShape, Tool};
    use eframe::egui::{Rect, pos2, vec2};

    #[test]
    fn the_tool_tips_say_what_a_right_click_does() {
        let tip = |action, right| tool_tip(Keyboard::DESKTOP, action, None, right);
        assert_eq!(
            tip(Action::Pencil, Tool::Eraser),
            "Pencil: paints the brush cell by cell (B)\nShift+click: straight line from the last \
             point\nShift+drag: across or down only\nRight-click: set as right-click tool"
        );
        assert_eq!(
            tip(Action::Eraser, Tool::Eraser),
            "Eraser: empties the cells it passes over (E)\nShift+click: straight line from the last \
             point\nShift+drag: across or down only\nThis is the right-click tool"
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
            "Reference tool: moves and scales the reference image (P)\nSelect, Text, Reference and Move layer cannot be the right-click tool"
        );
        let (what, does) = &crate::dialogs::MOUSE_HELP[1];
        assert_eq!(what.to_string(), "Right-click on a tool");
        assert_eq!(
            does.to_string(),
            "Makes it the right-click tool (drawing tools only)"
        );
    }

    #[test]
    fn the_tool_tips_of_the_buttons_with_variants_name_all_the_others() {
        let tip = |action, current| tool_tip(Keyboard::DESKTOP, action, current, Tool::Eraser);
        let lasso = Some(Variant::Action(Icon::Lasso, Action::Lasso));
        assert_eq!(
            tip(Action::Lasso, lasso),
            "Lasso: picks the cells inside a free outline (Q)\nClick again: Rectangle selection (M), Magic wand (W)\n\
             Select, Text, Reference and Move layer cannot be the right-click tool"
        );
        let plain = Some(Variant::Action(Icon::Rect, Action::Rect));
        assert_eq!(
            tip(Action::Rect, plain),
            "Rectangle: draws a rectangle (U)\nClick again: Ellipse (O), Single box, Double box, Heavy box, Rounded box, ASCII box\n\
             Right-click: set as right-click tool"
        );
        let double = Some(Variant::Box(BoxStyle::Double));
        assert_eq!(
            tip(Action::BoxTool, double),
            "Box: draws a frame in box-drawing glyphs (K)\nClick again: Rectangle (U), Ellipse (O), Single box, Heavy box, Rounded box, ASCII box\n\
             Right-click: set as right-click tool"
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
    fn select_shapes_and_text_hold_variants_and_their_buttons_show_the_current_one() {
        for (_, action) in TOOLS {
            assert_eq!(
                variants(action).is_some(),
                matches!(action, Action::Select | Action::Rect | Action::Text),
                "{action:?}"
            );
        }
        assert_eq!(variants(Action::BigPixels), Some(&TEXT_VARIANTS[..]));
        let rows: Vec<String> = TEXT_VARIANTS.iter().map(|v| v.name()).collect();
        assert_eq!(rows, ["Text", "Big letters", "Big pixels"]);
        assert_eq!(variants(Action::Select), Some(&SELECT_VARIANTS[..]));
        assert_eq!(variants(Action::Wand), Some(&SELECT_VARIANTS[..]));
        assert_eq!(variants(Action::BoxTool), Some(&SHAPE_VARIANTS[..]));
        assert_eq!(variants(Action::Ellipse), Some(&SHAPE_VARIANTS[..]));
        let rows: Vec<String> = SHAPE_VARIANTS.iter().map(|v| v.name()).collect();
        assert_eq!(
            rows,
            [
                "Rectangle",
                "Ellipse",
                "Single",
                "Double",
                "Heavy",
                "Rounded",
                "ASCII"
            ]
        );
        let doc = asciitect_core::Document::new(4, 4, asciitect_io::default_font()).unwrap();
        let mut session = Session::new(doc);
        let look = |action, session: &Session| {
            shown(Icon::Select, action, in_force(action, session, Tool::Rect))
        };
        for (shape, seen) in [
            (SelectShape::Rect, (Icon::Select, Action::Select)),
            (SelectShape::Lasso, (Icon::Lasso, Action::Lasso)),
            (SelectShape::Wand, (Icon::Wand, Action::Wand)),
        ] {
            session.set_select_shape(shape);
            assert_eq!(look(Action::Select, &session), seen);
            assert_eq!(
                shown(
                    Icon::Pencil,
                    Action::Pencil,
                    in_force(Action::Pencil, &session, Tool::Rect)
                ),
                (Icon::Pencil, Action::Pencil)
            );
        }
        assert_eq!(
            shown(
                Icon::Rect,
                Action::Rect,
                in_force(Action::Rect, &session, Tool::Rect)
            ),
            (Icon::Rect, Action::Rect)
        );
        session.set_rect_shape(RectShape::Box);
        assert!(session.set_box_style(BoxStyle::Heavy));
        assert_eq!(
            in_force(Action::Rect, &session, Tool::Rect),
            Some(Variant::Box(BoxStyle::Heavy))
        );
        assert_eq!(
            shown(
                Icon::Rect,
                Action::Rect,
                in_force(Action::Rect, &session, Tool::Rect)
            ),
            (Icon::Box, Action::BoxTool)
        );
        // The Shapes button shows the ellipse while it is the shape tool in force.
        let ellipse = in_force(Action::Rect, &session, Tool::Ellipse);
        assert_eq!(
            shown(Icon::Rect, Action::Rect, ellipse),
            (Icon::Ellipse, Action::Ellipse)
        );
        for (shape, seen) in [
            (TextShape::Big, (Icon::BigLetters, Action::BigLetters)),
            (TextShape::Pixels, (Icon::BigPixels, Action::BigPixels)),
            (TextShape::Cells, (Icon::Text, Action::Text)),
        ] {
            session.set_text_shape(shape);
            assert_eq!(
                shown(
                    Icon::Text,
                    Action::Text,
                    in_force(Action::Text, &session, Tool::Rect)
                ),
                seen
            );
        }
    }

    #[test]
    fn the_shapes_button_stands_for_the_shape_tool_of_either_button_else_the_last_one() {
        let doc = asciitect_core::Document::new(4, 4, asciitect_io::default_font()).unwrap();
        let mut session = Session::new(doc);
        session.tool = Tool::Pencil;
        session.set_right_tool(Tool::Eraser);
        assert_eq!(shape_in_force(&session, Tool::Ellipse), Tool::Ellipse);
        session.set_right_tool(Tool::Rect);
        assert_eq!(shape_in_force(&session, Tool::Ellipse), Tool::Rect);
        session.tool = Tool::Ellipse;
        assert_eq!(
            shape_in_force(&session, Tool::Rect),
            Tool::Ellipse,
            "the left one first"
        );
    }

    #[test]
    fn the_frame_of_a_row_is_three_cells_on_two_lines_of_the_fonts_proportions() {
        let square = Rect::from_min_size(pos2(0.0, 0.0), vec2(30.0, 30.0));
        for font in [asciitect_io::default_font(), crate::test_fonts::tall_font()] {
            let cells = frame_cells(&font, square);
            assert_eq!(cells.len(), 6);
            let ratio = font.cell_w() as f32 / font.cell_h() as f32;
            for cell in &cells {
                assert!(
                    square.shrink(FRAME_MARGIN - 0.01).contains_rect(*cell),
                    "{cell:?}"
                );
                assert!((cell.width() / cell.height() - ratio).abs() < 1e-3);
            }
            assert!(
                (cells[1].left() - cells[0].right()).abs() < 1e-3,
                "side by side"
            );
            assert!(
                (cells[3].top() - cells[0].bottom()).abs() < 1e-3,
                "one under the other"
            );
        }
        // Every frame character belongs to the set of its style.
        for style in BoxStyle::ALL {
            for ch in frame_chars(style) {
                assert!(
                    asciitect_core::style_chars(style).contains(&ch),
                    "{style:?} {ch}"
                );
            }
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
