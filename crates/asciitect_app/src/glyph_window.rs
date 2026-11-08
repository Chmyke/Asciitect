//! ROLE: The floating character window: the glyph sheet, with its tabs, beside the brush glyph button.
//! OWNER: The application owns the window's state; the layout shows it.
//! INVARIANTS: It opens on the request the button raises and stays open after a pick; it closes on
//! Escape, a press outside it, its close button, the button again or a dialog, and nothing else
//! moves when it opens or closes.

use eframe::egui::{self, Area, Frame, Id, Key, Modifiers, Order, Rect, Sense, Vec2, vec2};

use asciitect_text::{CommonText, FontsText, Phrase};

use crate::colors::ColorPanel;
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet, GlyphTabs, NavKey, SheetNav};

/// Width of the sheet inside the window, in points: eight tiles and the lane of the scroll bar.
const SHEET_WIDTH: f32 = 290.0;

/// Height of the sheet inside the window, tabs included, in points. Kept whatever the tab, so
/// the window never changes size.
const SHEET_HEIGHT: f32 = 270.0;

/// Gap between the brush glyph button and the window, in points.
const GAP: f32 = 6.0;

/// The character window. It has its own tab, apart from the Typographer panel's.
#[derive(Default)]
pub struct GlyphWindow {
    open: bool,
    tabs: GlyphTabs,
    nav: SheetNav,
}

impl GlyphWindow {
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The tab the window last showed.
    pub fn tab(&self) -> Option<glyphs::Tab> {
        self.tabs.selected()
    }

    /// The item of the sheet the keys have highlighted, if any.
    pub fn highlight(&self) -> Option<usize> {
        self.nav.at()
    }

    /// Hands the window a key of the keyboard: the arrows move its highlight, Enter chooses.
    pub fn key(&mut self, key: NavKey) {
        self.nav.push(key);
    }

    /// Closes the window: a dialog or another window took the attention.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Opens the window if the brush glyph button asked, draws it while it is open, and tells the
    /// color panel whether it is. Returns whether a glyph was double-clicked: the window is then
    /// closed and the glyph is to be opened in the glyph editor.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        editor: &mut Editor,
        sheet: &mut GlyphSheet,
        panel: &mut ColorPanel,
    ) -> bool {
        let was_open = self.open;
        // The brush glyph button opens the window, and closes it when it is already open.
        if std::mem::take(&mut panel.open_glyph_window) {
            self.open = !self.open;
            self.nav.reset();
        }
        let mut edit = false;
        if let (true, Some(button)) = (self.open, panel.glyph_button) {
            edit = self.draw(ctx, editor, sheet, button);
        }
        if self.open != was_open {
            ctx.request_repaint();
        }
        panel.glyph_window_open = self.open;
        edit
    }

    fn draw(
        &mut self,
        ctx: &egui::Context,
        editor: &mut Editor,
        sheet: &mut GlyphSheet,
        button: Rect,
    ) -> bool {
        let mut edit = false;
        let shown = Area::new(Id::new("glyph_window")) // text-ok: the id of a window
            .order(Order::Foreground)
            .fixed_pos(button.right_top() + vec2(GAP, 0.0))
            .constrain(true)
            .sense(Sense::hover())
            .show(ctx, |ui| {
                Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_width(SHEET_WIDTH);
                    ui.horizontal(|ui| {
                        ui.strong(FontsText::GlyphWindowTitle.show());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let name = CommonText::Close.show();
                            let esc = crate::shortcuts::key_name(Key::Escape);
                            let what = FontsText::WhatCloseGlyphWindow.show();
                            let tip = crate::shortcuts::tip(&name, &what, Some(&esc));
                            let close = crate::icons::button_sized(
                                ui,
                                crate::icons::Icon::Cancel,
                                24.0,
                                &name,
                                &tip,
                                false,
                                true,
                            );
                            if close.clicked() {
                                self.open = false;
                            }
                        });
                    });
                    ui.allocate_ui(Vec2::new(SHEET_WIDTH, SHEET_HEIGHT), |ui| {
                        ui.set_min_size(Vec2::new(SHEET_WIDTH, SHEET_HEIGHT));
                        edit = glyphs::show(
                            ui,
                            editor,
                            sheet,
                            &mut self.tabs,
                            Some(&mut self.nav),
                            |_| {},
                        );
                    });
                });
            });
        let outside = ctx.input(|input| {
            input.pointer.any_pressed()
                && input
                    .pointer
                    .interact_pos()
                    .is_some_and(|at| !shown.response.rect.contains(at) && !button.contains(at))
        });
        if outside || ctx.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape)) || edit
        {
            self.open = false;
        }
        edit
    }
}
