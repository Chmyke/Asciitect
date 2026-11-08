//! ROLE: The bubble above the brush block that picks the brush glyph from the keyboard: C opens
//! it, a typed character picks the glyph of the font that stands for it, the arrows move a
//! highlight over the font's glyphs and Enter picks the highlighted one.
//! OWNER: The application owns the state; the layout shows it; the keyboard feeds it.
//! INVARIANTS: It takes the frame's key and text events while it is open, so no shortcut fires.
//! It is a menu: it closes on Escape (changing nothing) and on a press outside. The line for
//! the "no glyph" message is always there, so nothing moves when the message comes or goes.

use eframe::egui::{
    self, Align2, Area, Event, Frame, Id, Key, Label, Order, Rect, RichText, ScrollArea, Sense,
    StrokeKind, TextWrapMode, Vec2, vec2,
};

use asciitect_core::{Font, GlyphId};
use asciitect_text::{FontsText, Phrase};

use crate::glyphs::{self, GlyphSheet};
use crate::theme;

/// Glyphs per row of the bubble, whatever the font.
pub const COLUMNS: usize = 16;

/// Side of one glyph tile, in points.
const TILE: f32 = 20.0;

/// Gap between tiles, in points.
const GAP: f32 = 2.0;

/// Gap between the bubble and the brush block, in points.
const LIFT: f32 = 6.0;

/// Rows in sight; a font with more scrolls.
const ROWS_IN_SIGHT: usize = 6;

/// Height of the line kept for the message, in points.
const MESSAGE_HEIGHT: f32 = 16.0;

#[derive(Default)]
pub struct GlyphBubble {
    open: bool,
    highlight: Option<GlyphId>,
    /// The last character typed that the font has no glyph for.
    missing: Option<char>,
    /// The first row in sight.
    top_row: usize,
    /// The view is to be put on `top_row` in the next drawing.
    scroll_to: bool,
}

impl GlyphBubble {
    /// Opens the bubble with the highlight on `current`.
    pub fn open(&mut self, current: Option<GlyphId>) {
        self.open = true;
        self.highlight = current;
        self.missing = None;
        self.scroll_to = true;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Handles one frame's events while open; returns the glyph chosen, if any (the bubble is
    /// then closed). A typed character without a glyph in `font` is remembered for the message.
    pub fn keys(&mut self, events: &[Event], font: &Font, columns: usize) -> Option<GlyphId> {
        if !self.open {
            return None;
        }
        for event in events {
            match event {
                Event::Text(text) => {
                    for ch in text.chars().filter(|ch| !ch.is_control()) {
                        if let Some(id) = font.by_char(ch) {
                            self.open = false;
                            return Some(id);
                        }
                        self.missing = Some(ch);
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.command => match key {
                    Key::Escape => {
                        self.open = false;
                        return None;
                    }
                    Key::Enter => {
                        if let Some(id) = self.highlight.filter(|id| font.contains(*id)) {
                            self.open = false;
                            return Some(id);
                        }
                    }
                    Key::ArrowLeft => self.step(font, columns, -1, 0),
                    Key::ArrowRight => self.step(font, columns, 1, 0),
                    Key::ArrowUp => self.step(font, columns, 0, -1),
                    Key::ArrowDown => self.step(font, columns, 0, 1),
                    _ => {}
                },
                _ => {}
            }
        }
        None
    }

    /// Moves the highlight one glyph sideways or one row up or down, staying where it is at
    /// an edge. With no highlight yet, the first glyph gets it.
    fn step(&mut self, font: &Font, columns: usize, dx: isize, dy: isize) {
        let count = font.glyphs().len();
        if count == 0 {
            return;
        }
        self.missing = None;
        let at = self.highlight.and_then(|id| font.glyph_index(id));
        let to = match at {
            None => 0,
            Some(at) => {
                let wanted = at as isize + dx + dy * columns as isize;
                if (0..count as isize).contains(&wanted) {
                    wanted as usize
                } else {
                    at
                }
            }
        };
        self.highlight = Some(font.glyphs()[to].id());
        let row = to / columns;
        if row < self.top_row {
            self.top_row = row;
        } else if row >= self.top_row + ROWS_IN_SIGHT {
            self.top_row = row + 1 - ROWS_IN_SIGHT;
        }
        self.scroll_to = true;
    }

    /// Draws the bubble above `anchor` (the brush block) while open.
    pub fn show(&mut self, ctx: &egui::Context, anchor: Rect, font: &Font, sheet: &mut GlyphSheet) {
        if !self.open {
            return;
        }
        if self.scroll_to {
            let row = self
                .highlight
                .and_then(|id| font.glyph_index(id))
                .map_or(0, |index| index / COLUMNS);
            if row < self.top_row || row >= self.top_row + ROWS_IN_SIGHT {
                self.top_row = row.saturating_sub(ROWS_IN_SIGHT / 2);
            }
        }
        let rows = font.glyphs().len().div_ceil(COLUMNS);
        let height = rows.min(ROWS_IN_SIGHT) as f32 * (TILE + GAP) - GAP;
        let grid_width = COLUMNS as f32 * (TILE + GAP) - GAP;
        let shown = Area::new(Id::new("glyph_bubble")) // text-ok: the id of a window
            .order(Order::Foreground)
            .pivot(Align2::LEFT_BOTTOM)
            .fixed_pos(anchor.left_top() - vec2(0.0, LIFT))
            .constrain(true)
            .sense(Sense::hover())
            .show(ctx, |ui| {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
                    theme::lane_scroll_bar(ui);
                    let width = grid_width + ui.spacing().scroll.allocated_width();
                    ui.set_width(width);
                    ui.strong(FontsText::TypeAGlyph.show());
                    let mut area = ScrollArea::vertical()
                        .id_salt("glyph_bubble_rows") // text-ok: an id
                        .max_height(height)
                        .auto_shrink([false, false]);
                    if std::mem::take(&mut self.scroll_to) {
                        area = area.vertical_scroll_offset(self.top_row as f32 * (TILE + GAP));
                    }
                    area.show_rows(ui, TILE, rows, |ui, range| {
                        for row in range {
                            ui.horizontal(|ui| {
                                for glyph in font.glyphs().iter().skip(row * COLUMNS).take(COLUMNS)
                                {
                                    let (rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(TILE), Sense::hover());
                                    let chosen = self.highlight == Some(glyph.id());
                                    let painter = ui.painter();
                                    painter.rect_filled(
                                        rect,
                                        2.0,
                                        if chosen { theme::CARD2 } else { theme::CARD },
                                    );
                                    if chosen {
                                        painter.rect_stroke(
                                            rect,
                                            2.0,
                                            (1.5, theme::BLUE),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    glyphs::paint_glyph(
                                        ui,
                                        sheet,
                                        font,
                                        glyph.id(),
                                        rect.shrink(2.0),
                                        theme::TEXT,
                                    );
                                }
                            });
                        }
                    });
                    // The line is there whether or not it says something.
                    let message = self
                        .missing
                        .map(|c| FontsText::NoGlyphForChar { c }.show())
                        .unwrap_or_default();
                    ui.add_sized(
                        [width, MESSAGE_HEIGHT],
                        Label::new(RichText::new(message).small().color(theme::DIM))
                            .wrap_mode(TextWrapMode::Truncate),
                    );
                });
            });
        let outside = ctx.input(|input| {
            input.pointer.any_pressed()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|at| !shown.response.rect.contains(at))
        });
        if outside {
            self.open = false;
        }
    }
}
