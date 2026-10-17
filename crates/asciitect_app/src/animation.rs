//! Timeline controls and transient playback state. Document mutations stay in Session.
mod grid;
mod onion;
mod playback;
mod preview;
mod selection;
use crate::editor::Editor;
use crate::widgets;
use eframe::egui::{self, Ui};
pub use onion::{OnionSpan, onion_image, onion_region};
pub use playback::Playback;
pub use selection::FrameSelection;

/// The longest duration the timeline shows whole, in the duration field and over a frame.
const LONGEST_DURATION: &str = "99999 ms";

pub struct AnimationPanel {
    pub active_tab: bool,
    pub onion: bool,
    pub onion_span: OnionSpan,
    pub looping: bool,
    pub playback: Playback,
    preview: preview::Preview,
    revision: u64,
    /// The frames the timeline acts on: the current one, or a run picked with Shift.
    pub selection: FrameSelection,
    grid: grid::GridState,
}
impl Default for AnimationPanel {
    fn default() -> Self {
        Self {
            active_tab: false,
            onion: false,
            onion_span: OnionSpan::default(),
            looping: true,
            playback: Playback::default(),
            preview: preview::Preview::default(),
            revision: 0,
            selection: FrameSelection::single(),
            grid: grid::GridState::default(),
        }
    }
}
impl AnimationPanel {
    /// A fresh panel for another document that keeps the person's own choices: the tab,
    /// onion skin, its span and looping.
    pub fn for_new_document(&self) -> Self {
        Self {
            active_tab: self.active_tab,
            onion: self.onion,
            onion_span: self.onion_span,
            looping: self.looping,
            ..Self::default()
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        if editor.session.revision() != self.revision {
            self.playback.stop();
        }
        self.revision = editor.session.revision();
        let now = ctx.input(|i| i.time);
        if let Some((frame, wait)) =
            self.playback
                .advance(now, editor.session.doc().frames(), self.looping)
        {
            editor.session.set_frame(frame);
            if self.playback.is_playing() {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
            }
        }
    }

    pub fn show_preview(&mut self, ui: &mut Ui, editor: &mut Editor) {
        self.preview.show(ui, editor);
    }

    pub fn show_timeline(&mut self, ui: &mut Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
        ui.spacing_mut().button_padding = egui::vec2(7.0, 4.0);
        // Each row is as tall as its buttons from the start, so a label set before them
        // stands on their center line.
        let row = widgets::button_size(ui, &["Play"]).y;
        ui.horizontal_wrapped(|ui| {
            ui.set_row_height(row);
            ui.strong("Timeline");
            let label = if self.playback.is_playing() {
                "Pause"
            } else {
                "Play"
            };
            if widgets::steady_button(ui, label, &["Play", "Pause"]).clicked() {
                if self.playback.is_playing() {
                    self.playback.stop();
                } else {
                    editor.session.finish_cel_edit();
                    self.revision = editor.session.revision();
                    self.playback.start(
                        ui.input(|i| i.time),
                        editor.session.frame(),
                        editor.session.doc().frames(),
                    );
                    ui.ctx().request_repaint();
                }
            }
            if ui.button("Previous frame").clicked() {
                self.playback.stop();
                let n = editor.session.doc().frames().len();
                editor
                    .session
                    .set_frame((editor.session.frame() + n - 1) % n);
            }
            if ui.button("Next frame").clicked() {
                self.playback.stop();
                let n = editor.session.doc().frames().len();
                editor.session.set_frame((editor.session.frame() + 1) % n);
            }
            ui.checkbox(&mut self.looping, "Loop playback");
            ui.checkbox(&mut self.onion, "Onion skin");
            let mut ms = editor.session.doc().frames()[editor.session.frame()].duration_ms;
            ui.label("Duration");
            // As wide as the longest duration the timeline holds, shown or typed in: a longer
            // one is cut rather than widening the field.
            let response = ui
                .allocate_ui_with_layout(
                    widgets::button_size(ui, &[LONGEST_DURATION]),
                    egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
                    |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                        ui.add(
                            egui::DragValue::new(&mut ms)
                                .range(1..=u32::MAX)
                                .suffix(" ms"),
                        )
                    },
                )
                .inner;
            if response.drag_started() || response.gained_focus() {
                editor.session.begin_duration_edit();
            }
            if response.changed() {
                self.playback.stop();
                editor.session.set_frame_duration(ms);
            }
            if response.drag_stopped() || response.lost_focus() {
                editor.session.finish_duration_edit();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.set_row_height(row);
            if ui.button("Add frame").clicked() {
                self.playback.stop();
                editor.session.insert_frame(false);
            }
            if ui.button("Duplicate frame").clicked() {
                self.playback.stop();
                editor.session.insert_frame(true);
            }
            if ui
                .add_enabled(
                    editor.session.doc().frames().len() > 1,
                    egui::Button::new("Delete frame"),
                )
                .clicked()
            {
                self.playback.stop();
                editor.session.delete_frame();
            }
            let frame = editor.session.frame();
            let count = editor.session.doc().frames().len();
            if ui
                .add_enabled(frame > 0, egui::Button::new("Move frame left"))
                .clicked()
            {
                self.playback.stop();
                editor.session.move_frame(frame - 1);
            }
            if ui
                .add_enabled(frame + 1 < count, egui::Button::new("Move frame right"))
                .clicked()
            {
                self.playback.stop();
                editor.session.move_frame(frame + 1);
            }
        });
        grid::show(ui, editor, self);
    }
}
