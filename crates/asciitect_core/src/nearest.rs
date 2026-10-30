//! ROLE: The colour of a palette nearest to a colour, in OKLab, and the OKLab and OKLCh of a
//! colour of the drawing: what the filters (and the effects after them) use so that a colour they
//! make is always one of the palette, and what the conversion of a picture measures with.
//! INVARIANTS: The OKLab of a colour goes through the sRGB table and `to_oklab` of `oklab`, the
//! same as the conversion's. A search breaks a tie of distance by the lower identifier, so its
//! answer depends on nothing but its inputs. `from_oklch` always gives a colour: one outside the
//! gamut loses chroma, keeping its lightness and its hue.

use crate::oklab::{
    atan2_degrees, cos_sin_degrees, distance, from_oklab, linear_to_srgb, srgb_to_linear, to_oklab,
};
use crate::{ColorId, Palette, Rgb};

/// How far outside `0..=1` a linear channel may lie and still count as in the gamut: the
/// rounding of the matrices, far under the step of a byte.
const GAMUT_SLACK: f32 = 1e-6;

/// How many halvings of the chroma bring a colour outside the gamut back inside: 2^-24 of a
/// chroma is far under the step of a byte.
const GAMUT_HALVINGS: u32 = 24;

/// The OKLab `[L, a, b]` of a colour of the drawing.
pub fn oklab(rgb: Rgb) -> [f32; 3] {
    to_oklab([rgb.r, rgb.g, rgb.b].map(srgb_to_linear))
}

/// The OKLCh `[L, C, h]` of a colour: its lightness (0 to 1), its chroma (0 and up) and its hue,
/// in degrees from 0 to 360 (0 for a grey).
pub fn oklch(rgb: Rgb) -> [f32; 3] {
    let [l, a, b] = oklab(rgb);
    let (a, b) = (f64::from(a), f64::from(b));
    let chroma = (a * a + b * b).sqrt();
    [l, chroma as f32, atan2_degrees(b, a) as f32]
}

/// The colour of an OKLCh `[L, C, h]`, brought into the gamut: the lightness is held to 0..=1,
/// a negative chroma counts as 0, and a colour no screen can show loses chroma until it can,
/// keeping its lightness and its hue.
pub fn from_oklch(lch: [f32; 3]) -> Rgb {
    let lightness = if lch[0].is_nan() {
        0.0
    } else {
        lch[0].clamp(0.0, 1.0)
    };
    let chroma = if lch[1].is_nan() {
        0.0
    } else {
        lch[1].max(0.0)
    };
    let (cos, sin) = cos_sin_degrees(f64::from(lch[2]));
    let (cos, sin) = if cos.is_nan() {
        (1.0, 0.0)
    } else {
        (cos as f32, sin as f32)
    };
    let linear = |c: f32| from_oklab([lightness, c * cos, c * sin]);
    let mut shown = linear(chroma);
    if !in_gamut(shown) {
        // A grey of this lightness is in the gamut: halve the gap between it and the colour.
        let (mut inside, mut outside) = (0.0_f32, chroma);
        shown = linear(0.0);
        for _ in 0..GAMUT_HALVINGS {
            let middle = (inside + outside) / 2.0;
            let tried = linear(middle);
            if in_gamut(tried) {
                inside = middle;
                shown = tried;
            } else {
                outside = middle;
            }
        }
    }
    let [r, g, b] = shown.map(linear_to_srgb);
    Rgb::new(r, g, b)
}

/// Whether a linear sRGB colour is one a screen can show.
fn in_gamut(linear: [f32; 3]) -> bool {
    linear
        .iter()
        .all(|&c| (-GAMUT_SLACK..=1.0 + GAMUT_SLACK).contains(&c))
}

/// The colours of a palette in OKLab, measured once, to find many nearest colours in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Nearest {
    lab: Vec<[f32; 3]>,
}

impl Nearest {
    /// The colours of `palette`, entry for entry.
    pub fn new(palette: &Palette) -> Self {
        Self {
            lab: palette.colors().iter().map(|&rgb| oklab(rgb)).collect(),
        }
    }

    /// The OKLab of the entry `id`, if the palette has it.
    pub fn lab(&self, id: ColorId) -> Option<[f32; 3]> {
        self.lab.get(id.0 as usize).copied()
    }

    /// The entry nearest to the OKLab `lab`, the lowest of those equally near; `None` for an
    /// empty palette.
    pub fn find_lab(&self, lab: [f32; 3]) -> Option<ColorId> {
        let mut best: Option<(f32, usize)> = None;
        for (place, &entry) in self.lab.iter().enumerate() {
            let gap = distance(lab, entry);
            // Strictly nearer only: an entry as near as the best so far comes after it.
            if best.is_none_or(|(kept, _)| gap.total_cmp(&kept).is_lt()) {
                best = Some((gap, place));
            }
        }
        // A palette holds at most `u32::MAX` entries: an identifier is a `u32`.
        best.map(|(_, place)| ColorId(place as u32))
    }

    /// The entry nearest to `rgb`; see `find_lab`.
    pub fn find(&self, rgb: Rgb) -> Option<ColorId> {
        self.find_lab(oklab(rgb))
    }
}

/// The colour of `palette` nearest to `rgb` in OKLab, the lowest identifier of those equally
/// near; `None` for an empty palette.
pub fn nearest(palette: &Palette, rgb: Rgb) -> Option<ColorId> {
    Nearest::new(palette).find(rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLACK: Rgb = Rgb::new(0, 0, 0);
    const WHITE: Rgb = Rgb::new(255, 255, 255);
    const GREY: Rgb = Rgb::new(128, 128, 128);

    fn assert_close(got: [f32; 3], want: [f32; 3], tolerance: [f32; 3], what: &str) {
        for i in 0..3 {
            assert!(
                (got[i] - want[i]).abs() <= tolerance[i],
                "{what}: got {got:?}, want {want:?}"
            );
        }
    }

    #[test]
    fn oklch_matches_the_reference_values() {
        // The OKLCh of the sRGB primaries and white (CSS Color 4, Ottosson's matrices).
        let references = [
            (Rgb::new(255, 0, 0), [0.627_96, 0.257_68, 29.234], "red"),
            (Rgb::new(0, 255, 0), [0.866_44, 0.294_83, 142.495], "green"),
            (Rgb::new(0, 0, 255), [0.452_01, 0.313_21, 264.052], "blue"),
        ];
        for (rgb, want, name) in references {
            assert_close(oklch(rgb), want, [1e-3, 1e-3, 0.05], name);
        }
        let white = oklch(WHITE);
        assert_close(white, [1.0, 0.0, white[2]], [1e-4, 1e-4, 360.0], "white");
        assert_eq!(oklch(BLACK), [0.0, 0.0, 0.0]);
        assert_eq!(oklab(BLACK), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn oklch_round_trips_every_byte_of_a_coarse_cube() {
        let steps = [0_u8, 1, 37, 64, 127, 128, 200, 254, 255];
        for &r in &steps {
            for &g in &steps {
                for &b in &steps {
                    let rgb = Rgb::new(r, g, b);
                    assert_eq!(from_oklch(oklch(rgb)), rgb, "{rgb:?}");
                }
            }
        }
    }

    #[test]
    fn a_colour_outside_the_gamut_keeps_its_lightness_and_hue() {
        let lch = [0.7, 0.5, 150.0];
        let shown = oklch(from_oklch(lch));
        assert!((shown[0] - 0.7).abs() < 0.01, "{shown:?}");
        assert!((shown[2] - 150.0).abs() < 1.0, "{shown:?}");
        assert!(shown[1] < 0.5 && shown[1] > 0.1, "{shown:?}");
        assert_eq!(from_oklch([1.5, 0.0, 0.0]), WHITE);
        assert_eq!(from_oklch([-0.5, 0.2, 40.0]), BLACK);
        assert_eq!(from_oklch([f32::NAN, f32::NAN, f32::NAN]), BLACK);
        // A full turn of hue is the same colour.
        let red = oklch(Rgb::new(200, 30, 30));
        assert_eq!(
            from_oklch([red[0], red[1], red[2] + 360.0]),
            from_oklch(red)
        );
    }

    #[test]
    fn nearest_is_by_distance_then_by_identifier() {
        // Two blacks: the tie goes to the lower identifier.
        let palette =
            Palette::from_colors(vec![WHITE, BLACK, GREY, BLACK, Rgb::new(120, 120, 120)]);
        assert_eq!(nearest(&palette, BLACK), Some(ColorId(1)));
        assert_eq!(nearest(&palette, Rgb::new(10, 10, 10)), Some(ColorId(1)));
        assert_eq!(nearest(&palette, Rgb::new(121, 121, 121)), Some(ColorId(4)));
        assert_eq!(nearest(&palette, Rgb::new(250, 250, 250)), Some(ColorId(0)));
        assert_eq!(nearest(&Palette::new(), BLACK), None);
        let measured = Nearest::new(&palette);
        assert_eq!(measured.lab(ColorId(1)), Some(oklab(BLACK)));
        assert_eq!(measured.lab(ColorId(5)), None);
        assert_eq!(measured.find_lab(oklab(GREY)), Some(ColorId(2)));
    }
}
