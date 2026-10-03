//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use asciitect_core::{ColorId, Rgb};
use eframe::egui::{self, Color32, Id, color_picker};

pub enum Dialog {
    /// Edits a palette entry, or adds one when `target` is `None`.
    Color {
        target: Option<ColorId>,
        color: Color32,
        hex: String,
    },
}

impl Dialog {
    pub fn color(target: Option<ColorId>, rgb: Rgb) -> Self {
        Self::Color {
            target,
            color: Color32::from_rgb(rgb.r, rgb.g, rgb.b),
            hex: rgb.to_hex(),
        }
    }
}

/// What the person chose in a dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    Color { target: Option<ColorId>, rgb: Rgb },
}

/// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
    let mut answer = None;
    let response = egui::Modal::new(Id::new("dialog")).show(ctx, |ui| match dialog {
        Dialog::Color { target, color, hex } => {
            ui.heading(if target.is_some() {
                "Edit color"
            } else {
                "New color"
            });
            if color_picker::color_picker_color32(ui, color, color_picker::Alpha::Opaque) {
                *hex = to_rgb(*color).to_hex();
            }
            ui.horizontal(|ui| {
                let label = ui.label("Hex");
                let field = ui.text_edit_singleline(hex).labelled_by(label.id);
                if field.changed()
                    && let Some(rgb) = Rgb::from_hex(hex.trim().trim_start_matches('#'))
                {
                    *color = Color32::from_rgb(rgb.r, rgb.g, rgb.b);
                }
            });
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    answer = Some(Answer::Color {
                        target: *target,
                        rgb: to_rgb(*color),
                    });
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(Answer::Cancel);
                }
            });
        }
    });
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

fn to_rgb(color: Color32) -> Rgb {
    Rgb::new(color.r(), color.g(), color.b())
}
