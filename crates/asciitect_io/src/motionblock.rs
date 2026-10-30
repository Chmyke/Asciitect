//! ROLE: The `value` and `key` lines that follow the `layer` line of a layer in a format 5 or 6
//! project file: what its position, anchor, scale, rotation and (format 6) opacity are, and where
//! they are keyed.
//! INVARIANTS: A neutral motion writes no line at all, so a file without animation is the same
//! bytes as before; lines come by property (position, anchor, scale, rotation, opacity), a `value` line
//! before the `key` lines of its property, keys on strictly increasing images; a curve is one of
//! the five presets, as no other curve exists yet; a key past the last image is refused by the
//! reader of the timeline, which knows the number of images only after the layers.

use std::fmt::Write as _;

use asciitect_core::{CELLS, CellPoint, Channels, Ease, Motion, OPACITY, ROTATION, SCALE, Track};
use asciitect_text::ErrorText;

use crate::text::{FormatError, Lines};

const PROPERTIES: [&str; 5] = ["position", "anchor", "scale", "rotation", "opacity"];
/// The index in `PROPERTIES` of the first property that only format 6 has.
const FORMAT_6_PROPERTY: usize = 4;
pub(crate) const CURVES: [&str; 5] = ["linear", "ease-in", "ease-out", "ease-in-out", "hold"];

/// A track as a file writes and reads its values: one integer, or a point of two.
trait Field: Channels + PartialEq + Sized {
    fn write(self, out: &mut String);
    /// The value in `tokens`, if they are exactly its integers and each is in bounds.
    fn parse(tokens: &[&str], bounds: &Bounds) -> Option<Self>;
    const COUNT: usize;
}

/// The range a track's integers are held to.
struct Bounds(std::ops::RangeInclusive<i32>);

impl Field for i32 {
    const COUNT: usize = 1;
    fn write(self, out: &mut String) {
        let _ = write!(out, "{self}");
    }
    fn parse(tokens: &[&str], bounds: &Bounds) -> Option<Self> {
        let n: i32 = tokens.first()?.parse().ok()?;
        bounds.0.contains(&n).then_some(n)
    }
}

impl Field for CellPoint {
    const COUNT: usize = 2;
    fn write(self, out: &mut String) {
        let _ = write!(out, "{} {}", self.0, self.1);
    }
    fn parse(tokens: &[&str], bounds: &Bounds) -> Option<Self> {
        let x: i32 = tokens.first()?.parse().ok()?;
        let y: i32 = tokens.get(1)?.parse().ok()?;
        (bounds.0.contains(&x) && bounds.0.contains(&y)).then_some((x, y))
    }
}

/// Writes the lines of `motion`: nothing for a neutral one.
pub(crate) fn write_motion(out: &mut String, motion: &Motion) {
    let neutral = Motion::default();
    write_track(out, PROPERTIES[0], &motion.position, &neutral.position);
    write_track(out, PROPERTIES[1], &motion.anchor, &neutral.anchor);
    write_track(out, PROPERTIES[2], &motion.scale, &neutral.scale);
    write_track(out, PROPERTIES[3], &motion.rotation, &neutral.rotation);
    write_track(out, PROPERTIES[4], &motion.opacity, &neutral.opacity);
}

/// Whether `motion` needs format 6: an opacity that is not full or is keyed.
pub(crate) fn needs_format_6(motion: &Motion) -> bool {
    motion.opacity != Motion::default().opacity
}

fn write_track<T: Field>(out: &mut String, name: &str, track: &Track<T>, neutral: &Track<T>) {
    // WHY: the value is written whenever it is not the default, even under keys, which hide it:
    // the file then reads back as the exact document, not as an equivalent one.
    if track.value != neutral.value {
        let _ = write!(out, "value {name} ");
        track.value.write(out);
        out.push('\n');
    }
    for key in &track.keys {
        let _ = write!(out, "key {name} {} ", key.frame);
        key.value.write(out);
        // WHY: no custom curve can be made yet; a stray one is kept as the nearest preset
        // rather than failing a save.
        let curve = CURVES[Ease::PRESETS
            .iter()
            .position(|&preset| preset == key.ease)
            .unwrap_or(0)];
        let _ = writeln!(out, " {curve}");
    }
}

/// The lines of one layer being read: the motion so far, and where the order of lines stands.
#[derive(Default)]
pub(crate) struct MotionRead {
    pub motion: Motion,
    /// The property of the last line, from 0, and what it had: 1 a value, 2 keys.
    last: (usize, u8),
    /// The image of the last key read, to keep the keys of a property in increasing order.
    last_frame: usize,
    /// The key with the furthest image read and its line, to check against the number of images.
    pub furthest: Option<(usize, usize)>,
}

/// Whether the next line starts a motion line.
pub(crate) fn is_motion_line(lines: &Lines) -> bool {
    lines
        .peek_line()
        .is_some_and(|line| matches!(line.split_whitespace().next(), Some("value" | "key")))
}

impl MotionRead {
    /// Reads the `value` or `key` line that comes next into the motion, in a file of `format`.
    pub(crate) fn line(&mut self, lines: &mut Lines, format: u32) -> Result<(), FormatError> {
        let line = lines.next_line()?;
        let mut tokens = line.split_whitespace();
        let keyword = tokens.next().unwrap_or("");
        let is_key = keyword == "key";
        let name = tokens.next().unwrap_or("");
        // WHY: a format 5 file never has an opacity line; reading one there would accept what
        // the software that wrote format 5 refused.
        let property = PROPERTIES
            .iter()
            .position(|&p| p == name)
            .filter(|&p| format >= 6 || p < FORMAT_6_PROPERTY)
            .ok_or_else(|| {
                lines.error(ErrorText::FileMotionProperty {
                    text: name.to_owned(),
                })
            })?;
        let rest: Vec<&str> = tokens.collect();
        let point = property < 2;
        let width = if point { 2 } else { 1 };
        let expected = width + if is_key { 2 } else { 0 };
        if rest.len() != expected {
            return Err(lines.error(ErrorText::FileValueCount {
                keyword: keyword.to_owned(),
                count: expected + 1,
            }));
        }
        // The order: by property, a value first, then keys.
        let stage = if is_key { 2 } else { 1 };
        if property < self.last.0 || (property == self.last.0 && !is_key && self.last.1 != 0) {
            return Err(lines.error(ErrorText::FileMotionOrder));
        }
        // `value <property> <value>`, or `key <property> <image> <value> <curve>`.
        let at = usize::from(is_key);
        let tokens = &rest[at..at + width];
        let bad_value = || {
            lines.error(ErrorText::FileMotionValue {
                text: tokens.join(" "),
            })
        };
        let (frame, ease) = if is_key {
            let frame: usize = lines.number(rest[0])?;
            let curve = rest[1 + width];
            let ease = CURVES
                .iter()
                .position(|&c| c == curve)
                .map(|i| Ease::PRESETS[i])
                .ok_or_else(|| {
                    lines.error(ErrorText::FileMotionCurve {
                        text: curve.to_owned(),
                    })
                })?;
            if self.last == (property, 2) && frame <= self.last_frame {
                return Err(lines.error(ErrorText::FileMotionOrder));
            }
            (Some(frame), ease)
        } else {
            (None, Ease::LINEAR)
        };
        match property {
            0 => put(
                &mut self.motion.position,
                tokens,
                &Bounds(CELLS),
                frame,
                ease,
            ),
            1 => put(&mut self.motion.anchor, tokens, &Bounds(CELLS), frame, ease),
            2 => put(&mut self.motion.scale, tokens, &Bounds(SCALE), frame, ease),
            4 => put(
                &mut self.motion.opacity,
                tokens,
                &Bounds(OPACITY),
                frame,
                ease,
            ),
            _ => put(
                &mut self.motion.rotation,
                tokens,
                &Bounds(ROTATION),
                frame,
                ease,
            ),
        }
        .ok_or_else(bad_value)?;
        self.last = (property, stage);
        if let Some(frame) = frame {
            self.last_frame = frame;
            if self.furthest.is_none_or(|(furthest, _)| frame > furthest) {
                self.furthest = Some((frame, lines.position()));
            }
        }
        Ok(())
    }
}

/// Sets a track's value, or adds a key to it. `None` if the tokens are not a value in bounds.
fn put<T: Field>(
    track: &mut Track<T>,
    tokens: &[&str],
    bounds: &Bounds,
    frame: Option<usize>,
    ease: Ease,
) -> Option<()> {
    debug_assert_eq!(tokens.len(), T::COUNT);
    let value = T::parse(tokens, bounds)?;
    match frame {
        None => track.value = value,
        Some(frame) => track.keys.push(asciitect_core::Key { frame, value, ease }),
    }
    Some(())
}
