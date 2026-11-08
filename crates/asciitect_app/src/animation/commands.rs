//! The actions of the timeline that a key asks for as well as a button: one place says when
//! each can be done and does it, so a key never does what its greyed button would refuse.
use super::AnimationPanel;
use super::grid::{self, LayerAction};
use super::transport::{self, picked};
use crate::editor::Editor;
use crate::shortcuts::Action;

/// Whether `action`, a timeline action, can be done now; `None` for another action.
pub fn can(editor: &Editor, panel: &AnimationPanel, action: Action) -> Option<bool> {
    let session = &editor.session;
    let count = session.doc().frames().len();
    let picked = picked(editor, panel);
    let layers = session.doc().layers().len();
    let layer = session.layer();
    let locked = session.doc().locked_in(layer);
    let subtree = session.doc().subtree(layer);
    Some(match action {
        // One frame has nothing to play, and playing it would freeze the canvas for good.
        Action::PlayPause => count > 1,
        // The ends stop the steps: a key never wraps round to the other end.
        Action::PreviousFrame => session.frame() > 0,
        Action::NextFrame => session.frame() + 1 < count,
        Action::FirstFrame
        | Action::LastFrame
        | Action::LoopPlayback
        | Action::OnionSkin
        | Action::NewFrame
        | Action::DuplicateFrame
        | Action::NewLayer => true,
        Action::DeleteFrame => picked.len() < count,
        Action::MoveFrameLeft => picked.first().is_some_and(|first| *first > 0),
        Action::MoveFrameRight => picked.last().is_some_and(|last| last + 1 < count),
        Action::DeleteLayer => subtree.len() < layers && !locked,
        Action::MoveLayerUp => !locked && subtree.end < layers,
        Action::MoveLayerDown => !locked && subtree.start > 0,
        _ => return None,
    })
}

/// Does `action`, a timeline action, if it can be done now; `now` is the time of the frame,
/// where playback starts. Returns whether `action` is a timeline action at all.
pub fn act(editor: &mut Editor, panel: &mut AnimationPanel, action: Action, now: f64) -> bool {
    let Some(possible) = can(editor, panel, action) else {
        return false;
    };
    if !possible {
        return true;
    }
    let count = editor.session.doc().frames().len();
    let current = editor.session.frame();
    match action {
        Action::PlayPause => transport::toggle_play(editor, panel, now),
        Action::FirstFrame => transport::go_to(editor, panel, 0),
        Action::PreviousFrame => transport::go_to(editor, panel, current.saturating_sub(1)),
        Action::NextFrame => transport::go_to(editor, panel, (current + 1).min(count - 1)),
        Action::LastFrame => transport::go_to(editor, panel, count - 1),
        Action::LoopPlayback => panel.looping = !panel.looping,
        Action::OnionSkin => transport::toggle_onion(panel),
        Action::NewFrame => transport::add_frame(editor, panel),
        Action::DuplicateFrame => transport::duplicate_frames(editor, panel),
        Action::DeleteFrame => transport::delete_frames(editor, panel),
        Action::MoveFrameLeft => transport::move_frames(editor, panel, false),
        Action::MoveFrameRight => transport::move_frames(editor, panel, true),
        Action::NewLayer => grid::layer_action(editor, panel, LayerAction::Add),
        Action::DeleteLayer => grid::layer_action(editor, panel, LayerAction::Delete),
        Action::MoveLayerUp => grid::layer_action(editor, panel, LayerAction::Up),
        Action::MoveLayerDown => grid::layer_action(editor, panel, LayerAction::Down),
        _ => {}
    }
    true
}
