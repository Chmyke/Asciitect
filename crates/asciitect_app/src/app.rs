//! The editor window: panels around the canvas.

use eframe::egui::{self, Ui};

/// Width of the tools and colors panel, in points.
const TOOLS_WIDTH: f32 = 184.0;

/// Starting width of the glyph panel, in points.
const GLYPHS_WIDTH: f32 = 220.0;

/// The editor window. `show` draws all of it, so tests drive it without a window.
#[derive(Default)]
pub struct App {}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        egui::Panel::top("top_bar").show(ui, |_ui| {});
        egui::Panel::bottom("status_bar").show(ui, |_ui| {});
        egui::Panel::left("tools")
            .exact_size(TOOLS_WIDTH)
            .resizable(false)
            .show(ui, |_ui| {});
        egui::Panel::right("glyphs")
            .default_size(GLYPHS_WIDTH)
            .show(ui, |_ui| {});
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
