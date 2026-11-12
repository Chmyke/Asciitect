//! ROLE: A live effect: an effect of the registry laid on a layer or a group with its settings
//! as tracks, keyed like the opacity, without touching the cells (R5b).
//! INVARIANTS: One track per declared setting, in the order of the declaration; every value
//! (constant or key) is of its setting's kind and within its bounds. A number follows the curves
//! of its keys, then lands on its step and within its bounds; any other setting, and a number
//! declared held, holds the value of its last key until the next one, so its keys are all
//! `Ease::Hold`.

use crate::GlyphId;
use crate::motion::{Ease, Key, Track};

use super::{Effect, Param, ParamValue, Settings};

/// The most live effects one layer may hold.
pub const MAX_EFFECTS: usize = 8;

/// An effect laid on a layer, with its settings over time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveEffect {
    pub effect: Effect,
    /// Off, the effect is skipped: the stack keeps it, nothing shows it.
    pub on: bool,
    /// One track per declared setting, in the order of the declaration.
    pub params: Vec<Track<ParamValue>>,
}

/// Whether `value` is of the kind `param` holds, whatever its bounds.
fn same_kind(param: &Param, value: &ParamValue) -> bool {
    matches!(
        (param, value),
        (Param::Number { .. }, ParamValue::Number(_))
            | (Param::Color { .. }, ParamValue::Color(_))
            | (Param::Glyph { .. }, ParamValue::Glyph(_))
            | (Param::Choice { .. }, ParamValue::Choice(_))
            | (Param::Toggle { .. }, ParamValue::Toggle(_))
    )
}

/// The value of `track`, a track of `param`, at `frame`.
fn value_of(param: &Param, track: &Track<ParamValue>, frame: usize) -> ParamValue {
    match *param {
        // Number: the curve of the keys (Track::value_at on the numbers), then on the step from
        // min, then within the bounds. Anything else: the value of the last key at or before
        // `frame`, the first key before it, the constant without keys.
        Param::Number {
            min,
            max,
            step,
            held,
            ..
        } => {
            let number = |value| match value {
                ParamValue::Number(n) => [f64::from(n), 0.0],
                _ => [f64::from(min), 0.0],
            };
            let [blended, _] = if held {
                // A held number takes the last key's value, with no blend.
                number(track.held(frame))
            } else {
                track.blend(frame as f64, number)
            };
            let step = step.max(1);
            let v = min as f64 + ((blended - min as f64) / step as f64).round() * step as f64;
            ParamValue::Number((v as i32).clamp(min, max))
        }
        _ => track.held(frame),
    }
}

impl LiveEffect {
    /// `effect` at its defaults, on, without keys.
    pub fn new(effect: Effect) -> Self {
        Self {
            effect,
            on: true,
            params: effect
                .decl()
                .params
                .iter()
                .map(|param| Track::new(param.default_value()))
                .collect(),
        }
    }

    /// The declaration of setting `param` and its track, when the effect declares it.
    fn setting(&self, param: usize) -> Option<(&'static Param, &Track<ParamValue>)> {
        Some((
            self.effect.decl().params.get(param)?,
            self.params.get(param)?,
        ))
    }

    /// The value of setting `param` at `frame`. A setting the effect does not declare, or whose
    /// track is missing, gives its default (`ParamValue::Toggle(false)` past the declaration).
    pub fn value_at(&self, param: usize, frame: usize) -> ParamValue {
        match self.setting(param) {
            Some((decl, track)) => value_of(decl, track, frame),
            None => self
                .effect
                .decl()
                .params
                .get(param)
                .map_or(ParamValue::Toggle(false), Param::default_value),
        }
    }

    /// The settings at `frame`, one value per declared setting, each within its declaration.
    pub fn settings_at(&self, frame: usize) -> Settings {
        let decl = self.effect.decl();
        let values: Vec<ParamValue> = (0..decl.params.len())
            .map(|param| self.value_at(param, frame))
            .collect();
        decl.fitted(&values)
    }

    /// The path a wave has run before `frame`: the sum of Speed over the frames `0..frame`, 0 for
    /// any effect but Wave. Summing the speeds (not multiplying) keeps an animated Speed from
    /// making the wave jump. It costs time proportional to `frame`: a caller that reads many
    /// frames should keep the running sums instead of calling this for each frame.
    pub fn travel(&self, frame: usize) -> i64 {
        if self.effect != Effect::Wave {
            return 0;
        }
        (0..frame)
            .map(|f| match self.value_at(super::at::wave::SPEED, f) {
                ParamValue::Number(n) => i64::from(n),
                _ => 0,
            })
            .sum()
    }

    /// Sets setting `param`: its constant for `None`, else its key at that frame (a new key of a
    /// number is linear, of anything else held; an existing key keeps its curve). The value is
    /// brought within the setting (`Param::fit`). One of the wrong kind, or a setting the effect
    /// does not declare, changes nothing and gives `false`.
    pub fn set(&mut self, param: usize, frame: Option<usize>, value: ParamValue) -> bool {
        let Some(decl) = self.effect.decl().params.get(param) else {
            return false;
        };
        let Some(track) = self.params.get_mut(param) else {
            return false;
        };
        if !same_kind(decl, &value) {
            return false;
        }
        let value = decl.fit(&value);
        match frame {
            None => track.value = value,
            Some(frame) => {
                track.set_key(frame, value);
                if decl.is_held() {
                    track.set_ease(frame, Ease::Hold);
                }
            }
        }
        true
    }

    /// Sets the key of setting `param` at `key.frame` to the key's value, brought within the
    /// setting, and its curve (held, for a setting that is held: anything but a number that
    /// blends). A key of the wrong kind changes nothing and gives `false`.
    pub fn put_key(&mut self, param: usize, key: Key<ParamValue>) -> bool {
        let held = self
            .effect
            .decl()
            .params
            .get(param)
            .is_some_and(Param::is_held);
        if !self.set(param, Some(key.frame), key.value) {
            return false;
        }
        let ease = if held { Ease::Hold } else { key.ease };
        self.params[param].set_ease(key.frame, ease)
    }

    /// The key of setting `param` at `frame`.
    pub fn key(&self, param: usize, frame: usize) -> Option<Key<ParamValue>> {
        self.params.get(param)?.key_at(frame).copied()
    }

    /// Whether setting `param` has keys.
    pub fn is_animated(&self, param: usize) -> bool {
        self.params.get(param).is_some_and(Track::animated)
    }

    /// Whether any setting has keys.
    pub fn animated(&self) -> bool {
        self.params.iter().any(Track::animated)
    }

    /// Makes the value setting `param` shows at `frame` its constant, without keys.
    pub fn freeze(&mut self, param: usize, frame: usize) {
        let shown = self.value_at(param, frame);
        if let Some(track) = self.params.get_mut(param) {
            track.value = shown;
            track.keys.clear();
        }
    }

    /// Freezes every setting at `frame`: what a document of that frame alone keeps.
    pub fn freeze_all(&mut self, frame: usize) {
        for param in 0..self.params.len() {
            self.freeze(param, frame);
        }
    }

    /// Moves or drops every key (on `None`), as `Track::shift_frames`.
    pub fn shift_frames(&mut self, remap: &impl Fn(usize) -> Option<usize>) {
        for track in &mut self.params {
            track.shift_frames(remap);
        }
    }

    /// Whether the effect may be in a document of `frames` frames: one track per declared
    /// setting, every value of its setting's kind and within its bounds, keys sorted, one per
    /// frame, before `frames`, and held for a held setting (anything but a number that blends).
    pub fn fits(&self, frames: usize) -> bool {
        let decl = self.effect.decl();
        self.params.len() == decl.params.len()
            && decl.params.iter().zip(&self.params).all(|(param, track)| {
                track.holds(frames, |value| param.fits(&value))
                    && (!param.is_held() || track.keys.iter().all(|key| key.ease == Ease::Hold))
            })
    }

    /// Every glyph a setting names, once per constant and once per key that names it.
    pub fn glyphs(&self) -> impl Iterator<Item = GlyphId> + '_ {
        self.params.iter().flat_map(|track| {
            std::iter::once(track.value)
                .chain(track.keys.iter().map(|key| key.value))
                .filter_map(|value| match value {
                    ParamValue::Glyph(glyph) => glyph,
                    _ => None,
                })
        })
    }

    /// Gives every setting (constant and keys) that names a glyph the glyph `map` makes of it.
    pub fn map_glyphs(&mut self, map: impl Fn(GlyphId) -> GlyphId) {
        for track in &mut self.params {
            let values = std::iter::once(&mut track.value)
                .chain(track.keys.iter_mut().map(|key| &mut key.value));
            for value in values {
                if let ParamValue::Glyph(Some(glyph)) = value {
                    *glyph = map(*glyph);
                }
            }
        }
    }

    /// The heap the effect holds: its tracks and their keys.
    pub(crate) fn heap_bytes(&self) -> usize {
        std::mem::size_of_val(self.params.as_slice())
            + self
                .params
                .iter()
                .map(|track| std::mem::size_of_val(track.keys.as_slice()))
                .sum::<usize>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Unit;
    use crate::{ColorId, Motion, Property, Value};
    use asciitect_text::EffectText;

    fn number_key(frame: usize, n: i32, ease: Ease) -> Key<ParamValue> {
        Key {
            frame,
            value: ParamValue::Number(n),
            ease,
        }
    }

    fn hue_keyed(ease: Ease) -> LiveEffect {
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.put_key(0, number_key(0, 0, ease)));
        assert!(hue.put_key(0, number_key(4, 180, Ease::LINEAR)));
        hue
    }

    #[test]
    fn a_number_follows_its_curve() {
        let linear = hue_keyed(Ease::LINEAR);
        assert_eq!(linear.value_at(0, 2), ParamValue::Number(90));
        assert_eq!(linear.value_at(0, 4), ParamValue::Number(180));
        let ParamValue::Number(eased) = hue_keyed(Ease::EASE_IN).value_at(0, 2) else {
            panic!("a number");
        };
        assert!(eased < 90, "{eased}");
        assert_eq!(linear.settings_at(2).get(0), Some(ParamValue::Number(90)));
    }

    #[test]
    fn a_number_stays_on_its_step_and_bounds() {
        let param = Param::Number {
            key: crate::effects::Label::Effect(EffectText::Saturation),
            min: 0,
            max: 10,
            step: 5,
            default: 0,
            unit: Unit::Plain,
            held: false,
        };
        let track = Track {
            value: ParamValue::Number(0),
            keys: vec![
                number_key(0, 0, Ease::LINEAR),
                number_key(5, 10, Ease::LINEAR),
            ],
        };
        let values: Vec<_> = (0..6).map(|f| value_of(&param, &track, f)).collect();
        // 0, 2, 4, 6, 8, 10 on the step of 5. WHY not 0 to 10 over 4 frames: 2.5 and 7.5 are
        // ties, and the linear curve gives them a hair under, so they fall either way.
        assert_eq!(
            values,
            [0, 0, 5, 5, 10, 10].map(ParamValue::Number),
            "on the step of 5"
        );
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(0, Some(3), ParamValue::Number(999)));
        assert_eq!(hue.value_at(0, 3), ParamValue::Number(180));
        assert_eq!(hue.params[0].keys[0].value, ParamValue::Number(180));
    }

    #[test]
    fn a_held_number_keeps_its_last_key() {
        let mut jitter = LiveEffect::new(Effect::Jitter);
        let seed = crate::effects::at::jitter::SEED;
        assert!(jitter.put_key(seed, number_key(0, 0, Ease::LINEAR)));
        assert!(jitter.put_key(seed, number_key(10, 10, Ease::LINEAR)));
        // Stored as hold, whatever curve was passed; a new key by `set` is hold too.
        assert!(
            jitter.params[seed]
                .keys
                .iter()
                .all(|k| k.ease == Ease::Hold)
        );
        assert!(jitter.set(seed, Some(12), ParamValue::Number(7)));
        assert_eq!(jitter.params[seed].keys[2].ease, Ease::Hold);
        assert!(jitter.fits(20));
        jitter.params[seed].keys[0].ease = Ease::LINEAR;
        assert!(!jitter.fits(20), "a held number requires hold");
        jitter.params[seed].keys[0].ease = Ease::Hold;
        assert_eq!(jitter.value_at(seed, 5), ParamValue::Number(0));
        assert_eq!(jitter.value_at(seed, 10), ParamValue::Number(10));
        // A number that is not held still follows its curve.
        let amount = crate::effects::at::jitter::AMOUNT;
        assert!(jitter.put_key(amount, number_key(0, 0, Ease::LINEAR)));
        assert!(jitter.put_key(amount, number_key(4, 4, Ease::LINEAR)));
        assert_eq!(jitter.value_at(amount, 2), ParamValue::Number(2));
    }

    #[test]
    fn a_keyed_wavelength_holds_its_last_key() {
        // WHY: an integer wavelength that followed a curve would make the lower rows jump at
        // each whole step; held, it changes only on its keys.
        let mut wave = LiveEffect::new(Effect::Wave);
        let wavelength = crate::effects::at::wave::WAVELENGTH;
        assert!(wave.put_key(wavelength, number_key(0, 12, Ease::LINEAR)));
        assert!(wave.put_key(wavelength, number_key(10, 40, Ease::LINEAR)));
        assert!(
            wave.params[wavelength]
                .keys
                .iter()
                .all(|k| k.ease == Ease::Hold)
        );
        let shown: Vec<_> = [0, 1, 5, 9, 10, 15]
            .map(|f| wave.value_at(wavelength, f))
            .to_vec();
        assert_eq!(shown, [12, 12, 12, 12, 40, 40].map(ParamValue::Number));
    }

    #[test]
    fn a_colour_and_a_glyph_hold_until_the_next_key() {
        let mut replace = LiveEffect::new(Effect::ReplaceColor);
        assert!(replace.set(0, Some(0), ParamValue::Color(ColorId(1))));
        assert!(replace.set(0, Some(5), ParamValue::Color(ColorId(3))));
        let shown: Vec<_> = (0..7).map(|f| replace.value_at(0, f)).collect();
        assert_eq!(
            shown,
            [1, 1, 1, 1, 1, 3, 3].map(|id| ParamValue::Color(ColorId(id)))
        );
        // Before the first key, the first key's value.
        let mut late = LiveEffect::new(Effect::ReplaceGlyph);
        assert!(late.set(1, Some(3), ParamValue::Glyph(Some(GlyphId(64)))));
        assert_eq!(late.value_at(1, 0), ParamValue::Glyph(Some(GlyphId(64))));
        assert_eq!(late.glyphs().collect::<Vec<_>>(), [GlyphId(64)]);
    }

    #[test]
    fn a_new_key_of_a_non_number_is_hold() {
        let mut replace = LiveEffect::new(Effect::ReplaceColor);
        assert!(replace.set(1, Some(2), ParamValue::Color(ColorId(4))));
        assert_eq!(replace.params[1].keys[0].ease, Ease::Hold);
        // Even put with a curve.
        let key = Key {
            frame: 3,
            value: ParamValue::Choice(1),
            ease: Ease::LINEAR,
        };
        assert!(replace.put_key(2, key));
        assert_eq!(replace.params[2].keys[0].ease, Ease::Hold);
        // A number keeps the linear curve of a new key.
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(0, Some(2), ParamValue::Number(10)));
        assert_eq!(hue.params[0].keys[0].ease, Ease::LINEAR);
    }

    #[test]
    fn a_key_of_the_wrong_kind_is_refused() {
        let mut replace = LiveEffect::new(Effect::ReplaceColor);
        let before = replace.clone();
        assert!(!replace.put_key(0, number_key(0, 4, Ease::LINEAR)));
        assert!(!replace.set(0, None, ParamValue::Glyph(None)));
        assert!(!replace.set(9, None, ParamValue::Color(ColorId(1))));
        assert_eq!(replace, before);
    }

    #[test]
    fn motion_shift_frames_moves_effect_keys() {
        let mut motion = Motion::default();
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(0, Some(3), ParamValue::Number(30)));
        motion.effects.push(hue);
        // Frame 1 deleted.
        motion.shift_frames(|f| match f.cmp(&1) {
            std::cmp::Ordering::Less => Some(f),
            std::cmp::Ordering::Equal => None,
            std::cmp::Ordering::Greater => Some(f - 1),
        });
        assert_eq!(motion.effects[0].params[0].keys[0].frame, 2);
    }

    #[test]
    fn motion_fits_counts_effects() {
        let mut motion = Motion {
            effects: vec![LiveEffect::new(Effect::Levels); MAX_EFFECTS],
            ..Motion::default()
        };
        assert!(motion.fits(1));
        motion.effects.push(LiveEffect::new(Effect::Hue));
        assert!(!motion.fits(1));
        motion.effects.truncate(1);
        assert!(motion.effects[0].set(0, Some(4), ParamValue::Number(10)));
        assert!(motion.fits(5) && !motion.fits(4));
        // A colour key with a curve.
        let mut replace = LiveEffect::new(Effect::ReplaceColor);
        replace.params[0].keys.push(Key {
            frame: 0,
            value: ParamValue::Color(ColorId(1)),
            ease: Ease::LINEAR,
        });
        motion.effects = vec![replace];
        assert!(!motion.fits(5));
        // A value of the wrong kind, a track short.
        let mut wrong = LiveEffect::new(Effect::Hue);
        wrong.params[0].value = ParamValue::Toggle(true);
        motion.effects = vec![wrong];
        assert!(!motion.fits(5));
        let mut short = LiveEffect::new(Effect::Hue);
        short.params.pop();
        motion.effects = vec![short];
        assert!(!motion.fits(5));
    }

    #[test]
    fn motion_with_effects_is_animated_only_with_keys() {
        let mut motion = Motion::default();
        motion.effects.push(LiveEffect::new(Effect::Hue));
        assert!(!motion.animated() && !motion.is_neutral());
        assert!(motion.effects[0].set(1, Some(0), ParamValue::Number(-20)));
        assert!(motion.animated() && !motion.pose_animated());
        assert!(motion.effects[0].is_animated(1) && !motion.effects[0].is_animated(0));
        assert!(motion.set(Property::Scale, Some(0), Value::Number(50)));
        assert!(motion.pose_animated());
    }
}
