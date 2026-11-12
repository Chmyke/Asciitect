//! ROLE: The registry of the effects: what each declares (a stable identifier, its name, its
//! settings with their bounds and defaults) and what it does to a cell. The interface builds its
//! fields from the declarations alone; the filters write the result into the drawing, and the
//! live effects of R5b will apply the same functions when rendering.
//! INVARIANTS: An effect is a pure function of a cell, its settings and its context. It never
//! makes a colour: every colour it writes is an entry of the palette (the nearest in OKLab to the
//! one it computed), and a colour equally near to the one the cell had keeps it. An empty cell
//! stays empty and an absent channel (no glyph, no background) stays absent. Settings that do not
//! fit their declaration change nothing. Identifiers are stable: R5b writes them into files.

use asciitect_text::{EffectText, Lang, Phrase, ToolText, WorkshopText};

mod chain;
mod live;
mod moving;
mod stack;
mod trails;

pub use chain::Chain;
#[cfg(any(test, feature = "testing"))]
pub use chain::chain_builds;
pub use live::{LiveEffect, MAX_EFFECTS};
pub use moving::{moved, stays};
#[cfg(any(test, feature = "testing"))]
pub use stack::shown_builds;
pub use stack::{MAX_ONION_SPAN, MotionCache, shown, shown_cached};
pub use trails::trailed;

use crate::nearest::{Nearest, from_oklch, oklch};
use crate::oklab::{distance, pow};
use crate::{Cell, ColorId, Font, GlyphId, Palette, Rgb};

/// The name of an effect or of a setting: a key of whichever domain already holds the phrase.
#[derive(Debug, Clone, PartialEq)]
pub enum Label {
    Effect(EffectText),
    Tool(ToolText),
    Workshop(WorkshopText),
}

impl Phrase for Label {
    fn in_lang(&self, lang: Lang) -> std::borrow::Cow<'static, str> {
        match self {
            Self::Effect(text) => text.in_lang(lang),
            Self::Tool(text) => text.in_lang(lang),
            Self::Workshop(text) => text.in_lang(lang),
        }
    }
}

asciitect_text::phrase_display!(Label);

/// How a number setting reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// A plain count.
    Plain,
    /// Degrees of a turn.
    Degrees,
    /// Whole percents (50 is 50 %).
    Percent,
    /// Hundredths, shown as a decimal number (100 is 1.00).
    Hundredths,
}

/// One setting of an effect, as the interface shows it.
#[derive(Debug, Clone, PartialEq)]
pub enum Param {
    /// A whole number from `min` to `max`, by `step`.
    Number {
        key: Label,
        min: i32,
        max: i32,
        step: i32,
        default: i32,
        unit: Unit,
        /// Whether the value between two keys is the last key's (a count of frames, a seed),
        /// not a blend of the two: it has no curve.
        held: bool,
    },
    /// A colour of the palette; the first one until chosen.
    Color { key: Label },
    /// A glyph of the drawing's font; none until chosen, and an effect with a glyph unchosen
    /// leaves the cells alone.
    Glyph { key: Label },
    /// One of `options`, by its place.
    Choice {
        key: Label,
        options: &'static [Label],
        default: u8,
    },
    /// On or off.
    Toggle { key: Label, default: bool },
}

impl Param {
    /// The name of the setting.
    pub fn key(&self) -> &Label {
        match self {
            Self::Number { key, .. }
            | Self::Color { key }
            | Self::Glyph { key }
            | Self::Choice { key, .. }
            | Self::Toggle { key, .. } => key,
        }
    }

    /// Whether the value between two keys is the last key's: every setting but a number, and a
    /// number declared `held`. Such a key has no curve.
    pub fn is_held(&self) -> bool {
        !matches!(self, Self::Number { held: false, .. })
    }

    /// The value of the setting until the person changes it.
    pub fn default_value(&self) -> ParamValue {
        match *self {
            Self::Number { default, .. } => ParamValue::Number(default),
            Self::Color { .. } => ParamValue::Color(ColorId(0)),
            Self::Glyph { .. } => ParamValue::Glyph(None),
            Self::Choice { default, .. } => ParamValue::Choice(default),
            Self::Toggle { default, .. } => ParamValue::Toggle(default),
        }
    }

    /// Whether `value` is of this setting's kind and within its bounds. A colour or a glyph is
    /// checked against the drawing by the effect, not here.
    pub fn fits(&self, value: &ParamValue) -> bool {
        match (self, value) {
            (Self::Number { min, max, .. }, ParamValue::Number(n)) => (*min..=*max).contains(n),
            (Self::Choice { options, .. }, ParamValue::Choice(at)) => {
                usize::from(*at) < options.len()
            }
            (Self::Color { .. }, ParamValue::Color(_))
            | (Self::Glyph { .. }, ParamValue::Glyph(_))
            | (Self::Toggle { .. }, ParamValue::Toggle(_)) => true,
            _ => false,
        }
    }

    /// `value` brought within this setting: a number held to its bounds, anything else that does
    /// not fit replaced by the default.
    pub fn fit(&self, value: &ParamValue) -> ParamValue {
        match (self, value) {
            (Self::Number { min, max, .. }, ParamValue::Number(n)) => {
                ParamValue::Number((*n).clamp(*min, *max))
            }
            _ if self.fits(value) => *value,
            _ => self.default_value(),
        }
    }
}

/// The value of one setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamValue {
    Number(i32),
    Color(ColorId),
    Glyph(Option<GlyphId>),
    Choice(u8),
    Toggle(bool),
}

/// The values of the settings of an effect, in the order it declares them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    effect: Effect,
    values: Vec<ParamValue>,
}

impl Settings {
    /// The effect these are the settings of.
    pub fn effect(&self) -> Effect {
        self.effect
    }

    /// The values, in the order of the declaration.
    pub fn values(&self) -> &[ParamValue] {
        &self.values
    }

    /// The value of setting `index`.
    pub fn get(&self, index: usize) -> Option<ParamValue> {
        self.values.get(index).copied()
    }

    /// Gives setting `index` the value `value` when the effect declares that setting and the
    /// value fits it (`Param::fits`); returns whether it did, changing nothing otherwise.
    pub fn set(&mut self, index: usize, value: ParamValue) -> bool {
        let fits = self
            .effect
            .decl()
            .params
            .get(index)
            .is_some_and(|param| param.fits(&value));
        match self.values.get_mut(index) {
            Some(slot) if fits => {
                *slot = value;
                true
            }
            _ => false,
        }
    }
}

/// One effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Effect {
    /// Turns the hue, and changes the saturation and the lightness, in OKLCh.
    Hue,
    /// Moves the black, the white and the middle of each channel.
    Levels,
    /// Replaces one colour of the palette with another.
    ReplaceColor,
    /// Replaces one glyph with another.
    ReplaceGlyph,
    /// Moves the rows or the columns along a wave.
    Wave,
    /// Shakes the layer, the rows or the cells.
    Jitter,
    /// Scatters the cells.
    Scatter,
    /// Leaves the cells of the frames before behind.
    Trails,
}

impl Effect {
    /// Every effect, in the order of the registry.
    pub const ALL: [Effect; 8] = [
        Effect::Hue,
        Effect::Levels,
        Effect::ReplaceColor,
        Effect::ReplaceGlyph,
        Effect::Wave,
        Effect::Jitter,
        Effect::Scatter,
        Effect::Trails,
    ];

    /// Whether the effect moves cells (so it is not a filter: it has no per-cell action, and
    /// only the live effects of a layer carry it).
    pub fn moves(self) -> bool {
        matches!(
            self,
            Effect::Wave | Effect::Jitter | Effect::Scatter | Effect::Trails
        )
    }

    /// The declaration of the effect.
    pub fn decl(self) -> &'static EffectDecl {
        &REGISTRY[self as usize]
    }

    /// The effect of the stable identifier `id`.
    pub fn from_id(id: &str) -> Option<Effect> {
        REGISTRY
            .iter()
            .find(|decl| decl.id == id)
            .map(|decl| decl.effect)
    }
}

/// What an effect declares: everything the interface and the files need to know of it.
#[derive(Debug, PartialEq)]
pub struct EffectDecl {
    /// The stable identifier, the one files will hold.
    pub id: &'static str,
    pub effect: Effect,
    pub name: Label,
    pub params: &'static [Param],
}

impl EffectDecl {
    /// The settings at their defaults.
    pub fn defaults(&self) -> Settings {
        Settings {
            effect: self.effect,
            values: self.params.iter().map(Param::default_value).collect(),
        }
    }

    /// Whether `settings` are this effect's, with one value per declared setting, each fitting
    /// it.
    pub fn validate(&self, settings: &Settings) -> bool {
        settings.effect == self.effect
            && settings.values.len() == self.params.len()
            && self
                .params
                .iter()
                .zip(&settings.values)
                .all(|(param, value)| param.fits(value))
    }

    /// The settings made of `values` (from the preferences, say): each brought within its
    /// setting by `Param::fit`, a missing one at its default, the extra ones dropped.
    pub fn fitted(&self, values: &[ParamValue]) -> Settings {
        Settings {
            effect: self.effect,
            values: self
                .params
                .iter()
                .enumerate()
                .map(|(index, param)| match values.get(index) {
                    Some(value) => param.fit(value),
                    None => param.default_value(),
                })
                .collect(),
        }
    }

    /// The first glyph chosen in `settings` that `font` does not hold: the effect cannot be
    /// written while there is one.
    pub fn missing_glyph(&self, settings: &Settings, font: &Font) -> Option<GlyphId> {
        settings.values.iter().find_map(|value| match value {
            ParamValue::Glyph(Some(id)) if !font.contains(*id) => Some(*id),
            _ => None,
        })
    }
}

/// Where a colour effect writes, by the place of the option.
const WRITES: &[Label] = &[
    Label::Tool(ToolText::Color),
    Label::Effect(EffectText::Background),
    Label::Effect(EffectText::Both),
];

/// The option of `WRITES` that writes both channels: every colour effect starts on it.
const BOTH: u8 = 2;

static HUE: [Param; 4] = [
    Param::Number {
        key: Label::Tool(ToolText::Hue),
        min: -180,
        max: 180,
        step: 1,
        default: 0,
        unit: Unit::Degrees,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::Saturation),
        min: -100,
        max: 100,
        step: 1,
        default: 0,
        unit: Unit::Percent,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::Lightness),
        min: -100,
        max: 100,
        step: 1,
        default: 0,
        unit: Unit::Percent,
        held: false,
    },
    Param::Choice {
        key: Label::Tool(ToolText::Writes),
        options: WRITES,
        default: BOTH,
    },
];

static LEVELS: [Param; 4] = [
    Param::Number {
        key: Label::Effect(EffectText::Black),
        min: 0,
        max: 255,
        step: 1,
        default: 0,
        unit: Unit::Plain,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::White),
        min: 0,
        max: 255,
        step: 1,
        default: 255,
        unit: Unit::Plain,
        held: false,
    },
    Param::Number {
        key: Label::Workshop(WorkshopText::Gamma),
        min: 10,
        max: 990,
        step: 1,
        default: 100,
        unit: Unit::Hundredths,
        held: false,
    },
    Param::Choice {
        key: Label::Tool(ToolText::Writes),
        options: WRITES,
        default: BOTH,
    },
];

static REPLACE_COLOR: [Param; 3] = [
    Param::Color {
        key: Label::Effect(EffectText::From),
    },
    Param::Color {
        key: Label::Effect(EffectText::To),
    },
    Param::Choice {
        key: Label::Tool(ToolText::Writes),
        options: WRITES,
        default: BOTH,
    },
];

static REPLACE_GLYPH: [Param; 2] = [
    Param::Glyph {
        key: Label::Effect(EffectText::From),
    },
    Param::Glyph {
        key: Label::Effect(EffectText::To),
    },
];

/// The places of the settings of the motion effects, in the order they are declared.
pub mod at {
    pub mod wave {
        pub const DIRECTION: usize = 0;
        pub const AMPLITUDE: usize = 1;
        pub const WAVELENGTH: usize = 2;
        pub const SPEED: usize = 3;
    }
    pub mod jitter {
        pub const UNIT: usize = 0;
        pub const AMOUNT: usize = 1;
        pub const HOLD: usize = 2;
        pub const SEED: usize = 3;
    }
    pub mod scatter {
        pub const AMOUNT: usize = 0;
        pub const DISTANCE: usize = 1;
        pub const DIRECTION: usize = 2;
        pub const SEED: usize = 3;
    }
    pub mod trails {
        pub const LENGTH: usize = 0;
        pub const FADE: usize = 1;
    }
}

const ROWS_OR_COLUMNS: &[Label] = &[
    Label::Effect(EffectText::Rows),
    Label::Effect(EffectText::Columns),
];

static WAVE: [Param; 4] = [
    Param::Choice {
        key: Label::Effect(EffectText::Direction),
        options: ROWS_OR_COLUMNS,
        default: 0,
    },
    Param::Number {
        key: Label::Effect(EffectText::Amplitude),
        min: 0,
        max: 16,
        step: 1,
        default: 2,
        unit: Unit::Plain,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::Wavelength),
        min: 2,
        max: 200,
        step: 1,
        default: 12,
        unit: Unit::Plain,
        held: true,
    },
    Param::Number {
        key: Label::Effect(EffectText::Speed),
        min: -400,
        max: 400,
        step: 1,
        default: 50,
        unit: Unit::Hundredths,
        held: false,
    },
];

const JITTER_UNITS: &[Label] = &[
    Label::Effect(EffectText::WholeLayer),
    Label::Effect(EffectText::Rows),
    Label::Effect(EffectText::Cells),
];

static JITTER: [Param; 4] = [
    Param::Choice {
        key: Label::Effect(EffectText::Moves),
        options: JITTER_UNITS,
        default: 0,
    },
    Param::Number {
        key: Label::Effect(EffectText::Amount),
        min: 0,
        max: 8,
        step: 1,
        default: 1,
        unit: Unit::Plain,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::Hold),
        min: 1,
        max: 20,
        step: 1,
        default: 2,
        unit: Unit::Plain,
        held: true,
    },
    Param::Number {
        key: Label::Workshop(WorkshopText::Seed),
        min: 0,
        max: 999,
        step: 1,
        default: 0,
        unit: Unit::Plain,
        held: true,
    },
];

const SCATTER_DIRECTIONS: &[Label] = &[
    Label::Effect(EffectText::All),
    Label::Effect(EffectText::Up),
    Label::Effect(EffectText::Down),
    Label::Effect(EffectText::Left),
    Label::Effect(EffectText::Right),
];

static SCATTER: [Param; 4] = [
    Param::Number {
        key: Label::Effect(EffectText::Amount),
        min: 0,
        max: 100,
        step: 1,
        default: 50,
        unit: Unit::Percent,
        held: false,
    },
    Param::Number {
        key: Label::Effect(EffectText::Distance),
        min: 1,
        max: 64,
        step: 1,
        default: 12,
        unit: Unit::Plain,
        held: false,
    },
    Param::Choice {
        key: Label::Effect(EffectText::Direction),
        options: SCATTER_DIRECTIONS,
        default: 0,
    },
    Param::Number {
        key: Label::Workshop(WorkshopText::Seed),
        min: 0,
        max: 999,
        step: 1,
        default: 0,
        unit: Unit::Plain,
        held: true,
    },
];

const FADES: &[Label] = &[
    Label::Effect(EffectText::Solid),
    Label::Effect(EffectText::ThinOut),
];

static TRAILS: [Param; 2] = [
    Param::Number {
        key: Label::Effect(EffectText::Length),
        min: 1,
        max: 8,
        step: 1,
        default: 3,
        unit: Unit::Plain,
        held: true,
    },
    Param::Choice {
        key: Label::Effect(EffectText::Fade),
        options: FADES,
        default: 1,
    },
];

/// The effects, in the order of `Effect::ALL`.
static REGISTRY: [EffectDecl; 8] = [
    EffectDecl {
        id: "hue",
        effect: Effect::Hue,
        name: Label::Effect(EffectText::HueSaturation),
        params: &HUE,
    },
    EffectDecl {
        id: "levels",
        effect: Effect::Levels,
        name: Label::Effect(EffectText::Levels),
        params: &LEVELS,
    },
    EffectDecl {
        id: "replace-color",
        effect: Effect::ReplaceColor,
        name: Label::Effect(EffectText::ReplaceColor),
        params: &REPLACE_COLOR,
    },
    EffectDecl {
        id: "replace-glyph",
        effect: Effect::ReplaceGlyph,
        name: Label::Effect(EffectText::ReplaceGlyph),
        params: &REPLACE_GLYPH,
    },
    EffectDecl {
        id: "wave",
        effect: Effect::Wave,
        name: Label::Effect(EffectText::Wave),
        params: &WAVE,
    },
    EffectDecl {
        id: "jitter",
        effect: Effect::Jitter,
        name: Label::Effect(EffectText::Jitter),
        params: &JITTER,
    },
    EffectDecl {
        id: "scatter",
        effect: Effect::Scatter,
        name: Label::Effect(EffectText::Scatter),
        params: &SCATTER,
    },
    EffectDecl {
        id: "trails",
        effect: Effect::Trails,
        name: Label::Effect(EffectText::Trails),
        params: &TRAILS,
    },
];

/// Every effect, in the order of `Effect::ALL`.
pub fn registry() -> &'static [EffectDecl] {
    &REGISTRY
}

/// What an effect reads besides the cell: the drawing's palette and font, where the cell is and
/// in which frame. The filters of R5a read only the palette and the font.
#[derive(Clone, Copy, Debug)]
pub struct EffectContext<'a> {
    pub palette: &'a Palette,
    pub font: &'a Font,
    pub x: i32,
    pub y: i32,
    pub frame: usize,
}

/// What `effect` does to `cell` with `settings` in `ctx`. For many cells, `prepare` once and
/// `Prepared::apply` each.
pub fn apply_cell(effect: Effect, settings: &Settings, cell: Cell, ctx: &EffectContext) -> Cell {
    prepare(effect, settings, ctx.palette, ctx.font).apply(cell)
}

/// `effect` with `settings`, ready to be applied to the cells of a drawing with this palette and
/// font. Settings that do not fit the declaration give an effect that changes nothing.
pub fn prepare(effect: Effect, settings: &Settings, palette: &Palette, font: &Font) -> Prepared {
    prepare_with(effect, settings, palette, font, |transform| {
        computed(transform, palette)
    })
}

/// What `transform` makes of the colours of `palette`, worked out as cells ask.
fn computed(transform: Transform, palette: &Palette) -> Colours {
    Colours::Computed {
        transform,
        nearest: Nearest::new(palette),
        rgb: palette.colors().to_vec(),
        memo: vec![None; palette.len()],
    }
}

/// `prepare`, with `colours_of` giving what a computed transform does to the colours: the chain
/// of the live effects takes its table from a cache instead.
fn prepare_with(
    effect: Effect,
    settings: &Settings,
    palette: &Palette,
    font: &Font,
    colours_of: impl FnOnce(Transform) -> Colours,
) -> Prepared {
    let mut prepared = Prepared {
        colours: Colours::Same,
        fg: false,
        bg: false,
        glyph: None,
    };
    // A motion effect moves cells: it never goes through the chain of per-cell effects.
    if effect.moves() || !effect.decl().validate(settings) {
        return prepared;
    }
    let number = |index| match settings.get(index) {
        Some(ParamValue::Number(n)) => n,
        _ => 0,
    };
    let writes = |index| match settings.get(index) {
        Some(ParamValue::Choice(at)) => (at != 1, at != 0),
        _ => (false, false),
    };
    let colour = |index| match settings.get(index) {
        Some(ParamValue::Color(id)) => id,
        _ => ColorId(0),
    };
    let glyph = |index| match settings.get(index) {
        Some(ParamValue::Glyph(id)) => id,
        _ => None,
    };
    match effect {
        Effect::Hue => {
            let transform = Transform::Hue {
                turn: number(0),
                saturation: number(1),
                lightness: number(2),
            };
            if transform
                != (Transform::Hue {
                    turn: 0,
                    saturation: 0,
                    lightness: 0,
                })
            {
                prepared.colours = colours_of(transform);
            }
            (prepared.fg, prepared.bg) = writes(3);
        }
        Effect::Levels => {
            let transform = Transform::Levels {
                black: number(0),
                white: number(1),
                gamma: number(2),
            };
            if transform
                != (Transform::Levels {
                    black: 0,
                    white: 255,
                    gamma: 100,
                })
            {
                prepared.colours = colours_of(transform);
            }
            (prepared.fg, prepared.bg) = writes(3);
        }
        Effect::ReplaceColor => {
            let (from, to) = (colour(0), colour(1));
            if from != to && palette.contains(to) {
                prepared.colours = Colours::Replace { from, to };
            }
            (prepared.fg, prepared.bg) = writes(2);
        }
        Effect::ReplaceGlyph => {
            if let (Some(from), Some(to)) = (glyph(0), glyph(1))
                && font.contains(to)
            {
                prepared.glyph = Some((from, to));
            }
        }
        // A motion effect returned above: a new one must fail loudly, not pass as a filter.
        Effect::Wave | Effect::Jitter | Effect::Scatter | Effect::Trails => {
            unreachable!("a motion effect has no per-cell action")
        }
    }
    prepared
}

/// What a colour effect computes of one colour, before the palette's nearest is taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Transform {
    Hue {
        turn: i32,
        saturation: i32,
        lightness: i32,
    },
    Levels {
        black: i32,
        white: i32,
        gamma: i32,
    },
}

impl Transform {
    /// The colour this makes of `rgb`, which need not be in the palette.
    fn of(self, rgb: Rgb) -> Rgb {
        match self {
            Self::Hue {
                turn,
                saturation,
                lightness,
            } => {
                let [l, c, h] = oklch(rgb);
                let shift = lightness as f32 / 100.0;
                // Towards white for a positive lightness, towards black for a negative one.
                let l = if shift > 0.0 {
                    l + shift * (1.0 - l)
                } else {
                    l + shift * l
                };
                let c = c * (1.0 + saturation as f32 / 100.0);
                from_oklch([l, c, h + turn as f32])
            }
            Self::Levels {
                black,
                white,
                gamma,
            } => {
                let level = |v: u8| -> u8 {
                    let v = i32::from(v);
                    if white <= black {
                        // No range between them: a threshold at the black.
                        return if v >= black { 255 } else { 0 };
                    }
                    let t = ((v - black) as f32 / (white - black) as f32).clamp(0.0, 1.0);
                    let out = pow(t, 100.0 / gamma as f32) * 255.0;
                    // `out` is within 0..=255: rounded half up, as a byte.
                    (out + 0.5).floor().clamp(0.0, 255.0) as u8
                };
                Rgb::new(level(rgb.r), level(rgb.g), level(rgb.b))
            }
        }
    }
}

/// What a prepared effect does to the colours of the palette.
#[derive(Debug, Clone, PartialEq)]
enum Colours {
    /// Nothing.
    Same,
    /// `from` becomes `to`, which the palette holds.
    Replace { from: ColorId, to: ColorId },
    /// Each colour becomes the entry nearest to what `transform` makes of it, worked out the
    /// first time a cell asks for it.
    Computed {
        transform: Transform,
        nearest: Nearest,
        rgb: Vec<Rgb>,
        memo: Vec<Option<ColorId>>,
    },
    /// Each colour becomes the entry the shared table gives it, worked out the first time any
    /// chain asks for it; an id past the table is left alone.
    Table(std::sync::Arc<chain::Table>),
}

impl Colours {
    /// The colour these make of entry `id`; an id the palette lacks is left alone.
    fn colour(&mut self, id: ColorId) -> ColorId {
        if let Colours::Computed {
            transform,
            nearest,
            rgb,
            memo,
        } = self
        {
            let at = id.0 as usize;
            let Some(&source) = rgb.get(at) else {
                return id;
            };
            return *memo[at].get_or_insert_with(|| made_of(*transform, nearest, id, source));
        }
        self.colour_shared(id)
    }

    /// `colour`, remembering nothing here: a computed colour is worked out again, a table
    /// remembers on its own.
    fn colour_shared(&self, id: ColorId) -> ColorId {
        match self {
            Colours::Same => id,
            Colours::Replace { from, to } => {
                if id == *from {
                    *to
                } else {
                    id
                }
            }
            Colours::Table(table) => table.colour(id),
            Colours::Computed {
                transform,
                nearest,
                rgb,
                ..
            } => rgb
                .get(id.0 as usize)
                .map_or(id, |&source| made_of(*transform, nearest, id, source)),
        }
    }
}

/// The entry `transform` makes of entry `id`, of colour `source`: the entry of `nearest` nearest
/// to what it computes, `id` itself when the colour does not move.
fn made_of(transform: Transform, nearest: &Nearest, id: ColorId, source: Rgb) -> ColorId {
    let made = transform.of(source);
    if made == source {
        id
    } else {
        nearest_keeping(nearest, id, made)
    }
}

/// An effect with its settings, ready for the cells of one drawing: see `prepare`.
///
/// WHY: the colour a filter makes of an entry depends on the entry alone, so it is worked out
/// once per entry the cells use, not once per cell: a scope of fifty million cells stays usable.
#[derive(Debug, Clone)]
pub struct Prepared {
    colours: Colours,
    /// Whether the colours of the glyphs change.
    fg: bool,
    /// Whether the backgrounds change.
    bg: bool,
    /// The glyph replaced and the one replacing it, which the font holds.
    glyph: Option<(GlyphId, GlyphId)>,
}

impl Prepared {
    /// Whether no cell can change.
    pub fn is_identity(&self) -> bool {
        self.glyph.is_none() && (matches!(self.colours, Colours::Same) || !(self.fg || self.bg))
    }

    /// What the effect makes of `cell`.
    pub fn apply(&mut self, cell: Cell) -> Cell {
        let mut out = cell;
        if let Some(ink) = &mut out.ink {
            if let Some((from, to)) = self.glyph
                && ink.glyph == from
            {
                ink.glyph = to;
            }
            if self.fg {
                ink.fg = self.colour(ink.fg);
            }
        }
        if self.bg
            && let Some(bg) = &mut out.bg
        {
            *bg = self.colour(*bg);
        }
        out
    }

    /// The colour the effect makes of entry `id`; an id the palette lacks is left alone.
    fn colour(&mut self, id: ColorId) -> ColorId {
        self.colours.colour(id)
    }
}

/// The entry of `nearest` nearest to `made`, or `own` when it is as near: a filter that moves a
/// colour less than to another entry leaves the cell as it was, even when the palette holds the
/// same colour twice.
fn nearest_keeping(nearest: &Nearest, own: ColorId, made: Rgb) -> ColorId {
    let lab = crate::nearest::oklab(made);
    let Some(found) = nearest.find_lab(lab) else {
        return own;
    };
    match (nearest.lab(own), nearest.lab(found)) {
        (Some(mine), Some(theirs)) if distance(lab, mine) <= distance(lab, theirs) => own,
        _ => found,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_registry_holds_the_four_motion_effects() {
        let ids: Vec<_> = registry().iter().map(|d| d.id).collect();
        assert_eq!(
            ids,
            [
                "hue",
                "levels",
                "replace-color",
                "replace-glyph",
                "wave",
                "jitter",
                "scatter",
                "trails"
            ]
        );
        assert!(Effect::ALL.iter().all(|e| e.decl().effect == *e));
        assert_eq!(Effect::ALL.iter().filter(|e| e.moves()).count(), 4);
        assert!(!Effect::ReplaceGlyph.moves() && Effect::Wave.moves() && Effect::Trails.moves());
    }

    fn number(effect: Effect, index: usize) -> (i32, i32, i32, i32, Unit, bool) {
        match &effect.decl().params[index] {
            Param::Number {
                min,
                max,
                step,
                default,
                unit,
                ..
            } => (
                *min,
                *max,
                *step,
                *default,
                *unit,
                effect.decl().params[index].is_held(),
            ),
            other => panic!("not a number: {other:?}"),
        }
    }

    fn choice(effect: Effect, index: usize) -> (usize, u8) {
        match &effect.decl().params[index] {
            Param::Choice {
                options, default, ..
            } => (options.len(), *default),
            other => panic!("not a choice: {other:?}"),
        }
    }

    #[test]
    fn the_motion_defaults_are_the_ones_of_the_spec() {
        use Unit::{Hundredths, Percent, Plain};
        assert_eq!(Effect::Wave.decl().params.len(), 4);
        assert_eq!(choice(Effect::Wave, at::wave::DIRECTION), (2, 0));
        assert_eq!(
            number(Effect::Wave, at::wave::AMPLITUDE),
            (0, 16, 1, 2, Plain, false)
        );
        assert_eq!(
            number(Effect::Wave, at::wave::WAVELENGTH),
            (2, 200, 1, 12, Plain, true)
        );
        assert_eq!(
            number(Effect::Wave, at::wave::SPEED),
            (-400, 400, 1, 50, Hundredths, false)
        );
        assert_eq!(Effect::Jitter.decl().params.len(), 4);
        assert_eq!(choice(Effect::Jitter, at::jitter::UNIT), (3, 0));
        assert_eq!(
            number(Effect::Jitter, at::jitter::AMOUNT),
            (0, 8, 1, 1, Plain, false)
        );
        assert_eq!(
            number(Effect::Jitter, at::jitter::HOLD),
            (1, 20, 1, 2, Plain, true)
        );
        assert_eq!(
            number(Effect::Jitter, at::jitter::SEED),
            (0, 999, 1, 0, Plain, true)
        );
        assert_eq!(Effect::Scatter.decl().params.len(), 4);
        assert_eq!(
            number(Effect::Scatter, at::scatter::AMOUNT),
            (0, 100, 1, 50, Percent, false)
        );
        assert_eq!(
            number(Effect::Scatter, at::scatter::DISTANCE),
            (1, 64, 1, 12, Plain, false)
        );
        assert_eq!(choice(Effect::Scatter, at::scatter::DIRECTION), (5, 0));
        assert_eq!(
            number(Effect::Scatter, at::scatter::SEED),
            (0, 999, 1, 0, Plain, true)
        );
        assert_eq!(Effect::Trails.decl().params.len(), 2);
        assert_eq!(
            number(Effect::Trails, at::trails::LENGTH),
            (1, 8, 1, 3, Plain, true)
        );
        assert_eq!(choice(Effect::Trails, at::trails::FADE), (2, 1));
        // The numbers of the colour effects stay continuous.
        assert!(!Effect::Hue.decl().params[0].is_held());
        // Anything but a number is held.
        assert!(Effect::Wave.decl().params[0].is_held());
    }

    #[test]
    fn a_motion_effect_does_nothing_to_a_cell() {
        let palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
        let font = Font::new(1, 1).unwrap();
        for effect in Effect::ALL.into_iter().filter(|e| e.moves()) {
            let settings = effect.decl().defaults();
            assert!(prepare(effect, &settings, &palette, &font).is_identity());
        }
    }
}
