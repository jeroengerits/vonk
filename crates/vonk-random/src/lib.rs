//! Reproducible `SplitMix64` draws and shuffles for simulation.
//!
//! Keep presentation draws on a separate stream so visual effects cannot
//! change replay results. This generator is unsuitable for security purposes.
//!
//! Use `Random::shuffle` to permute an existing deck once. Use `ShuffleBag` for
//! successive rounds and `peek` to show the next draw without consuming it.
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

/// A `SplitMix64` stream whose entire position fits in one `u64`.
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

    /// Advances once and returns a full-width `SplitMix64` draw.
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
    ///
    /// # Panics
    /// The internal draw requires a nonzero bound. Every prefix visited has
    /// at least two elements, so no slice length can violate this requirement.
    pub fn shuffle<T>(&mut self, values: &mut [T]) {
        for end in (1..values.len()).rev() {
            let index = self.below((end + 1) as u64).expect("nonempty prefix");
            values.swap(end, index as usize);
        }
    }
}

/// Draws every entry once per round, reshuffling the original order at each boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShuffleBag<T, const N: usize> {
    random: Random,
    source: [T; N],
    bag: [T; N],
    next: usize,
}

impl<T: Copy, const N: usize> ShuffleBag<T, N> {
    /// Starts a seeded sequence. A zero-length bag is rejected at compile time.
    pub fn new(seed: u64, source: [T; N]) -> Self {
        const {
            assert!(N > 0);
        }
        let mut random = Random::new(seed);
        let mut bag = source;
        random.shuffle(&mut bag);
        Self {
            random,
            source,
            bag,
            next: 0,
        }
    }

    /// Previews the next draw without advancing the sequence.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_random::ShuffleBag;
    ///
    /// let mut rewards = ShuffleBag::new(42, ["key", "torch"]);
    /// let shown = rewards.peek();
    /// assert_eq!(rewards.peek(), shown);
    /// assert_eq!(rewards.draw(), shown);
    /// ```
    pub fn peek(&self) -> T {
        self.bag[self.next]
    }

    /// Returns the next entry and prepares a fresh round after the last draw.
    pub fn draw(&mut self) -> T {
        let item = self.bag[self.next];
        self.next += 1;
        if self.next == N {
            self.bag = self.source;
            self.random.shuffle(&mut self.bag);
            self.next = 0;
        }
        item
    }
}
