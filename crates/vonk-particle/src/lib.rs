//! Sample independent pixel particles at arbitrary ticks, including during replay.
//!
//! ```
//! let spark = vonk_particle::Particle {origin:[5,9], velocity:[1,-2], lifetime:4};
//! assert_eq!(spark.position(2), Some([7,5]));
//! ```
#![forbid(unsafe_code)]
/// A linear particle with an exclusive lifetime and saturating pixel coordinates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Particle {
    /// Starting x and y.
    pub origin: [i32; 2],
    /// Pixel displacement per tick.
    pub velocity: [i32; 2],
    /// Number of visible ticks.
    pub lifetime: u32,
}
impl Particle {
    /// Returns the position while alive.
    pub fn position(&self, age: u32) -> Option<[i32; 2]> {
        (age < self.lifetime).then(|| {
            std::array::from_fn(|i| {
                let v = i64::from(self.origin[i]) + i64::from(self.velocity[i]) * i64::from(age);
                v.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            })
        })
    }
    /// Recycles at expiry with a per-particle phase offset. Zero lifetime stays invisible.
    pub fn repeating(&self, tick: u64, offset: u32) -> Option<[i32; 2]> {
        let period = u64::from(self.lifetime);
        let age = (tick.checked_rem(period)? + u64::from(offset)) % period;
        self.position(age as u32)
    }
}
