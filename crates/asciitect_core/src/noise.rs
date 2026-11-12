//! ROLE: The integer arithmetic the motion effects share: a frozen pseudo-random draw, a sine
//! table and a rounded division, so that no float enters an effect.
//! INVARIANTS: Everything here is integer and stateless. The draws and the sine table are
//! frozen: a saved animation replays these exact numbers forever, so neither the mixing nor a
//! table entry may ever change (the frozen test guards it). Rounding is to the nearest, a half
//! going away from zero.

/// A pseudo-random fraction from -1000 to 1000 (both included, in thousandths), fixed by the
/// seed, the cell (`x`, `y`), the frame `step` and the `channel` alone.
///
/// WHY: each input is folded in by an odd multiplier, a rotation and a xor, then a final
/// avalanche spreads every bit, so changing any one input changes the whole result.
pub fn draw(seed: u32, x: i32, y: i32, step: u32, channel: u8) -> i32 {
    let mut h = 0x9E37_79B9_u32;
    for input in [seed, x as u32, y as u32, step, u32::from(channel)] {
        h = (h ^ input).wrapping_mul(0x85EB_CA6B).rotate_left(13) ^ (h >> 15);
        h = h.wrapping_mul(0xC2B2_AE35);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 16;
    (h % 2001) as i32 - 1000
}

/// `1024 x sin(2 pi phase / 256)`: a full turn is 256 phases.
pub fn sine(phase: u8) -> i32 {
    i32::from(SINE[usize::from(phase)])
}

/// `num / den` rounded to the nearest, a half going away from zero. `den` must be positive.
pub fn scaled(num: i64, den: i64) -> i32 {
    debug_assert!(den > 0, "scaled needs a positive divisor");
    let half = den / 2;
    let rounded = if num >= 0 {
        (num + half) / den
    } else {
        (num - half) / den
    };
    rounded as i32
}

/// `round(1024 x sin(2 pi i / 256))`, generated once by a script outside the repository.
static SINE: [i16; 256] = [
    0, 25, 50, 75, 100, 125, 150, 175, 200, 224, 249, 273, 297, 321, 345, 369, 392, 415, 438, 460,
    483, 505, 526, 548, 569, 590, 610, 630, 650, 669, 688, 706, 724, 742, 759, 775, 792, 807, 822,
    837, 851, 865, 878, 891, 903, 915, 926, 936, 946, 955, 964, 972, 980, 987, 993, 999, 1004,
    1009, 1013, 1016, 1019, 1021, 1023, 1024, 1024, 1024, 1023, 1021, 1019, 1016, 1013, 1009, 1004,
    999, 993, 987, 980, 972, 964, 955, 946, 936, 926, 915, 903, 891, 878, 865, 851, 837, 822, 807,
    792, 775, 759, 742, 724, 706, 688, 669, 650, 630, 610, 590, 569, 548, 526, 505, 483, 460, 438,
    415, 392, 369, 345, 321, 297, 273, 249, 224, 200, 175, 150, 125, 100, 75, 50, 25, 0, -25, -50,
    -75, -100, -125, -150, -175, -200, -224, -249, -273, -297, -321, -345, -369, -392, -415, -438,
    -460, -483, -505, -526, -548, -569, -590, -610, -630, -650, -669, -688, -706, -724, -742, -759,
    -775, -792, -807, -822, -837, -851, -865, -878, -891, -903, -915, -926, -936, -946, -955, -964,
    -972, -980, -987, -993, -999, -1004, -1009, -1013, -1016, -1019, -1021, -1023, -1024, -1024,
    -1024, -1023, -1021, -1019, -1016, -1013, -1009, -1004, -999, -993, -987, -980, -972, -964,
    -955, -946, -936, -926, -915, -903, -891, -878, -865, -851, -837, -822, -807, -792, -775, -759,
    -742, -724, -706, -688, -669, -650, -630, -610, -590, -569, -548, -526, -505, -483, -460, -438,
    -415, -392, -369, -345, -321, -297, -273, -249, -224, -200, -175, -150, -125, -100, -75, -50,
    -25,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Captured once from the first implementation; never updated.
    const FROZEN: [i32; 8] = [-168, 530, -274, 248, -29, 716, -276, 316];

    #[test]
    fn sine_hits_the_quarter_turns() {
        assert_eq!(
            [sine(0), sine(64), sine(128), sine(192)],
            [0, 1024, 0, -1024]
        );
        assert_eq!(sine(32), 724);
        for p in 0..=255u8 {
            assert_eq!(sine(p), -sine(p.wrapping_add(128)), "phase {p}");
        }
    }

    #[test]
    fn the_whole_sine_table_is_frozen() {
        // WHY checksums and not a second copy of the table: a copy pasted from the table would
        // follow any edit of it. Captured once from the table (equal to round(1024 sin) on all
        // 256 entries); weighting by position catches a changed entry and two swapped ones, the
        // sum of squares a changed magnitude. Never updated: a Wave GIF depends on every entry.
        let (mut by_position, mut by_square, mut squares) = (0_i64, 0_i64, 0_i64);
        for p in 0..=255u8 {
            let (i, v) = (i64::from(p) + 1, i64::from(sine(p)));
            by_position += i * v;
            by_square += i * i * v;
            squares += v * v;
        }
        assert_eq!(
            (by_position, by_square, squares),
            (-10_679_552, -2_755_324_416, 134_207_748)
        );
        // A quarter turn mirrors the next one.
        for p in 0..=128u8 {
            assert_eq!(sine(p), sine(128 - p), "phase {p}");
        }
    }

    #[test]
    fn scaled_rounds_half_away_from_zero() {
        assert_eq!(
            [
                scaled(1, 2),
                scaled(-1, 2),
                scaled(3, 2),
                scaled(-3, 2),
                scaled(1, 3),
                scaled(0, 5)
            ],
            [1, -1, 2, -2, 0, 0]
        );
        assert_eq!([scaled(-1, 3), scaled(5, 2), scaled(-7, 4)], [0, 3, -2]);
    }

    #[test]
    fn a_draw_stays_in_its_bounds_and_depends_on_every_input() {
        let (mut neg, mut pos) = (false, false);
        let mut count = 0;
        for seed in [0_u32, 1, 77, 999, u32::MAX] {
            for (x, y) in [(0, 0), (5, 9), (-4, 3), (199, 99)] {
                for step in 0..25_u32 {
                    for channel in 0..4_u8 {
                        let d = draw(seed, x, y, step, channel);
                        assert!((-1000..=1000).contains(&d), "{d}");
                        neg |= d < 0;
                        pos |= d > 0;
                        count += 1;
                    }
                }
            }
        }
        assert!(count >= 400 && neg && pos);
        // Each input alone, over a row of 64 values, changes at least one draw.
        let differs = |f: &dyn Fn(u32) -> i32| (1..64).any(|k| f(k) != f(0));
        assert!(differs(&|k| draw(k, 10, 20, 4, 1)), "seed");
        assert!(differs(&|k| draw(3, 10 + k as i32, 20, 4, 1)), "x");
        assert!(differs(&|k| draw(3, 10, 20 + k as i32, 4, 1)), "y");
        assert!(differs(&|k| draw(3, 10, 20, k, 1)), "step");
        assert!(differs(&|k| draw(3, 10, 20, 4, k as u8)), "channel");
        // Both ends of the range are reachable.
        let mut seen = [false; 2];
        for i in 0..400_000_i32 {
            match draw(1, i, 0, 0, 0) {
                -1000 => seen[0] = true,
                1000 => seen[1] = true,
                _ => {}
            }
        }
        assert_eq!(seen, [true, true]);
    }

    #[test]
    fn the_draws_are_frozen() {
        // WHY: saved animations replay these numbers; never update this test.
        let now = [
            draw(0, 0, 0, 0, 0),
            draw(1, 0, 0, 0, 0),
            draw(0, 1, 0, 0, 0),
            draw(0, 0, 1, 0, 0),
            draw(0, 0, 0, 1, 0),
            draw(0, 0, 0, 0, 1),
            draw(999, 199, 99, 499, 1),
            draw(7, -3, -5, 2, 0),
        ];
        assert_eq!(FROZEN, now);
    }
}
