//! Where the panels go around the canvas. What the top bar and the tools ask for goes back to
//! `app` as an `Action`; the other panels act on the session themselves.

use asciitect_text::{BarText, CommonText, Phrase, ShortcutText};
use eframe::egui::{self, Ui};

use crate::canvas::{self, Surface};
use crate::colors::{self, ColorPanel};
use crate::editor::Editor;
use crate::glyph_window::GlyphWindow;
use crate::glyphs::{self, GlyphSheet};
use crate::icons::{self, Icon};
use crate::resize::ResizePanel;
use crate::shortcuts::Action;
use crate::{bars, tools};

/// Width of the tool column, in points: one 32-point button and its margins.
pub const TOOLS_WIDTH: f32 = 48.0;

/// Width of the color column, in points: its left margin (8), eight palette blocks (144) and
/// the lane of their scroll bar (8), the lane of the column's own bar in place of a right margin
/// (8), and the point egui keeps for the line between the column and the canvas.
pub const COLORS_WIDTH: f32 = 169.0;

/// Width of the glyph panel, in points.
pub const GLYPHS_WIDTH: f32 = 280.0;

/// The canvas never gets narrower than this, in points.
pub const MIN_CANVAS_WIDTH: f32 = 320.0;

/// The smallest window: the side panels and a usable canvas.
pub const MIN_WINDOW: [f32; 2] = [880.0, 560.0];

/// The inner size that brings a window larger than its screen back within it, or `None` when
/// it fits. `frame` is what the system adds around the inner size (the title bar). A dialog is
/// centred on the window: on a window taller than the screen, it would open out of reach.
pub fn fit_on_screen(
    inner: egui::Vec2,
    frame: egui::Vec2,
    monitor: egui::Vec2,
) -> Option<egui::Vec2> {
    let limit = (monitor - frame).max(egui::Vec2::from(MIN_WINDOW));
    // Half a point of slack: a size converted back and forth between points and pixels.
    let over = inner.x > limit.x + 0.5 || inner.y > limit.y + 0.5;
    over.then(|| inner.min(limit))
}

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

/// Height the band folded to the layers starts with, in points: the row of the corner and two
/// layers, with the margins of the panel.
pub const DEFAULT_LAYERS_HEIGHT: f32 = 112.0;

/// The folded band never gets lower than this, in points: the corner and one layer.
const MIN_LAYERS_HEIGHT: f32 = 82.0;

/// The height of the band folded to the layers, in points, as the person last left it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayersHeight(pub f32);

impl Default for LayersHeight {
    fn default() -> Self {
        Self(DEFAULT_LAYERS_HEIGHT)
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
    pub glyph_tabs: glyphs::GlyphTabs,
    pub glyph_window: GlyphWindow,
    pub resize: ResizePanel,
    pub brush: crate::tool_options::BrushMenu,
    pub variant_menu: tools::VariantMenu,
    pub reference: crate::reference_panel::ReferencePanel,
    pub layer: crate::layer_panel::LayerPanel,
    pub glyph_editor: crate::glyph_editor::GlyphEditor,
    pub fonts: crate::fonts::FontPanel,
    pub big_text: crate::big_text::BigTextPanel,
    pub filters: crate::filters::FilterPanel,
    pub workshop: crate::workshop::Workshop,
    pub timeline_height: TimelineHeight,
    pub layers_height: LayersHeight,
}

/// The width of the vertical line between two groups of the strip, in points.
const SEPARATOR_WIDTH: f32 = 6.0;

/// The label of the button that lays a floating paste, and the key that does the same.
const APPLY: (CommonText, ShortcutText) = (CommonText::Apply, ShortcutText::KeyEnter);

/// The label of the button that drops a floating paste, and the key that does the same.
const CANCEL: (CommonText, ShortcutText) = (CommonText::Cancel, ShortcutText::KeyEsc);

/// How wide a button that reads `text` is, framed, in points.
fn button_width(ui: &Ui, text: &str) -> f32 {
    let font = ui
        .style()
        .override_font_id
        .clone()
        .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()));
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER);
    // Exact: egui's frame margin is integral (Margin is i8) and so is the padding of the theme.
    galley.size().x + 2.0 * ui.spacing().button_padding.x
}

/// Whether each group of `widths` starts a new line, on lines `row` wide where `first` points of
/// the first line are taken; a group is preceded by a separator, except at the start of a line.
pub(crate) fn group_breaks<const N: usize>(
    row: f32,
    gap: f32,
    first: f32,
    widths: [f32; N],
) -> [bool; N] {
    // `used` is where the next widget goes on its line, the gap after the last one included.
    let mut used = first + gap;
    widths.map(|width| {
        let new_line = row - used < SEPARATOR_WIDTH + gap + width;
        if new_line {
            used = 0.0;
        } else {
            used += SEPARATOR_WIDTH + gap;
        }
        used += width + gap;
        new_line
    })
}

/// Starts a group, on the next line with no separator or after a separator on this one.
pub(crate) fn begin_group(ui: &mut Ui, new_line: bool) {
    if new_line {
        ui.end_row();
    } else {
        ui.add(egui::Separator::default().spacing(SEPARATOR_WIDTH));
    }
}

/// The strip over the canvas: the grid, the transparency, the four turns and Apply and Cancel,
/// always all there and greyed when they cannot act; returns the turn that was asked for.
fn strip(ui: &mut Ui, editor: &mut Editor, surface: &mut Surface, playing: bool) -> Option<Action> {
    let mut asked = None;
    ui.horizontal_wrapped(|ui| {
        // The lines break on the width of the strip and on widths worked out here, the toggles
        // framed: where a widget ended up, framed or not, never moves a group to another line.
        let gap = ui.spacing().item_spacing.x;
        let turns = TURNS.len() as f32 * icons::BUTTON + (TURNS.len() - 1) as f32 * gap;
        let (grid, transparency) = (BarText::Grid.show(), BarText::Transparency.show());
        let placing = button_width(ui, &APPLY.0.show()) + gap + button_width(ui, &CANCEL.0.show());
        let toggles = button_width(ui, &grid) + gap + button_width(ui, &transparency);
        let [turns_new_line, placing_new_line] =
            group_breaks(ui.available_width(), gap, toggles, [turns, placing]);
        ui.toggle_value(&mut surface.grid, grid);
        ui.toggle_value(&mut surface.transparency, transparency);
        begin_group(ui, turns_new_line);
        let turnable = editor.session.can_turn_selection() && !playing;
        for (icon, action) in TURNS {
            if bars::action_button(ui, icon, action, false, turnable) {
                asked = Some(action);
            }
        }
        begin_group(ui, placing_new_line);
        let floating = editor.session.has_floating_selection();
        let apply = ui.add_enabled(floating, egui::Button::new(APPLY.0.show()));
        if apply
            .on_hover_text(APPLY.1.show())
            .on_disabled_hover_text(APPLY.1.show())
            .clicked()
        {
            editor.session.commit_floating();
        }
        let cancel = ui.add_enabled(floating, egui::Button::new(CANCEL.0.show()));
        if cancel
            .on_hover_text(CANCEL.1.show())
            .on_disabled_hover_text(CANCEL.1.show())
            .clicked()
        {
            editor.session.cancel_selection_gesture();
        }
    });
    asked
}

/// Top bar, status bar, tools, timeline, then colors, canvas and glyphs from left to right. Returns
/// what the person asked for in the panels during this frame.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    panels: &mut Panels,
    notice: Option<&str>,
) -> Option<Action> {
    let mut asked = None;
    panels.animation.tick(ui.ctx(), editor);
    // A click that closes the size or the reference panel is the panel's: the canvas under it
    // ignores it.
    let canvas_editable = !panels.resize.open
        && !panels.reference.open
        && !panels.workshop.is_open
        && !panels.animation.playback.is_playing();
    // text-ok: the id of a panel
    let top_bar = egui::Panel::top("top_bar").show(ui, |ui| {
        asked = asked.or(bars::top(
            ui,
            editor,
            &mut panels.resize,
            &mut panels.reference,
        ));
    });
    // text-ok: the id of a panel
    let status_bar = egui::Panel::bottom("status_bar").show(ui, |ui| {
        let editing = colors::edit_status(&mut panels.colors, &editor.session);
        bars::status(ui, editor, editing.as_deref(), notice);
    });
    // The tools go in before the timeline, so their column runs down to the status bar and the
    // timeline starts at its right.
    // text-ok: the id of a panel
    egui::Panel::left("tools")
        .exact_size(TOOLS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            asked = asked.or(tools::show(ui, editor, &mut panels.variant_menu));
        });
    // The band of the timeline, or of the layers alone when it is folded: each keeps its own
    // height, so the panels have their own ids.
    let open = panels.animation.timeline_open();
    let (id, height, min) = if open {
        // text-ok: the id of a panel
        ("timeline", panels.timeline_height.0, 150.0)
    } else {
        // text-ok: the id of a panel
        ("layers", panels.layers_height.0, MIN_LAYERS_HEIGHT)
    };
    let band = egui::Panel::bottom(id)
        .default_size(height)
        .min_size(min)
        .max_size((ui.available_height() * 0.45).max(min))
        .resizable(true)
        .show(ui, |ui| {
            panels.animation.show_timeline(ui, editor);
        });
    let height = band.response.rect.height();
    if open {
        panels.timeline_height = TimelineHeight(height);
    } else {
        panels.layers_height = LayersHeight(height);
    }
    // The band asked in it, or by a key, takes its other height from the next frame on.
    if panels.animation.take_band_moved() {
        panels.surface.keep_drawing_in_place(editor);
    }
    // The column's scroll bar takes the place of the right margin, beside the blocks.
    let mut colors_frame = egui::Frame::side_top_panel(ui.style());
    colors_frame.inner_margin.right = 0;
    // text-ok: the id of a panel
    egui::Panel::left("colors")
        .exact_size(COLORS_WIDTH)
        .resizable(false)
        .frame(colors_frame)
        .show(ui, |ui| {
            colors::show(ui, editor, &mut panels.colors, &mut panels.glyph_sheet);
        });
    // Asked in the column, opened once the column has its place, which the panel takes.
    let mut open_fonts = false;
    // text-ok: the id of a panel
    let glyphs_column = egui::Panel::right("glyphs")
        .exact_size(GLYPHS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            // The font panel, the panel of big letters and that of a filter lie over the column:
            // the column keeps its width, so the drawing stays where it is, and shows nothing
            // under the panel.
            if panels.fonts.is_open
                || panels.big_text.is_open()
                || editor.session.filter().is_some()
            {
                return;
            }
            // The section of the current layer goes in first, at the foot of the column, so
            // that the glyphs take what it leaves and it keeps its place when it opens.
            // text-ok: the id of a panel
            let section = egui::Panel::bottom("layer_panel")
                .resizable(false)
                .show_separator_line(false)
                .show(ui, |ui| panels.layer.show(ui, editor));
            ui.horizontal(|ui| {
                if ui.button(BarText::Fonts.show()).clicked() {
                    editor.session.finish_glyph_stroke();
                    open_fonts = true;
                }
                // At the end of the row, over the column its panels lie on: there is no room
                // left in the top bar of the smallest window, nor in the strip over the canvas.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    panels.filters.button(ui);
                });
            });
            // The sheet takes a share of the column as if the section were not there: opening
            // the section shortens the glyph editor under it, and the sheet stays as it is.
            let opened = panels.layer.open_height();
            let below = ui.available_height() + section.response.rect.height();
            let sheet_height = (below * 0.46).max(120.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), sheet_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    glyphs::show(ui, editor, &mut panels.glyph_sheet, &mut panels.glyph_tabs);
                },
            );
            ui.separator();
            // The editor sizes itself on the room the closed section leaves, so that opening the
            // section changes nothing of it: what the open section covers scrolls into view.
            let room = ui.available_height();
            egui::ScrollArea::vertical()
                .id_salt("glyph-editor") // text-ok: the id of a scroll area
                .auto_shrink([false, false])
                // WHY: egui keeps 64 points by default, more than the room a small window leaves.
                .min_scrolled_height(0.0)
                .max_height(room)
                .show(ui, |ui| {
                    ui.set_max_height(room + opened);
                    panels.glyph_editor.show(ui, editor);
                });
        });
    // The right column, from under the top bar to over the status bar.
    let right_column = egui::Rect::from_min_max(
        egui::pos2(
            glyphs_column.response.rect.left(),
            top_bar.response.rect.bottom(),
        ),
        egui::pos2(
            ui.ctx().content_rect().right(),
            status_bar.response.rect.top(),
        ),
    );
    panels.fonts.set_place(right_column);
    panels.big_text.set_place(right_column);
    panels.filters.set_place(right_column);
    if open_fonts {
        panels.fonts.open(editor);
    }
    egui::CentralPanel::no_frame().show(ui, |ui| {
        egui::Frame::NONE
            .fill(crate::theme::CARD)
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let playing = panels.animation.playback.is_playing();
                asked = asked.or(strip(ui, editor, &mut panels.surface, playing));
                crate::tool_options::show(ui, &mut editor.session, &mut panels.brush);
            });
        // The onion skin is a setting of the timeline: folded, its button is out of sight.
        let animation = &panels.animation;
        panels.surface.onion =
            (animation.onion && animation.timeline_open() && !animation.playback.is_playing())
                .then_some(animation.onion_span);
        canvas::show(
            ui,
            editor,
            &mut panels.surface,
            canvas_editable && !panels.animation.playback.is_playing(),
        );
    });
    // A double-click on a glyph of the window opens it in the glyph editor, always in view.
    panels.glyph_window.show(
        ui.ctx(),
        editor,
        &mut panels.glyph_sheet,
        &mut panels.colors,
    );
    asked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_that_does_not_fit_starts_the_next_line_and_the_next_one_follows_it() {
        // Lines of 400, gaps of 10, 100 taken by the toggles: 110 is used when the first group
        // comes, and it needs a separator of 6 and a gap of 10 besides its 150.
        assert_eq!(
            group_breaks(400.0, 10.0, 100.0, [150.0, 120.0]),
            [false, true]
        );
        assert_eq!(
            group_breaks(900.0, 10.0, 100.0, [150.0, 120.0]),
            [false, false]
        );
        assert_eq!(
            group_breaks(250.0, 10.0, 100.0, [150.0, 120.0]),
            [true, true]
        );
        // The group that breaks goes first on its line, where the next one may still fit.
        assert_eq!(
            group_breaks(300.0, 10.0, 100.0, [200.0, 50.0]),
            [true, false]
        );
    }

    #[test]
    fn a_group_that_fits_exactly_stays_on_the_line() {
        assert_eq!(group_breaks(276.0, 10.0, 100.0, [150.0]), [false]);
        assert_eq!(group_breaks(275.9, 10.0, 100.0, [150.0]), [true]);
    }
}
