//! ROLE: The settings of a conversion, their defaults and their bounds, the dice that draw them
//! anew from a seed, and the locks that keep a section of them still when the dice are thrown.
//! INVARIANTS: `Settings::clamped` brings every field into the bounds listed on the field, and
//! changes nothing that is already inside them. Every consumer of a `Settings` reads it through
//! `clamped`, so a value from a damaged preference file never reaches the maths. The dice draw
//! inside the bounds, in a fixed order, so a seed always brings the same draw back.

use crate::seed::SplitMix64;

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
    /// How far a cell is read toward the tones next to it, as a share of one tone step of the
    /// colours, in an ordered pattern between cells: 0 to 100.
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

impl Settings {
    /// These settings after the dice are thrown with `seed`: every section not locked is drawn
    /// anew, every locked one keeps its values, and `seed` is kept in the result so that typing
    /// it again brings the draw back. `has_blocks` tells whether the font has blocks to draw
    /// with: without them the Blocks method is not among those drawn.
    ///
    /// The draws, in this order: the method (one of those offered, equally likely) and the edge
    /// threshold 10 to 60; brightness -30 to 30, contrast -20 to 60, gamma 7 to 15, sharpen 0
    /// to 60 and detail against texture 20 to 90; the colours, those of the drawing one time in
    /// four, otherwise 4, 6, 8, 12, 16, 24 or 32 from the picture; the dither 0 to 100 and the
    /// variants 0 to 50. All ends are included.
    ///
    /// WHY: every section is drawn whether it is locked or not, from one run of the generator
    /// in a fixed order and with a fixed number of draws a section, and a lock only decides
    /// whether the draw is kept. A lock therefore never changes what the other sections get,
    /// and the same seed brings the same draw whatever is locked.
    pub fn shuffled(&self, seed: u32, locks: Locks, has_blocks: bool) -> Settings {
        let drawn = Self::drawn(seed, has_blocks);
        Settings {
            method: keep(locks.method, self.method, drawn.method),
            edge_threshold: keep(locks.method, self.edge_threshold, drawn.edge_threshold),
            brightness: keep(locks.image, self.brightness, drawn.brightness),
            contrast: keep(locks.image, self.contrast, drawn.contrast),
            gamma: keep(locks.image, self.gamma, drawn.gamma),
            sharpen: keep(locks.image, self.sharpen, drawn.sharpen),
            texture: keep(locks.image, self.texture, drawn.texture),
            colours: keep(locks.colours, self.colours, drawn.colours),
            dither: keep(locks.dither, self.dither, drawn.dither),
            variants: keep(locks.dither, self.variants, drawn.variants),
            seed,
        }
    }

    /// Every section drawn from `seed`, in the order of `shuffled`.
    fn drawn(seed: u32, has_blocks: bool) -> Settings {
        // The counts of colours the dice offer, from a coarse palette to a rich one.
        const COLOUR_COUNTS: [u8; 7] = [4, 6, 8, 12, 16, 24, 32];
        let mut dice = SplitMix64::new(u64::from(seed));

        let methods: &[Method] = if has_blocks {
            &[
                Method::Shape,
                Method::Density,
                Method::Edges,
                Method::Blocks,
            ]
        } else {
            &[Method::Shape, Method::Density, Method::Edges]
        };
        let method = methods[dice.below(methods.len() as u64) as usize];
        let edge_threshold = between(&mut dice, 10, 60) as u8;

        let brightness = between(&mut dice, -30, 30) as i8;
        let contrast = between(&mut dice, -20, 60) as i8;
        let gamma = between(&mut dice, 7, 15) as u8;
        let sharpen = between(&mut dice, 0, 60) as u8;
        let texture = between(&mut dice, 20, 90) as u8;

        // Both dice are thrown whichever way the first falls, for a fixed number of draws.
        let from_drawing = dice.below(4) == 0;
        let count = COLOUR_COUNTS[dice.below(COLOUR_COUNTS.len() as u64) as usize];
        let colours = if from_drawing {
            ColourSource::Drawing
        } else {
            ColourSource::FromImage(count)
        };

        let dither = between(&mut dice, 0, 100) as u8;
        let variants = between(&mut dice, 0, 50) as u8;
        Settings {
            method,
            brightness,
            contrast,
            gamma,
            sharpen,
            texture,
            colours,
            dither,
            variants,
            edge_threshold,
            seed,
        }
    }
}

/// `kept` when the section is locked, else what was `drawn`.
fn keep<T>(locked: bool, kept: T, drawn: T) -> T {
    if locked { kept } else { drawn }
}

/// A number from `low` to `high`, both included, from one draw.
fn between(dice: &mut SplitMix64, low: i32, high: i32) -> i32 {
    debug_assert!(low <= high, "a range holds a number");
    low + dice.below((high - low + 1) as u64) as i32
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

    // ----- the dice -----

    /// Settings no draw can give: every field away from the ranges the dice draw in, so that a
    /// field kept by a lock is told from one that was drawn.
    fn odd() -> Settings {
        Settings {
            method: Method::Blocks,
            brightness: 77,
            contrast: -77,
            gamma: 33,
            sharpen: 99,
            texture: 3,
            colours: ColourSource::FromImage(3),
            dither: 101,
            variants: 99,
            edge_threshold: 5,
            seed: 424_242,
        }
    }

    /// The locks `mask` stands for: bit 0 method, 1 image, 2 colours, 3 dither.
    fn locks_of(mask: u8) -> Locks {
        Locks {
            method: mask & 1 != 0,
            image: mask & 2 != 0,
            colours: mask & 4 != 0,
            dither: mask & 8 != 0,
        }
    }

    /// `kept` when the section is locked, else what was `drawn`.
    fn pick<T>(locked: bool, kept: T, drawn: T) -> T {
        if locked { kept } else { drawn }
    }

    #[test]
    fn the_same_seed_draws_the_same_settings() {
        for seed in [0, 1, 99, 2026, u32::MAX] {
            let once = Settings::default().shuffled(seed, Locks::default(), true);
            let twice = Settings::default().shuffled(seed, Locks::default(), true);
            assert_eq!(once, twice, "seed {seed}");
            assert_eq!(once.seed, seed, "the seed is kept to bring the draw back");
            // With nothing locked, what the settings were before does not matter.
            assert_eq!(odd().shuffled(seed, Locks::default(), true), once);
        }
        let draws: Vec<Settings> = (0..20)
            .map(|seed| Settings::default().shuffled(seed, Locks::default(), true))
            .collect();
        for (at, one) in draws.iter().enumerate() {
            assert!(
                draws[at + 1..].iter().all(|other| other != one),
                "seed {at}"
            );
        }
    }

    #[test]
    fn a_lock_keeps_its_section_and_leaves_the_others_as_drawn() {
        let kept = odd();
        for seed in 0..40 {
            // Every section drawn, with no lock: what each section gets from this seed.
            let free = Settings::default().shuffled(seed, Locks::default(), true);
            for mask in 0..16 {
                let locks = locks_of(mask);
                let got = kept.shuffled(seed, locks, true);
                let what = format!("seed {seed}, locks {mask:#06b}");
                assert_eq!(
                    got.method,
                    pick(locks.method, kept.method, free.method),
                    "{what}"
                );
                assert_eq!(
                    got.edge_threshold,
                    pick(locks.method, kept.edge_threshold, free.edge_threshold),
                    "{what}"
                );
                assert_eq!(
                    got.brightness,
                    pick(locks.image, kept.brightness, free.brightness),
                    "{what}"
                );
                assert_eq!(
                    got.contrast,
                    pick(locks.image, kept.contrast, free.contrast),
                    "{what}"
                );
                assert_eq!(
                    got.gamma,
                    pick(locks.image, kept.gamma, free.gamma),
                    "{what}"
                );
                assert_eq!(
                    got.sharpen,
                    pick(locks.image, kept.sharpen, free.sharpen),
                    "{what}"
                );
                assert_eq!(
                    got.texture,
                    pick(locks.image, kept.texture, free.texture),
                    "{what}"
                );
                assert_eq!(
                    got.colours,
                    pick(locks.colours, kept.colours, free.colours),
                    "{what}"
                );
                assert_eq!(
                    got.dither,
                    pick(locks.dither, kept.dither, free.dither),
                    "{what}"
                );
                assert_eq!(
                    got.variants,
                    pick(locks.dither, kept.variants, free.variants),
                    "{what}"
                );
                assert_eq!(got.seed, seed, "{what}: the seed is never locked");
            }
            // All four locked: nothing but the seed changes.
            let all = kept.shuffled(seed, locks_of(15), true);
            assert_eq!(all, Settings { seed, ..kept });
        }
    }

    #[test]
    fn a_locked_method_stays_even_when_the_font_has_no_blocks() {
        let locked = Locks {
            method: true,
            ..Locks::default()
        };
        let got = odd().shuffled(8, locked, false);
        assert_eq!(got.method, Method::Blocks);
    }

    #[test]
    fn the_dice_draw_inside_their_ranges_and_reach_all_of_them() {
        let mut seen_methods = [false; 4];
        let mut drawing = 0;
        let mut counts = [false; 64];
        // The lowest and the highest drawn of each setting.
        let mut low = [i32::MAX; 8];
        let mut high = [i32::MIN; 8];
        let seeds = 4000;
        for seed in 0..seeds {
            let drawn = Settings::default().shuffled(seed, Locks::default(), true);
            assert_eq!(drawn.clamped(), drawn, "seed {seed}: inside the bounds");
            seen_methods[drawn.method as usize] = true;
            match drawn.colours {
                ColourSource::Drawing => drawing += 1,
                ColourSource::FromImage(n) => counts[usize::from(n)] = true,
            }
            let values = [
                i32::from(drawn.edge_threshold),
                i32::from(drawn.brightness),
                i32::from(drawn.contrast),
                i32::from(drawn.gamma),
                i32::from(drawn.sharpen),
                i32::from(drawn.texture),
                i32::from(drawn.dither),
                i32::from(drawn.variants),
            ];
            for (at, value) in values.into_iter().enumerate() {
                low[at] = low[at].min(value);
                high[at] = high[at].max(value);
            }
        }
        assert_eq!(seen_methods, [true; 4]);
        // One in four: 1000 of 4000, give or take a hundred (three deviations are 70).
        assert!(
            (900..1100).contains(&drawing),
            "{drawing} draws of the drawing's colours"
        );
        let reached: Vec<usize> = (0..64).filter(|&n| counts[n]).collect();
        assert_eq!(reached, [4, 6, 8, 12, 16, 24, 32]);
        // Edge threshold, brightness, contrast, gamma, sharpen, texture, dither, variants.
        let ranges = [
            (10, 60),
            (-30, 30),
            (-20, 60),
            (7, 15),
            (0, 60),
            (20, 90),
            (0, 100),
            (0, 50),
        ];
        for (at, (lowest, highest)) in ranges.into_iter().enumerate() {
            assert_eq!((low[at], high[at]), (lowest, highest), "setting {at}");
        }
    }

    #[test]
    fn blocks_are_drawn_only_when_the_font_has_blocks() {
        let mut with = [0_u32; 4];
        for seed in 0..2000 {
            let without = Settings::default().shuffled(seed, Locks::default(), false);
            assert_ne!(without.method, Method::Blocks, "seed {seed}");
            with[Settings::default()
                .shuffled(seed, Locks::default(), true)
                .method as usize] += 1;
        }
        // A quarter each, 500 of 2000 give or take a hundred (three deviations are 58).
        for (method, count) in with.into_iter().enumerate() {
            assert!(
                (400..600).contains(&count),
                "method {method}: {count} of 2000"
            );
        }
        // Whether the font has blocks changes the method alone, not what is drawn after it.
        for seed in 0..50 {
            let (yes, no) = (
                Settings::default().shuffled(seed, Locks::default(), true),
                Settings::default().shuffled(seed, Locks::default(), false),
            );
            assert_eq!(
                Settings {
                    method: Method::Shape,
                    ..yes
                },
                Settings {
                    method: Method::Shape,
                    ..no
                },
                "seed {seed}"
            );
        }
    }

    #[test]
    fn a_seed_brings_back_the_same_draw_in_every_version() {
        // Fixed by an independent implementation of the draws, in the order of the plan: a seed a
        // user wrote down has to give the same settings after an update.
        let draw =
            |seed, has_blocks| Settings::default().shuffled(seed, Locks::default(), has_blocks);
        let settings = |method,
                        edge_threshold,
                        brightness,
                        contrast,
                        gamma,
                        sharpen,
                        texture,
                        colours,
                        dither,
                        variants,
                        seed| Settings {
            method,
            brightness,
            contrast,
            gamma,
            sharpen,
            texture,
            colours,
            dither,
            variants,
            edge_threshold,
            seed,
        };
        assert_eq!(
            draw(0, true),
            settings(
                Method::Blocks,
                32,
                -29,
                58,
                7,
                19,
                32,
                ColourSource::FromImage(6),
                96,
                20,
                0
            )
        );
        assert_eq!(
            draw(1, true),
            settings(
                Method::Edges,
                48,
                29,
                15,
                10,
                46,
                82,
                ColourSource::FromImage(6),
                80,
                20,
                1
            )
        );
        assert_eq!(
            draw(2026, true),
            settings(
                Method::Blocks,
                34,
                10,
                11,
                14,
                44,
                87,
                ColourSource::FromImage(8),
                23,
                17,
                2026
            )
        );
        assert_eq!(
            draw(u32::MAX, true),
            settings(
                Method::Density,
                29,
                26,
                -15,
                13,
                59,
                52,
                ColourSource::FromImage(4),
                4,
                19,
                u32::MAX
            )
        );
        // Without blocks the method is drawn among three; the rest is as with them.
        assert_eq!(
            draw(0, false),
            settings(
                Method::Edges,
                32,
                -29,
                58,
                7,
                19,
                32,
                ColourSource::FromImage(6),
                96,
                20,
                0
            )
        );
        assert_eq!(
            draw(1, false),
            settings(
                Method::Density,
                48,
                29,
                15,
                10,
                46,
                82,
                ColourSource::FromImage(6),
                80,
                20,
                1
            )
        );
    }
}
