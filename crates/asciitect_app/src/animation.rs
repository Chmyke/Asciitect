//! Timeline controls and transient playback state. Document mutations stay in Session.
pub mod commands;
mod grid;
mod onion;
mod playback;
mod selection;
mod transport;
use crate::editor::Editor;
use asciitect_text::TimelineText;
use eframe::egui::{self, Ui};
pub use onion::{OnionSpan, onion_image, onion_image_cached, onion_region, onion_region_cached};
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
    /// The timeline is open: its playback bar, its frame numbers and its cels. Folded, the
    /// bottom band keeps only the layers.
    timeline_open: bool,
    /// How many frames the document had when last seen: one more opens the timeline.
    seen_frames: usize,
    /// The band changed its height this frame, by a choice of the person or a frame that came.
    band_moved: bool,
    pub onion: bool,
    pub onion_span: OnionSpan,
    pub looping: bool,
    /// The one unit the timeline shows and takes durations in, as the settings choose.
    pub duration_unit: DurationUnit,
    pub playback: Playback,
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
            timeline_open: false,
            seen_frames: 0,
            band_moved: false,
            onion: false,
            onion_span: OnionSpan::default(),
            looping: true,
            duration_unit: DurationUnit::default(),
            playback: Playback::default(),
            revision: 0,
            now: 0.0,
            selection: FrameSelection::single(),
            grid: grid::GridState::default(),
        }
    }
}
impl AnimationPanel {
    /// A fresh panel for another document that keeps the person's own choices: onion skin,
    /// its span, looping and the unit of durations. The timeline opens when the document has
    /// more than one frame.
    pub fn for_new_document(&self) -> Self {
        Self {
            onion: self.onion,
            onion_span: self.onion_span,
            looping: self.looping,
            duration_unit: self.duration_unit,
            ..Self::default()
        }
    }

    /// Whether the timeline is open, rather than folded to the layers.
    pub fn timeline_open(&self) -> bool {
        self.timeline_open
    }

    /// Opens or folds the timeline; folding it stops the playback, whose buttons it hides.
    pub fn set_timeline_open(&mut self, open: bool) {
        if open != self.timeline_open {
            self.timeline_open = open;
            self.band_moved = true;
        }
        if !open {
            self.playback.stop();
        }
    }

    /// Whether the band changed its height since the last call: the drawing then keeps its
    /// place on screen.
    pub fn take_band_moved(&mut self) -> bool {
        std::mem::take(&mut self.band_moved)
    }

    pub fn tick(&mut self, ctx: &egui::Context, editor: &mut Editor) {
        // A frame that comes, whatever brought it, opens the timeline: a second frame is an
        // animation. Fewer frames fold nothing.
        let frames = editor.session.doc().frames().len();
        if frames > self.seen_frames && frames > 1 {
            self.set_timeline_open(true);
        }
        self.seen_frames = frames;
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

    /// The bottom band: the playback bar and the grid when the timeline is open, the grid
    /// folded to its layers when not.
    pub fn show_timeline(&mut self, ui: &mut Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
        ui.spacing_mut().button_padding = egui::vec2(7.0, 4.0);
        if self.timeline_open {
            transport::show(ui, editor, self);
        }
        grid::show(ui, editor, self);
    }
}
