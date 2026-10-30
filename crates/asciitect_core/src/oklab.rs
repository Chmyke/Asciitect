//! ROLE: The colour math the core and the conversion share: sRGB to linear light and back, OKLab,
//! and the hand-written power, cube root and angles they need.
//! INVARIANTS: Only `+`, `-`, `*`, `/` and `sqrt` are used on floats, so a result is the same on
//! every platform (desktop and web give the same GIF). `linear_to_srgb(srgb_to_linear(v)) == v`
//! for all 256 values of `v`.

use std::f64::consts::{LN_2, LOG2_E, SQRT_2};
use std::sync::OnceLock;

/// The two lookup tables of the sRGB transfer curve, built once.
struct SrgbTables {
    /// The linear light of each sRGB byte.
    to_linear: [f32; 256],
    /// `midpoints[i]` lies halfway between `to_linear[i]` and `to_linear[i + 1]`.
    midpoints: [f32; 255],
}

fn srgb_tables() -> &'static SrgbTables {
    static TABLES: OnceLock<SrgbTables> = OnceLock::new();
    TABLES.get_or_init(|| {
        let mut to_linear = [0.0_f32; 256];
        for (byte, slot) in to_linear.iter_mut().enumerate() {
            let c = byte as f64 / 255.0;
            // The standard sRGB transfer function (IEC 61966-2-1).
            let linear = if c <= 0.04045 {
                c / 12.92
            } else {
                pow_f64((c + 0.055) / 1.055, 2.4)
            };
            *slot = linear as f32;
        }
        let mut midpoints = [0.0_f32; 255];
        for (i, slot) in midpoints.iter_mut().enumerate() {
            *slot = (to_linear[i] + to_linear[i + 1]) / 2.0;
        }
        SrgbTables {
            to_linear,
            midpoints,
        }
    })
}

/// The linear light of every sRGB byte, indexed by the byte.
///
/// WHY: a hot loop fetches the table once instead of paying the lazy-initialisation check of
/// `srgb_to_linear` on every pixel.
pub fn srgb_to_linear_table() -> &'static [f32; 256] {
    &srgb_tables().to_linear
}

/// The linear light of an sRGB byte.
pub fn srgb_to_linear(v: u8) -> f32 {
    srgb_to_linear_table()[usize::from(v)]
}

/// The sRGB byte whose linear light is nearest to `v`; a value outside `0..=1` gives 0 or 255,
/// and NaN gives 0. A value exactly halfway between two bytes gives the brighter one.
///
/// WHY: a binary search over the midpoints of the table, not the inverse formula, so that this is
/// the exact inverse of `srgb_to_linear` on the 256 values it can return, whatever rounding the
/// formula would add.
pub fn linear_to_srgb(v: f32) -> u8 {
    let count = srgb_tables().midpoints.partition_point(|&m| m <= v);
    // At most 255 midpoints exist, so `count` fits a byte.
    count as u8
}

/// `x` to the power `y`, for `x >= 0`. A negative or NaN `x` gives NaN; a result too small or
/// too large for an `f32` gives 0 or infinity.
///
/// WHY: the standard `powf` calls the platform's math library, which differs between targets in
/// the last bit; this one is the same everywhere. The work is done in `f64` so that the product
/// `y * log2(x)`, which can reach a few dozen, does not cost the result more than the final
/// rounding to `f32`.
pub fn pow(x: f32, y: f32) -> f32 {
    pow_f64(f64::from(x), f64::from(y)) as f32
}

/// `pow` on `f64`: `exp2(y * log2(x))`, accurate to about 1e-9 relative. `x` must be a normal
/// number (every `f32` is one once widened); a subnormal `f64` is not handled.
fn pow_f64(x: f64, y: f64) -> f64 {
    if x.is_nan() || y.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if y == 0.0 {
        return 1.0;
    }
    if x == 0.0 {
        return if y > 0.0 { 0.0 } else { f64::INFINITY };
    }
    if x.is_infinite() {
        return if y > 0.0 { f64::INFINITY } else { 0.0 };
    }
    exp2(y * log2(x))
}

/// The base 2 logarithm of a finite `x > 0`.
///
/// The exponent comes from the bits, the mantissa is brought to `[1/sqrt(2), sqrt(2))`, and
/// `ln m = 2 * atanh((m - 1) / (m + 1))` is summed as its odd series: the argument stays under
/// 0.172, so seven terms leave an error near 1e-12.
fn log2(x: f64) -> f64 {
    let bits = x.to_bits();
    let mut exponent = ((bits >> 52) & 0x7ff) as i64 - 1023;
    // The mantissa with the exponent of 1.0: a value in [1, 2). Every `f32` is a normal `f64`.
    let mut m = f64::from_bits((bits & 0x000f_ffff_ffff_ffff) | 0x3ff0_0000_0000_0000);
    if m > SQRT_2 {
        m /= 2.0;
        exponent += 1;
    }
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let series = 1.0
        + s2 * (1.0 / 3.0
            + s2 * (1.0 / 5.0
                + s2 * (1.0 / 7.0 + s2 * (1.0 / 9.0 + s2 * (1.0 / 11.0 + s2 * (1.0 / 13.0))))));
    exponent as f64 + 2.0 * s * series * LOG2_E
}

/// Two to the power `t`, as far as the result is an `f32`: below -150 it is 0, above 128 it is
/// infinity.
///
/// The integer part of `t` goes into the exponent bits; the fraction `f` in `[0, 1)` is
/// `2^f = sqrt(2) * exp((f - 1/2) * ln 2)`, with a Taylor series of `exp` on `[-0.35, 0.35]`
/// whose tenth term is under 1e-11.
fn exp2(t: f64) -> f64 {
    if t < -150.0 {
        return 0.0;
    }
    if t > 128.0 {
        return f64::INFINITY;
    }
    let mut whole = t as i64;
    if (whole as f64) > t {
        whole -= 1;
    }
    let r = (t - whole as f64 - 0.5) * LN_2;
    let series = 1.0
        + r * (1.0
            + r * (1.0 / 2.0
                + r * (1.0 / 6.0
                    + r * (1.0 / 24.0
                        + r * (1.0 / 120.0
                            + r * (1.0 / 720.0
                                + r * (1.0 / 5040.0
                                    + r * (1.0 / 40320.0 + r * (1.0 / 362_880.0)))))))));
    // `whole` is in -150..=128, so the biased exponent is a valid normal one.
    let scale = f64::from_bits(((whole + 1023) as u64) << 52);
    SQRT_2 * series * scale
}

/// The cube root of `x`, with its sign. Accurate to a few `f32` ulps; NaN and the infinities
/// come back unchanged.
///
/// WHY: like `pow`, the standard `cbrt` is not promised to agree between platforms. This one
/// starts from the bits (the exponent divided by three, good to about 2%) and polishes with
/// three Newton steps, each of which squares the relative error.
pub fn cbrt(x: f32) -> f32 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    // A subnormal loses the precision the bit trick relies on: lift it by 2^24, whose cube root
    // is exactly 2^8.
    if x.abs() < f32::MIN_POSITIVE {
        return cbrt(x * 16_777_216.0) / 256.0;
    }
    let a = x.abs();
    // log2 of a float is nearly its bits; a third of it is a third of the bits, plus the
    // offset that puts the exponent back: 2/3 of the bits of 1.0.
    let mut y = f32::from_bits(a.to_bits() / 3 + 0x2a55_5555);
    for _ in 0..3 {
        y = (2.0 * y + a / (y * y)) / 3.0;
    }
    if x < 0.0 { -y } else { y }
}

/// A matrix of published decimals, rounded once to `f32` at compile time.
const fn narrow(matrix: [[f64; 3]; 3]) -> [[f32; 3]; 3] {
    let mut out = [[0.0_f32; 3]; 3];
    let mut row = 0;
    while row < 3 {
        let mut column = 0;
        while column < 3 {
            out[row][column] = matrix[row][column] as f32;
            column += 1;
        }
        row += 1;
    }
    out
}

// The four matrices below are Björn Ottosson's, from "A perceptual color space for image
// processing" (2020), digit for digit.

/// From linear sRGB to the cone responses LMS.
const SRGB_TO_LMS: [[f32; 3]; 3] = narrow([
    [0.4122214708, 0.5363325363, 0.0514459929],
    [0.2119034982, 0.6806995451, 0.1073969566],
    [0.0883024619, 0.2817188376, 0.6299787005],
]);

/// From the cube roots of LMS to OKLab.
const LMS_TO_LAB: [[f32; 3]; 3] = narrow([
    [0.2104542553, 0.7936177850, -0.0040720468],
    [1.9779984951, -2.4285922050, 0.4505937099],
    [0.0259040371, 0.7827717662, -0.8086757660],
]);

/// The inverse of `LMS_TO_LAB`.
const LAB_TO_LMS: [[f32; 3]; 3] = narrow([
    [1.0, 0.3963377774, 0.2158037573],
    [1.0, -0.1055613458, -0.0638541728],
    [1.0, -0.0894841775, -1.2914855480],
]);

/// The inverse of `SRGB_TO_LMS`.
const LMS_TO_SRGB: [[f32; 3]; 3] = narrow([
    [4.0767416621, -3.3077115913, 0.2309699292],
    [-1.2684380046, 2.6097574011, -0.3413193965],
    [-0.0041960863, -0.7034186147, 1.7076147010],
]);

fn multiply(matrix: &[[f32; 3]; 3], v: [f32; 3]) -> [f32; 3] {
    matrix.map(|row| row[0] * v[0] + row[1] * v[1] + row[2] * v[2])
}

/// OKLab `[L, a, b]` of a linear sRGB colour: linear to LMS, cube root, then to Lab (Ottosson,
/// 2020). White is `[1, 0, 0]`; the distance between two Labs is close to what an eye sees.
pub fn to_oklab(linear: [f32; 3]) -> [f32; 3] {
    let lms = multiply(&SRGB_TO_LMS, linear);
    multiply(&LMS_TO_LAB, lms.map(cbrt))
}

/// The linear sRGB colour of an OKLab `[L, a, b]`, not clamped to the gamut: a colour made of
/// averaged Labs can fall slightly outside it.
pub fn from_oklab(lab: [f32; 3]) -> [f32; 3] {
    let cube_roots = multiply(&LAB_TO_LMS, lab);
    multiply(&LMS_TO_SRGB, cube_roots.map(|c| c * c * c))
}

/// The squared OKLab distance between two Labs: what "nearest" means between two colours.
pub fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    d[0] * d[0] + d[1] * d[1] + d[2] * d[2]
}

/// The cosine and the sine of an angle in degrees, any angle, accurate to about 1e-15.
///
/// WHY: like `pow`, the standard `sin` and `cos` are not promised to agree between platforms. The
/// angle is brought to `[-45, 45]` degrees around the nearest quarter turn (`round` is exact, so
/// the same everywhere), where Taylor series of eight terms are exact to the last bit of an
/// `f32`, and the quarter turn swaps and signs them.
pub fn cos_sin_degrees(degrees: f64) -> (f64, f64) {
    if !degrees.is_finite() {
        return (f64::NAN, f64::NAN);
    }
    let turns = f64::round(degrees / 360.0);
    let within = degrees - 360.0 * turns;
    let quarter = f64::round(within / 90.0);
    let x = (within - 90.0 * quarter) * (std::f64::consts::PI / 180.0);
    let x2 = x * x;
    // Horner forms of the series of sin (to x^15) and cos (to x^16).
    let mut sin = 0.0;
    let mut cos = 0.0;
    for n in (0..8).rev() {
        let n = n as f64;
        sin = 1.0 - sin * x2 / ((2.0 * n + 2.0) * (2.0 * n + 3.0));
        cos = 1.0 - cos * x2 / ((2.0 * n + 1.0) * (2.0 * n + 2.0));
    }
    let sin = sin * x;
    // `quarter` is -2..=2 once `within` is in [-180, 180].
    match quarter as i64 {
        -2 | 2 => (-cos, -sin),
        -1 => (sin, -cos),
        1 => (-sin, cos),
        _ => (cos, sin),
    }
}

/// The angle of the point (`x`, `y`) from the positive `x` axis, in degrees from 0 (included) to
/// 360 (excluded), turning towards the positive `y` axis; 0 at the origin. Accurate to about
/// 1e-13 degrees.
///
/// WHY: the standard `atan2` is not promised to agree between platforms. The ratio of the smaller
/// to the larger side is at most 1; halving its angle twice (`t / (1 + sqrt(1 + t^2))`) brings it
/// under tan(pi/16), about 0.2, where eleven terms of the series of atan leave less than 1e-17.
pub fn atan2_degrees(y: f64, x: f64) -> f64 {
    if !(x.is_finite() && y.is_finite()) || (x == 0.0 && y == 0.0) {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let mut t = ax.min(ay) / ax.max(ay);
    for _ in 0..2 {
        t /= 1.0 + (1.0 + t * t).sqrt();
    }
    let t2 = t * t;
    let mut series = 0.0;
    for n in (0..11).rev() {
        let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
        series = sign / (2.0 * n as f64 + 1.0) + series * t2;
    }
    let half_pi = std::f64::consts::FRAC_PI_2;
    let mut angle = 4.0 * t * series;
    if ay > ax {
        angle = half_pi - angle;
    }
    if x < 0.0 {
        angle = 2.0 * half_pi - angle;
    }
    let mut degrees = angle * (180.0 / std::f64::consts::PI);
    if y < 0.0 {
        degrees = 360.0 - degrees;
    }
    if degrees >= 360.0 { 0.0 } else { degrees }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(got: f32, want: f32, tolerance: f32, what: &str) {
        assert!(
            (got - want).abs() <= tolerance,
            "{what}: got {got}, want {want} (tolerance {tolerance})"
        );
    }

    #[test]
    fn pow_matches_the_standard_library() {
        for y in [0.1_f32, 0.4167, 1.0, 2.4, 5.0] {
            assert_eq!(pow(0.0, y), 0.0, "pow(0, {y})");
            for i in 1..=1000 {
                let x = i as f32 / 1000.0;
                let want = x.powf(y);
                assert_close(pow(x, y), want, 2e-6 * want, &format!("pow({x}, {y})"));
            }
        }
    }

    #[test]
    fn pow_reaches_beyond_one_and_the_ends_of_the_float_range() {
        for y in [0.4167_f32, 2.4, 5.0] {
            for i in 1..=800 {
                let x = i as f32 / 100.0;
                let want = x.powf(y);
                assert_close(pow(x, y), want, 2e-6 * want, &format!("pow({x}, {y})"));
            }
        }
        assert_eq!(pow(0.0, 0.0), 1.0);
        assert_eq!(pow(0.5, 0.0), 1.0);
        assert_eq!(pow(1.0, 7.3), 1.0);
        assert_eq!(pow(1e-30, 5.0), 0.0, "underflows to zero");
        assert_eq!(pow(1e10, 10.0), f32::INFINITY, "overflows to infinity");
        assert!(pow(-1.0, 2.0).is_nan());
        assert!(pow(f32::NAN, 2.0).is_nan());
    }

    #[test]
    fn cbrt_matches_the_standard_library() {
        for i in -8000..=8000 {
            let x = i as f32 / 1000.0;
            let want = x.cbrt();
            assert_close(cbrt(x), want, 1e-6 * want.abs(), &format!("cbrt({x})"));
        }
        assert_eq!(cbrt(0.0), 0.0);
    }

    #[test]
    fn cbrt_holds_across_magnitudes() {
        let mut x = 1e-37_f32;
        while x < 1e37 {
            for signed in [x, -x] {
                let want = signed.cbrt();
                assert_close(
                    cbrt(signed),
                    want,
                    1e-6 * want.abs(),
                    &format!("cbrt({signed})"),
                );
            }
            x *= 1.7;
        }
        let tiny = 1e-40_f32;
        assert_close(cbrt(tiny), tiny.cbrt(), 1e-6 * tiny.cbrt(), "a subnormal");
        assert!(cbrt(f32::NAN).is_nan());
        assert_eq!(cbrt(f32::INFINITY), f32::INFINITY);
        assert_eq!(cbrt(f32::NEG_INFINITY), f32::NEG_INFINITY);
    }

    #[test]
    fn srgb_round_trips_exactly() {
        for v in 0..=255_u8 {
            assert_eq!(linear_to_srgb(srgb_to_linear(v)), v, "value {v}");
        }
    }

    #[test]
    fn the_srgb_table_follows_the_standard_curve() {
        assert_eq!(srgb_to_linear(0), 0.0);
        assert_eq!(srgb_to_linear(255), 1.0);
        let mut previous = -1.0_f32;
        for v in 0..=255_u8 {
            let c = f64::from(v) / 255.0;
            let want = if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            } as f32;
            let got = srgb_to_linear(v);
            assert_close(got, want, 1e-6 * want, &format!("srgb_to_linear({v})"));
            assert!(got > previous, "the table rises at {v}");
            previous = got;
        }
    }

    #[test]
    fn linear_to_srgb_picks_the_nearest_byte_and_clamps() {
        let (a, b) = (srgb_to_linear(100), srgb_to_linear(101));
        assert_eq!(linear_to_srgb(a + (b - a) * 0.4), 100);
        assert_eq!(linear_to_srgb(a + (b - a) * 0.6), 101);
        assert_eq!(linear_to_srgb(-3.0), 0);
        assert_eq!(linear_to_srgb(0.0), 0);
        assert_eq!(linear_to_srgb(1.0), 255);
        assert_eq!(linear_to_srgb(40.0), 255);
        assert_eq!(linear_to_srgb(f32::NAN), 0);
        assert_eq!(linear_to_srgb(f32::INFINITY), 255);
    }

    #[test]
    fn oklab_matches_the_reference_values() {
        let white = to_oklab([1.0, 1.0, 1.0]);
        for (got, want) in white.into_iter().zip([1.0, 0.0, 0.0]) {
            assert_close(got, want, 1e-4, "white");
        }
        let black = to_oklab([0.0, 0.0, 0.0]);
        assert_eq!(black, [0.0, 0.0, 0.0]);
        // Ottosson, "A perceptual color space for image processing" (2020), the pure sRGB primaries.
        let references = [
            (
                [1.0, 0.0, 0.0],
                [0.627_955_4, 0.224_863_1, 0.125_846_3],
                "red",
            ),
            (
                [0.0, 1.0, 0.0],
                [0.866_439_6, -0.233_887_6, 0.179_498_5],
                "green",
            ),
            (
                [0.0, 0.0, 1.0],
                [0.452_013_7, -0.032_457_0, -0.311_528_1],
                "blue",
            ),
        ];
        for (linear, want, name) in references {
            for (got, want) in to_oklab(linear).into_iter().zip(want) {
                assert_close(got, want, 1e-3, name);
            }
        }
    }

    #[test]
    fn oklab_round_trips() {
        let mut checked = 0;
        for r in 0..10 {
            for g in 0..10 {
                for b in 0..10 {
                    let linear = [r as f32 / 9.0, g as f32 / 9.0, b as f32 / 9.0];
                    let back = from_oklab(to_oklab(linear));
                    for (got, want) in back.into_iter().zip(linear) {
                        assert_close(got, want, 1e-5, &format!("{linear:?}"));
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 1000);
    }

    #[test]
    fn oklab_keeps_a_colour_slightly_out_of_gamut_finite() {
        let lab = to_oklab([-0.01, 0.5, 1.2]);
        assert!(lab.iter().all(|c| c.is_finite()));
        let back = from_oklab(lab);
        for (got, want) in back.into_iter().zip([-0.01, 0.5, 1.2]) {
            assert_close(got, want, 1e-5, "out of gamut");
        }
    }

    #[test]
    fn cos_sin_match_the_standard_library_at_any_angle() {
        for i in -7200..=7200 {
            let degrees = f64::from(i) * 0.37;
            let (cos, sin) = cos_sin_degrees(degrees);
            let radians = degrees.to_radians();
            assert!((cos - radians.cos()).abs() < 1e-12, "cos({degrees})");
            assert!((sin - radians.sin()).abs() < 1e-12, "sin({degrees})");
        }
        assert_eq!(cos_sin_degrees(0.0), (1.0, 0.0));
        assert!(cos_sin_degrees(f64::NAN).0.is_nan());
    }

    #[test]
    fn atan2_matches_the_standard_library_on_every_side() {
        for i in 0..2000 {
            let radians = f64::from(i) * std::f64::consts::TAU / 2000.0;
            for length in [1e-6, 0.3, 1.0, 250.0] {
                let (x, y) = (length * radians.cos(), length * radians.sin());
                let want = y.atan2(x).to_degrees().rem_euclid(360.0);
                let got = atan2_degrees(y, x);
                let gap = (got - want).abs();
                assert!(
                    gap.min(360.0 - gap) < 1e-9,
                    "atan2({y}, {x}): {got}, {want}"
                );
                assert!((0.0..360.0).contains(&got));
            }
        }
        assert_eq!(atan2_degrees(0.0, 0.0), 0.0);
        assert_eq!(atan2_degrees(0.0, 1.0), 0.0);
        assert_eq!(atan2_degrees(1.0, 0.0), 90.0);
        assert_eq!(atan2_degrees(0.0, -1.0), 180.0);
        assert_eq!(atan2_degrees(-1.0, 0.0), 270.0);
    }

    #[test]
    fn distance_is_the_squared_gap() {
        assert_eq!(distance([0.0, 0.0, 0.0], [1.0, 2.0, 2.0]), 9.0);
        assert_eq!(distance([0.5, 0.1, -0.1], [0.5, 0.1, -0.1]), 0.0);
    }
}
