//! ROLE: The `effect` and `param` lines that follow the motion lines of a layer in a format 7 or 8
//! project file: its stack of live effects, top first, each by its stable identifier, on or off,
//! and each setting as a constant and keys (R5b).
//! INVARIANTS: An empty stack writes no line at all, so a file without effects is the same bytes
//! as before. Each `effect` line is followed by its `param` lines, by the place of the setting in
//! the declaration, a `value` line (only when it is not the default) before the `key` lines, keys
//! on strictly increasing images; a curve is one of the five presets, always `hold` for a held
//! setting (`Param::is_held`: anything but a number that blends). Reading brings a value within
//! its setting (`Param::fit`) and reads any curve of such a setting as `hold`; a key past the
//! last image is refused by the reader of the timeline, as the keys of the motion are.

use std::fmt::Write as _;

use asciitect_core::effects::{Effect, Param, ParamValue};
use asciitect_core::{ColorId, Ease, GlyphId, Key, LiveEffect, MAX_EFFECTS, Motion};
use asciitect_text::{ErrorText, FormatKind};

use crate::motionblock::CURVES;
use crate::text::{FormatError, Lines};

/// Writes the lines of `effects`: nothing for an empty stack.
pub(crate) fn write_effects(out: &mut String, effects: &[LiveEffect]) {
    for live in effects {
        let decl = live.effect.decl();
        let _ = writeln!(out, "effect {} {}", decl.id, on_off(live.on));
        for (index, (param, track)) in decl.params.iter().zip(&live.params).enumerate() {
            if track.value != param.default_value() {
                let _ = writeln!(out, "param {index} value {}", token(track.value));
            }
            for key in &track.keys {
                // WHY: no custom curve can be made; a stray one is kept as the nearest preset,
                // and a held setting (anything but a number that blends) holds, as the reader
                // reads it.
                let ease = if param.is_held() {
                    Ease::Hold
                } else {
                    key.ease
                };
                let curve = CURVES[Ease::PRESETS
                    .iter()
                    .position(|&preset| preset == ease)
                    .unwrap_or(0)];
                let _ = writeln!(
                    out,
                    "param {index} key {} {} {curve}",
                    key.frame,
                    token(key.value)
                );
            }
        }
    }
}

/// Whether `motion` needs format 7: a stack of live effects.
pub(crate) fn needs_format_7(motion: &Motion) -> bool {
    !motion.effects.is_empty()
}

/// Whether `motion` needs format 8: a live effect that moves cells, switched on or off. An older
/// version does not know its identifier and says it needs a newer one.
pub(crate) fn needs_format_8(motion: &Motion) -> bool {
    motion.effects.iter().any(|live| live.effect.moves())
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// How a file writes a value: a number, an id, a place, `on` or `off`, `-` for no glyph.
fn token(value: ParamValue) -> String {
    match value {
        ParamValue::Number(n) => n.to_string(),
        ParamValue::Color(id) => id.0.to_string(),
        ParamValue::Glyph(Some(id)) => id.0.to_string(),
        ParamValue::Glyph(None) => "-".to_owned(),
        ParamValue::Choice(at) => at.to_string(),
        ParamValue::Toggle(on) => on_off(on).to_owned(),
    }
}

/// The value of `param` that `text` writes, brought within the setting; `None` when it is not a
/// value of its kind.
fn parse(param: &Param, text: &str) -> Option<ParamValue> {
    let value = match param {
        Param::Number { .. } => ParamValue::Number(text.parse().ok()?),
        Param::Color { .. } => ParamValue::Color(ColorId(text.parse().ok()?)),
        Param::Glyph { .. } if text == "-" => ParamValue::Glyph(None),
        Param::Glyph { .. } => ParamValue::Glyph(Some(GlyphId(text.parse().ok()?))),
        // A place past what a choice holds is brought back to its default.
        Param::Choice { .. } => {
            ParamValue::Choice(u8::try_from(text.parse::<u32>().ok()?).unwrap_or(u8::MAX))
        }
        Param::Toggle { .. } => match text {
            "on" => ParamValue::Toggle(true),
            "off" => ParamValue::Toggle(false),
            _ => return None,
        },
    };
    Some(param.fit(&value))
}

/// Whether the next line is an `effect` or `param` line.
pub(crate) fn is_effect_line(lines: &Lines) -> bool {
    lines
        .peek_line()
        .is_some_and(|line| matches!(line.split_whitespace().next(), Some("effect" | "param")))
}

/// The lines of one layer's stack being read.
#[derive(Default)]
pub(crate) struct EffectsRead {
    pub effects: Vec<LiveEffect>,
    /// Each key's image and line, to check against the number of images.
    pub furthest: Vec<(usize, usize)>,
    /// The setting of the last `param` line, and whether it was a key, with that key's image.
    last: Option<(usize, Option<usize>)>,
}

impl EffectsRead {
    /// Reads the `effect` or `param` line that comes next.
    pub(crate) fn line(&mut self, lines: &mut Lines) -> Result<(), FormatError> {
        let line = lines.next_line()?;
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.first() == Some(&"effect") {
            return self.effect(lines, line, &tokens);
        }
        let bad = || {
            lines.error(ErrorText::FileEffectParam {
                text: line.to_owned(),
            })
        };
        let Some(live) = self.effects.last_mut() else {
            return Err(bad());
        };
        let decl = live.effect.decl();
        let index: usize = tokens
            .get(1)
            .and_then(|t| t.parse().ok())
            .filter(|&index| index < decl.params.len())
            .ok_or_else(bad)?;
        let param = &decl.params[index];
        // `param <index> value <value>`, or `param <index> key <image> <value> <curve>`.
        let key = match tokens.get(2..) {
            Some(["value", value]) => {
                if self.last.is_some_and(|(last, _)| last >= index) {
                    return Err(lines.error(ErrorText::FileEffectOrder));
                }
                live.params[index].value = parse(param, value).ok_or_else(bad)?;
                None
            }
            Some(["key", frame, value, curve]) => {
                let frame: usize = lines.number(frame)?;
                let ease = CURVES
                    .iter()
                    .position(|c| c == curve)
                    .map(|i| Ease::PRESETS[i])
                    .ok_or_else(|| {
                        lines.error(ErrorText::FileMotionCurve {
                            text: (*curve).to_owned(),
                        })
                    })?;
                let ordered = match self.last {
                    Some((last, Some(before))) if last == index => frame > before,
                    Some((last, _)) => last <= index,
                    None => true,
                };
                if !ordered {
                    return Err(lines.error(ErrorText::FileEffectOrder));
                }
                let value = parse(param, value).ok_or_else(bad)?;
                let ease = if param.is_held() { Ease::Hold } else { ease };
                live.params[index].keys.push(Key { frame, value, ease });
                self.furthest.push((frame, lines.position()));
                Some(frame)
            }
            _ => return Err(bad()),
        };
        self.last = Some((index, key));
        Ok(())
    }

    /// Reads `effect <id> <on|off>`, already split into `tokens`.
    fn effect(&mut self, lines: &Lines, line: &str, tokens: &[&str]) -> Result<(), FormatError> {
        let bad = || {
            lines.error(ErrorText::FileEffectLine {
                text: line.to_owned(),
            })
        };
        let [_, id, on] = tokens else {
            return Err(bad());
        };
        let on = match *on {
            "on" => true,
            "off" => false,
            _ => return Err(bad()),
        };
        // WHY: an identifier this version does not know comes from a newer one.
        let effect = Effect::from_id(id).ok_or_else(|| {
            lines.error(ErrorText::FileNeedsNewer {
                kind: FormatKind::Project,
                version: 8,
            })
        })?;
        if self.effects.len() >= MAX_EFFECTS {
            return Err(lines.error(ErrorText::EffectLimit { max: MAX_EFFECTS }));
        }
        let mut live = LiveEffect::new(effect);
        live.on = on;
        self.effects.push(live);
        self.last = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Vec<LiveEffect>, FormatError> {
        let index = crate::text::LineIndex::new(text);
        let mut lines = Lines::at(text, &index, 0);
        let mut read = EffectsRead::default();
        while is_effect_line(&lines) {
            read.line(&mut lines)?;
        }
        Ok(read.effects)
    }

    #[test]
    fn a_stack_reads_back_as_written() {
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(1, None, ParamValue::Number(-30)));
        assert!(hue.put_key(
            0,
            Key {
                frame: 2,
                value: ParamValue::Number(90),
                ease: Ease::EASE_OUT,
            }
        ));
        let mut glyph = LiveEffect::new(Effect::ReplaceGlyph);
        glyph.on = false;
        assert!(glyph.set(0, None, ParamValue::Glyph(Some(GlyphId(35)))));
        assert!(glyph.set(1, Some(0), ParamValue::Glyph(None)));
        assert!(glyph.set(1, Some(4), ParamValue::Glyph(Some(GlyphId(64)))));
        let stack = vec![hue, glyph];
        let mut text = String::new();
        write_effects(&mut text, &stack);
        assert_eq!(
            text,
            "effect hue on\nparam 0 key 2 90 ease-out\nparam 1 value -30\n\
             effect replace-glyph off\nparam 0 value 35\nparam 1 key 0 - hold\n\
             param 1 key 4 64 hold\n"
        );
        assert_eq!(read(&text).unwrap(), stack);
        let mut empty = String::new();
        write_effects(&mut empty, &[]);
        assert!(empty.is_empty());
    }

    #[test]
    fn a_held_number_is_written_and_read_as_hold() {
        let mut jitter = LiveEffect::new(Effect::Jitter);
        let seed = asciitect_core::effects::at::jitter::SEED;
        for (frame, n) in [(0, 3), (5, 9)] {
            let key = Key {
                frame,
                value: ParamValue::Number(n),
                ease: Ease::LINEAR,
            };
            assert!(jitter.put_key(seed, key));
        }
        let stack = vec![jitter];
        let mut text = String::new();
        write_effects(&mut text, &stack);
        assert!(
            text.contains(
                "param 3 key 0 3 hold
param 3 key 5 9 hold
"
            ),
            "{text}"
        );
        assert_eq!(read(&text).unwrap(), stack);
        // A hand-written curve on it reads as hold.
        let by_hand = "effect jitter on
param 3 key 0 3 linear
";
        let read_back = read(by_hand).unwrap();
        assert_eq!(read_back[0].params[seed].keys[0].ease, Ease::Hold);
        assert!(read_back[0].fits(1));
        // A number that blends keeps its curve.
        let by_hand = "effect jitter on
param 1 key 0 3 linear
";
        assert_eq!(
            read(by_hand).unwrap()[0].params[1].keys[0].ease,
            Ease::LINEAR
        );
    }

    #[test]
    fn values_out_of_bounds_are_brought_within_and_curves_held() {
        let text = "effect hue on\nparam 0 value 900\nparam 3 value 9\n\
                    effect replace-color on\nparam 0 key 1 4 linear\n";
        let stack = read(text).unwrap();
        assert_eq!(stack[0].value_at(0, 0), ParamValue::Number(180));
        assert_eq!(stack[0].value_at(3, 0), ParamValue::Choice(2));
        assert_eq!(stack[1].params[0].keys[0].ease, Ease::Hold);
        assert!(stack.iter().all(|live| live.fits(2)));
    }

    #[test]
    fn a_damaged_line_is_refused_on_its_line() {
        for (text, line, says) in [
            ("effect hue maybe\n", 1, "is not `effect"),
            ("effect hue\n", 1, "is not `effect"),
            ("effect sparkle on\n", 1, "newer version"),
            ("param 0 value 3\n", 1, "not a setting"),
            ("effect hue on\nparam 4 value 3\n", 2, "not a setting"),
            ("effect hue on\nparam 0 value x\n", 2, "not a setting"),
            (
                "effect hue on\nparam 0 key 1 2 wobbly\n",
                2,
                "unknown curve",
            ),
            ("effect toggle on\n", 1, "newer version"),
            (
                "effect hue on\nparam 0 key 3 1 linear\nparam 0 key 3 2 linear\n",
                3,
                "order",
            ),
            (
                "effect hue on\nparam 1 value 3\nparam 0 value 3\n",
                3,
                "order",
            ),
        ] {
            let error = read(text).unwrap_err();
            assert_eq!(error.line, line, "{text}: {error}");
            assert!(error.message.to_string().contains(says), "{text}: {error}");
        }
        let nine = "effect levels on\n".repeat(MAX_EFFECTS + 1);
        assert_eq!(read(&nine).unwrap_err().line, MAX_EFFECTS + 1);
    }
}
