//! ROLE: The footers of the workshop's columns: the source's line under the title, and the
//! bottom of the shade column, from the choice of the image shown to Cancel and Apply.
//! INVARIANTS: Every zone keeps its place and its height, empty or not: nothing moves when a
//! result, a progress or a picked shade comes or goes. Nothing is cut: a long name ends early
//! with `…` on the source's line and wraps on the result's.

use asciitect_text::{CommonText, Phrase, WorkshopText};
use eframe::egui::{self, Align, Label, Layout, Ui, Vec2};

use super::job::Computer;
use super::shade_panel::text_zone;
use super::source::Picture;
use super::{Asked, Open, layout};
use crate::icons::{self, Icon};
use crate::shortcuts;

impl Open {
    /// The bottom of the shade column, in a bottom-up `ui`: Cancel and Apply, what the result
    /// is, how far the engine is, how many cells share the shade picked, the click help, Hold to
    /// compare and the choice of the image shown. Returns the button pressed.
    pub(super) fn footer(&mut self, ui: &mut Ui, applying: bool) -> Option<Asked> {
        let mut asked = None;
        let can_apply = self.computer.is_some() && !applying;
        let name = &self.picture.layer;
        let result = self
            .added()
            .map_or_else(String::new, |added| result_line(name, added));
        // Longer than the line ever gets (the name, already cut as the drawing cuts it, and the
        // most colours): its zone keeps its height before the first result too.
        let result_template = result_line(name, usize::from(u16::MAX));
        let progress = self
            .computer
            .as_ref()
            .and_then(Computer::progress)
            .map_or_else(String::new, |progress| {
                WorkshopText::Converting {
                    done: progress.done,
                    total: progress.total,
                }
                .to_string()
            });
        let share = self.picked.map_or_else(String::new, |picked| {
            WorkshopText::CellsShareShade {
                cells: picked.cells,
            }
            .to_string()
        });
        let can_compare = self.picture.area.is_some() && !self.picture.frames.is_empty();
        let row = Vec2::new(ui.available_width(), layout::button_height(ui));
        ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
            let cancel = CommonText::Cancel.to_string();
            let esc = shortcuts::key_name(egui::Key::Escape);
            let tip = shortcuts::tip(&cancel, &WorkshopText::WhatCancel.show(), Some(&esc));
            if icons::button(ui, Icon::Cancel, &cancel, &tip, false, true).clicked() {
                asked = Some(Asked::Cancel);
            }
            let apply = CommonText::Apply.to_string();
            let enter = shortcuts::key_name(egui::Key::Enter);
            let tip = shortcuts::tip(&apply, &WorkshopText::WhatApply.show(), Some(&enter));
            // Enter applies too, unless a field of the settings takes it.
            let entered = can_apply && crate::widgets::enter_answers(ui);
            if icons::button(ui, Icon::Apply, &apply, &tip, false, can_apply).clicked() || entered {
                asked = Some(Asked::Apply);
            }
        });
        // Each zone keeps its place and its height, empty or not.
        text_zone(ui, &result, &result_template);
        let progress_template = WorkshopText::Converting {
            done: u32::MAX,
            total: u32::MAX,
        };
        text_zone(ui, &progress, &progress_template.to_string());
        let share_template = WorkshopText::CellsShareShade {
            cells: u32::MAX as usize,
        };
        text_zone(ui, &share, &share_template.to_string());
        let help = WorkshopText::ClickHelp.to_string();
        text_zone(ui, &help, &help);
        let name = WorkshopText::CompareHold.to_string();
        let tip = shortcuts::tip(&name, &WorkshopText::WhatCompare.show(), None);
        let compare = icons::labeled(ui, Icon::Compare, &name, &tip, can_compare);
        let held = compare.is_pointer_button_down_on();
        if held != self.comparing {
            self.comparing = held;
            // The middle was painted before this column: the next frame shows the change.
            ui.ctx().request_repaint();
        }
        self.image_chooser(ui, !applying);
        asked
    }

    /// The choice of the image shown, `Image {i} of {n}` over a slider, in a bottom-up `ui`:
    /// greyed for a still picture rather than absent, so that nothing moves. A change shows that
    /// image, which goes in the same frame of the drawing.
    fn image_chooser(&mut self, ui: &mut Ui, enabled: bool) {
        let images = self.picture.frames.len().max(1);
        let mut shown = self.tuning.frame + 1;
        let width = ui.available_width();
        let height = ui.spacing().interact_size.y;
        // Bottom-up: the slider's place first, then the name above it.
        let (slider_rect, _) =
            ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
        let name = WorkshopText::ImageOf { shown, images }.to_string();
        let most = asciitect_io::MAX_ANIMATION_FRAMES;
        let template = WorkshopText::ImageOf {
            shown: most,
            images: most,
        }
        .to_string();
        let font = egui::TextStyle::Body.resolve(ui.style());
        let zone = ui.ctx().fonts_mut(|fonts| {
            fonts
                .layout(template, font, egui::Color32::PLACEHOLDER, width)
                .size()
                .y
        });
        let (label_rect, _) = ui.allocate_exact_size(Vec2::new(width, zone), egui::Sense::hover());
        let label = ui.put(label_rect, Label::new(name).wrap());
        let changed = ui
            .scope_builder(egui::UiBuilder::new().max_rect(slider_rect), |ui| {
                ui.spacing_mut().slider_width = width;
                let slider = egui::Slider::new(&mut shown, 1..=images).show_value(false);
                ui.add_enabled(enabled && images > 1, slider)
                    .labelled_by(label.id)
                    .changed()
            })
            .inner;
        if changed && shown - 1 != self.tuning.frame {
            self.tuning.frame = shown - 1;
            self.ask_preview();
        }
    }
}

/// The source's line under the title, `{name} · {w} × {h}`, on one line: a name too long for
/// the column ends early with `…`, the size is always whole; the whole line shows on
/// hovering it. Nothing is cut.
pub(super) fn source_line(ui: &mut Ui, picture: &Picture) {
    if picture.title.is_empty() {
        ui.label("");
        return;
    }
    let size = format!(" · {} × {}", picture.size.0, picture.size.1);
    let whole = format!("{}{size}", picture.title);
    let width = ui.available_width();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let fits = |text: &str| {
        ui.ctx().fonts_mut(|fonts| {
            fonts
                .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
                .size()
                .x
                <= width
        })
    };
    let line = if fits(&whole) {
        whole.clone()
    } else {
        // The longest start of the name that fits with `…` and the size.
        let chars: Vec<char> = picture.title.chars().collect();
        let with = |kept: usize| format!("{}…{size}", chars[..kept].iter().collect::<String>());
        let (mut low, mut high) = (0, chars.len());
        while low < high {
            let middle = (low + high).div_ceil(2);
            if fits(&with(middle)) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        with(low)
    };
    ui.add(Label::new(line).extend()).on_hover_text(whole);
}

/// What the result line says of a layer named `name` adding `added` colours.
fn result_line(name: &str, added: usize) -> String {
    WorkshopText::ResultLine {
        name: name.to_owned(),
        added,
    }
    .to_string()
}
