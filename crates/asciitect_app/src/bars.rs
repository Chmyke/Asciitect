//! The bar above the canvas and the status line below it.

use asciitect_core::{Channel, FillMode, MAX_CANVAS, Mask, PasteNotice, Tool};
use asciitect_text::{BarText, Phrase};
use eframe::egui::{self, TextStyle, Ui};

use crate::canvas::Surface;
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::reference_panel::ReferencePanel;
use crate::resize::ResizePanel;
use crate::shortcuts::{Action, Keyboard};
use crate::size_bar;
use crate::{theme, view, widgets};

/// Side of the buttons of the top bar, in points.
const BUTTON_SIDE: f32 = 32.0;

/// Side of the buttons of the status bar, in points: smaller than the top bar's, so that the bar
/// stays a thin line under the drawing.
const STATUS_BUTTON: f32 = 20.0;

/// What the status bar says about a pasted text: the characters the font lacks, which became
/// empty cells, and the cut at the largest canvas, joined by ` · `; or that there was nothing to
/// draw. Empty when nothing was lost, and then the status bar shows no line.
pub fn paste_notice_text(notice: PasteNotice) -> String {
    match notice {
        PasteNotice::Nothing => BarText::NothingToPaste.to_string(),
        PasteNotice::Lost { missing, cut } => {
            let mut parts = Vec::new();
            if missing > 0 {
                parts.push(BarText::CharactersNotInFont { count: missing }.to_string());
            }
            if cut {
                parts.push(BarText::CutTo { size: MAX_CANVAS }.to_string());
            }
            parts.join(" · ")
        }
    }
}

/// The reminders the status bar shows while a setting that the color column may hide changes
/// what the tools do: a mask that is not all on, then a fill that reaches beyond the cells
/// touching the pressed one (only when Fill is the tool of a button). The Color-only reminder
/// gives way to the eraser notice, which says it already. Nothing at the default settings.
pub fn reminders(
    mask: Mask,
    fill: FillMode,
    tool: Tool,
    right_tool: Tool,
    erase_notice: bool,
) -> Vec<BarText> {
    let mut shown = Vec::new();
    let writes = match (
        mask.has(Channel::Glyph),
        mask.has(Channel::Color),
        mask.has(Channel::Background),
    ) {
        (true, true, true) => None,
        (true, false, false) => Some(BarText::WritesGlyphOnly),
        (false, true, false) => (!erase_notice).then_some(BarText::WritesColorOnly),
        (false, false, true) => Some(BarText::WritesBackgroundOnly),
        (true, true, false) => Some(BarText::WritesGlyphAndColor),
        (true, false, true) => Some(BarText::WritesGlyphAndBackground),
        (false, true, true) => Some(BarText::WritesColorAndBackground),
        // A mask is never empty.
        (false, false, false) => None,
    };
    shown.extend(writes);
    if fill.everywhere && (tool == Tool::Fill || right_tool == Tool::Fill) {
        shown.push(if fill.all_frames {
            BarText::FillEverywhereInEveryFrame
        } else {
            BarText::FillEverywhereInFrame
        });
    }
    shown
}

/// An icon button for an action: named by the action's label, with its shortcut in the tooltip.
pub fn action_button(
    ui: &mut Ui,
    icon: Icon,
    action: Action,
    selected: bool,
    enabled: bool,
) -> bool {
    action_button_sized(ui, icon, BUTTON_SIDE, action, selected, enabled)
}

/// `action_button` in a square of `size` points.
pub fn action_button_sized(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    action: Action,
    selected: bool,
    enabled: bool,
) -> bool {
    let tip = Keyboard::of(ui.ctx()).tip(action);
    icons::button_sized(ui, icon, size, &action.label(), &tip, selected, enabled).clicked()
}

/// File buttons: the same four on the desktop and in a page.
const FILES: [(Icon, Action); 4] = [
    (Icon::New, Action::New),
    (Icon::Open, Action::Open),
    (Icon::Save, Action::Save),
    (Icon::Export, Action::Export),
];

/// Files, undo and redo, the reference image and the size, then the settings and the help on the right. The
/// document name is the window's title (the tab's in a page), with its unsaved mark. Returns the
/// clicked action.
pub fn top(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut ResizePanel,
    reference: &mut ReferencePanel,
) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (icon, action) in FILES {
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
        reference.button(ui);
        ui.separator();
        size_bar::show(ui, editor, panel);
        // Right to left: the help menu's button is the rightmost, the settings before it.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (icon, action) in [
                (Icon::Help, Action::Help),
                (Icon::Settings, Action::Settings),
            ] {
                let tip = Keyboard::of(ui.ctx()).tip(action);
                let response =
                    icons::button_sized(ui, icon, BUTTON_SIDE, &action.label(), &tip, false, true);
                if action == Action::Help {
                    crate::help_menu::remember_anchor(ui.ctx(), response.rect);
                }
                if response.clicked() {
                    clicked = Some(action);
                }
            }
        });
    });
    clicked
}

/// The width of the view group at the right end of the status bar, spacings included: the grid
/// and the transparency, a separator, the zoom out button, the zoom and the zoom in button.
fn view_group_width(ui: &Ui) -> f32 {
    let zooms: Vec<String> = view::zoom_steps().map(view::zoom_label).collect();
    let label = widgets::widest(ui, &zooms, TextStyle::Body).x;
    let gap = ui.spacing().item_spacing.x;
    4.0 * STATUS_BUTTON + label + 6.0 * gap + SEPARATOR_ROOM
}

/// The room a separator takes in a row, in points: egui's default spacing.
const SEPARATOR_ROOM: f32 = 6.0;

/// The view of the drawing at the right end of the status bar, as Photoshop and Aseprite keep it
/// under the document: the grid and the transparency, on or off, then the zoom. Returns the zoom
/// asked for.
fn view_group(ui: &mut Ui, editor: &Editor, surface: &mut Surface) -> Option<Action> {
    let mut clicked = None;
    // Right to left: the first widget added is the rightmost.
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if action_button_sized(ui, Icon::ZoomIn, STATUS_BUTTON, Action::ZoomIn, false, true) {
            clicked = Some(Action::ZoomIn);
        }
        // As wide as the widest zoom, so the button left of it never moves.
        let zooms: Vec<String> = view::zoom_steps().map(view::zoom_label).collect();
        widgets::steady_label(ui, &view::zoom_label(editor.view.zoom), &zooms);
        if action_button_sized(
            ui,
            Icon::ZoomOut,
            STATUS_BUTTON,
            Action::ZoomOut,
            false,
            true,
        ) {
            clicked = Some(Action::ZoomOut);
        }
        ui.add(egui::Separator::default().spacing(SEPARATOR_ROOM));
        let keyboard = Keyboard::of(ui.ctx());
        for (icon, name, action, on) in [
            (
                Icon::Checker,
                BarText::Transparency,
                Action::Transparency,
                &mut surface.transparency,
            ),
            (
                Icon::Grid,
                BarText::Grid,
                Action::ToggleGrid,
                &mut surface.grid,
            ),
        ] {
            let name = name.show();
            let tip = keyboard.tip_as(action, &name, &action.what());
            if icons::toggle_sized(ui, icon, STATUS_BUTTON, &name, &tip, *on) {
                *on = !*on;
            }
        }
    });
    clicked
}

/// The cell under the pointer, what the settings change (see `reminders`), a crop, a swatch
/// being edited and a problem worth knowing, if any; then, at the right end, the view of the
/// drawing (see `view_group`). The size of the drawing is in the top bar alone.
///
/// The cell has a place of its own, as wide as the largest it can be, so that the pointer coming
/// and going never moves what follows. Returns the zoom asked for.
pub fn status(
    ui: &mut Ui,
    editor: &Editor,
    surface: &mut Surface,
    editing: Option<&str>,
    notice: Option<&str>,
) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        // The messages take what the view group leaves, and are cut at its edge rather than
        // pushing it: it stays in one place.
        let room = ui.available_width() - view_group_width(ui) - ui.spacing().item_spacing.x;
        ui.scope(|ui| {
            ui.set_max_width(room.max(0.0));
            let mut clip = ui.clip_rect();
            clip.max.x = clip.max.x.min(ui.max_rect().left() + room.max(0.0));
            ui.set_clip_rect(clip);
            messages(ui, editor, editing, notice);
        });
        clicked = view_group(ui, editor, surface);
    });
    clicked
}

/// The left side of the status bar: the cell under the pointer, then the messages.
fn messages(ui: &mut Ui, editor: &Editor, editing: Option<&str>, notice: Option<&str>) {
    // The place holds numbers up to the size of the largest canvas; a pointer far in the
    // margin of a zoomed-out one reads none, rather than numbers that would not fit.
    let hovered = editor
        .hover
        .filter(|(x, y)| x.unsigned_abs() <= MAX_CANVAS && y.unsigned_abs() <= MAX_CANVAS);
    let cell = hovered.map_or_else(String::new, |(x, y)| format!("{x}, {y}"));
    widgets::steady_label_left(
        ui,
        egui::RichText::new(cell).weak(),
        &[format!("-{MAX_CANVAS}, -{MAX_CANVAS}")],
    );
    let session = &editor.session;
    for text in reminders(
        session.mask(),
        session.fill,
        session.tool,
        session.right_tool(),
        session.erased_nothing(),
    ) {
        ui.separator();
        ui.weak(text.show());
    }
    if editor.crop_notice() {
        ui.separator();
        let keys = Keyboard::of(ui.ctx());
        let undo = keys
            .first_key(Action::Undo)
            .map(|binding| keys.describe(binding))
            .unwrap_or_default();
        ui.weak(BarText::CroppedUndoRestores { undo }.to_string());
    }
    if let Some(editing) = editing {
        ui.separator();
        ui.colored_label(theme::AMBER, editing);
    }
    if editor.session.erased_nothing() {
        ui.separator();
        ui.weak(BarText::ErasesNothing.show());
    }
    let pasted = session.paste_notice().map(paste_notice_text);
    if let Some(pasted) = pasted.filter(|text| !text.is_empty()) {
        ui.separator();
        ui.weak(pasted);
    }
    if let Some(notice) = notice {
        ui.separator();
        ui.colored_label(theme::RED, notice);
    }
    crate::refusals::show(ui, &editor.session);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(glyph: bool, color: bool, background: bool) -> Mask {
        Mask::new(glyph, color, background).unwrap()
    }

    fn texts(reminders: Vec<BarText>) -> Vec<String> {
        reminders.iter().map(ToString::to_string).collect()
    }

    fn shown(mask: Mask, fill: FillMode, tool: Tool, right_tool: Tool) -> Vec<String> {
        texts(reminders(mask, fill, tool, right_tool, false))
    }

    #[test]
    fn the_default_settings_show_nothing() {
        let fill = FillMode::default();
        assert!(shown(Mask::ALL, fill, Tool::Pencil, Tool::Eraser).is_empty());
        assert!(shown(Mask::ALL, fill, Tool::Fill, Tool::Eraser).is_empty());
    }

    #[test]
    fn each_mask_that_is_not_all_on_has_its_sentence() {
        let fill = FillMode::default();
        for (mask, text) in [
            (mask(true, false, false), "Writes: Glyph only"),
            (mask(false, true, false), "Writes: Color only"),
            (mask(false, false, true), "Writes: Background only"),
            (mask(true, true, false), "Writes: Glyph and Color"),
            (mask(true, false, true), "Writes: Glyph and Background"),
            (mask(false, true, true), "Writes: Color and Background"),
        ] {
            assert_eq!(shown(mask, fill, Tool::Pencil, Tool::Eraser), [text]);
        }
    }

    #[test]
    fn a_fill_that_reaches_far_is_named_only_when_fill_is_a_tool() {
        let frame = FillMode {
            everywhere: true,
            all_frames: false,
        };
        let every = FillMode {
            everywhere: true,
            all_frames: true,
        };
        let all = Mask::ALL;
        for (tool, right) in [
            (Tool::Fill, Tool::Eraser),
            (Tool::Pencil, Tool::Fill),
            (Tool::Fill, Tool::Fill),
        ] {
            assert_eq!(
                shown(all, frame, tool, right),
                ["Fill: everywhere in this frame"]
            );
            assert_eq!(
                shown(all, every, tool, right),
                ["Fill: everywhere in every frame"]
            );
        }
        assert!(shown(all, every, Tool::Pencil, Tool::Eraser).is_empty());
    }

    #[test]
    fn all_frames_counts_only_with_everywhere() {
        let fill = FillMode {
            everywhere: false,
            all_frames: true,
        };
        assert!(shown(Mask::ALL, fill, Tool::Fill, Tool::Fill).is_empty());
    }

    #[test]
    fn the_mask_and_the_fill_reminders_come_together_in_that_order() {
        let fill = FillMode {
            everywhere: true,
            all_frames: false,
        };
        assert_eq!(
            shown(mask(true, false, true), fill, Tool::Fill, Tool::Eraser),
            [
                "Writes: Glyph and Background",
                "Fill: everywhere in this frame"
            ]
        );
    }

    #[test]
    fn the_eraser_notice_replaces_the_color_only_reminder_alone() {
        let fill = FillMode {
            everywhere: true,
            all_frames: false,
        };
        assert_eq!(
            texts(reminders(
                mask(false, true, false),
                fill,
                Tool::Fill,
                Tool::Eraser,
                true
            )),
            ["Fill: everywhere in this frame"]
        );
        assert_eq!(
            texts(reminders(
                mask(true, false, false),
                fill,
                Tool::Fill,
                Tool::Eraser,
                true
            )),
            ["Writes: Glyph only", "Fill: everywhere in this frame"]
        );
    }

    #[test]
    fn the_paste_notice_says_what_was_lost() {
        for (notice, text) in [
            (
                PasteNotice::Lost {
                    missing: 1,
                    cut: false,
                },
                "1 character not in the font: left empty",
            ),
            (
                PasteNotice::Lost {
                    missing: 3,
                    cut: false,
                },
                "3 characters not in the font: left empty",
            ),
            (
                PasteNotice::Lost {
                    missing: 0,
                    cut: true,
                },
                "Cut to 1024 × 1024",
            ),
            (
                PasteNotice::Lost {
                    missing: 2,
                    cut: true,
                },
                "2 characters not in the font: left empty · Cut to 1024 × 1024",
            ),
            (PasteNotice::Nothing, "Nothing to paste from this text"),
        ] {
            assert_eq!(paste_notice_text(notice), text, "{notice:?}");
        }
    }

    #[test]
    fn a_notice_that_lost_nothing_has_no_text_for_the_status_bar_to_show() {
        let nothing_lost = PasteNotice::Lost {
            missing: 0,
            cut: false,
        };
        assert_eq!(paste_notice_text(nothing_lost), "");
    }
}
