//! Timeline controls and transient playback state. Document mutations stay in Session.
pub mod commands;
mod grid;
mod onion;
mod playback;
mod preview;
mod selection;
mod transport;
use crate::editor::Editor;
use asciitect_text::TimelineText;
use eframe::egui::{self, Ui};
pub use onion::{OnionSpan, onion_image, onion_region};
pub use playback::Playback;
pub use selection::FrameSelection;
pub use transport::DurationUnit;

/// What the help window tells of the timeline: the gestures no icon shows, then how. Keep it
/// in step with `grid`.
pub const GESTURES: [(TimelineText, TimelineText); 5] = [
    (
        TimelineText::GestureSelectFrames,
        TimelineText::GestureSelectFramesHow,
    ),
    (
        TimelineText::GesturePickFrames,
        TimelineText::GesturePickFramesHow,
    ),
    (
        TimelineText::GestureRenameLayer,
        TimelineText::GestureRenameLayerHow,
    ),
    (TimelineText::GestureMove, TimelineText::GestureMoveHow),
    (
        TimelineText::GestureMoreActions,
        TimelineText::GestureMoreActionsHow,
    ),
];

pub struct AnimationPanel {
    pub active_tab: bool,
    pub onion: bool,
    pub onion_span: OnionSpan,
    pub looping: bool,
    /// The one unit the timeline shows and takes durations in, as the settings choose.
    pub duration_unit: DurationUnit,
    pub playback: Playback,
    preview: preview::Preview,
    revision: u64,
    /// The time of the last frame, where a playback asked for by a key starts.
    pub now: f64,
    /// The frames the timeline acts on: the current one, or those picked with Shift or Ctrl.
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
            duration_unit: DurationUnit::default(),
            playback: Playback::default(),
            preview: preview::Preview::default(),
            revision: 0,
            now: 0.0,
            selection: FrameSelection::single(),
            grid: grid::GridState::default(),
        }
    }
}
impl AnimationPanel {
    /// A fresh panel for another document that keeps the person's own choices: the tab,
    /// onion skin, its span, looping and the unit of durations.
    pub fn for_new_document(&self) -> Self {
        Self {
            active_tab: self.active_tab,
            onion: self.onion,
            onion_span: self.onion_span,
            looping: self.looping,
            duration_unit: self.duration_unit,
            ..Self::default()
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        if editor.session.revision() != self.revision {
            self.playback.stop();
        }
        self.revision = editor.session.revision();
        let now = ctx.input(|i| i.time);
        self.now = now;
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

    /// Unfolds the tracks of `layer` under its row in the timeline.
    pub fn unfold(&mut self, layer: usize) {
        self.grid.unfold(layer);
    }

    pub fn show_preview(&mut self, ui: &mut Ui, editor: &mut Editor) {
        self.preview.show(ui, editor);
    }

    pub fn show_timeline(&mut self, ui: &mut Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
        ui.spacing_mut().button_padding = egui::vec2(7.0, 4.0);
        transport::show(ui, editor, self);
        grid::show(ui, editor, self);
    }
}
