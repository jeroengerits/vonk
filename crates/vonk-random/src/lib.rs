//! Reproducible SplitMix64 draws and shuffles for simulation.
//!
//! Keep presentation draws on a separate stream so visual effects cannot
//! change replay results. This generator is unsuitable for security purposes.
//!
//! ```
//! use vonk_random::Random;
//!
//! let mut stream = Random::new(42);
//! stream.shuffle(&mut [1, 2, 3]);
//! let mut resumed = Random::new(stream.state());
//! assert_eq!(stream.below(9), resumed.below(9));
//! ```

#![forbid(unsafe_code)]

/// A SplitMix64 stream whose entire position fits in one `u64`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Random {
    state: u64,
}

impl Random {
    /// Starts from any seed, including zero, or resumes from [`Self::state`].
    #[must_use]
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Returns the seed that reproduces the next draw and all subsequent draws.
    #[must_use]
    pub const fn state(&self) -> u64 {
        self.state
    }

    /// Advances once and returns a full-width SplitMix64 draw.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut word = self.state;
        word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        word ^ (word >> 31)
    }

    /// Samples uniformly from `0..bound`, returning `None` for zero without advancing.
    ///
    /// A positive bound consumes at least one draw, including when `bound` is one.
    pub fn below(&mut self, bound: u64) -> Option<u64> {
        // Skipping the first 2^64 mod bound words leaves equally many of each residue.
        let threshold = bound.wrapping_neg().checked_rem(bound)?;
        loop {
            let draw = self.next_u64();
            if draw >= threshold {
                return Some(draw % bound);
            }
        }
    }

    /// Applies a descending Fisher–Yates shuffle in place.
    ///
    /// Slices shorter than two consume no draws.
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for end in (1..values.len()).rev() {
            let index = self.below((end + 1) as u64).expect("nonempty prefix");
            values.swap(end, index as usize);
        }
    }
}
