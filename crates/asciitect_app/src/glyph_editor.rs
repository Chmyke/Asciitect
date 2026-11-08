//! A live bitmap editor for the current brush glyph.

use asciitect_core::{GlyphId, Grid, Session};
use eframe::egui::{
    self, PointerButton, Rect, Sense, StrokeKind, TextStyle, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use asciitect_text::{CommonText, FontsText, Phrase};

use crate::icons::{self, Icon};
use crate::{editor::Editor, shortcuts, theme, widgets};

#[derive(Default)]
pub struct GlyphEditor {
    pub new_open: bool,
    character: String,
    error: Option<String>,
    stroke: Option<(GlyphId, PointerButton)>,
    usage: UsageCache,
}

/// The number of cells showing a glyph, kept while it is still true.
///
/// Outside a glyph stroke the count holds as long as the session's revision does. A stroke moves
/// the revision with every pixel yet never writes a cell, and a count scans every cell of every
/// frame: so during a stroke it holds as long as the cells do, told by a copy of the grids that
/// shares its cells with the document's until one of them writes. The copy is dropped when the
/// stroke ends; kept at rest, it would make the next cell write copy the whole grid.
#[derive(Default)]
struct UsageCache {
    entry: Option<Counted>,
    /// How many times the cells were scanned.
    #[cfg(test)]
    scans: u32,
}

struct Counted {
    id: GlyphId,
    count: usize,
    basis: Basis,
}

/// What a count was taken from, which says when it stops being true.
enum Basis {
    /// The revision moves with every change of the document, font and cells alike, which may
    /// share one undo group.
    Revision(u64),
    /// The grids as they were: a cell written since is a grid that no longer shares its cells.
    Cels(Vec<Grid>),
}

impl Basis {
    fn of(session: &Session, stroking: bool) -> Self {
        if stroking {
            Self::Cels(session.doc().cels().to_vec())
        } else {
            Self::Revision(session.revision())
        }
    }

    fn holds(&self, session: &Session) -> bool {
        match self {
            Self::Revision(revision) => *revision == session.revision(),
            Self::Cels(copies) => {
                let cels = session.doc().cels();
                copies.len() == cels.len()
                    && copies
                        .iter()
                        .zip(cels)
                        .all(|(copy, cel)| copy.shares_cells_with(cel))
            }
        }
    }
}

impl UsageCache {
    /// The cells showing `id`; `stroking` tells whether a glyph stroke is going on.
    fn count(&mut self, session: &Session, id: GlyphId, stroking: bool) -> usize {
        match &mut self.entry {
            Some(counted) if counted.id == id && counted.basis.holds(session) => {
                // The count is still true; only what vouches for it changes with the stroke.
                if matches!(counted.basis, Basis::Cels(_)) != stroking {
                    counted.basis = Basis::of(session, stroking);
                }
                counted.count
            }
            entry => {
                #[cfg(test)]
                {
                    self.scans += 1;
                }
                let count = session.glyph_usage(id);
                *entry = Some(Counted {
                    id,
                    count,
                    basis: Basis::of(session, stroking),
                });
                count
            }
        }
    }
}

impl GlyphEditor {
    /// The glyph of the brush, its pixels on the left at the height the column leaves them, and
    /// beside them what remains: New glyph and Duplicate glyph, its code and its uses. How to draw
    /// and what an edit reaches are told by the tooltip of the pixels.
    pub fn show(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let Some(id) = editor
            .session
            .brush
            .glyph
            .filter(|id| editor.session.doc().font.contains(*id))
        else {
            if self.new_glyph_button(ui, false) {
                editor.session.finish_glyph_stroke();
            }
            ui.weak(FontsText::SelectGlyph.to_string());
            return;
        };
        let font = editor.session.doc().font.clone();
        let glyph = font.get(id).unwrap();
        let count = self.usage.count(&editor.session, id, self.stroke.is_some());
        let name = glyph.ch().map_or_else(
            || format!("#{}", id.0),
            |ch| FontsText::GlyphCode { ch }.to_string(),
        );
        let uses = FontsText::GlyphUses { count }.to_string();
        let (new, duplicate) = (
            FontsText::NewGlyph.to_string(),
            FontsText::DuplicateGlyph.to_string(),
        );
        // The side is as wide as its widest text, so that no language cuts a word.
        let side = widgets::widest(ui, &[&name, &uses, &new, &duplicate], TextStyle::Body).x
            + 2.0 * ui.spacing().button_padding.x;
        let gap = ui.spacing().item_spacing.x;
        let (w, h) = (font.cell_w(), font.cell_h());
        let height = (ui.available_height() - 8.0).clamp(64.0, 240.0);
        let step = ((ui.available_width() - side - gap) / w as f32)
            .min(height / h as f32)
            .floor()
            .max(1.0);
        let size = vec2(step * w as f32, step * h as f32);
        let mut duplicated = false;
        let (rect, response) = ui
            .horizontal_top(|ui| {
                let grid = ui.allocate_exact_size(size, Sense::click_and_drag());
                // The buttons first: a short window keeps them in sight, and the code below.
                ui.vertical(|ui| {
                    // Beside the glyph the two buttons are icons, side by side: the glyph keeps
                    // its room, and the tooltips say them in words.
                    ui.horizontal(|ui| {
                        if self.new_glyph_button(ui, true) {
                            editor.session.finish_glyph_stroke();
                        }
                        let what = FontsText::WhatDuplicateGlyph.show();
                        let tip = shortcuts::tip(&duplicate, &what, None);
                        let icon = Icon::DuplicateFrame;
                        duplicated =
                            icons::button(ui, icon, &duplicate, &tip, false, true).clicked();
                    });
                    ui.label(&name);
                    ui.weak(&uses);
                });
                grid
            })
            .inner;
        response.widget_info(|| {
            WidgetInfo::labeled(WidgetType::Other, true, FontsText::GlyphPixels.to_string())
        });
        let tip = format!(
            "{}
{}",
            FontsText::DrawErase,
            FontsText::EditsUpdate
        );
        let response = response
            .on_hover_cursor(egui::CursorIcon::Crosshair)
            .on_hover_text(tip);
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
        if duplicated {
            match editor.session.duplicate_glyph(id) {
                Ok(id) => editor.session.use_glyph(Some(id)),
                Err(error) => self.error = Some(error.to_string()),
            }
        }
        if let Some(error) = &self.error {
            ui.colored_label(theme::TEXT, error);
        }
    }

    /// The button that opens the dialog of a new glyph, its icon alone when `compact`. Returns
    /// whether it was clicked.
    fn new_glyph_button(&mut self, ui: &mut Ui, compact: bool) -> bool {
        let name = FontsText::NewGlyph.to_string();
        let tip = shortcuts::tip(&name, &FontsText::WhatNewGlyph.show(), None);
        let clicked = if compact {
            icons::button(ui, Icon::Plus, &name, &tip, false, true).clicked()
        } else {
            icons::labeled(ui, Icon::Plus, &name, &tip, true).clicked()
        };
        if clicked {
            self.character.clear();
            self.error = None;
            self.new_open = true;
        }
        clicked
    }

    pub fn modal(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        if !self.new_open {
            return;
        }
        let mut close = false;
        let response = widgets::steady_modal(ctx, egui::Id::new("new_glyph"), |ui| {
            ui.heading(FontsText::NewGlyph.to_string());
            let label = ui.label(FontsText::CharacterOptional.to_string());
            ui.text_edit_singleline(&mut self.character)
                .labelled_by(label.id);
            ui.weak(FontsText::LeaveEmpty.to_string());
            let valid = self.character.chars().count() <= 1
                && self
                    .character
                    .chars()
                    .all(|ch| editor.session.check_new_glyph_char(ch).is_ok());
            // What is wrong with the character, else why the last glyph could not be made.
            let unusable = FontsText::UnusableCharacter.to_string();
            let message = if valid {
                self.error.clone()
            } else {
                Some(unusable.clone())
            };
            widgets::message_slot(ui, &[&unusable], message);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(valid, egui::Button::new(FontsText::CreateGlyph.to_string()))
                    .clicked()
                {
                    match editor.session.add_glyph(self.character.chars().next()) {
                        Ok(id) => {
                            editor.session.use_glyph(Some(id));
                            close = true;
                        }
                        Err(error) => self.error = Some(error.to_string()),
                    }
                }
                if ui.button(CommonText::Cancel.to_string()).clicked() {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawing with the `#` glyph (the brush's) painted at the first `n` cells of its top row.
    fn editor_with_cells(n: i32) -> (Editor, GlyphId) {
        let mut editor = Editor::blank(6, 4).unwrap();
        let id = editor.session.brush.glyph.unwrap();
        for x in 0..n {
            editor.session.pointer_down(x, 0);
            editor.session.pointer_up(x, 0);
        }
        (editor, id)
    }

    #[test]
    fn a_glyph_stroke_counts_the_usage_once() {
        let (mut editor, id) = editor_with_cells(3);
        let session = &mut editor.session;
        let mut usage = UsageCache::default();
        assert_eq!(usage.count(session, id, false), 3);
        assert_eq!(usage.count(session, id, false), 3);
        assert_eq!(usage.scans, 1, "nothing changed at rest");
        let before = session.revision();
        session.begin_glyph_stroke(id, 0, 0, true);
        assert_eq!(usage.count(session, id, true), 3);
        let first = usage.scans;
        for step in 1..=20 {
            session.drag_glyph_stroke(step % 8, step / 8);
            assert_eq!(usage.count(session, id, true), 3);
        }
        assert_ne!(session.revision(), before, "the stroke moved the revision");
        assert_eq!(usage.scans, first, "twenty steps counted nothing more");
        session.finish_glyph_stroke();
        assert_eq!(usage.count(session, id, false), 3);
        assert_eq!(
            usage.scans, first,
            "the end of the stroke counts nothing more"
        );
    }

    #[test]
    fn a_painted_cell_is_counted_again() {
        let (mut editor, id) = editor_with_cells(3);
        let session = &mut editor.session;
        let mut usage = UsageCache::default();
        usage.count(session, id, false);
        session.begin_glyph_stroke(id, 0, 0, true);
        assert_eq!(usage.count(session, id, true), 3);
        let scans = usage.scans;
        // A cell written during the stroke (a shortcut, an undo) moves the count.
        session.pointer_down(4, 3);
        session.pointer_up(4, 3);
        assert_eq!(usage.count(session, id, true), 4);
        assert_eq!(usage.scans, scans + 1);
        session.finish_glyph_stroke();
        session.pointer_down(5, 3);
        session.pointer_up(5, 3);
        assert_eq!(usage.count(session, id, false), 5);
        assert_eq!(usage.scans, scans + 2);
    }

    #[test]
    fn another_glyph_is_counted_on_its_own() {
        let (mut editor, id) = editor_with_cells(2);
        let session = &mut editor.session;
        let mut usage = UsageCache::default();
        assert_eq!(usage.count(session, id, false), 2);
        let other = GlyphId(id.0 + 1);
        assert_eq!(usage.count(session, other, false), 0);
        assert_eq!(usage.scans, 2);
    }
}
