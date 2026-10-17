//! ROLE: The chance of the engine: a small seeded generator, which the dice of the settings and
//! the variants draw from, and the hash that gives every cell of a drawing a number of its own.
//! INVARIANTS: Integer arithmetic only, wrapping where it can overflow, so that a seed gives the
//! same numbers on x86_64 and on wasm32, and in every later version: a seed typed in by the user
//! has to bring the same draw back. A number drawn depends on the seed and on how many numbers
//! were drawn before it, on nothing else.

#![cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the engine that calls the selection, which reads the hash of a cell, comes in the next task of the plan"
    )
)]

/// A generator of 64-bit numbers: SplitMix64 (Steele, Lea and Flood), a counter that steps by a
/// constant and is mixed, at each step, by two multiplications and three shifts.
///
/// WHY: eight lines, no table, the same on every target, and good enough for the draw of a few
/// settings and for a variant a cell: any seed, 0 included, gives a sequence that looks random.
pub(crate) struct SplitMix64(u64);

impl SplitMix64 {
    /// The generator that starts from `seed`.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(GOLDEN);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number from 0 to `bound - 1`, taken from exactly one draw; `bound` must not be 0 (it
    /// would give 0).
    ///
    /// WHY: the high half of the 128-bit product of a draw and the bound, not a remainder: the
    /// high bits of the generator are its best, and the product spreads them evenly over the
    /// bound. It is off by at most one draw in `2^64 / bound`, far beyond what a die of a few
    /// faces can show, and it takes one draw whatever the draw is, so that a section of the
    /// dice always uses the same number of them.
    pub fn below(&mut self, bound: u64) -> u64 {
        debug_assert!(bound > 0, "a die has at least one face");
        ((u128::from(self.next_u64()) * u128::from(bound)) >> 64) as u64
    }
}

/// The step of the counter SplitMix64 walks along: 2^64 over the golden ratio, odd, so that the
/// counter goes through every 64-bit number before it repeats.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// A number of its own for cell (`x`, `y`) of a drawing under `seed`: the same three give the
/// same number, and a change of any of them changes about half the bits.
///
/// WHY: two rounds of the generator. The first turns the seed into a key that no other seed
/// shares (the finaliser is a bijection); the second starts from that key combined with the
/// position of the cell, one number each, and mixes it all the way down. A hash of `x` and `y`
/// alone would give the same pattern whatever the seed.
pub(crate) fn cell_hash(seed: u32, x: u32, y: u32) -> u64 {
    let key = SplitMix64::new(u64::from(seed)).next_u64();
    SplitMix64::new(key ^ (u64::from(x) << 32 | u64::from(y))).next_u64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_gives_the_numbers_of_its_authors() {
        // The first numbers of the reference implementation started from 0, as published, and
        // from 1234567, as computed by an independent implementation.
        let mut zero = SplitMix64::new(0);
        let got: Vec<u64> = (0..5).map(|_| zero.next_u64()).collect();
        assert_eq!(
            got,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F,
                0xF88B_B8A8_724C_81EC,
                0x1B39_896A_51A8_749B,
            ]
        );
        let mut other = SplitMix64::new(1_234_567);
        let got: Vec<u64> = (0..3).map(|_| other.next_u64()).collect();
        assert_eq!(
            got,
            [
                0x599E_D017_FB08_FC85,
                0x2C73_F084_5854_0FA5,
                0x883E_BCE5_A3F2_7C77
            ]
        );
    }

    #[test]
    fn below_takes_one_draw_and_stays_under_its_bound() {
        let mut dice = SplitMix64::new(7);
        let got: Vec<u64> = (0..12).map(|_| dice.below(10)).collect();
        assert_eq!(got, [3, 0, 9, 5, 4, 2, 4, 3, 1, 4, 1, 9]);

        // One draw each: after `below`, the generator is where one `next_u64` leaves it.
        let (mut one, mut two) = (SplitMix64::new(99), SplitMix64::new(99));
        let _ = one.below(5);
        let _ = two.next_u64();
        assert_eq!(one.next_u64(), two.next_u64());

        // A bound of 1 is always 0; the greatest bound still stays under it.
        let mut dice = SplitMix64::new(3);
        assert!((0..50).all(|_| dice.below(1) == 0));
        assert!((0..50).all(|_| dice.below(u64::MAX) < u64::MAX));
    }

    #[test]
    fn below_reaches_every_number_about_as_often() {
        let mut dice = SplitMix64::new(2026);
        let mut seen = [0_u32; 7];
        for _ in 0..7000 {
            seen[dice.below(7) as usize] += 1;
        }
        // 1000 each on average; a fair die strays by about 29 (one deviation), so 150 is far.
        for (number, &count) in seen.iter().enumerate() {
            assert!(count.abs_diff(1000) < 150, "{number} came {count} times");
        }
    }

    #[test]
    fn cell_hash_is_stable() {
        // Fixed by an independent implementation: a seed brings the same cells' chance back in
        // every version.
        assert_eq!(cell_hash(0, 0, 0), 0xA706_DD2F_4D19_7E6F);
        assert_eq!(cell_hash(1, 2, 3), 0x7035_435F_94B9_9176);
        assert_eq!(cell_hash(0xDEAD_BEEF, 4000, 123_456), 0xD3C0_32C6_939C_A9BD);
    }

    #[test]
    fn cell_hash_tells_cells_and_seeds_apart() {
        // A cell, its neighbours and the same cell under other seeds all get different numbers.
        let mut seen: Vec<u64> = Vec::new();
        for seed in 0..4 {
            for y in 0..16 {
                for x in 0..16 {
                    seen.push(cell_hash(seed, x, y));
                }
            }
        }
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 4 * 16 * 16);
        // x and y are not interchangeable.
        assert_ne!(cell_hash(5, 1, 2), cell_hash(5, 2, 1));
    }

    #[test]
    fn a_change_of_one_input_bit_changes_about_half_the_bits() {
        // Averaged over many inputs, flipping any one bit of the seed, the column or the row
        // flips 32 of the 64 bits of the hash: a hash of neighbouring cells is not a pattern.
        for (what, flip) in [
            ("seed", (1_u32 << 0, 0_u32, 0_u32)),
            ("seed high", (1 << 31, 0, 0)),
            ("x", (0, 1, 0)),
            ("x high", (0, 1 << 20, 0)),
            ("y", (0, 0, 1)),
            ("y high", (0, 0, 1 << 20)),
        ] {
            let mut flipped = 0_u32;
            let samples = 2000_u32;
            for i in 0..samples {
                let (seed, x, y) = (i * 7919, i % 97, i / 97);
                let before = cell_hash(seed, x, y);
                let after = cell_hash(seed ^ flip.0, x ^ flip.1, y ^ flip.2);
                flipped += (before ^ after).count_ones();
            }
            let mean = f64::from(flipped) / f64::from(samples);
            assert!((mean - 32.0).abs() < 1.0, "{what}: {mean} bits flip");
        }
    }
}
