//! Texts of the timeline: the bar, the grid of cels, the preview and the gestures the help lists.

use std::borrow::Cow;

use crate::{Lang, LayerProperty, Phrase, en, fr};

/// One of the curves a key offers, in the order the menu lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCurve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    Hold,
}

impl KeyCurve {
    pub const ALL: [KeyCurve; 5] = [
        Self::Linear,
        Self::EaseIn,
        Self::EaseOut,
        Self::EaseInOut,
        Self::Hold,
    ];
}

/// A text of the timeline.
#[derive(Debug, Clone, PartialEq)]
pub enum TimelineText {
    // The bar: playback, display, duration, frames.
    FirstFrame,
    PreviousFrame,
    NextFrame,
    LastFrame,
    LoopPlayback,
    OnionSkin,
    OnionSkinSettings,
    OnionBefore,
    OnionAfter,
    OnionFramesBefore,
    OnionFramesAfter,
    DurationSuffix,
    LongestDuration,
    DurationOfPicked {
        count: usize,
    },
    DurationOfFrame,
    // A frame rate: `value` shown with `decimals` digits after the point, a trailing zero dropped.
    Fps {
        value: f64,
        decimals: usize,
    },
    FpsBelowHundredth,
    /// A frame rate alone, as `Fps` writes it without its unit: under a frame number.
    Rate {
        value: f64,
        decimals: usize,
    },
    /// What follows a frame rate typed in the duration field.
    FpsSuffix,
    /// A duration in milliseconds, with its unit.
    Milliseconds {
        ms: u32,
    },
    // The actions on the frames, in the bar and in the menu of a frame number.
    Frames,
    AddFrame,
    DuplicateFrame,
    DeleteFrame,
    KeepsOneFrame,
    WhatPlay,
    WhatPause,
    WhatOnionSkinSettings,
    WhatDuplicatePicked,
    WhatDeletePicked,
    MoveFrameLeft,
    // The label that follows the pointer while frames are dragged by their numbers.
    MovingFrames {
        count: usize,
    },
    MoveFrameRight,
    // The grid of cels, the frame numbers and the layers.
    CelName {
        layer: usize,
        frame: usize,
    },
    CelDrawn,
    CelEmpty,
    // A cel of a drawing held over several frames, numbered from 1.
    CelHeld {
        from: usize,
        to: usize,
    },
    // The menu of a cel: the actions on its block. The last one is in the menu of a layer.
    SplitBlock,
    MakeUnique,
    DeleteBlock,
    ExtendBlock,
    MergeIdentical,
    LayerVisible {
        number: usize,
    },
    HideLayer,
    ShowLayer,
    LayerLocked {
        number: usize,
    },
    UnlockLayer,
    LockLayer,
    // The solo of a layer: the canvas shows it alone.
    SoloMark,
    LayerSolo {
        number: usize,
    },
    SoloLayer,
    UnsoloLayer,
    Frame {
        number: usize,
    },
    /// The tooltip of a frame number: `duration` in the unit of the settings, with it.
    FrameTip {
        number: usize,
        duration: String,
    },
    Layers,
    AddLayer,
    KeepsOneLayer,
    LayerIsLocked,
    DeleteLayer,
    MoveLayerUp,
    MoveLayerDown,
    RenameLayer,
    // Groups: the menu entries, and the triangle of a group row that shows or hides its layers.
    GroupLayer,
    Ungroup,
    GroupContent {
        number: usize,
    },
    OpenGroup,
    CloseGroup,
    // The tracks of a layer's pose, unfolded under its row, and their keys, numbered from 1.
    LayerTracks {
        number: usize,
    },
    ShowTracks,
    HideTracks,
    Track {
        layer: usize,
        property: LayerProperty,
    },
    TrackCel {
        layer: usize,
        property: LayerProperty,
        frame: usize,
    },
    Key {
        layer: usize,
        property: LayerProperty,
        frame: usize,
    },
    // The tracks of the animated settings of a layer's live effects, under those of its pose:
    // the name a track shows, then the accessible names of the track, a cel and a key.
    EffectSetting {
        effect: String,
        param: String,
    },
    EffectTrack {
        layer: usize,
        effect: String,
        param: String,
    },
    EffectTrackCel {
        layer: usize,
        effect: String,
        param: String,
        frame: usize,
    },
    EffectKey {
        layer: usize,
        effect: String,
        param: String,
        frame: usize,
    },
    // The menu of a key: its curve, then the key itself.
    Curve(KeyCurve),
    DeleteKey,
    CopyKey,
    PasteKey,
    // The preview.
    Preview,
    PixelsOneToOne,
    PixelsReduced {
        step: u32,
    },
    AnimationPreview,
    // The help: the gestures of the timeline, what happens then how.
    GestureSelectFrames,
    GestureSelectFramesHow,
    GesturePickFrames,
    GesturePickFramesHow,
    GestureRenameLayer,
    GestureRenameLayerHow,
    GestureMove,
    GestureMoveHow,
    GestureMoreActions,
    GestureMoreActionsHow,
}

impl Phrase for TimelineText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::timeline(self),
            Lang::Fr => fr::timeline(self),
        }
    }
}

crate::phrase_display!(TimelineText);
