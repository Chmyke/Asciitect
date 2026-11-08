//! The bar of the timeline: playback, what the canvas shows, the duration of the frames and
//! the actions on them, each an icon of a fixed size.

use eframe::egui::{
    self, Popup, PopupCloseBehavior, RectAlign, RichText, Sense, Ui, UiBuilder, WidgetInfo, vec2,
};

use super::selection::FrameSelection;
use super::{AnimationPanel, OnionSpan, commands};
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{self, Action, Keyboard};
use crate::{theme, widgets};
use asciitect_text::{DialogText, Phrase, TimelineText};

/// The one unit the timeline shows and takes the duration of a frame in. The document keeps
/// milliseconds whatever the unit: frames per second are only how they are shown and typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DurationUnit {
    #[default]
    Milliseconds,
    FramesPerSecond,
}

/// The widest durations the field shows, in either unit: the field keeps one width, so that
/// changing the unit moves nothing after it.
fn widest_durations() -> [String; 4] {
    [
        TimelineText::LongestDuration.to_string(),
        TimelineText::Fps {
            value: 1000.0,
            decimals: 0,
        }
        .to_string(),
        TimelineText::Fps {
            value: 0.0123,
            decimals: 4,
        }
        .to_string(),
        TimelineText::FpsBelowHundredth.to_string(),
    ]
}

/// How many digits after the point show `fps` with three significant digits at most.
fn rate_decimals(fps: f64) -> usize {
    (2 - fps.log10().floor() as i32).max(0) as usize
}

/// The frame rate of a frame of `ms` milliseconds.
fn rate_of(ms: u32) -> f64 {
    1000.0 / f64::from(ms.max(1))
}

/// The milliseconds a frame lasts at `fps` frames per second, one at least.
fn ms_of(fps: f64) -> u32 {
    (1000.0 / fps).round().clamp(1.0, f64::from(u32::MAX)) as u32
}

/// A frame of `ms` milliseconds as frames per second, with three significant digits at most
/// and no useless zero: 100 ms is "10 fps", 80 ms "12.5 fps".
pub fn fps_text(ms: u32) -> String {
    let fps = rate_of(ms);
    if fps < 0.01 {
        return TimelineText::FpsBelowHundredth.to_string();
    }
    TimelineText::Fps {
        value: fps,
        decimals: rate_decimals(fps),
    }
    .to_string()
}

/// A duration of `ms` milliseconds in `unit`, with the unit: a tooltip of a frame.
pub fn duration_text(ms: u32, unit: DurationUnit) -> String {
    match unit {
        DurationUnit::Milliseconds => TimelineText::Milliseconds { ms }.to_string(),
        DurationUnit::FramesPerSecond => fps_text(ms),
    }
}

/// A duration of `ms` milliseconds in `unit`, the number alone: under a frame number.
pub fn duration_number(ms: u32, unit: DurationUnit) -> String {
    match unit {
        DurationUnit::Milliseconds => ms.to_string(),
        DurationUnit::FramesPerSecond => {
            let value = rate_of(ms);
            TimelineText::Rate {
                value,
                decimals: rate_decimals(value),
            }
            .to_string()
        }
    }
}

/// Shows the bar on one row, which never wraps: playback, display, duration, frames.
pub(super) fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    widgets::row(ui, |ui| {
        playback(ui, editor, panel);
        ui.separator();
        display(ui, editor, panel);
        ui.separator();
        duration(ui, editor, panel);
        ui.separator();
        frames(ui, editor, panel);
    });
}

/// The frames the timeline acts on now, sorted: the current one, or those picked with Shift or
/// Ctrl.
pub(super) fn picked(editor: &Editor, panel: &AnimationPanel) -> Vec<usize> {
    let session = &editor.session;
    panel.selection.frames(
        session.frame(),
        session.frames_revision(),
        session.doc().frames().len(),
    )
}

/// Starts the playback from the current frame, or stops it when it plays; `now` is the time
/// of the frame.
pub(crate) fn toggle_play(editor: &mut Editor, panel: &mut AnimationPanel, now: f64) {
    if panel.playback.is_playing() {
        panel.playback.stop();
    } else {
        editor.session.finish_cel_edit();
        panel.revision = editor.session.revision();
        panel.selection = FrameSelection::single();
        panel
            .playback
            .start(now, editor.session.frame(), editor.session.doc().frames());
    }
}

/// Shows or hides the onion skin.
pub(crate) fn toggle_onion(panel: &mut AnimationPanel) {
    panel.onion = !panel.onion;
}

/// Makes `frame` the current frame, alone, and stops the playback.
pub(crate) fn go_to(editor: &mut Editor, panel: &mut AnimationPanel, frame: usize) {
    panel.playback.stop();
    panel.selection = FrameSelection::single();
    editor.session.set_frame(frame);
}

fn playback(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    button(
        ui,
        editor,
        panel,
        Icon::FirstFrame,
        Action::FirstFrame,
        None,
    );
    button(
        ui,
        editor,
        panel,
        Icon::PreviousFrame,
        Action::PreviousFrame,
        None,
    );
    let (icon, name, what) = if panel.playback.is_playing() {
        (Icon::Pause, DialogText::Pause, TimelineText::WhatPause)
    } else {
        (Icon::Play, DialogText::Play, TimelineText::WhatPlay)
    };
    let words = (name.show().into_owned(), what.show().into_owned());
    if button_as(ui, editor, panel, icon, Action::PlayPause, words, false) {
        ui.ctx().request_repaint();
    }
    button(ui, editor, panel, Icon::NextFrame, Action::NextFrame, None);
    button(ui, editor, panel, Icon::LastFrame, Action::LastFrame, None);
}

/// An icon of the bar for `action`: named after it, greyed when it cannot be done, and a click
/// does it as its key would. `what`, when given, says what it does in other words than the
/// action's own. Returns whether it was clicked.
fn button(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    icon: Icon,
    action: Action,
    what: Option<TimelineText>,
) -> bool {
    let what = what.map_or_else(|| action.what(), |what| what.show().into_owned());
    let selected = match action {
        Action::LoopPlayback => panel.looping,
        Action::OnionSkin => panel.onion,
        _ => false,
    };
    button_as(
        ui,
        editor,
        panel,
        icon,
        action,
        (action.label(), what),
        selected,
    )
}

/// `button` with its own name and words, `(name, what)`.
fn button_as(
    ui: &mut Ui,
    editor: &mut Editor,
    panel: &mut AnimationPanel,
    icon: Icon,
    action: Action,
    (name, what): (String, String),
    selected: bool,
) -> bool {
    let enabled = commands::can(editor, panel, action) == Some(true);
    let tip = Keyboard::of(ui.ctx()).tip_as(action, &name, &what);
    let clicked = icons::button(ui, icon, &name, &tip, selected, enabled).clicked();
    if clicked {
        commands::act(editor, panel, action, ui.input(|i| i.time));
    }
    clicked
}

/// The switches of what the canvas shows while editing: looping playback and the onion skin,
/// with the onion skin's span in a window that floats over the canvas.
fn display(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    button(ui, editor, panel, Icon::Loop, Action::LoopPlayback, None);
    button(ui, editor, panel, Icon::Onion, Action::OnionSkin, None);
    let name = TimelineText::OnionSkinSettings.show();
    let settings = icons::button_sized(
        ui,
        Icon::Chevron,
        20.0,
        &name,
        &shortcuts::tip(&name, &TimelineText::WhatOnionSkinSettings.show(), None),
        false,
        true,
    );
    Popup::from_toggle_button_response(&settings)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .align(RectAlign::TOP_START)
        .show(|ui| onion_settings(ui, &mut panel.onion_span));
}

/// The two counts of the onion skin, seen on the canvas as soon as they change.
fn onion_settings(ui: &mut Ui, span: &mut OnionSpan) {
    // text-ok: the id of the grid
    egui::Grid::new("onion-span").show(ui, |ui| {
        for (label, name, count) in [
            (
                TimelineText::OnionBefore,
                TimelineText::OnionFramesBefore,
                &mut span.before,
            ),
            (
                TimelineText::OnionAfter,
                TimelineText::OnionFramesAfter,
                &mut span.after,
            ),
        ] {
            ui.label(label.show());
            let value = egui::DragValue::new(count).range(0..=OnionSpan::MAX);
            let response = widgets::steady_value(ui, value, "5");
            let shown = f64::from(*count);
            response.widget_info(|| {
                let mut info = WidgetInfo::drag_value(true, shown);
                info.label = Some(name.to_string());
                info
            });
            ui.end_row();
        }
    });
}

/// The duration of the current frame, in the unit of the settings; a new one goes to every
/// frame the timeline acts on, in one undo step.
fn duration(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let (clock, _) = ui.allocate_exact_size(vec2(22.0, 32.0), Sense::hover());
    icons::paint(ui.painter(), clock, Icon::Clock, theme::DIM);
    let picked = picked(editor, panel);
    let mut ms = editor.session.doc().frames()[editor.session.frame()].duration_ms;
    // As wide as the longest duration the timeline holds, shown or typed in: a longer one is
    // cut by the edges of its place rather than widening the field.
    let (place, _) = ui.allocate_exact_size(
        widgets::button_size(ui, &widest_durations()),
        Sense::hover(),
    );
    let mut field = ui.new_child(UiBuilder::new().max_rect(place).layout(
        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
    ));
    field.set_clip_rect(place.intersect(ui.clip_rect()));
    let response = match panel.duration_unit {
        DurationUnit::Milliseconds => field.add(
            egui::DragValue::new(&mut ms)
                .range(1..=u32::MAX)
                .suffix(TimelineText::DurationSuffix.show()),
        ),
        DurationUnit::FramesPerSecond => {
            let mut fps = rate_of(ms);
            let response = field.add(
                egui::DragValue::new(&mut fps)
                    .range(0.001..=1000.0)
                    .speed(0.05)
                    .suffix(TimelineText::FpsSuffix.show())
                    .custom_formatter(|value, _| {
                        TimelineText::Rate {
                            value,
                            decimals: rate_decimals(value),
                        }
                        .to_string()
                    }),
            );
            if response.changed() {
                ms = ms_of(fps);
            }
            response
        }
    };
    let count = picked.len();
    let response = if count > 1 {
        response.on_hover_text(TimelineText::DurationOfPicked { count }.show())
    } else {
        response.on_hover_text(TimelineText::DurationOfFrame.show())
    };
    if response.drag_started() || response.gained_focus() {
        editor.session.begin_duration_edit();
    }
    if response.changed() {
        panel.playback.stop();
        let before = editor.session.frames_revision();
        editor.session.set_frames_duration(picked, ms);
        panel
            .selection
            .carry(before, editor.session.frames_revision());
    }
    if response.drag_stopped() || response.lost_focus() {
        editor.session.finish_duration_edit();
    }
}

/// The actions on the frames the timeline acts on.
fn frames(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    ui.label(RichText::new(TimelineText::Frames.show()).small().weak());
    let picked = picked(editor, panel);
    let count = editor.session.doc().frames().len();
    let many = picked.len() > 1;
    button(ui, editor, panel, Icon::AddFrame, Action::NewFrame, None);
    let duplicate = many.then_some(TimelineText::WhatDuplicatePicked);
    button(
        ui,
        editor,
        panel,
        Icon::DuplicateFrame,
        Action::DuplicateFrame,
        duplicate,
    );
    let delete = if picked.len() == count {
        Some(TimelineText::KeepsOneFrame)
    } else {
        many.then_some(TimelineText::WhatDeletePicked)
    };
    button(ui, editor, panel, Icon::Trash, Action::DeleteFrame, delete);
    button(
        ui,
        editor,
        panel,
        Icon::MoveFrameLeft,
        Action::MoveFrameLeft,
        None,
    );
    button(
        ui,
        editor,
        panel,
        Icon::MoveFrameRight,
        Action::MoveFrameRight,
        None,
    );
}

/// Adds an empty frame after the current one, which becomes current, alone.
pub(super) fn add_frame(editor: &mut Editor, panel: &mut AnimationPanel) {
    panel.playback.stop();
    panel.selection = FrameSelection::single();
    // Past the cell budget it is refused, and the notice of the refusal says so.
    editor.session.insert_frame(false).ok();
}

/// Copies the frames the timeline acts on, each run in a row right after itself; the copies
/// are picked next.
pub(super) fn duplicate_frames(editor: &mut Editor, panel: &mut AnimationPanel) {
    let picked = picked(editor, panel);
    panel.playback.stop();
    if editor
        .session
        .duplicate_frames(picked.iter().copied())
        .is_err()
    {
        // Refused past the cell budget: the notice says so, and the same frames stay picked.
        return;
    }
    let session = &editor.session;
    panel
        .selection
        .set(copies(&picked), session.frame(), session.frames_revision());
}

/// Where the copies of `frames` (sorted, each once) are once each run in a row is copied right
/// after itself, as `Session::duplicate_frames` does.
fn copies(frames: &[usize]) -> Vec<usize> {
    let mut copies = Vec::with_capacity(frames.len());
    // How many frames the copies before have pushed right, and where the run in hand starts.
    let mut pushed = 0;
    let mut run = 0;
    for (i, &frame) in frames.iter().enumerate() {
        let last = frames.get(i + 1) != Some(&(frame + 1));
        if last {
            let length = i + 1 - run;
            let end = frame + pushed;
            copies.extend(end + 1..=end + length);
            pushed += length;
            run = i + 1;
        }
    }
    copies
}

/// Deletes the frames the timeline acts on, unless they are all of them.
pub(super) fn delete_frames(editor: &mut Editor, panel: &mut AnimationPanel) {
    let picked = picked(editor, panel);
    panel.playback.stop();
    panel.selection = FrameSelection::single();
    editor.session.delete_frames(picked);
}

/// Moves each frame the timeline acts on one place to the right, or to the left, the gaps
/// between them kept; they stay picked.
pub(super) fn move_frames(editor: &mut Editor, panel: &mut AnimationPanel, right: bool) {
    let picked = picked(editor, panel);
    let count = editor.session.doc().frames().len();
    let room = if right {
        picked[picked.len() - 1] + 1 < count
    } else {
        picked[0] > 0
    };
    if !room {
        return;
    }
    panel.playback.stop();
    editor.session.shift_frames(picked.iter().copied(), right);
    let moved = picked
        .iter()
        .map(|&frame| if right { frame + 1 } else { frame - 1 })
        .collect();
    let session = &editor.session;
    panel
        .selection
        .set(moved, session.frame(), session.frames_revision());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_run_is_copied_right_after_itself() {
        assert_eq!(copies(&[2, 3, 4]), [5, 6, 7]);
        // 0 1 2 3 4 5 becomes 0 1 1' 2 3 4 3' 4' 5.
        assert_eq!(copies(&[1, 3, 4]), [2, 6, 7]);
        assert_eq!(copies(&[0, 5]), [1, 7]);
    }

    #[test]
    fn a_rate_typed_comes_back_as_the_same_rate() {
        for fps in [12.0, 8.33, 10.0, 25.0, 0.5] {
            let ms = ms_of(fps);
            assert_eq!(
                duration_number(ms, DurationUnit::FramesPerSecond),
                format!("{fps}"),
                "{fps} fps is {ms} ms"
            );
        }
        assert_eq!(ms_of(5000.0), 1, "never shorter than a millisecond");
        assert_eq!(duration_number(120, DurationUnit::Milliseconds), "120");
        assert_eq!(duration_text(120, DurationUnit::Milliseconds), "120 ms");
        assert_eq!(
            duration_text(120, DurationUnit::FramesPerSecond),
            "8.33 fps"
        );
    }

    #[test]
    fn fps_has_three_significant_digits_at_most() {
        let cases = [
            (100, "10 fps"),
            (80, "12.5 fps"),
            (30, "33.3 fps"),
            (3000, "0.333 fps"),
            (1, "1000 fps"),
            (7, "143 fps"),
            (99_999, "0.01 fps"),
            (200_000, "< 0.01 fps"),
        ];
        for (ms, text) in cases {
            assert_eq!(fps_text(ms), text, "{ms} ms");
        }
    }
}
