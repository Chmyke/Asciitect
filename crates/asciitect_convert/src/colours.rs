//! ROLE: The colours a conversion may use, in sRGB for the drawing and in OKLab for the
//! comparisons, and the searches for the nearest of them.
//! INVARIANTS: An entry is known by its place, a `u16`. The OKLab of an entry goes through the
//! same sRGB table and the same `to_oklab` as the samples, so a pixel of a rendering read back
//! 1:1 has exactly the OKLab of the entry it was drawn with. A search breaks a tie of distance by
//! the lower place, so its answer depends on nothing but its inputs.

#![cfg_attr(
    not(any(test, feature = "testing")),
    expect(
        dead_code,
        reason = "the selection and the engine that read the colours come in the next tasks of the plan"
    )
)]

use asciitect_core::Rgb;

use crate::math::{srgb_to_linear, to_oklab};

/// The most entries a `Colours` holds: a place is a `u16`.
pub(crate) const MAX_COLOURS: usize = 1 << 16;

/// The colours of a conversion. The candidates name a colour by its place here.
#[derive(Clone, Debug, PartialEq)]
pub struct Colours {
    /// The colours as the drawing stores them.
    rgb: Vec<Rgb>,
    /// The OKLab of each, in the same order.
    lab: Vec<[f32; 3]>,
    /// A hash of `rgb`, in order: the same colours give the same number.
    fingerprint: u64,
}

impl Colours {
    /// The palette of a drawing, entry for entry, so that place `i` is `ColorId(i)`. Only the
    /// first `MAX_COLOURS` entries can be named by a place; the rest are left out.
    pub fn drawing(palette: &[Rgb]) -> Self {
        let rgb: Vec<Rgb> = palette.iter().take(MAX_COLOURS).copied().collect();
        let lab = rgb.iter().map(|&colour| oklab_of(colour)).collect();
        let fingerprint = fingerprint_of(&rgb);
        Self {
            rgb,
            lab,
            fingerprint,
        }
    }

    /// The colours, in the order of their places.
    pub fn rgb(&self) -> &[Rgb] {
        &self.rgb
    }

    /// The number of colours.
    pub fn len(&self) -> usize {
        self.rgb.len()
    }

    /// Whether there is no colour at all.
    pub fn is_empty(&self) -> bool {
        self.rgb.is_empty()
    }

    /// The OKLab of each colour, in the order of their places.
    pub(crate) fn lab(&self) -> &[[f32; 3]] {
        &self.lab
    }

    /// A number that tells these colours, in this order, from other colours: what a cell keeps
    /// of the searches it made, to know whether they were made in these colours.
    pub(crate) fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    /// The `count` entries nearest to entry `of` in OKLab, `of` first; nothing when `of` is not
    /// an entry. An entry of the very colour of `of` comes right after it.
    pub fn nearest_to(&self, of: u16, count: usize) -> Vec<u16> {
        let Some(&centre) = self.lab.get(usize::from(of)) else {
            return Vec::new();
        };
        if count == 0 {
            return Vec::new();
        }
        let mut nearest = vec![of];
        nearest.extend(self.nearest_except(centre, count - 1, Some(of)));
        nearest
    }

    /// The `count` entries nearest to `lab`, nearest first.
    pub(crate) fn nearest(&self, lab: [f32; 3], count: usize) -> Vec<u16> {
        self.nearest_except(lab, count, None)
    }

    /// The `count` entries nearest to `lab`, nearest first, leaving out `except`.
    ///
    /// WHY: one pass that keeps the best few in order, rather than a sort of the whole palette:
    /// a cell asks for two or four of them, and a palette may hold thousands.
    fn nearest_except(&self, lab: [f32; 3], count: usize, except: Option<u16>) -> Vec<u16> {
        let mut best: Vec<(f32, u16)> = Vec::with_capacity(count.min(self.lab.len()) + 1);
        for (place, &entry) in self.lab.iter().enumerate() {
            // `drawing` keeps at most `MAX_COLOURS` entries, so a place fits a `u16`.
            let place = place as u16;
            if Some(place) == except {
                continue;
            }
            let gap = distance(lab, entry);
            // Places come in rising order, so an entry as far as one already kept goes after
            // it: a tie goes to the lower place.
            if best.len() == count
                && best
                    .last()
                    .is_none_or(|&(worst, _)| gap.total_cmp(&worst).is_ge())
            {
                continue;
            }
            let at = best.partition_point(|&(kept, _)| kept.total_cmp(&gap).is_le());
            best.insert(at, (gap, place));
            best.truncate(count);
        }
        best.into_iter().map(|(_, place)| place).collect()
    }
}

/// The 64-bit FNV-1a hash of the colours, bytes in order, then their number.
fn fingerprint_of(rgb: &[Rgb]) -> u64 {
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for colour in rgb {
        for byte in [colour.r, colour.g, colour.b] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(PRIME);
        }
    }
    (hash ^ rgb.len() as u64).wrapping_mul(PRIME)
}

/// The squared OKLab distance between two colours.
pub(crate) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

/// The OKLab of an sRGB colour, through the sRGB table.
fn oklab_of(colour: Rgb) -> [f32; 3] {
    to_oklab([colour.r, colour.g, colour.b].map(srgb_to_linear))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adjust::adjust;
    use crate::sample::{Area, Source, sample};
    use crate::settings::Settings;

    const BLACK: Rgb = Rgb::new(0, 0, 0);
    const WHITE: Rgb = Rgb::new(255, 255, 255);
    const GREY: Rgb = Rgb::new(128, 128, 128);

    #[test]
    fn the_oklab_of_an_entry_is_that_of_its_pixels_read_back() {
        let palette = [
            BLACK,
            WHITE,
            GREY,
            Rgb::new(200, 30, 90),
            Rgb::new(3, 250, 17),
        ];
        let colours = Colours::drawing(&palette);
        assert_eq!(colours.rgb(), &palette);
        assert_eq!(colours.len(), 5);
        assert!(!colours.is_empty());
        for (place, &colour) in palette.iter().enumerate() {
            assert_eq!(colours.lab()[place], oklab_of(colour));
            // A one-pixel picture of the colour, sampled 1:1 and adjusted with neutral settings:
            // the very OKLab of the entry, bit for bit.
            let source = Source {
                width: 1,
                height: 1,
                rgba: vec![colour.r, colour.g, colour.b, 255].into(),
            };
            let area = Area {
                x: 0,
                y: 0,
                width: 1,
                height: 1,
            };
            let adjusted = adjust(&sample(&source, area, 1, 1, 1, 1), &Settings::default());
            assert_eq!(adjusted.lab[0], colours.lab()[place], "{colour:?}");
        }
        assert!(Colours::drawing(&[]).is_empty());
    }

    #[test]
    fn nearest_is_by_distance_then_by_place() {
        // Two blacks: the tie goes to the lower place.
        let colours = Colours::drawing(&[WHITE, BLACK, GREY, BLACK, Rgb::new(120, 120, 120)]);
        let black = colours.lab()[1];
        assert_eq!(colours.nearest(black, 1), vec![1]);
        assert_eq!(colours.nearest(black, 2), vec![1, 3]);
        assert_eq!(colours.nearest(black, 4), vec![1, 3, 4, 2]);
        assert_eq!(colours.nearest(black, 99), vec![1, 3, 4, 2, 0]);
        assert_eq!(colours.nearest(black, 0), Vec::<u16>::new());
        assert_eq!(Colours::drawing(&[]).nearest(black, 3), Vec::<u16>::new());
    }

    #[test]
    fn nearest_to_puts_the_entry_first() {
        let colours = Colours::drawing(&[WHITE, BLACK, GREY, BLACK, Rgb::new(120, 120, 120)]);
        // Entry 3 first, though entry 1 is the same colour at a lower place.
        assert_eq!(colours.nearest_to(3, 1), vec![3]);
        assert_eq!(colours.nearest_to(3, 3), vec![3, 1, 4]);
        assert_eq!(colours.nearest_to(1, 3), vec![1, 3, 4]);
        assert_eq!(colours.nearest_to(2, 2), vec![2, 4]);
        assert_eq!(colours.nearest_to(0, 99), vec![0, 2, 4, 1, 3]);
        assert_eq!(colours.nearest_to(0, 0), Vec::<u16>::new());
        assert_eq!(colours.nearest_to(5, 2), Vec::<u16>::new(), "not an entry");
    }

    #[test]
    fn the_fingerprint_tells_colours_from_other_colours_in_order() {
        let palette = [BLACK, WHITE, GREY];
        let colours = Colours::drawing(&palette);
        assert_eq!(
            colours.fingerprint(),
            Colours::drawing(&palette).fingerprint()
        );
        assert_eq!(colours.fingerprint(), colours.clone().fingerprint());
        for other in [
            vec![WHITE, BLACK, GREY],
            vec![BLACK, WHITE],
            vec![BLACK, WHITE, GREY, GREY],
            vec![BLACK, WHITE, Rgb::new(128, 128, 129)],
            Vec::new(),
        ] {
            assert_ne!(
                colours.fingerprint(),
                Colours::drawing(&other).fingerprint(),
                "{other:?}"
            );
        }
    }

    #[test]
    fn a_palette_too_long_keeps_what_a_place_can_name() {
        let palette: Vec<Rgb> = (0..MAX_COLOURS + 3)
            .map(|i| Rgb::new(i as u8, (i >> 8) as u8, 7))
            .collect();
        let colours = Colours::drawing(&palette);
        assert_eq!(colours.len(), MAX_COLOURS);
        assert_eq!(colours.rgb(), &palette[..MAX_COLOURS]);
        assert_eq!(colours.lab().len(), MAX_COLOURS);
    }
}
