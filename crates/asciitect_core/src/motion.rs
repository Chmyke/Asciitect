//! ROLE: the animatable transform of a layer: five keyed tracks (position, anchor, scale,
//! rotation, opacity), the preset easing curves between their keys, and the stack of live
//! effects, whose settings are keyed the same way. No I/O, no UI.
//!
//! WHY integers everywhere: a `Layer` stays `Eq` and a file writes byte for byte; a curve is in
//! thousandths, a scale in percent, a rotation in degrees, a position in whole cells.

use std::ops::RangeInclusive;

use crate::effects::{LiveEffect, MAX_EFFECTS};

/// Percent; 100 leaves the layer at its size.
pub const SCALE: RangeInclusive<i32> = 1..=1600;
/// Degrees, clockwise; several turns are allowed.
pub const ROTATION: RangeInclusive<i32> = -36_000..=36_000;
/// Cells, for a position or an anchor.
pub const CELLS: RangeInclusive<i32> = -4096..=4096;
/// Percent; 100 shows the layer whole, 0 not at all.
pub const OPACITY: RangeInclusive<i32> = 0..=100;

/// A cubic Bezier easing curve through (0, 0) and (1, 1), its two control points in thousandths,
/// as in CSS `cubic-bezier`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bezier {
    pub x1: i16,
    pub y1: i16,
    pub x2: i16,
    pub y2: i16,
}

impl Bezier {
    /// One coordinate of the curve at parameter `t`, from the control values `a` and `b`.
    fn coord(a: f64, b: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    }

    /// The slope of `coord` at `t`.
    fn slope(a: f64, b: f64, t: f64) -> f64 {
        let u = 1.0 - t;
        3.0 * u * u * a + 6.0 * u * t * (b - a) + 3.0 * t * t * (1.0 - b)
    }

    /// The eased progress for a linear progress `x` in 0..=1: solves `x(t) = x`, then gives `y(t)`.
    pub fn y_at(self, x: f64) -> f64 {
        let (x1, x2) = (f64::from(self.x1) / 1000.0, f64::from(self.x2) / 1000.0);
        let (y1, y2) = (f64::from(self.y1) / 1000.0, f64::from(self.y2) / 1000.0);
        let x = x.clamp(0.0, 1.0);
        if x == 0.0 || x == 1.0 {
            return x;
        }
        let mut t = x;
        for _ in 0..8 {
            let err = Self::coord(x1, x2, t) - x;
            if err.abs() < 1e-9 {
                return Self::coord(y1, y2, t);
            }
            let slope = Self::slope(x1, x2, t);
            if slope.abs() < 1e-6 {
                break;
            }
            t = (t - err / slope).clamp(0.0, 1.0);
        }
        if (Self::coord(x1, x2, t) - x).abs() >= 1e-9 {
            // WHY: Newton can stall on a flat slope; bisection always converges on a monotonic x(t).
            let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
            for _ in 0..60 {
                t = (lo + hi) / 2.0;
                if Self::coord(x1, x2, t) < x {
                    lo = t;
                } else {
                    hi = t;
                }
            }
        }
        Self::coord(y1, y2, t)
    }
}

/// How a key hands over to the next one on its track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    /// Keeps the key's value until the next key, then jumps.
    Hold,
    Curve(Bezier),
}

impl Ease {
    pub const LINEAR: Ease = Ease::Curve(Bezier {
        x1: 0,
        y1: 0,
        x2: 1000,
        y2: 1000,
    });
    pub const EASE_IN: Ease = Ease::Curve(Bezier {
        x1: 420,
        y1: 0,
        x2: 1000,
        y2: 1000,
    });
    pub const EASE_OUT: Ease = Ease::Curve(Bezier {
        x1: 0,
        y1: 0,
        x2: 580,
        y2: 1000,
    });
    pub const EASE_IN_OUT: Ease = Ease::Curve(Bezier {
        x1: 420,
        y1: 0,
        x2: 580,
        y2: 1000,
    });
    /// The curves a key offers: Linear, Ease in, Ease out, Ease in-out, Hold.
    pub const PRESETS: [Ease; 5] = [
        Self::LINEAR,
        Self::EASE_IN,
        Self::EASE_OUT,
        Self::EASE_IN_OUT,
        Self::Hold,
    ];

    /// The share of the way from this key's value to the next one's at linear progress `t`.
    pub fn progress(self, t: f64) -> f64 {
        match self {
            Self::Hold => {
                if t >= 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Self::Curve(b) => b.y_at(t),
        }
    }
}

/// One keyed value; its curve governs the segment that follows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Key<T> {
    pub frame: usize,
    pub value: T,
    pub ease: Ease,
}

/// A value that blends channel by channel. Two channels cover a point; a number uses the first.
pub trait Channels: Copy {
    fn channels(self) -> [f64; 2];
    /// The value nearest `channels`, rounded to whole units.
    fn rounded(channels: [f64; 2]) -> Self;
    fn to_value(self) -> Value;
    /// `None` when `value` is not of this kind.
    fn from_value(value: Value) -> Option<Self>;
}

/// Rounds half away from zero, as the pose does, saturating at the ends of `i32`.
fn round(x: f64) -> i32 {
    x.round() as i32
}

impl Channels for i32 {
    fn channels(self) -> [f64; 2] {
        [f64::from(self), 0.0]
    }

    fn rounded(channels: [f64; 2]) -> Self {
        round(channels[0])
    }

    fn to_value(self) -> Value {
        Value::Number(self)
    }

    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Number(n) => Some(n),
            Value::Point(_) => None,
        }
    }
}

/// A position or an anchor, in cells.
pub type CellPoint = (i32, i32);

impl Channels for CellPoint {
    fn channels(self) -> [f64; 2] {
        [f64::from(self.0), f64::from(self.1)]
    }

    fn rounded(channels: [f64; 2]) -> Self {
        (round(channels[0]), round(channels[1]))
    }

    fn to_value(self) -> Value {
        Value::Point(self)
    }

    fn from_value(value: Value) -> Option<Self> {
        match value {
            Value::Point(p) => Some(p),
            Value::Number(_) => None,
        }
    }
}

/// A property's value over time: a base value, or keys (sorted, one per frame) that replace it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Track<T> {
    /// The value while there are no keys.
    pub value: T,
    pub keys: Vec<Key<T>>,
}

impl<T: Copy> Track<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            keys: Vec::new(),
        }
    }

    /// Whether the value changes over time, that is, the track has keys.
    pub fn animated(&self) -> bool {
        !self.keys.is_empty()
    }

    pub fn key_at(&self, frame: usize) -> Option<&Key<T>> {
        self.keys
            .binary_search_by_key(&frame, |k| k.frame)
            .ok()
            .map(|i| &self.keys[i])
    }

    /// The value at a (possibly fractional) frame, each value read as `channels` gives it: held
    /// before the first key and after the last, along the curves between.
    pub(crate) fn blend(&self, frame: f64, channels: impl Fn(T) -> [f64; 2]) -> [f64; 2] {
        let (Some(first), Some(last)) = (self.keys.first(), self.keys.last()) else {
            return channels(self.value);
        };
        if frame <= first.frame as f64 {
            return channels(first.value);
        }
        if frame >= last.frame as f64 {
            return channels(last.value);
        }
        let next = self.keys.partition_point(|k| (k.frame as f64) <= frame);
        let (a, b) = (&self.keys[next - 1], &self.keys[next]);
        let t = (frame - a.frame as f64) / (b.frame - a.frame) as f64;
        let p = a.ease.progress(t);
        let (va, vb) = (channels(a.value), channels(b.value));
        [va[0] + (vb[0] - va[0]) * p, va[1] + (vb[1] - va[1]) * p]
    }

    /// The value at `frame` without blending: that of the last key at or before it, that of the
    /// first key before the first, the track's own value without keys.
    pub fn held(&self, frame: usize) -> T {
        let next = self.keys.partition_point(|k| k.frame <= frame);
        match next.checked_sub(1) {
            Some(at) => self.keys[at].value,
            None => self.keys.first().map_or(self.value, |first| first.value),
        }
    }

    /// Sets the key at `frame`, keeping its curve if it had one (Linear for a new key).
    pub fn set_key(&mut self, frame: usize, value: T) {
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => self.keys[i].value = value,
            Err(i) => self.keys.insert(
                i,
                Key {
                    frame,
                    value,
                    ease: Ease::LINEAR,
                },
            ),
        }
    }

    /// Moves every key to `remap(frame)` or drops it on `None`. When two keys land on one frame
    /// the earlier one is kept.
    ///
    /// A track that loses every key keeps the value of its first one, as `remove_key` does.
    pub fn shift_frames(&mut self, remap: &impl Fn(usize) -> Option<usize>) {
        let mut moved: Vec<Key<T>> = self
            .keys
            .iter()
            .filter_map(|k| remap(k.frame).map(|frame| Key { frame, ..*k }))
            .collect();
        moved.sort_by_key(|k| k.frame);
        moved.dedup_by_key(|k| k.frame);
        if moved.is_empty()
            && let Some(first) = self.keys.first()
        {
            self.value = first.value;
        }
        self.keys = moved;
    }

    /// Removes the key at `frame`. The last key leaves its value as the track's value: removing
    /// it moves nothing.
    pub fn remove_key(&mut self, frame: usize) -> Option<Key<T>> {
        let i = self.keys.binary_search_by_key(&frame, |k| k.frame).ok()?;
        let key = self.keys.remove(i);
        if self.keys.is_empty() {
            self.value = key.value;
        }
        Some(key)
    }

    /// Sets the curve of the key at `frame`; false when there is none.
    pub fn set_ease(&mut self, frame: usize, ease: Ease) -> bool {
        match self.keys.binary_search_by_key(&frame, |k| k.frame) {
            Ok(i) => {
                self.keys[i].ease = ease;
                true
            }
            Err(_) => false,
        }
    }

    /// Moves the key at `from` toward `to`, stopping next to the key it would reach: two keys
    /// never share a frame and never pass each other. Returns where it lands, `None` when there
    /// is no key at `from`.
    pub fn move_key(&mut self, from: usize, to: usize) -> Option<usize> {
        let i = self.keys.binary_search_by_key(&from, |k| k.frame).ok()?;
        let low = i
            .checked_sub(1)
            .map_or(0, |before| self.keys[before].frame + 1);
        let high = self
            .keys
            .get(i + 1)
            .map_or(usize::MAX, |after| after.frame - 1);
        let at = to.clamp(low, high);
        self.keys[i].frame = at;
        Some(at)
    }

    /// Whether the keys are sorted, one per frame, all before `frames`, and every value passes
    /// `fits`.
    pub(crate) fn holds(&self, frames: usize, fits: impl Fn(T) -> bool) -> bool {
        fits(self.value)
            && self
                .keys
                .windows(2)
                .all(|pair| pair[0].frame < pair[1].frame)
            && self.keys.last().is_none_or(|last| last.frame < frames)
            && self.keys.iter().all(|k| fits(k.value))
    }
}

impl<T: Channels> Track<T> {
    /// The value at a (possibly fractional) frame: held before the first key and after the last.
    pub fn value_at(&self, frame: f64) -> [f64; 2] {
        self.blend(frame, T::channels)
    }

    /// The value shown at `frame`, rounded to whole units.
    pub fn shown(&self, frame: usize) -> T {
        T::rounded(self.value_at(frame as f64))
    }

    /// Makes the value shown at `frame` the track's value and drops every key.
    pub fn freeze(&mut self, frame: usize) {
        self.value = self.shown(frame);
        self.keys.clear();
    }
}

impl<T: Channels> Key<T> {
    fn to_value(self) -> Key<Value> {
        Key {
            frame: self.frame,
            value: self.value.to_value(),
            ease: self.ease,
        }
    }
}

/// Binds `$t` to the track of property `$p`, reached through `$m` (`&self` or `&mut self`), and
/// evaluates `$body`: once per kind of track, so the body may use the track's own type.
macro_rules! on_track {
    ([$($m:tt)+] $p:expr, |$t:ident| $body:expr) => {
        match $p {
            Property::Position => {
                let $t = $($m)+.position;
                $body
            }
            Property::Anchor => {
                let $t = $($m)+.anchor;
                $body
            }
            Property::Scale => {
                let $t = $($m)+.scale;
                $body
            }
            Property::Rotation => {
                let $t = $($m)+.rotation;
                $body
            }
            Property::Opacity => {
                let $t = $($m)+.opacity;
                $body
            }
        }
    };
}

/// The five animatable properties of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Property {
    Position,
    Anchor,
    Scale,
    Rotation,
    Opacity,
}

impl Property {
    pub const ALL: [Property; 5] = [
        Self::Position,
        Self::Anchor,
        Self::Scale,
        Self::Rotation,
        Self::Opacity,
    ];
}

/// A property's value at the generic boundary: a point or a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Point(CellPoint),
    Number(i32),
}

/// The transform of a layer over time. The neutral motion leaves the layer as drawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Motion {
    /// Offset of the layer, in cells.
    pub position: Track<CellPoint>,
    /// The pivot of scale and rotation, in cells from the canvas center.
    pub anchor: Track<CellPoint>,
    /// Percent.
    pub scale: Track<i32>,
    /// Degrees, clockwise.
    pub rotation: Track<i32>,
    /// Percent.
    pub opacity: Track<i32>,
    /// The live effects of the layer, applied from the first to the last (R5b). They ride in the
    /// motion so that frame edits shift their keys, validation checks them, and an edit of them
    /// is one `TimelineEdit::Motion`, which `LayerProperties` cannot undo.
    pub effects: Vec<LiveEffect>,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            position: Track::new((0, 0)),
            anchor: Track::new((0, 0)),
            scale: Track::new(100),
            rotation: Track::new(0),
            opacity: Track::new(100),
            effects: Vec::new(),
        }
    }
}

/// `v` within the bounds of `p`; `None` when `v` is not the kind `p` holds.
fn bounded(p: Property, v: Value) -> Option<Value> {
    match (p, v) {
        (Property::Position | Property::Anchor, Value::Point(v)) => {
            Some(Value::Point(clamp_point(v)))
        }
        (Property::Scale, Value::Number(v)) => {
            Some(Value::Number(v.clamp(*SCALE.start(), *SCALE.end())))
        }
        (Property::Rotation, Value::Number(v)) => {
            Some(Value::Number(v.clamp(*ROTATION.start(), *ROTATION.end())))
        }
        (Property::Opacity, Value::Number(v)) => {
            Some(Value::Number(v.clamp(*OPACITY.start(), *OPACITY.end())))
        }
        _ => None,
    }
}

fn clamp_point((x, y): CellPoint) -> CellPoint {
    (
        x.clamp(*CELLS.start(), *CELLS.end()),
        y.clamp(*CELLS.start(), *CELLS.end()),
    )
}

impl Motion {
    /// Whether the motion changes nothing: no keys and every base value at its default.
    pub fn is_neutral(&self) -> bool {
        *self == Self::default()
    }

    /// A property at a (possibly fractional) frame. A number fills only the first element.
    pub fn value_at(&self, p: Property, frame: f64) -> [f64; 2] {
        match p {
            Property::Position => self.position.value_at(frame),
            Property::Anchor => self.anchor.value_at(frame),
            Property::Scale => self.scale.value_at(frame),
            Property::Rotation => self.rotation.value_at(frame),
            Property::Opacity => self.opacity.value_at(frame),
        }
    }

    /// A property's base value (what it is while it has no keys).
    pub fn get(&self, p: Property) -> Value {
        match p {
            Property::Position => Value::Point(self.position.value),
            Property::Anchor => Value::Point(self.anchor.value),
            Property::Scale => Value::Number(self.scale.value),
            Property::Rotation => Value::Number(self.rotation.value),
            Property::Opacity => Value::Number(self.opacity.value),
        }
    }

    /// Sets a property, clamped to its bounds: its base value for `None`, else the key at that
    /// frame. Returns false and changes nothing when `v` is not the kind the property holds.
    pub fn set(&mut self, p: Property, frame: Option<usize>, v: Value) -> bool {
        match (p, v) {
            (Property::Position, Value::Point(v)) => {
                set_track(&mut self.position, frame, clamp_point(v));
            }
            (Property::Anchor, Value::Point(v)) => {
                set_track(&mut self.anchor, frame, clamp_point(v));
            }
            (Property::Scale, Value::Number(v)) => {
                set_track(
                    &mut self.scale,
                    frame,
                    v.clamp(*SCALE.start(), *SCALE.end()),
                );
            }
            (Property::Rotation, Value::Number(v)) => {
                let (lo, hi) = (*ROTATION.start(), *ROTATION.end());
                set_track(&mut self.rotation, frame, v.clamp(lo, hi));
            }
            (Property::Opacity, Value::Number(v)) => {
                let (lo, hi) = (*OPACITY.start(), *OPACITY.end());
                set_track(&mut self.opacity, frame, v.clamp(lo, hi));
            }
            _ => return false,
        }
        true
    }

    /// Moves or drops every key (on `None`) when frames are inserted, deleted or reordered.
    pub fn shift_frames(&mut self, remap: impl Fn(usize) -> Option<usize>) {
        self.position.shift_frames(&remap);
        self.anchor.shift_frames(&remap);
        self.scale.shift_frames(&remap);
        self.rotation.shift_frames(&remap);
        self.opacity.shift_frames(&remap);
        for effect in &mut self.effects {
            effect.shift_frames(&remap);
        }
    }

    /// Whether any property, or any setting of an effect, has keys.
    pub fn animated(&self) -> bool {
        self.pose_animated() || self.effects.iter().any(LiveEffect::animated)
    }

    /// Whether any of the five properties has keys: whether the layer moves, turns or fades
    /// from frame to frame, whatever its effects do.
    pub fn pose_animated(&self) -> bool {
        Property::ALL.into_iter().any(|p| self.is_animated(p))
    }

    /// Whether property `p` has keys.
    pub fn is_animated(&self, p: Property) -> bool {
        on_track!([&self] p, |t| t.animated())
    }

    /// The value property `p` shows at `frame`, rounded to whole units.
    pub fn shown(&self, p: Property, frame: usize) -> Value {
        on_track!([&self] p, |t| t.shown(frame).to_value())
    }

    /// The key of property `p` at `frame`.
    pub fn key(&self, p: Property, frame: usize) -> Option<Key<Value>> {
        on_track!([&self] p, |t| t.key_at(frame).map(|k| k.to_value()))
    }

    /// Removes the key of property `p` at `frame`; the last key leaves its value as the
    /// property's value.
    pub fn remove_key(&mut self, p: Property, frame: usize) -> Option<Key<Value>> {
        on_track!([&mut self] p, |t| t.remove_key(frame).map(Key::to_value))
    }

    /// Sets the curve of the key of `p` at `frame`; false when there is none.
    pub fn set_ease(&mut self, p: Property, frame: usize, ease: Ease) -> bool {
        on_track!([&mut self] p, |t| t.set_ease(frame, ease))
    }

    /// Makes the value `p` shows at `frame` its constant value, without keys.
    pub fn freeze(&mut self, p: Property, frame: usize) {
        on_track!([&mut self] p, |t| t.freeze(frame))
    }

    /// Moves the key of `p` at `from` toward `to`, stopping next to the key it would reach;
    /// returns where it lands.
    pub fn move_key(&mut self, p: Property, from: usize, to: usize) -> Option<usize> {
        on_track!([&mut self] p, |t| t.move_key(from, to))
    }

    /// Sets the key of `p` at `key.frame` to the key's value, clamped, and curve. Returns false
    /// and changes nothing when the value is not the kind `p` holds.
    pub fn put_key(&mut self, p: Property, key: Key<Value>) -> bool {
        self.set(p, Some(key.frame), key.value) && self.set_ease(p, key.frame, key.ease)
    }

    /// Whether every track keeps its keys sorted, one per frame and before `frames`, and every
    /// value within its bounds: what an edit may put in a document of `frames` frames.
    pub fn fits(&self, frames: usize) -> bool {
        let pose = Property::ALL.into_iter().all(|p| {
            on_track!([&self] p, |t| t.holds(frames, |v| {
                let v = v.to_value();
                bounded(p, v) == Some(v)
            }))
        });
        pose && self.effects.len() <= MAX_EFFECTS
            && self.effects.iter().all(|effect| effect.fits(frames))
    }
}

fn set_track<T: Channels>(track: &mut Track<T>, frame: Option<usize>, v: T) {
    match frame {
        None => track.value = v,
        Some(f) => track.set_key(f, v),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-3
    }

    fn key(frame: usize, value: i32, ease: Ease) -> Key<i32> {
        Key { frame, value, ease }
    }

    fn two_keys(ease: Ease) -> Track<i32> {
        Track {
            value: 7,
            keys: vec![key(10, 0, ease), key(20, 100, Ease::LINEAR)],
        }
    }

    #[test]
    fn each_preset_at_zero_half_and_one() {
        let halves = [0.5, 0.3153, 0.6847, 0.5, 0.0];
        for (ease, half) in Ease::PRESETS.iter().zip(halves) {
            assert_eq!(ease.progress(0.0), 0.0);
            assert_eq!(ease.progress(1.0), 1.0);
            assert!(
                close(ease.progress(0.5), half),
                "{ease:?} at half: {}",
                ease.progress(0.5)
            );
        }
    }

    #[test]
    fn a_track_holds_before_the_first_key_and_after_the_last() {
        let t = two_keys(Ease::LINEAR);
        assert_eq!(t.value_at(0.0)[0], 0.0);
        assert_eq!(t.value_at(30.0)[0], 100.0);
        assert!(close(t.value_at(15.0)[0], 50.0));
    }

    #[test]
    fn a_track_without_keys_is_its_value() {
        let t = Track::new((3, -4));
        assert!(!t.animated());
        assert_eq!(t.value_at(12.5), [3.0, -4.0]);
    }

    #[test]
    fn hold_keeps_the_value_until_the_next_key() {
        let t = two_keys(Ease::Hold);
        assert_eq!(t.value_at(19.0)[0], 0.0);
        assert_eq!(t.value_at(20.0)[0], 100.0);
    }

    #[test]
    fn shift_frames_drops_and_moves_keys() {
        let mut m = Motion::default();
        for f in [2, 5, 9] {
            assert!(m.set(Property::Scale, Some(f), Value::Number(f as i32 * 10)));
        }
        m.shift_frames(|f| match f {
            2 => Some(3),
            5 => None,
            f => Some(f + 1),
        });
        let frames: Vec<_> = m.scale.keys.iter().map(|k| (k.frame, k.value)).collect();
        assert_eq!(frames, [(3, 20), (10, 90)]);
        assert!(m.scale.key_at(10).is_some() && m.scale.key_at(9).is_none());
    }

    #[test]
    fn neutral_motion_is_default() {
        let m = Motion::default();
        assert!(m.is_neutral());
        assert_eq!(m.get(Property::Position), Value::Point((0, 0)));
        assert_eq!(m.get(Property::Scale), Value::Number(100));
        let mut moved = m.clone();
        moved.set(Property::Rotation, None, Value::Number(90));
        assert!(!moved.is_neutral());
    }

    #[test]
    fn set_clamps_to_bounds_and_refuses_the_wrong_kind() {
        let mut m = Motion::default();
        m.set(Property::Scale, None, Value::Number(5000));
        m.set(Property::Position, Some(4), Value::Point((9999, -9999)));
        assert_eq!(m.get(Property::Scale), Value::Number(1600));
        assert_eq!(m.position.key_at(4).unwrap().value, (4096, -4096));
        assert!(!m.set(Property::Scale, None, Value::Point((1, 1))));
    }

    #[test]
    fn opacity_is_a_fifth_track_full_by_default_and_held_to_a_percent() {
        let mut m = Motion::default();
        assert_eq!(m.get(Property::Opacity), Value::Number(100));
        assert!(Property::ALL.contains(&Property::Opacity));
        m.set(Property::Opacity, None, Value::Number(-20));
        assert_eq!(m.get(Property::Opacity), Value::Number(0));
        assert!(!m.is_neutral());
        m.set(Property::Opacity, Some(4), Value::Number(250));
        assert_eq!(m.opacity.key_at(4).unwrap().value, 100);
        assert!(m.is_animated(Property::Opacity) && m.fits(5) && !m.fits(4));
        assert_eq!(m.shown(Property::Opacity, 0), Value::Number(100));
        assert!(!m.set(Property::Opacity, None, Value::Point((1, 1))));
    }
}
