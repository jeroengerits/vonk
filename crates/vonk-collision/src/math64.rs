use std::ops::{Add, Mul, Neg, Sub};

/// Planar queries embed their vectors in the XY plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub [f64; 3]);

impl V {
    pub const ZERO: Self = Self([0.; 3]);
    pub const AXES: [Self; 3] = [Self([1., 0., 0.]), Self([0., 1., 0.]), Self([0., 0., 1.])];
    /// Widens input coordinates, padding a planar vector with a zero third component.
    pub fn from<const D: usize, T: Into<f64> + Copy>(a: [T; D]) -> Self {
        let mut v = Self::ZERO;
        for (x, y) in v.0.iter_mut().zip(a) {
            *x = y.into();
        }
        v
    }
    /// Returns the leading coordinates for the requested query dimension.
    pub fn array<const D: usize>(self) -> [f64; D] {
        std::array::from_fn(|i| self.0[i])
    }
    /// Computes the signed scalar projection product in working precision.
    pub fn dot(self, b: Self) -> f64 {
        self.0[0] * b.0[0] + self.0[1] * b.0[1] + self.0[2] * b.0[2]
    }
    /// Returns the right-handed normal scaled by the spanned parallelogram area.
    pub fn cross(self, b: Self) -> Self {
        let [x, y, z] = self.0;
        let [u, v, w] = b.0;
        Self([y * w - z * v, z * u - x * w, x * v - y * u])
    }
    /// Returns Euclidean length in query coordinates.
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    /// Returns a unit direction only for a finite, nonzero length.
    pub fn unit(self) -> Option<Self> {
        let l = self.len();
        (l > 0. && l.is_finite()).then(|| self * (1. / l))
    }
    /// Rotates the planar component clockwise by a quarter turn and clears the third component.
    pub fn perp(self) -> Self {
        Self([self.0[1], -self.0[0], 0.])
    }
}
impl Add for V {
    type Output = Self;
    /// Adds corresponding working-precision coordinates without narrowing the witnesses.
    fn add(self, b: Self) -> Self {
        Self(std::array::from_fn(|i| self.0[i] + b.0[i]))
    }
}
impl Sub for V {
    type Output = Self;
    /// Returns the directed difference in the common three-component query frame.
    fn sub(self, b: Self) -> Self {
        self + (-b)
    }
}
impl Mul<f64> for V {
    type Output = Self;
    /// Scales all working coordinates, including displacement along the query direction.
    fn mul(self, b: f64) -> Self {
        Self(self.0.map(|x| x * b))
    }
}
impl Neg for V {
    type Output = Self;
    /// Reverses direction without changing the query frame.
    fn neg(self) -> Self {
        self * (-1.)
    }
}
