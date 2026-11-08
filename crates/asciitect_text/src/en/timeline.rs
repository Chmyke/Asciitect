//! English texts of the timeline.

use std::borrow::Cow;

use crate::TimelineText;
use crate::en::layer::property;
use crate::keys::KeyCurve;

pub(crate) fn timeline(t: &TimelineText) -> Cow<'static, str> {
    use TimelineText as T;
    match t {
        T::FirstFrame => "First frame".into(),
        T::PreviousFrame => "Previous frame".into(),
        T::NextFrame => "Next frame".into(),
        T::LastFrame => "Last frame".into(),
        T::LoopPlayback => "Loop playback".into(),
        T::OnionSkin => "Onion skin".into(),
        T::OnionSkinTip => "Onion skin: the frames around this one, in color".into(),
        T::OnionSkinSettings => "Onion skin settings".into(),
        T::OnionSkinSettingsTip => "How many frames the onion skin shows".into(),
        T::OnionBefore => "Before".into(),
        T::OnionAfter => "After".into(),
        T::OnionFramesBefore => "Onion frames before".into(),
        T::OnionFramesAfter => "Onion frames after".into(),
        T::DurationSuffix => " ms".into(),
        T::LongestDuration => "99999 ms".into(),
        T::DurationOfPicked { count } => {
            format!("Duration of each of the {count} picked frames").into()
        }
        T::MovingFrames { count: 1 } => "Moving 1 frame".into(),
        T::MovingFrames { count } => format!("Moving {count} frames").into(),
        T::DurationOfFrame => "Duration of the frame".into(),
        T::Fps { value, decimals } => format!("{} fps", rate(*value, *decimals)).into(),
        T::FpsBelowHundredth => "< 0.01 fps".into(),
        T::Frames => "Frames".into(),
        T::AddFrame => "Add frame".into(),
        T::AddFrameTip => "Add an empty frame after this one".into(),
        T::DuplicateFrame => "Duplicate frame".into(),
        T::DuplicatePickedFramesTip => "Duplicate the picked frames".into(),
        T::DuplicateFrameTip => "Duplicate the frame".into(),
        T::DeleteFrame => "Delete frame".into(),
        T::KeepsOneFrame => "A drawing keeps at least one frame".into(),
        T::DeletePickedFramesTip => "Delete the picked frames".into(),
        T::DeleteFrameTip => "Delete the frame".into(),
        T::MoveFrameLeft => "Move frame left".into(),
        T::MoveLeft => "Move left".into(),
        T::MoveFrameRight => "Move frame right".into(),
        T::MoveRight => "Move right".into(),
        T::CelName { layer, frame } => format!("Layer {layer}, frame {frame}").into(),
        T::CelDrawn => "drawn".into(),
        T::CelEmpty => "empty".into(),
        T::CelHeld { from, to } => format!("held from frame {from} to {to}").into(),
        T::SplitBlock => "Split here".into(),
        T::MakeUnique => "Make unique".into(),
        T::DeleteBlock => "Delete block".into(),
        T::ExtendBlock => "Extend".into(),
        T::MergeIdentical => "Merge identical frames".into(),
        T::LayerVisible { number } => format!("Layer {number} visible").into(),
        T::HideLayer => "Hide the layer".into(),
        T::ShowLayer => "Show the layer".into(),
        T::LayerLocked { number } => format!("Layer {number} locked").into(),
        T::UnlockLayer => "Unlock the layer".into(),
        T::LockLayer => "Lock the layer: drawing leaves it alone".into(),
        T::SoloMark => "S".into(),
        T::LayerSolo { number } => format!("Layer {number} solo").into(),
        T::SoloLayer => "Show only this layer on the canvas".into(),
        T::UnsoloLayer => "Show every layer on the canvas again".into(),
        T::Frame { number } => format!("Frame {number}").into(),
        T::FrameTip { number, ms } => format!("Frame {number} · {ms} ms").into(),
        T::Layers => "Layers".into(),
        T::AddLayer => "Add layer".into(),
        T::AddLayerTip => "Add a layer above".into(),
        T::KeepsOneLayer => "A drawing keeps at least one layer".into(),
        T::LayerIsLocked => "Layer is locked".into(),
        T::DeleteLayerTip => "Delete the layer".into(),
        T::DeleteLayer => "Delete layer".into(),
        T::MoveLayerUp => "Move layer up".into(),
        T::MoveLayerUpTip => "Move the layer up".into(),
        T::MoveLayerDown => "Move layer down".into(),
        T::MoveLayerDownTip => "Move the layer down".into(),
        T::RenameLayer => "Rename layer".into(),
        T::GroupLayer => "Group layer".into(),
        T::Ungroup => "Ungroup".into(),
        T::GroupContent { number } => format!("Layer {number} content").into(),
        T::OpenGroup => "Show the layers of the group".into(),
        T::CloseGroup => "Hide the layers of the group".into(),
        T::LayerTracks { number } => format!("Layer {number} tracks").into(),
        T::ShowTracks => "Show the tracks: position, anchor, scale, rotation, opacity".into(),
        T::HideTracks => "Hide the tracks".into(),
        T::Track { layer, property: p } => format!("Layer {layer}, {}", property(*p)).into(),
        T::TrackCel {
            layer,
            property: p,
            frame,
        } => format!("Layer {layer}, {}, frame {frame}", property(*p)).into(),
        T::Key {
            layer,
            property: p,
            frame,
        } => format!("Layer {layer}, {} key, frame {frame}", property(*p)).into(),
        T::EffectSetting { effect, param } => format!("{effect}: {param}").into(),
        T::EffectTrack {
            layer,
            effect,
            param,
        } => format!("Layer {layer}, {effect}: {param}").into(),
        T::EffectTrackCel {
            layer,
            effect,
            param,
            frame,
        } => format!("Layer {layer}, {effect}: {param}, frame {frame}").into(),
        T::EffectKey {
            layer,
            effect,
            param,
            frame,
        } => format!("Layer {layer}, {effect}: {param} key, frame {frame}").into(),
        T::Curve(curve) => match curve {
            KeyCurve::Linear => "Linear",
            KeyCurve::EaseIn => "Ease in",
            KeyCurve::EaseOut => "Ease out",
            KeyCurve::EaseInOut => "Ease in-out",
            KeyCurve::Hold => "Hold",
        }
        .into(),
        T::DeleteKey => "Delete key".into(),
        T::CopyKey => "Copy key".into(),
        T::PasteKey => "Paste key".into(),
        T::Preview => "Preview".into(),
        T::PixelsOneToOne => "1:1 pixels · scroll to inspect".into(),
        T::PixelsReduced { step } => format!("1:{step} pixels · scroll to inspect").into(),
        T::AnimationPreview => "Animation preview".into(),
        T::GestureSelectFrames => "Select frames in a row".into(),
        T::GestureSelectFramesHow => "Shift + click a frame number".into(),
        T::GesturePickFrames => "Select frames apart".into(),
        T::GesturePickFramesHow => "Ctrl + click frame numbers".into(),
        T::GestureRenameLayer => "Rename a layer".into(),
        T::GestureRenameLayerHow => "Double-click its name".into(),
        T::GestureMove => "Move a frame or a layer".into(),
        T::GestureMoveHow => "Drag it".into(),
        T::GestureMoreActions => "More actions".into(),
        T::GestureMoreActionsHow => "Right-click a frame number or a layer name".into(),
    }
}

/// `value` with `decimals` digits after the point and no useless zero: 12.50 is "12.5", 10.0 "10".
fn rate(value: f64, decimals: usize) -> String {
    let text = format!("{value:.decimals$}");
    if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    }
}
