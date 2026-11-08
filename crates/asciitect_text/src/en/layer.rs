//! English texts of the layer's pose.

use std::borrow::Cow;

use crate::LayerText;
use crate::keys::LayerProperty;

/// The name of a property, as its row and its track show it.
pub(crate) fn property(p: LayerProperty) -> &'static str {
    match p {
        LayerProperty::Position => "Position",
        LayerProperty::Anchor => "Anchor",
        LayerProperty::Scale => "Scale",
        LayerProperty::Rotation => "Rotation",
        LayerProperty::Opacity => "Opacity",
    }
}

pub(crate) fn layer(t: &LayerText) -> Cow<'static, str> {
    use LayerText as L;
    Cow::Borrowed(match t {
        L::DefaultLayer { n } => return Cow::Owned(format!("Layer {n}")),
        L::DefaultGroup { n } => return Cow::Owned(format!("Group {n}")),
        L::Current { name } => return Cow::Owned(name.clone()),
        L::CurrentNamed { name } => return Cow::Owned(format!("Settings of {name}")),
        L::Animate(p) => return Cow::Owned(format!("Animate {}", property(*p))),
        L::Freeze(p) => {
            return Cow::Owned(format!("Stop animating {} (animated)", property(*p)));
        }
        L::FreezeKeyed(p) => {
            return Cow::Owned(format!(
                "Stop animating {} (key at this frame)",
                property(*p)
            ));
        }
        L::AxisField { property: p, y } => {
            return Cow::Owned(format!("{} {}", property(*p), if *y { "Y" } else { "X" }));
        }
        L::Property(p) => property(*p),
        L::Section => "Layer",
        L::WhatSection => "the place, the size, the turn and the opacity of the layer",
        L::WhatAnimate => "lets the value change from frame to frame",
        L::WhatFreeze => "keeps one value for every frame",
        L::AxisX => "X",
        L::AxisY => "Y",
        L::PercentSuffix => " %",
        L::DegreesSuffix => "°",
        L::ToolMoveLayer => "Move layer",
        L::GestureMove => "Move the layer",
        L::GestureMoveHow => "Drag with Move layer",
        L::GestureRotate => "Turn the layer",
        L::GestureRotateHow => "Shift + drag with Move layer",
        L::GestureScale => "Scale the layer",
        L::GestureScaleHow => "Ctrl + drag with Move layer",
    })
}
