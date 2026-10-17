//! Where the panels go around the canvas. What the top bar and the tools ask for goes back to
//! `app` as an `Action`; the other panels act on the session themselves.

use eframe::egui::{self, Ui};

use crate::canvas::{self, Surface};
use crate::colors::{self, ColorPanel};
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::{self, Icon};
use crate::resize::ResizePanel;
use crate::shortcuts::Action;
use crate::{bars, tools};

/// Width of the tool column, in points: one 32-point button and its margins.
pub const TOOLS_WIDTH: f32 = 48.0;

/// Width of the color column, in points: eight palette blocks and its margins.
pub const COLORS_WIDTH: f32 = 164.0;

/// Width of the glyph panel, in points.
pub const GLYPHS_WIDTH: f32 = 280.0;

/// The canvas never gets narrower than this, in points.
pub const MIN_CANVAS_WIDTH: f32 = 320.0;

/// The smallest window: the side panels and a usable canvas.
pub const MIN_WINDOW: [f32; 2] = [880.0, 560.0];

/// Height the timeline starts with, in points.
pub const DEFAULT_TIMELINE_HEIGHT: f32 = 210.0;

/// The timeline's height in points, as the person last left it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineHeight(pub f32);

impl Default for TimelineHeight {
    fn default() -> Self {
        Self(DEFAULT_TIMELINE_HEIGHT)
    }
}

/// The buttons that flip and turn the selection, in the order of the strip over the canvas.
const TURNS: [(Icon, Action); 4] = [
    (Icon::FlipHorizontal, Action::FlipHorizontal),
    (Icon::FlipVertical, Action::FlipVertical),
    (Icon::RotateRight, Action::RotateRight),
    (Icon::RotateLeft, Action::RotateLeft),
];

/// What the panels keep from one frame to the next.
#[derive(Default)]
pub struct Panels {
    pub animation: crate::animation::AnimationPanel,
    pub surface: Surface,
    pub colors: ColorPanel,
    pub glyph_sheet: GlyphSheet,
    pub resize: ResizePanel,
    pub glyph_editor: crate::glyph_editor::GlyphEditor,
    pub fonts: crate::fonts::FontPanel,
    pub timeline_height: TimelineHeight,
}

/// The width of the vertical line between two groups of the strip, in points.
const SEPARATOR_WIDTH: f32 = 6.0;

/// The label of the button that lays a floating paste, and the key that does the same.
const APPLY: (&str, &str) = ("Apply", "Enter");

/// The label of the button that drops a floating paste, and the key that does the same.
const CANCEL: (&str, &str) = ("Cancel", "Esc");

/// How wide a button that reads `text` is, in points.
fn button_width(ui: &Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER);
    (galley.size().x + 2.0 * ui.spacing().button_padding.x).max(ui.spacing().interact_size.x)
}

/// Starts a group of `width` points in a wrapping row: after a separator when the group fits on
/// the line, else on the next line, with no separator.
fn begin_group(ui: &mut Ui, width: f32) {
    // The separator and the space after it come first; a group never wraps in the middle.
    let separated = SEPARATOR_WIDTH + ui.spacing().item_spacing.x + width;
    if ui.available_size_before_wrap().x < separated {
        ui.end_row();
    } else {
        ui.add(egui::Separator::default().spacing(SEPARATOR_WIDTH));
    }
}

/// The strip over the canvas: the grid, the transparency, the four turns and Apply and Cancel,
/// always all there and greyed when they cannot act; returns the turn that was asked for.
fn strip(ui: &mut Ui, editor: &mut Editor, surface: &mut Surface, playing: bool) -> Option<Action> {
    // It wraps on the width of the window alone, and each group wraps whole.
    let mut asked = None;
    ui.horizontal_wrapped(|ui| {
        ui.toggle_value(&mut surface.grid, "Grid");
        ui.toggle_value(&mut surface.transparency, "Transparency");
        let gap = ui.spacing().item_spacing.x;
        begin_group(
            ui,
            TURNS.len() as f32 * icons::BUTTON + (TURNS.len() - 1) as f32 * gap,
        );
        let turnable = editor.session.can_turn_selection() && !playing;
        for (icon, action) in TURNS {
            if bars::action_button(ui, icon, action, false, turnable) {
                asked = Some(action);
            }
        }
        begin_group(
            ui,
            button_width(ui, APPLY.0) + gap + button_width(ui, CANCEL.0),
        );
        let floating = editor.session.has_floating_selection();
        let apply = ui.add_enabled(floating, egui::Button::new(APPLY.0));
        if apply
            .on_hover_text(APPLY.1)
            .on_disabled_hover_text(APPLY.1)
            .clicked()
        {
            editor.session.commit_floating();
        }
        let cancel = ui.add_enabled(floating, egui::Button::new(CANCEL.0));
        if cancel
            .on_hover_text(CANCEL.1)
            .on_disabled_hover_text(CANCEL.1)
            .clicked()
        {
            editor.session.cancel_selection_gesture();
        }
    });
    asked
}

/// Top bar, status bar, then tools, colors, canvas and glyphs from left to right. Returns
/// what the person asked for in the panels during this frame.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    panels: &mut Panels,
    notice: Option<&str>,
) -> Option<Action> {
    let mut asked = None;
    panels.animation.tick(ui.ctx(), editor);
    // A click that closes the size panel is the panel's: the canvas under it ignores it.
    let canvas_editable = !panels.resize.open && !panels.animation.playback.is_playing();
    egui::Panel::top("top_bar").show(ui, |ui| {
        asked = asked.or(bars::top(ui, editor, &mut panels.resize));
    });
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        bars::status(ui, editor, notice);
    });
    let timeline = egui::Panel::bottom("timeline")
        .default_size(panels.timeline_height.0)
        .min_size(150.0)
        .max_size((ui.available_height() * 0.45).max(150.0))
        .resizable(true)
        .show(ui, |ui| {
            panels.animation.show_timeline(ui, editor);
        });
    panels.timeline_height = TimelineHeight(timeline.response.rect.height());
    egui::Panel::left("tools")
        .exact_size(TOOLS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            asked = asked.or(tools::show(ui, editor));
        });
    egui::Panel::left("colors")
        .exact_size(COLORS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            colors::show(ui, editor, &mut panels.colors, &mut panels.glyph_sheet);
        });
    egui::Panel::right("glyphs")
        .exact_size(GLYPHS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(!panels.animation.active_tab, "Typographer")
                    .clicked()
                {
                    panels.animation.active_tab = false;
                }
                if ui
                    .selectable_label(panels.animation.active_tab, "Animation")
                    .clicked()
                {
                    editor.session.finish_glyph_stroke();
                    panels.animation.active_tab = true;
                }
            });
            if panels.animation.active_tab {
                panels.animation.show_preview(ui, editor);
                return;
            }
            ui.horizontal(|ui| {
                if ui.button("Fonts…").clicked() {
                    editor.session.finish_glyph_stroke();
                    panels.fonts.open(&editor.session.doc().font);
                }
            });
            let sheet_height = (ui.available_height() * 0.46).max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), sheet_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    glyphs::show(ui, editor, &mut panels.glyph_sheet);
                },
            );
            ui.separator();
            panels.glyph_editor.show(ui, editor);
        });
    egui::CentralPanel::no_frame().show(ui, |ui| {
        egui::Frame::NONE
            .fill(crate::theme::CARD)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let playing = panels.animation.playback.is_playing();
                asked = asked.or(strip(ui, editor, &mut panels.surface, playing));
            });
        panels.surface.onion = panels.animation.onion && !panels.animation.playback.is_playing();
        canvas::show(
            ui,
            editor,
            &mut panels.surface,
            canvas_editable && !panels.animation.playback.is_playing(),
        );
    });
    asked
}
