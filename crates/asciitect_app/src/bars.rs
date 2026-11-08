//! The bar above the canvas and the status line below it.

use asciitect_core::{Channel, FillMode, MAX_CANVAS, Mask, PasteNotice, Tool};
use asciitect_text::{BarText, Phrase};
use eframe::egui::{self, TextStyle, Ui, vec2};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::reference_panel::ReferencePanel;
use crate::resize::ResizePanel;
use crate::shortcuts::{Action, Keyboard};
use crate::size_bar;
use crate::{theme, view, widgets};

/// Side of the buttons of the top bar, in points.
const BUTTON_SIDE: f32 = 32.0;

/// The room the top bar keeps for the document name, in points: a longer name is cut to fit, a
/// shorter one leaves the rest empty, so the widgets after the name never move with it.
pub const NAME_WIDTH: f32 = 220.0;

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

/// Files, undo and redo, the reference image, the document name and size, then the zoom on the
/// right. Returns the clicked action.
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
        // The name takes what the zoom group leaves, up to its place (the bar is built to leave it
        // room at the smallest window): the last of the left side, so that only a narrower window
        // moves it.
        let room = ui.available_width() - zoom_group_width(ui) - ui.spacing().item_spacing.x;
        document_name(ui, editor, room.clamp(0.0, NAME_WIDTH));
        // Right to left: the first button added is the rightmost.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (icon, action) in [
                (Icon::Help, Action::Help),
                (Icon::Settings, Action::Settings),
                (Icon::Fit, Action::ZoomFit),
                (Icon::ZoomIn, Action::ZoomIn),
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
            // As wide as the widest zoom, so the button left of it never moves.
            let zooms: Vec<String> = view::zoom_steps().map(view::zoom_label).collect();
            widgets::steady_label(ui, &view::zoom_label(editor.view.zoom), &zooms);
            if action_button(ui, Icon::ZoomOut, Action::ZoomOut, false, true) {
                clicked = Some(Action::ZoomOut);
            }
        });
    });
    clicked
}

/// The width of the zoom group at the right end of the top bar, spacings included: the help and
/// settings buttons, fit and zoom in buttons, the zoom, and the zoom out button.
fn zoom_group_width(ui: &Ui) -> f32 {
    let zooms: Vec<String> = view::zoom_steps().map(view::zoom_label).collect();
    let label = widgets::widest(ui, &zooms, TextStyle::Body).x;
    5.0 * BUTTON_SIDE + label + 5.0 * ui.spacing().item_spacing.x
}

/// The document name and, right after it, the mark of unsaved changes, in a place of `width`
/// (`NAME_WIDTH` at most) that they keep whatever they are, so that the widgets after it never
/// move. A name too long for the place is cut with "…" (it shows whole on hover), so that the
/// mark has its room, shown or not.
fn document_name(ui: &mut Ui, editor: &Editor, width: f32) {
    let mark_room = widgets::widest(ui, &["*"], TextStyle::Body).x + ui.spacing().item_spacing.x;
    let place = vec2(width, ui.spacing().interact_size.y);
    widgets::fixed_row(ui, place, |ui| {
        ui.scope(|ui| {
            ui.set_max_width((width - mark_room).max(0.0));
            ui.add(egui::Label::new(egui::RichText::new(editor.name()).strong()).truncate());
        });
        ui.add_visible(
            editor.is_modified(),
            egui::Label::new(egui::RichText::new("*").strong()),
        );
    });
}

/// Canvas size, the cell under the pointer, what the settings change (see `reminders`), a
/// crop, a swatch being edited, and a problem worth knowing, if any.
///
/// The size and the cell have a place of their own, as wide as the largest they can be, so that
/// the pointer coming and going, or a bigger canvas, never moves what follows. The separator
/// before the cell keeps its room while there is no cell to show.
pub fn status(ui: &mut Ui, editor: &Editor, editing: Option<&str>, notice: Option<&str>) {
    ui.horizontal(|ui| {
        let doc = editor.session.doc();
        widgets::steady_label_left(
            ui,
            egui::RichText::new(
                BarText::CanvasCells {
                    cols: doc.cols(),
                    rows: doc.rows(),
                }
                .to_string(),
            )
            .weak(),
            &[BarText::CanvasCells {
                cols: MAX_CANVAS,
                rows: MAX_CANVAS,
            }
            .to_string()],
        );
        // The place holds numbers up to the size of the largest canvas; a pointer far in the
        // margin of a zoomed-out one reads none, rather than numbers that would not fit.
        let hovered = editor
            .hover
            .filter(|(x, y)| x.unsigned_abs() <= MAX_CANVAS && y.unsigned_abs() <= MAX_CANVAS);
        ui.add_visible(hovered.is_some(), egui::Separator::default());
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
                .binding(Action::Undo)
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
    });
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
