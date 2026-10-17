//! ROLE: The settings of a conversion, their defaults and their bounds, and the locks that keep
//! a section of them still when the dice are thrown.
//! INVARIANTS: `Settings::clamped` brings every field into the bounds listed on the field, and
//! changes nothing that is already inside them. Every consumer of a `Settings` reads it through
//! `clamped`, so a value from a damaged preference file never reaches the maths.

/// How a cell picks its glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// The glyph whose shape and tones match the cell best.
    Shape,
    /// The glyph whose amount of ink matches the lightness of the cell.
    Density,
    /// The glyph that traces the edges of the picture.
    Edges,
    /// Shape, limited to the block glyphs of the font.
    Blocks,
}

/// Where the colours of the result come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColourSource {
    /// The palette of the drawing.
    Drawing,
    /// At most this many colours drawn from the picture, from 2 to 64.
    FromImage(u8),
}

/// Everything that tunes a conversion. Build it with `Settings::default()` and set the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// How a cell picks its glyph.
    pub method: Method,
    /// Added to the lightness, in two-hundredths: -100 to 100.
    pub brightness: i8,
    /// How far the lightness spreads from the middle, in percent: -100 to 100.
    pub contrast: i8,
    /// The lightness is raised to `10 / gamma`; in tenths, so 10 changes nothing: 2 to 50.
    pub gamma: u8,
    /// How strongly the lightness is sharpened: 0 to 100.
    pub sharpen: u8,
    /// Detail (0) against texture (100) in the comparison of a cell: 0 to 100.
    pub texture: u8,
    /// Where the colours come from.
    pub colours: ColourSource,
    /// How much of the tone error of a cell is passed on to its neighbours: 0 to 100.
    pub dither: u8,
    /// How much chance picks among nearly-as-good glyphs: 0 to 100.
    pub variants: u8,
    /// How strong an edge must be to draw a line: 0 to 100.
    pub edge_threshold: u8,
    /// Seeds the chance of `variants` and of the dice; any value.
    pub seed: u32,
}

impl Default for Settings {
    /// The settings of the spec: Shape, every image setting neutral, 16 colours from the
    /// picture, no dither and no variants.
    fn default() -> Self {
        Self {
            method: Method::Shape,
            brightness: 0,
            contrast: 0,
            gamma: 10,
            sharpen: 0,
            texture: 50,
            colours: ColourSource::FromImage(16),
            dither: 0,
            variants: 0,
            edge_threshold: 30,
            seed: 0,
        }
    }
}

impl Settings {
    /// These settings with every field brought into its bounds.
    pub fn clamped(self) -> Self {
        Self {
            brightness: self.brightness.clamp(-100, 100),
            contrast: self.contrast.clamp(-100, 100),
            gamma: self.gamma.clamp(2, 50),
            sharpen: self.sharpen.min(100),
            texture: self.texture.min(100),
            colours: match self.colours {
                ColourSource::Drawing => ColourSource::Drawing,
                ColourSource::FromImage(count) => ColourSource::FromImage(count.clamp(2, 64)),
            },
            dither: self.dither.min(100),
            variants: self.variants.min(100),
            edge_threshold: self.edge_threshold.min(100),
            ..self
        }
    }
}

/// Which sections of the settings the dice leave alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Locks {
    /// The method and the edge threshold.
    pub method: bool,
    /// Brightness, contrast, gamma, sharpen and detail against texture.
    pub image: bool,
    /// The source of the colours.
    pub colours: bool,
    /// The dither and the variants.
    pub dither: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_those_of_the_spec() {
        assert_eq!(
            Settings::default(),
            Settings {
                method: Method::Shape,
                brightness: 0,
                contrast: 0,
                gamma: 10,
                sharpen: 0,
                texture: 50,
                colours: ColourSource::FromImage(16),
                dither: 0,
                variants: 0,
                edge_threshold: 30,
                seed: 0,
            }
        );
        assert_eq!(
            Locks::default(),
            Locks {
                method: false,
                image: false,
                colours: false,
                dither: false,
            }
        );
    }

    #[test]
    fn clamped_keeps_every_field_in_bounds() {
        let lowest = Settings {
            method: Method::Edges,
            brightness: i8::MIN,
            contrast: i8::MIN,
            gamma: 0,
            sharpen: 0,
            texture: 0,
            colours: ColourSource::FromImage(0),
            dither: 0,
            variants: 0,
            edge_threshold: 0,
            seed: 0,
        };
        assert_eq!(
            lowest.clamped(),
            Settings {
                brightness: -100,
                contrast: -100,
                gamma: 2,
                colours: ColourSource::FromImage(2),
                ..lowest
            }
        );

        let highest = Settings {
            method: Method::Blocks,
            brightness: i8::MAX,
            contrast: i8::MAX,
            gamma: u8::MAX,
            sharpen: u8::MAX,
            texture: u8::MAX,
            colours: ColourSource::FromImage(u8::MAX),
            dither: u8::MAX,
            variants: u8::MAX,
            edge_threshold: u8::MAX,
            seed: u32::MAX,
        };
        assert_eq!(
            highest.clamped(),
            Settings {
                method: Method::Blocks,
                brightness: 100,
                contrast: 100,
                gamma: 50,
                sharpen: 100,
                texture: 100,
                colours: ColourSource::FromImage(64),
                dither: 100,
                variants: 100,
                edge_threshold: 100,
                seed: u32::MAX,
            },
            "the seed and the method have no bounds"
        );
    }

    #[test]
    fn clamped_changes_nothing_inside_the_bounds() {
        assert_eq!(Settings::default().clamped(), Settings::default());
        for colours in [
            ColourSource::Drawing,
            ColourSource::FromImage(2),
            ColourSource::FromImage(33),
            ColourSource::FromImage(64),
        ] {
            let inside = Settings {
                method: Method::Density,
                brightness: -100,
                contrast: 100,
                gamma: 2,
                sharpen: 100,
                texture: 100,
                colours,
                dither: 100,
                variants: 100,
                edge_threshold: 100,
                seed: 7,
            };
            assert_eq!(inside.clamped(), inside, "{colours:?}");
            let top = Settings {
                gamma: 50,
                ..inside
            };
            assert_eq!(top.clamped(), top);
        }
        let outside = Settings {
            colours: ColourSource::FromImage(65),
            ..Settings::default()
        };
        assert_eq!(outside.clamped().colours, ColourSource::FromImage(64));
        assert_eq!(outside.clamped().clamped(), outside.clamped());
    }
}
