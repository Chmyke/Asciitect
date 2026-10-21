//! Timeline controls and transient playback state. Document mutations stay in Session.
mod onion;
mod playback;
mod preview;
use crate::editor::Editor;
use crate::widgets;
use eframe::egui::{self, Ui};
pub use onion::{onion_image, onion_region};
pub use playback::Playback;

/// The longest duration the timeline shows whole, in the duration field and over a frame.
const LONGEST_DURATION: &str = "99999 ms";

/// The longest texts a frame column of the timeline shows whole: its heading, up to frame
/// 9999 and 99 999 ms, and its cels, up to layer 99.
const LONGEST_FRAME_CELLS: [&str; 3] = ["Frame 9999", LONGEST_DURATION, "L99 · F9999"];

pub struct AnimationPanel {
    pub active_tab: bool,
    pub onion: bool,
    pub looping: bool,
    pub playback: Playback,
    preview: preview::Preview,
    revision: u64,
    rename: Option<(usize, u64, String)>,
}
impl Default for AnimationPanel {
    fn default() -> Self {
        Self {
            active_tab: false,
            onion: false,
            looping: true,
            playback: Playback::default(),
            preview: preview::Preview::default(),
            revision: 0,
            rename: None,
        }
    }
}
impl AnimationPanel {
    /// A fresh panel for another document that keeps the person's own choices: the tab,
    /// onion skin and looping.
    pub fn for_new_document(&self) -> Self {
        Self {
            active_tab: self.active_tab,
            onion: self.onion,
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
        if self.rename.as_ref().is_some_and(|(layer, revision, _)| {
            *layer != editor.session.layer() || *revision != editor.session.revision()
        }) {
            self.rename = None;
        }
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
            // One frame has nothing to play, and playing it would freeze the canvas for good:
            // the button stays in its place, greyed, until a second frame comes.
            let playable = editor.session.doc().frames().len() > 1;
            let play = ui
                .add_enabled_ui(playable, |ui| {
                    widgets::steady_button(ui, label, &["Play", "Pause"])
                })
                .inner;
            if play.clicked() {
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
                editor.session.insert_frame(false).ok();
            }
            if ui.button("Duplicate frame").clicked() {
                self.playback.stop();
                editor.session.insert_frame(true).ok();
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
        ui.horizontal_wrapped(|ui| {
            ui.set_row_height(row);
            if ui.button("Add layer").clicked() {
                self.playback.stop();
                editor.session.insert_layer().ok();
                self.rename = None;
            }
            let layer = editor.session.layer();
            let count = editor.session.doc().layers().len();
            if ui
                .add_enabled(
                    count > 1 && !editor.session.doc().layers()[layer].locked,
                    egui::Button::new("Delete layer"),
                )
                .clicked()
            {
                self.playback.stop();
                editor.session.delete_layer();
                self.rename = None;
            }
            if ui
                .add_enabled(layer + 1 < count, egui::Button::new("Layer up"))
                .clicked()
            {
                self.playback.stop();
                editor.session.move_layer(layer + 1);
                self.rename = None;
            }
            if ui
                .add_enabled(layer > 0, egui::Button::new("Layer down"))
                .clicked()
            {
                self.playback.stop();
                editor.session.move_layer(layer - 1);
                self.rename = None;
            }
            if ui.button("Rename layer").clicked() {
                self.rename = Some((
                    editor.session.layer(),
                    editor.session.revision(),
                    editor.session.doc().layers()[editor.session.layer()]
                        .name
                        .clone(),
                ));
            }
            if let Some((_, _, name)) = &mut self.rename {
                let response = ui.add(egui::TextEdit::singleline(name).desired_width(100.0));
                let apply = ui.button("Apply name").clicked()
                    || (response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                if apply {
                    let mut layer = editor.session.doc().layers()[editor.session.layer()].clone();
                    layer.name = name.clone();
                    self.playback.stop();
                    editor.session.update_layer(layer);
                    self.rename = None;
                }
            }
        });
        egui::ScrollArea::both()
            .id_salt("timeline-cels")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let frames = editor.session.doc().frames().len();
                let layers = editor.session.doc().layers().len();
                // Every column keeps one width whatever its cells say, so a long name or
                // duration never moves the columns after it: a longer text is cut.
                let name_width = widgets::button_size(ui, &["Layers / Frames"]).x;
                let frame_width = widgets::button_size(ui, &LONGEST_FRAME_CELLS).x;
                egui::Grid::new("timeline-grid")
                    .min_col_width(48.0)
                    .show(ui, |ui| {
                        ui.label("Layers / Frames");
                        ui.label("");
                        ui.label("");
                        for f in 0..frames {
                            let label = format!(
                                "Frame {}\n{} ms",
                                f + 1,
                                editor.session.doc().frames()[f].duration_ms
                            );
                            if widgets::fixed_selectable(
                                ui,
                                frame_width,
                                editor.session.frame() == f,
                                &label,
                            )
                            .clicked()
                            {
                                self.playback.stop();
                                editor.session.set_frame(f);
                            }
                        }
                        ui.end_row();
                        for l in (0..layers).rev() {
                            let mut layer = editor.session.doc().layers()[l].clone();
                            if widgets::fixed_selectable(
                                ui,
                                name_width,
                                editor.session.layer() == l,
                                &layer.name,
                            )
                            .clicked()
                            {
                                self.playback.stop();
                                editor.session.set_layer(l);
                                self.rename = None;
                            }
                            let visible = ui.checkbox(&mut layer.visible, "Visible").changed();
                            let locked = ui.checkbox(&mut layer.locked, "Locked").changed();
                            if visible || locked {
                                self.rename = None;
                                self.playback.stop();
                                editor.session.set_layer(l);
                                editor.session.update_layer(layer);
                            }
                            for f in 0..frames {
                                let selected =
                                    editor.session.layer() == l && editor.session.frame() == f;
                                // The coordinate is the cel; avoid rescanning every drawing to decorate it.
                                let cel = format!("L{} · F{}", l + 1, f + 1);
                                if widgets::fixed_selectable(ui, frame_width, selected, &cel)
                                    .clicked()
                                {
                                    self.playback.stop();
                                    editor.session.set_layer(l);
                                    editor.session.set_frame(f);
                                    self.rename = None;
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
    }
}
