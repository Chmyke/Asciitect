//! A live bitmap editor for the current brush glyph.

use asciitect_core::GlyphId;
use eframe::egui::{
    self, PointerButton, Rect, Sense, StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::{editor::Editor, theme, widgets};

/// What the New glyph window says of a character it cannot give a glyph.
const UNUSABLE_CHARACTER: &str = "Use one unassigned, printable character.";

#[derive(Default)]
pub struct GlyphEditor {
    pub new_open: bool,
    character: String,
    error: Option<String>,
    stroke: Option<(GlyphId, PointerButton)>,
    usage: Option<(GlyphId, u64, usize)>,
}

impl GlyphEditor {
    pub fn show(&mut self, ui: &mut Ui, editor: &mut Editor) {
        ui.horizontal(|ui| {
            ui.strong("Glyph editor");
            if ui.small_button("New glyph").clicked() {
                editor.session.finish_glyph_stroke();
                self.character.clear();
                self.error = None;
                self.new_open = true;
            }
        });
        let Some(id) = editor
            .session
            .brush
            .glyph
            .filter(|id| editor.session.doc().font.contains(*id))
        else {
            ui.weak("Select a glyph to edit its pixels.");
            return;
        };
        let font = editor.session.doc().font.clone();
        let glyph = font.get(id).unwrap();
        let revision = editor.session.revision();
        // The count is stable between edits; font and cell changes may share one undo group.
        let count = match &self.usage {
            Some((previous, rev, count)) if *previous == id && *rev == revision => *count,
            _ => editor.session.glyph_usage(id),
        };
        self.usage = Some((id, revision, count));
        ui.horizontal(|ui| {
            let name = glyph.ch().map_or_else(
                || format!("#{}", id.0),
                |ch| format!("{ch} · U+{:04X}", ch as u32),
            );
            ui.label(name);
            ui.weak(format!("{count} uses"));
        });
        ui.weak("Edits update every use in the drawing.");
        let (w, h) = (font.cell_w(), font.cell_h());
        let height = (ui.available_height() - 88.0).clamp(64.0, 240.0);
        let step = (ui.available_width() / w as f32)
            .min(height / h as f32)
            .floor()
            .max(1.0);
        let size = vec2(step * w as f32, step * h as f32);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Glyph pixels"));
        let response = response.on_hover_cursor(egui::CursorIcon::Crosshair);
        let pointer = ui.input(|i| i.pointer.clone());
        if self.stroke.is_some_and(|(active, _)| active != id) {
            editor.session.finish_glyph_stroke();
            self.stroke = None;
        }
        for button in [PointerButton::Primary, PointerButton::Secondary] {
            if response.hovered()
                && pointer.button_pressed(button)
                && let Some(pos) = pointer.interact_pos()
            {
                let (x, y) = pixel_at(rect, step, pos);
                editor
                    .session
                    .begin_glyph_stroke(id, x, y, button == PointerButton::Primary);
                self.stroke = Some((id, button));
            }
        }
        if let Some((_, button)) = self.stroke {
            if let Some(pos) = pointer.interact_pos() {
                let (x, y) = pixel_at(rect, step, pos);
                editor.session.drag_glyph_stroke(x, y);
            }
            if !pointer.button_down(button) {
                editor.session.finish_glyph_stroke();
                self.stroke = None;
            }
        }
        let font = &editor.session.doc().font;
        ui.painter().rect_filled(rect, 0.0, theme::BG);
        for y in 0..h {
            for x in 0..w {
                let pixel = Rect::from_min_size(
                    rect.min + vec2(x as f32 * step, y as f32 * step),
                    vec2(step, step),
                );
                if font.pixel(id, x, y) {
                    ui.painter().rect_filled(pixel, 0.0, theme::TEXT);
                }
                if step >= 5.0 {
                    ui.painter()
                        .rect_stroke(pixel, 0.0, (0.5, theme::LINE), StrokeKind::Inside);
                }
            }
        }
        ui.painter()
            .rect_stroke(rect, 0.0, (1.0, theme::DIM), StrokeKind::Inside);
        if response.hovered()
            && let Some(pos) = pointer.hover_pos()
        {
            let (x, y) = pixel_at(rect, step, pos);
            let cell = Rect::from_min_size(
                pos2(rect.left() + x as f32 * step, rect.top() + y as f32 * step),
                vec2(step, step),
            );
            ui.painter()
                .rect_stroke(cell, 0.0, (1.5, theme::BLUE), StrokeKind::Inside);
        }
        ui.weak("Left: draw · Right: erase");
        if ui
            .button("Duplicate glyph")
            .on_hover_text("Create an independent variant; the drawing keeps the original.")
            .clicked()
        {
            match editor.session.duplicate_glyph(id) {
                Ok(id) => editor.session.brush.glyph = Some(id),
                Err(error) => self.error = Some(error.to_string()),
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(theme::TEXT, error);
        }
    }

    pub fn modal(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        if !self.new_open {
            return;
        }
        let mut close = false;
        let response = widgets::steady_modal(ctx, egui::Id::new("new_glyph"), |ui| {
            ui.heading("New glyph");
            let label = ui.label("Character (optional)");
            ui.text_edit_singleline(&mut self.character)
                .labelled_by(label.id);
            ui.weak("Leave empty for a drawing symbol without a keyboard character.");
            let valid = self.character.chars().count() <= 1
                && self
                    .character
                    .chars()
                    .all(|ch| editor.session.check_new_glyph_char(ch).is_ok());
            // What is wrong with the character, else why the last glyph could not be made.
            let message = if valid {
                self.error.as_deref()
            } else {
                Some(UNUSABLE_CHARACTER)
            };
            widgets::message_slot(ui, &[UNUSABLE_CHARACTER], message);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(valid, egui::Button::new("Create glyph"))
                    .clicked()
                {
                    match editor.session.add_glyph(self.character.chars().next()) {
                        Ok(id) => {
                            editor.session.brush.glyph = Some(id);
                            close = true;
                        }
                        Err(error) => self.error = Some(error.to_string()),
                    }
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
        if close || response.should_close() {
            self.new_open = false;
        }
    }
}

fn pixel_at(rect: Rect, step: f32, pos: egui::Pos2) -> (i32, i32) {
    (
        ((pos.x - rect.left()) / step).floor() as i32,
        ((pos.y - rect.top()) / step).floor() as i32,
    )
}
