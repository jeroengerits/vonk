use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub [f64; 2]);

impl V {
    pub const ZERO: Self = Self([0.; 2]);
    pub const AXES: [Self; 2] = [Self([1., 0.]), Self([0., 1.])];
    pub fn from<T: Into<f64>>(a: [T; 2]) -> Self {
        Self(a.map(Into::into))
    }
    pub fn array(self) -> [f64; 2] {
        self.0
    }
    /// Computes the signed scalar projection product in working precision.
    pub fn dot(self, b: Self) -> f64 {
        self.0[0] * b.0[0] + self.0[1] * b.0[1]
    }
    pub fn cross(self, b: Self) -> f64 {
        self.0[0] * b.0[1] - self.0[1] * b.0[0]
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
    /// Rotates the planar component clockwise by a quarter turn.
    pub fn perp(self) -> Self {
        Self([self.0[1], -self.0[0]])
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
    /// Returns the directed difference in the common query frame.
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
