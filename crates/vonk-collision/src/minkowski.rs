use crate::{
    CollisionError, Shape,
    math64::V,
    query::{Result, ValidatedQuery},
};

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Vertex {
    pub a: V,
    pub b: V,
    pub v: V,
}
impl Vertex {
    /// Interpolates the two shape witnesses and their difference with the same simplex weights.
    pub fn blend(points: &[Self], weights: &[f64]) -> Self {
        let mut out = Self::default();
        for (p, &w) in points.iter().zip(weights) {
            out.a = out.a + p.a * w;
            out.b = out.b + p.b * w;
            out.v = out.v + p.v * w;
        }
        out
    }
}

pub(crate) struct Pair<'a, const D: usize> {
    pub a: &'a dyn Shape<D>,
    pub b: &'a dyn Shape<D>,
    pub shift: V,
    pub direction: V,
    pub tolerance: f64,
    pub limit: usize,
}
impl<'a, const D: usize> Pair<'a, D> {
    /// Sets the separation tolerance from the larger shape extent.
    ///
    /// # Errors
    ///
    /// Returns an error if either shape lacks representable bounds.
    pub fn new(
        query: ValidatedQuery<'_>,
        a: &'a dyn Shape<D>,
        b: &'a dyn Shape<D>,
    ) -> Result<Self> {
        let q = query.settings();
        let [lo, hi] = a.bounds().ok_or(CollisionError::Unrepresentable)?.limits();
        let [min, max] = b.bounds().ok_or(CollisionError::Unrepresentable)?.limits();
        let scale = (hi - lo).len().max((max - min).len());
        Ok(Self {
            a,
            b,
            shift: V::ZERO,
            direction: (min + max - lo - hi) * 0.5,
            tolerance: q.absolute + scale * q.relative,
            limit: q.max_iterations,
        })
    }
    /// Returns opposing world-space witnesses and their difference, including the shift of shape A.
    ///
    /// # Errors
    ///
    /// Rejects an invalid direction or an unrepresentable support point.
    pub fn support(&self, direction: V) -> Result<Vertex> {
        let n = direction.unit().ok_or(CollisionError::InvalidInput)?;
        let a = self.a.support(n).ok_or(CollisionError::Unrepresentable)? + self.shift;
        let b = self.b.support(-n).ok_or(CollisionError::Unrepresentable)?;
        Ok(Vertex { a, b, v: a - b })
    }
}
