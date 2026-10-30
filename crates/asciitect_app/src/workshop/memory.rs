//! ROLE: What the workshop remembers from one opening to the next, and in the preferences from
//! one launch to the next: its settings (the seed among them), the locks of the dice, the count
//! of colours From image gives back, the glyph choices and the Density ramp; and its lines of
//! the preferences file, the `convert-*` keys.
//! INVARIANTS: Never anything of a drawing: the rules name colours of one picture and are not
//! kept, and the glyphs are kept by their character, so that the choices survive a change of
//! font (a glyph without a character is not kept). A value that cannot be read keeps its
//! default, and the defaults are those of the command line (`Recipe::default()`).

use asciitect_convert::{ColourSource, GlyphChoices, Locks, Method, Recipe, Settings};
use asciitect_core::{Font, GlyphId};

use super::Tuning;

/// The count of colours From image starts at: that of the default settings.
pub fn default_count() -> u8 {
    match Settings::default().colours {
        ColourSource::FromImage(count) => count,
        ColourSource::Drawing => 16,
    }
}

/// What the person left the workshop with last time: where it starts.
#[derive(Clone, Debug, PartialEq)]
pub struct Remembered {
    pub settings: Settings,
    pub locks: Locks,
    /// The count of colours From image draws, kept while the drawing's palette is used.
    pub count: u8,
    /// The characters of the banned glyphs.
    pub banned: Vec<char>,
    /// The characters of the favourite glyphs.
    pub favourite: Vec<char>,
    /// The characters of the Density ramp; `None` for every glyph of the font.
    pub ramp: Option<Vec<char>>,
}

impl Default for Remembered {
    fn default() -> Self {
        Self {
            settings: Settings::default(),
            locks: Locks::default(),
            count: default_count(),
            banned: Vec::new(),
            favourite: Vec::new(),
            ramp: None,
        }
    }
}

impl Remembered {
    /// What `tuning` leaves to remember, its glyphs named by their characters in `font`.
    pub fn of(tuning: &Tuning, font: &Font) -> Self {
        let glyphs = &tuning.recipe.glyphs;
        Self {
            settings: tuning.recipe.settings,
            locks: tuning.locks,
            count: tuning.count,
            banned: chars(font, glyphs.banned()),
            favourite: chars(font, glyphs.favourites()),
            ramp: tuning
                .recipe
                .ramp
                .as_ref()
                .map(|ramp| chars(font, ramp.iter().copied())),
        }
    }

    /// The tuning to start from on `font`, its glyphs found by their characters; a character
    /// the font lacks is let go. Blocks, when the font has no block glyph (`has_blocks`), is
    /// Shape: the method would draw nothing.
    pub fn tuning(&self, font: &Font, has_blocks: bool) -> Tuning {
        let mut settings = self.settings.clamped();
        if settings.method == Method::Blocks && !has_blocks {
            settings.method = Method::Shape;
        }
        let mut glyphs = GlyphChoices::default();
        for id in ids(font, &self.banned) {
            glyphs.ban(id);
        }
        for id in ids(font, &self.favourite) {
            glyphs.favour(id);
        }
        Tuning {
            recipe: Recipe {
                settings,
                glyphs,
                rules: Vec::new(),
                // A ramp the font has none of is no ramp: every glyph again.
                ramp: self
                    .ramp
                    .as_deref()
                    .map(|ramp| ids(font, ramp))
                    .filter(|ramp| !ramp.is_empty()),
            },
            locks: self.locks,
            count: self.count.clamp(2, 64),
            frame: 0,
        }
    }

    /// Its lines of the preferences file, `key value` each.
    pub fn write(&self, out: &mut String) {
        let s = &self.settings;
        let mut line = |key: &str, value: String| out.push_str(&format!("convert-{key} {value}\n")); // text-ok
        line("method", method_name(s.method).to_owned()); // text-ok
        line("edge-threshold", s.edge_threshold.to_string()); // text-ok
        line("brightness", s.brightness.to_string()); // text-ok
        line("contrast", s.contrast.to_string()); // text-ok
        line("gamma", s.gamma.to_string()); // text-ok
        line("sharpen", s.sharpen.to_string()); // text-ok
        line("texture", s.texture.to_string()); // text-ok
        let (colours, count) = match s.colours {
            ColourSource::Drawing => ("drawing", self.count), // text-ok
            ColourSource::FromImage(count) => ("image", count), // text-ok
        };
        line("colours", colours.to_owned()); // text-ok
        line("count", count.to_string()); // text-ok
        line("dither", s.dither.to_string()); // text-ok
        line("variants", s.variants.to_string()); // text-ok
        line("seed", s.seed.to_string()); // text-ok
        let locks = &self.locks;
        for (key, locked) in [
            ("lock-method", locks.method),   // text-ok
            ("lock-image", locks.image),     // text-ok
            ("lock-colours", locks.colours), // text-ok
            ("lock-dither", locks.dither),   // text-ok
        ] {
            line(key, if locked { "1" } else { "0" }.to_owned());
        }
        // An empty list is the default: no line.
        for (key, list) in [
            ("banned", Some(&self.banned)),       // text-ok
            ("favourite", Some(&self.favourite)), // text-ok
            ("ramp", self.ramp.as_ref()),         // text-ok
        ] {
            if let Some(list) = list.filter(|list| !list.is_empty()) {
                line(key, code_points(list));
            }
        }
    }

    /// Takes in the line `key value` of the preferences file, if `key` is one of its own and
    /// `value` can be read; anything else changes nothing.
    pub fn read(&mut self, key: &str, value: &str) {
        // text-ok: every key of the file starts so
        let Some(key) = key.strip_prefix("convert-") else {
            return;
        };
        let s = &mut self.settings;
        match key {
            "method" => keep(&mut s.method, method_of(value)), // text-ok
            "edge-threshold" => keep(&mut s.edge_threshold, within(value, 0, 100)), // text-ok
            "brightness" => keep(&mut s.brightness, within(value, -100, 100)), // text-ok
            "contrast" => keep(&mut s.contrast, within(value, -100, 100)), // text-ok
            "gamma" => keep(&mut s.gamma, within(value, 2, 50)), // text-ok
            "sharpen" => keep(&mut s.sharpen, within(value, 0, 100)), // text-ok
            "texture" => keep(&mut s.texture, within(value, 0, 100)), // text-ok
            // text-ok
            "colours" => match value {
                "drawing" => s.colours = ColourSource::Drawing, // text-ok
                "image" => s.colours = ColourSource::FromImage(self.count), // text-ok
                _ => {}
            },
            // text-ok
            "count" => {
                if let Some(count) = within(value, 2, 64) {
                    self.count = count;
                    if let ColourSource::FromImage(_) = s.colours {
                        s.colours = ColourSource::FromImage(count);
                    }
                }
            }
            "dither" => keep(&mut s.dither, within(value, 0, 100)), // text-ok
            "variants" => keep(&mut s.variants, within(value, 0, 100)), // text-ok
            "seed" => keep(&mut s.seed, value.parse().ok()),        // text-ok
            "lock-method" => keep(&mut self.locks.method, flag_of(value)), // text-ok
            "lock-image" => keep(&mut self.locks.image, flag_of(value)), // text-ok
            "lock-colours" => keep(&mut self.locks.colours, flag_of(value)), // text-ok
            "lock-dither" => keep(&mut self.locks.dither, flag_of(value)), // text-ok
            "banned" => keep(&mut self.banned, chars_of(value)),    // text-ok
            "favourite" => keep(&mut self.favourite, chars_of(value)), // text-ok
            // text-ok
            "ramp" => {
                if let Some(ramp) = chars_of(value) {
                    self.ramp = Some(ramp);
                }
            }
            _ => {}
        }
    }
}

/// The characters of `glyphs` in `font`, in their order; a glyph without one is left out.
fn chars(font: &Font, glyphs: impl Iterator<Item = GlyphId>) -> Vec<char> {
    glyphs
        .filter_map(|id| font.get(id).and_then(|glyph| glyph.ch()))
        .collect()
}

/// The glyphs of `font` drawing `chars`, in their order; a character it lacks is left out.
fn ids(font: &Font, chars: &[char]) -> Vec<GlyphId> {
    chars.iter().filter_map(|&ch| font.by_char(ch)).collect()
}

/// `chars` as their code points in hexadecimal, separated by spaces.
///
/// WHY: a character may be a space, which a line of the file would lose at its end.
pub(crate) fn code_points(chars: &[char]) -> String {
    chars
        .iter()
        .map(|&ch| format!("{:x}", u32::from(ch)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The characters of a list of code points; `None` when one of them is no character.
pub(crate) fn chars_of(value: &str) -> Option<Vec<char>> {
    value
        .split(' ')
        .map(|point| char::from_u32(u32::from_str_radix(point, 16).ok()?))
        .collect()
}

fn method_name(method: Method) -> &'static str {
    match method {
        Method::Shape => "shape",     // text-ok
        Method::Density => "density", // text-ok
        Method::Edges => "edges",     // text-ok
        Method::Blocks => "blocks",   // text-ok
    }
}

fn method_of(value: &str) -> Option<Method> {
    match value {
        "shape" => Some(Method::Shape),     // text-ok
        "density" => Some(Method::Density), // text-ok
        "edges" => Some(Method::Edges),     // text-ok
        "blocks" => Some(Method::Blocks),   // text-ok
        _ => None,
    }
}

/// A whole number from `low` to `high`, both included.
fn within<T: TryFrom<i64>>(value: &str, low: i64, high: i64) -> Option<T> {
    let number: i64 = value.parse().ok()?;
    if (low..=high).contains(&number) {
        T::try_from(number).ok()
    } else {
        None
    }
}

fn flag_of(value: &str) -> Option<bool> {
    match value {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// Stores `value` when it was readable.
fn keep<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glyphs_are_remembered_by_character_and_found_again_on_another_font() {
        let builtin = asciitect_io::default_font();
        let mut other = Font::new(8, 16).unwrap();
        for ch in ['B', 'x', 'A'] {
            other.push(Some(ch), vec![false; 128]).unwrap();
        }
        let id = |font: &Font, ch| font.by_char(ch).unwrap();
        let mut tuning = Remembered::default().tuning(&builtin, true);
        tuning.recipe.glyphs.ban(id(&builtin, 'A'));
        tuning.recipe.glyphs.favour(id(&builtin, 'B'));
        tuning.recipe.ramp = Some(vec![id(&builtin, 'x'), id(&builtin, 'Z')]);
        let remembered = Remembered::of(&tuning, &builtin);
        assert_eq!(remembered.banned, ['A']);
        assert_eq!(remembered.favourite, ['B']);
        assert_eq!(remembered.ramp, Some(vec!['x', 'Z']));
        let back = remembered.tuning(&other, true);
        assert!(back.recipe.glyphs.is_banned(id(&other, 'A')));
        assert!(back.recipe.glyphs.is_favourite(id(&other, 'B')));
        assert_eq!(
            back.recipe.ramp,
            Some(vec![id(&other, 'x')]),
            "a character the font lacks is let go"
        );
    }

    #[test]
    fn a_ramp_the_font_has_none_of_is_every_glyph_again() {
        let mut font = Font::new(8, 16).unwrap();
        font.push(Some('x'), vec![false; 128]).unwrap();
        let remembered = Remembered {
            ramp: Some(vec!['#', '@']),
            ..Remembered::default()
        };
        assert_eq!(remembered.tuning(&font, true).recipe.ramp, None);
    }

    #[test]
    fn nothing_remembered_is_the_command_line_and_blocks_needs_block_glyphs() {
        let font = asciitect_io::default_font();
        let tuning = Remembered::default().tuning(&font, true);
        assert_eq!(tuning.recipe, Recipe::default());
        assert_eq!(tuning.locks, Locks::default());
        let blocks = Remembered {
            settings: Settings {
                method: Method::Blocks,
                ..Settings::default()
            },
            ..Remembered::default()
        };
        assert_eq!(
            blocks.tuning(&font, true).recipe.settings.method,
            Method::Blocks
        );
        assert_eq!(
            blocks.tuning(&font, false).recipe.settings.method,
            Method::Shape
        );
    }
}
