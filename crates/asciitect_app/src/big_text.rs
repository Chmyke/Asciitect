//! ROLE: The panel of big letters and big pixels, the variants of the Text button: a click on
//! the drawing opens it over the right column, the text typed there is laid out (in a FIGlet
//! font, or in the drawing's font made big) and shown on the drawing at once, Place makes it a
//! paste to set down, Escape or Cancel give it up.
//! INVARIANTS: The panel darkens nothing and covers only the right column: the drawing stays in
//! sight, where it was. Every part of the panel has a height of its own and the list takes the
//! rest, so nothing in it moves as text is typed or a font chosen. Nothing is written until the
//! paste is set down: the session keeps the drawing and its history as they were.

use asciitect_core::{Session, TextShape};
use asciitect_io::figlet::{self, FigFont};
use asciitect_text::{CommonText, Phrase, ShortcutText, ToolText};
use eframe::egui::{
    self, Align2, Color32, CursorIcon, FontId, Rect, Sense, TextEdit, TextStyle, Ui, Vec2,
    WidgetInfo, WidgetType, vec2,
};

use crate::editor::Editor;
use crate::fonts::{PANEL_BORDER, PANEL_MARGIN};
use crate::{theme, widgets};

/// The FIGlet font the list starts on, by the stem of its file name.
pub const DEFAULT_FONT: &str = "standard"; // text-ok: the stem of a file name

/// What each row of the list writes in its font: a few letters, the same in every language.
const SAMPLE: &str = "Abc"; // text-ok: letters shown in a FIGlet font, not words

/// The height of a row of the list, its name and its sample, in points.
const ROW_HEIGHT: f32 = 52.0;

/// The room around the name and the sample in a row, in points.
const ROW_PAD: f32 = 4.0;

/// Between the rows of the list, in points.
const ROW_SPACING: f32 = 2.0;

/// The lines of the field where the text is typed.
const FIELD_ROWS: usize = 3;

/// The most characters the field takes: far past what the largest drawing holds in big letters,
/// and little enough that laying them out never makes the window wait.
const TEXT_LIMIT: usize = 1000;

/// The width of the field of the pixel character, in points.
const INK_FIELD_WIDTH: f32 = 36.0;

/// The lines kept for the message under the pixel character.
const MESSAGE_LINES: usize = 2;

/// The size the samples are measured at before they are scaled to their row, in points.
const SAMPLE_MEASURE: f32 = 10.0;

/// The samples are never written larger than this, in points.
const SAMPLE_LARGEST: f32 = 12.0;

/// The stem of a file name: `standard` for `standard.flf`.
fn stem(file: &str) -> &str {
    file.split_once('.').map_or(file, |(stem, _)| stem)
}

/// The place in the list of the FIGlet font whose file name has the stem `name`.
pub fn font_index(name: &str) -> Option<usize> {
    figlet::bundled()
        .iter()
        .position(|font| stem(font.file) == name)
}

/// What the drawing shows of the panel: the letters are laid out again only when it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Shown {
    text: String,
    shape: TextShape,
    font: usize,
    ink: char,
}

/// The fonts of the list, read, with their samples laid out.
struct Library {
    fonts: Vec<FigFont>,
    samples: Vec<String>,
}

impl Library {
    fn read() -> Self {
        let fonts: Vec<FigFont> = figlet::bundled().iter().map(|font| font.font()).collect();
        let samples = fonts
            .iter()
            .map(|font| figlet::render(font, SAMPLE).join("\n"))
            .collect();
        Self { fonts, samples }
    }
}

#[derive(Default)]
pub struct BigTextPanel {
    open: bool,
    text: String,
    /// The FIGlet font chosen, by its place in the list.
    font: usize,
    /// The field of the pixel character, as it is typed.
    ink: String,
    /// Read the first time the panel opens.
    library: Option<Library>,
    shown: Option<Shown>,
    /// The field of the text asks for the keyboard in the next frame.
    focus: bool,
    /// Where the panel lies, frame included: the right column of the window, from under the top
    /// bar to over the status bar. Whoever lays out the window sets it in every frame; until then
    /// the panel is not drawn.
    place: Option<Rect>,
}

impl BigTextPanel {
    /// Whether the panel is open: it then holds the keys and the pointer.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Lays the panel at `place`, frame included, from this frame on.
    pub fn set_place(&mut self, place: Rect) {
        self.place = Some(place);
    }

    /// The FIGlet font chosen, by the stem of its file name.
    pub fn font_name(&self) -> &'static str {
        let fonts = figlet::bundled();
        stem(fonts[self.font.min(fonts.len() - 1)].file)
    }

    /// Chooses the FIGlet font whose file name has the stem `name`; any other name, Standard.
    pub fn set_font(&mut self, name: &str) {
        self.font = font_index(name).unwrap_or(0);
    }

    /// Opens the panel on an empty text, the keyboard in its field.
    fn open(&mut self, session: &Session) {
        self.open = true;
        self.text.clear();
        self.ink = session.pixel_ink().to_string();
        self.shown = None;
        self.focus = true;
        self.library.get_or_insert_with(Library::read);
    }

    fn close(&mut self) {
        self.open = false;
        self.shown = None;
    }

    /// Opens the panel once the Text tool has anchored big letters, the click over; shows it,
    /// and shows on the drawing what it holds. Closes it when the anchor goes.
    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        let session = &mut editor.session;
        let anchored = session.big_text_at().is_some();
        if !self.open {
            // After the release: a panel opened under a held button would take its release.
            if anchored && session.gesture_tool().is_none() {
                self.open(session);
            } else {
                return;
            }
        } else if !anchored {
            self.close();
            return;
        }
        // Not laid yet, or in a place too small for its own frame: there is nothing to draw in.
        let frame_size = Vec2::splat(2.0 * (PANEL_MARGIN + PANEL_BORDER));
        let Some(place) = self
            .place
            .filter(|place| place.size().min_elem() > frame_size.min_elem())
        else {
            return;
        };
        let shape = session.text_shape();
        let mut place_it = false;
        let mut cancel = false;
        let id = egui::Id::new("big-text"); // text-ok: the id of a panel
        let inner = place.size() - frame_size;
        let style = ctx.global_style();
        let visuals = &style.visuals;
        let frame = egui::Frame::new()
            .fill(visuals.window_fill())
            .stroke(egui::Stroke::new(
                PANEL_BORDER,
                visuals.window_stroke().color,
            ))
            .shadow(visuals.popup_shadow)
            .inner_margin(PANEL_MARGIN);
        // At its place, over the right column, without darkening the drawing left of it.
        let modal = egui::Modal::new(id)
            .area(
                egui::Modal::default_area(id)
                    .anchor(Align2::LEFT_TOP, place.min - ctx.content_rect().min),
            )
            .backdrop_color(Color32::TRANSPARENT)
            .frame(frame);
        let mut field_focused = false;
        let response = modal.show(ctx, |ui| {
            ui.set_width(inner.x);
            ui.set_min_height(inner.y);
            let bottom = ui.cursor().top() + inner.y;
            let title = match shape {
                TextShape::Pixels => ShortcutText::ActionBigPixels,
                TextShape::Cells | TextShape::Big => ShortcutText::ActionBigLetters,
            };
            ui.heading(title.show());
            field_focused = self.text_field(ui);
            let buttons = button_height(ui);
            let rest = (bottom - ui.cursor().top() - buttons - ui.spacing().item_spacing.y)
                .floor()
                .max(0.0);
            widgets::fixed_region(ui, vec2(ui.available_width(), rest), |ui| match shape {
                TextShape::Pixels => self.ink_row(ui, session),
                TextShape::Cells | TextShape::Big => self.list(ui, rest),
            });
            let row = vec2(ui.available_width(), buttons);
            widgets::fixed_row(ui, row, |ui| {
                let place_text = ToolText::BigPlace.to_string();
                let cancel_text = CommonText::Cancel.to_string();
                let place_width =
                    widgets::button_size(ui, &[&place_text]).x + crate::icons::labeled_extra(ui);
                let room =
                    ui.available_width() - place_width - buttons - ui.spacing().item_spacing.x;
                ui.add_space(room.max(0.0));
                let enter = crate::shortcuts::key_name(egui::Key::Enter);
                let what = ToolText::BigPlaceTip.show();
                let tip = crate::shortcuts::tip(&place_text, &what, Some(&enter));
                let icon = crate::icons::Icon::Apply;
                if crate::icons::labeled_sized(ui, icon, &place_text, &tip, true, buttons).clicked()
                {
                    place_it = true;
                }
                let esc = crate::shortcuts::key_name(egui::Key::Escape);
                let what = ToolText::WhatBigCancel.show();
                let tip = crate::shortcuts::tip(&cancel_text, &what, Some(&esc));
                let icon = crate::icons::Icon::Cancel;
                if crate::icons::button_sized(ui, icon, buttons, &cancel_text, &tip, false, true)
                    .clicked()
                {
                    cancel = true;
                }
            });
        });
        let keys = response.is_top_modal && !response.any_popup_open;
        let escape = keys
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        // Enter in the field starts a new line; anywhere else in the panel, it places.
        let enter = keys
            && !field_focused
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        if escape || cancel {
            editor.session.cancel_big_text();
            self.close();
            return;
        }
        self.show_on_drawing(&mut editor.session);
        if place_it || enter {
            editor.session.place_big_text();
            self.close();
        }
    }

    /// The field where the text is typed, several lines, with the keyboard from the panel's
    /// first frame. Returns whether it has the keyboard.
    fn text_field(&mut self, ui: &mut Ui) -> bool {
        let field = TextEdit::multiline(&mut self.text)
            .desired_rows(FIELD_ROWS)
            .desired_width(ui.available_width())
            .char_limit(TEXT_LIMIT)
            .hint_text(ToolText::BigTextHint.show())
            .show(ui)
            .response
            .response;
        ui.ctx().accesskit_node_builder(field.id, |node| {
            node.set_label(ToolText::BigTextField.to_string());
        });
        if std::mem::take(&mut self.focus) {
            field.request_focus();
        }
        field.has_focus()
    }

    /// The list of the FIGlet fonts, `height` tall, each row naming its font and showing its
    /// sample: a click chooses it.
    fn list(&mut self, ui: &mut Ui, height: f32) {
        let Some(library) = &self.library else {
            return;
        };
        ui.weak(ToolText::BigFonts.show());
        let height =
            (height - ui.text_style_height(&TextStyle::Body) - ui.spacing().item_spacing.y)
                .max(0.0);
        let area = egui::ScrollArea::vertical()
            .max_height(height)
            .min_scrolled_height(height)
            .auto_shrink([false, false]);
        let mut chosen = None;
        theme::scroll_in_lane(ui, area, |ui| {
            ui.spacing_mut().item_spacing.y = ROW_SPACING;
            for (index, (bundled, sample)) in
                figlet::bundled().iter().zip(&library.samples).enumerate()
            {
                if font_row(ui, bundled.name, sample, index == self.font) {
                    chosen = Some(index);
                }
            }
        });
        if let Some(index) = chosen {
            self.font = index;
        }
    }

    /// The pixel character: a label and its field, then what the drawing's font lacks of it.
    fn ink_row(&mut self, ui: &mut Ui, session: &mut Session) {
        widgets::row(ui, |ui| {
            ui.weak(ToolText::BigPixelInk.show());
            let field = TextEdit::singleline(&mut self.ink)
                .desired_width(INK_FIELD_WIDTH)
                .show(ui)
                .response
                .response
                .on_hover_text(ToolText::BigPixelInkTip.show());
            ui.ctx().accesskit_node_builder(field.id, |node| {
                node.set_label(ToolText::BigPixelInk.to_string());
            });
            if field.changed() {
                // The character typed last is the one kept: the field holds one at a time.
                let typed = self.ink.chars().rev().find(|ch| !ch.is_whitespace());
                self.ink = typed.map(String::from).unwrap_or_default();
                session.set_pixel_ink(typed);
            }
        });
        let lacking = session
            .chosen_pixel_ink()
            .filter(|&ch| ch != session.pixel_ink());
        let message = lacking.map(|ch| ToolText::FontLacks { chars: vec![ch] }.to_string());
        let height = MESSAGE_LINES as f32 * ui.text_style_height(&TextStyle::Body);
        widgets::fixed_region(ui, vec2(ui.available_width(), height), |ui| {
            if let Some(message) = message {
                ui.label(message);
            }
        });
    }

    /// Lays the text out again and shows it on the drawing, once what it depends on changed.
    fn show_on_drawing(&mut self, session: &mut Session) {
        let Some(library) = &self.library else {
            return;
        };
        let now = Shown {
            text: self.text.clone(),
            shape: session.text_shape(),
            font: self.font,
            ink: session.pixel_ink(),
        };
        if self.shown.as_ref() == Some(&now) {
            return;
        }
        let lines = match now.shape {
            TextShape::Pixels => session.big_pixel_lines(&now.text),
            TextShape::Cells | TextShape::Big => {
                figlet::render(&library.fonts[now.font], &now.text)
            }
        };
        session.preview_big_text(&lines);
        self.shown = Some(now);
    }
}

/// The height of a button, rounded up to a whole point.
fn button_height(ui: &Ui) -> f32 {
    (ui.text_style_height(&TextStyle::Button) + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
}

/// A row of the list: the name of a font over its sample, lit when it is the one chosen or
/// under the pointer. Returns whether it was clicked.
fn font_row(ui: &mut Ui, name: &str, sample: &str, chosen: bool) -> bool {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, chosen, name));
    if ui.is_rect_visible(rect) {
        let lit = chosen || response.hovered();
        let painter = ui.painter_at(rect);
        if lit {
            painter.rect_filled(rect, 3.0, theme::CARD2);
        }
        if chosen {
            painter.rect_stroke(
                rect.shrink(0.5),
                3.0,
                egui::Stroke::new(1.0, theme::BLUE),
                egui::StrokeKind::Inside,
            );
        }
        let color = if lit { theme::TEXT } else { theme::DIM };
        let body = TextStyle::Body.resolve(ui.style());
        let top = rect.shrink(ROW_PAD);
        painter.text(top.min, Align2::LEFT_TOP, name, body.clone(), color);
        let room = Rect::from_min_max(
            egui::pos2(top.left(), top.top() + body.size + ROW_PAD),
            top.max,
        );
        paint_sample(&painter, room, sample, color);
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// Writes `sample` in monospace, as large as `room` allows up to `SAMPLE_LARGEST`, from its top
/// left corner.
fn paint_sample(painter: &egui::Painter, room: Rect, sample: &str, color: Color32) {
    let measured =
        painter.layout_no_wrap(sample.to_owned(), FontId::monospace(SAMPLE_MEASURE), color);
    let size = measured.size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let scale = (room.width() / size.x).min(room.height() / size.y);
    let font = FontId::monospace((SAMPLE_MEASURE * scale).min(SAMPLE_LARGEST));
    painter.text(room.min, Align2::LEFT_TOP, sample, font, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_of_the_list_is_found_by_the_stem_of_its_file_and_standard_comes_first() {
        assert_eq!(font_index(DEFAULT_FONT), Some(0));
        for (index, font) in figlet::bundled().iter().enumerate() {
            assert_eq!(font_index(stem(font.file)), Some(index), "{}", font.name);
        }
        assert_eq!(font_index("doom"), None);
        let mut panel = BigTextPanel::default();
        panel.set_font("slant");
        assert_eq!(panel.font_name(), "slant");
        panel.set_font("doom");
        assert_eq!(panel.font_name(), "standard");
    }

    #[test]
    fn every_sample_has_letters_to_show() {
        let library = Library::read();
        for (sample, font) in library.samples.iter().zip(figlet::bundled()) {
            assert!(
                sample.chars().any(|ch| !ch.is_whitespace()),
                "{}",
                font.name
            );
        }
    }
}
