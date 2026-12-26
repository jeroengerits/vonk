//! Unit vectors for operations that require normalized directions.
//!
//! Validate a direction once with `try_new` and pass the unit type to callers
//! that need the invariant. `into_inner` returns the normalized vector for
//! ordinary arithmetic.

use crate::{ApproxEq, Vector2, Vector3, Vector4};
/// A direction normalized to unit length within single-precision rounding.
///
/// # Examples
///
/// ```
/// use vonk_math::{UnitVector2, Vector2};
///
/// let up = UnitVector2::try_new(4.0 * Vector2::Y).ok_or("invalid direction")?;
/// assert_eq!(up.into_inner(), Vector2::Y);
/// assert!(UnitVector2::try_new(Vector2::ZERO).is_none());
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
pub struct Unit<T>(T);
impl<T: Copy> Unit<T> {
    /// Returns a copy of the validated value.
    pub const fn into_inner(self) -> T {
        self.0
    }
}
macro_rules! unit {
    ($name:ident,$v:ident) => {
        #[doc=concat!("Validated unit ",stringify!($v),".")]
        pub type $name = Unit<$v>;
        impl Unit<$v> {
            /// Normalizes finite nonzero inputs, including subnormals.
            pub fn try_new(value: $v) -> Option<Self> {
                value.try_normalize().map(Self)
            }
        }
        crate::comparison::compare!($name, |u: $name| [u.0]);
    };
}
unit!(UnitVector2, Vector2);
unit!(UnitVector3, Vector3);
unit!(UnitVector4, Vector4);
