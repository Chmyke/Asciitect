//! The bar of the timeline: playback, what the canvas shows, the duration of the frames and
//! the actions on them, each an icon of a fixed size.

use eframe::egui::{
    self, Popup, PopupCloseBehavior, RectAlign, RichText, Sense, Ui, UiBuilder, WidgetInfo, vec2,
};

use super::selection::FrameSelection;
use super::{AnimationPanel, OnionSpan};
use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::{theme, widgets};
use asciitect_text::{DialogText, Phrase, TimelineText};

/// The widest frame rates shown beside the duration.
fn widest_fps() -> [String; 3] {
    [
        fps_label(1000.0, 0),
        fps_label(0.0123, 4),
        TimelineText::FpsBelowHundredth.to_string(),
    ]
}

/// A frame rate of `value` frames per second, shown with `decimals` digits after the point.
fn fps_label(value: f64, decimals: usize) -> String {
    TimelineText::Fps { value, decimals }.to_string()
}

/// A frame of `ms` milliseconds as frames per second, with three significant digits at most
/// and no useless zero: 100 ms is "10 fps", 80 ms "12.5 fps".
pub fn fps_text(ms: u32) -> String {
    let fps = 1000.0 / f64::from(ms.max(1));
    if fps < 0.01 {
        return TimelineText::FpsBelowHundredth.to_string();
    }
    let decimals = (2 - fps.log10().floor() as i32).max(0) as usize;
    fps_label(fps, decimals)
}

/// Shows the bar on one row, which never wraps: playback, display, duration, frames.
pub(super) fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    widgets::row(ui, |ui| {
        playback(ui, editor, panel);
        ui.separator();
        display(ui, panel);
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

fn playback(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let count = editor.session.doc().frames().len();
    let current = editor.session.frame();
    let first = TimelineText::FirstFrame.show();
    if icons::button(ui, Icon::FirstFrame, &first, &first, false, true).clicked() {
        go_to(editor, panel, 0);
    }
    let previous = TimelineText::PreviousFrame.show();
    if icons::button(ui, Icon::PreviousFrame, &previous, &previous, false, true).clicked() {
        go_to(editor, panel, (current + count - 1) % count);
    }
    let (icon, name) = if panel.playback.is_playing() {
        (Icon::Pause, DialogText::Pause.show())
    } else {
        (Icon::Play, DialogText::Play.show())
    };
    // One frame has nothing to play, and playing it would freeze the canvas for good: the
    // button stays in its place, greyed, until a second frame comes.
    if icons::button(ui, icon, &name, &name, false, count > 1).clicked() {
        if panel.playback.is_playing() {
            panel.playback.stop();
        } else {
            editor.session.finish_cel_edit();
            panel.revision = editor.session.revision();
            panel.selection = FrameSelection::single();
            panel.playback.start(
                ui.input(|i| i.time),
                editor.session.frame(),
                editor.session.doc().frames(),
            );
            ui.ctx().request_repaint();
        }
    }
    let next = TimelineText::NextFrame.show();
    if icons::button(ui, Icon::NextFrame, &next, &next, false, true).clicked() {
        go_to(editor, panel, (current + 1) % count);
    }
    let last = TimelineText::LastFrame.show();
    if icons::button(ui, Icon::LastFrame, &last, &last, false, true).clicked() {
        go_to(editor, panel, count - 1);
    }
}

/// Makes `frame` the current frame, alone.
fn go_to(editor: &mut Editor, panel: &mut AnimationPanel, frame: usize) {
    panel.playback.stop();
    panel.selection = FrameSelection::single();
    editor.session.set_frame(frame);
}

/// The switches of what the canvas shows while editing: looping playback and the onion skin,
/// with the onion skin's span in a window that floats over the canvas.
fn display(ui: &mut Ui, panel: &mut AnimationPanel) {
    let loop_name = TimelineText::LoopPlayback.show();
    let looping = icons::button(ui, Icon::Loop, &loop_name, &loop_name, panel.looping, true);
    if looping.clicked() {
        panel.looping = !panel.looping;
    }
    let onion = icons::button(
        ui,
        Icon::Onion,
        &TimelineText::OnionSkin.show(),
        &TimelineText::OnionSkinTip.show(),
        panel.onion,
        true,
    );
    if onion.clicked() {
        panel.onion = !panel.onion;
    }
    let settings = icons::button_sized(
        ui,
        Icon::Chevron,
        20.0,
        &TimelineText::OnionSkinSettings.show(),
        &TimelineText::OnionSkinSettingsTip.show(),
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

/// The duration of the current frame, and the same as frames per second; a new one goes to
/// every frame the timeline acts on, in one undo step.
fn duration(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    let (clock, _) = ui.allocate_exact_size(vec2(22.0, 32.0), Sense::hover());
    icons::paint(ui.painter(), clock, Icon::Clock, theme::DIM);
    let picked = picked(editor, panel);
    let mut ms = editor.session.doc().frames()[editor.session.frame()].duration_ms;
    // As wide as the longest duration the timeline holds, shown or typed in: a longer one is
    // cut by the edges of its place rather than widening the field.
    let (place, _) = ui.allocate_exact_size(
        widgets::button_size(ui, &[TimelineText::LongestDuration.show()]),
        Sense::hover(),
    );
    let mut field = ui.new_child(UiBuilder::new().max_rect(place).layout(
        egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
    ));
    field.set_clip_rect(place.intersect(ui.clip_rect()));
    let response = field.add(
        egui::DragValue::new(&mut ms)
            .range(1..=u32::MAX)
            .suffix(TimelineText::DurationSuffix.show()),
    );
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
    widgets::steady_label(ui, &fps_text(ms), &widest_fps());
}

/// The actions on the frames the timeline acts on.
fn frames(ui: &mut Ui, editor: &mut Editor, panel: &mut AnimationPanel) {
    ui.label(RichText::new(TimelineText::Frames.show()).small().weak());
    let picked = picked(editor, panel);
    let count = editor.session.doc().frames().len();
    let many = picked.len() > 1;
    if icons::button(
        ui,
        Icon::AddFrame,
        &TimelineText::AddFrame.show(),
        &TimelineText::AddFrameTip.show(),
        false,
        true,
    )
    .clicked()
    {
        add_frame(editor, panel);
    }
    let duplicate_tip = if many {
        TimelineText::DuplicatePickedFramesTip
    } else {
        TimelineText::DuplicateFrameTip
    };
    if icons::button(
        ui,
        Icon::DuplicateFrame,
        &TimelineText::DuplicateFrame.show(),
        &duplicate_tip.show(),
        false,
        true,
    )
    .clicked()
    {
        duplicate_frames(editor, panel);
    }
    let all = picked.len() == count;
    let delete_tip = if all {
        TimelineText::KeepsOneFrame
    } else if many {
        TimelineText::DeletePickedFramesTip
    } else {
        TimelineText::DeleteFrameTip
    };
    let delete = TimelineText::DeleteFrame.show();
    if icons::button(ui, Icon::Trash, &delete, &delete_tip.show(), false, !all).clicked() {
        delete_frames(editor, panel);
    }
    if icons::button(
        ui,
        Icon::MoveFrameLeft,
        &TimelineText::MoveFrameLeft.show(),
        &TimelineText::MoveLeft.show(),
        false,
        picked[0] > 0,
    )
    .clicked()
    {
        move_frames(editor, panel, false);
    }
    if icons::button(
        ui,
        Icon::MoveFrameRight,
        &TimelineText::MoveFrameRight.show(),
        &TimelineText::MoveRight.show(),
        false,
        picked[picked.len() - 1] + 1 < count,
    )
    .clicked()
    {
        move_frames(editor, panel, true);
    }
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
