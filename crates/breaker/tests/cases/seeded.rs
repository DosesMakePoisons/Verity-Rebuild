//! The fixed-seed generator for the scans and the answer writer (X12), written here so the tests
//! use no outside code. It is `SplitMix64`, the method the Numbers cases use: the same seed
//! always gives the same numbers, on every machine. Its steps wrap on purpose, since wrapping
//! is how the method is defined; nothing in the breaker is worked this way.

/// A stream of numbers from one fixed seed.
pub(crate) struct Seeded {
    state: u64,
}

impl Seeded {
    /// The stream for `seed`.
    pub(crate) fn new(seed: u64) -> Seeded {
        Seeded { state: seed }
    }

    /// The next 64 bits.
    fn next_bits(&mut self) -> u64 {
        // The method's own constants; wrapping is part of its definition.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// A whole number from `low` to `high`, both included: `low` plus the next 64 bits taken
    /// modulo the width. The callers' bounds are small fixed numbers, so the `low` that stands
    /// in for a failed step is never reached.
    pub(crate) fn within(&mut self, low: i64, high: i64) -> i64 {
        let drawn = i128::from(self.next_bits());
        i128::from(high)
            .checked_sub(i128::from(low))
            .and_then(|gap| gap.checked_add(1))
            .and_then(|width| drawn.checked_rem(width))
            .and_then(|offset| offset.checked_add(i128::from(low)))
            .and_then(|value| i64::try_from(value).ok())
            .unwrap_or(low)
    }

    /// Whether a draw falls in `chance` out of `out_of`.
    pub(crate) fn one_in(&mut self, chance: i64, out_of: i64) -> bool {
        self.within(1, out_of) <= chance
    }
}
