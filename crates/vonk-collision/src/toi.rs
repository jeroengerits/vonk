use crate::{
    CollisionError, CollisionPair, Penetration, Shape, ShapeHit, SpatialQuery as Query,
    TimeOfImpact, advancement, math64::V, minkowski::Pair, query::Result, shapes::Bounds,
};
use std::any::Any;
use vonk_geometry::{Aabb2, Aabb3, Circle, Sphere};
use vonk_math::{Point2, Point3};

/// Returns an analytic hit or miss, or no answer when the pair needs iterative advancement.
fn analytic<const D: usize>(a: &dyn Shape<D>, b: &dyn Shape<D>, v: V) -> Option<Option<f64>> {
    let a = a as &dyn Any;
    let b = b as &dyn Any;
    macro_rules! cast {
        ($t:ty) => {
            if let (Some(x), Some(y)) = (a.downcast_ref::<$t>(), b.downcast_ref::<$t>()) {
                return Some(x.shape_cast_f64(y, v.array()));
            }
        };
    }
    cast!(Circle);
    cast!(Sphere);
    cast!(Aabb2);
    cast!(Aabb3);
    None
}

/// Places coincident witnesses on the shared patch of the translated boxes at contact.
fn box_contact<const D: usize>(a: Bounds, b: Bounds, relative: V, db: V) -> Penetration<D> {
    let [l, h] = a.limits().map(|x| x + relative);
    let [m, k] = b.limits();
    let mut normal = V::ZERO;
    let mut depth = f64::INFINITY;
    let mut p = V::ZERO;
    for i in 0..D {
        p.0[i] = (l.0[i].max(m.0[i]) + h.0[i].min(k.0[i])) * 0.5;
        for (gap, n) in [
            (h.0[i] - m.0[i], V::AXES[i]),
            (k.0[i] - l.0[i], -V::AXES[i]),
        ] {
            if gap < depth {
                depth = gap;
                normal = n;
            }
        }
    }
    let p = p + db;
    Penetration {
        a: p.array(),
        b: p.array(),
        normal: normal.array(),
        depth: 0.,
    }
}

/// Encloses a full translation, rounding bounds outward and including query tolerance.
///
/// # Errors
///
/// Rejects invalid settings, nonfinite motion or unavailable shape bounds.
fn swept<const D: usize>(q: &Query, a: &dyn Shape<D>, d: [f64; D]) -> Result<[[f32; D]; 2]> {
    q.validate()?;
    d.into_iter()
        .all(f64::is_finite)
        .ok_or(CollisionError::InvalidInput)?;
    let [lo, hi] = a.bounds().ok_or(CollisionError::Unrepresentable)?.limits();
    let eps = q.absolute + q.relative * (hi - lo).len();
    let mut out = [[0.; D]; 2];
    for (i, x) in d.into_iter().enumerate() {
        let l = lo.0[i] + x.min(0.) - eps;
        let h = hi.0[i] + x.max(0.) + eps;
        let (u, v) = (l as f32, h as f32);
        out[0][i] = if f64::from(u) > l { u.next_down() } else { u };
        out[1][i] = if f64::from(v) < h { v.next_up() } else { v };
    }
    Ok(out)
}
impl Query {
    /// Bounds the entire planar translation, including contact tolerance.
    ///
    /// # Errors
    /// Rejects invalid motion or bounds outside the geometry coordinate range.
    pub fn swept_bounds2(&self, a: &dyn Shape<2>, d: [f64; 2]) -> Result<Aabb2> {
        let [lo, hi] = swept(self, a, d)?;
        Aabb2::try_new(Point2::from_array(lo), Point2::from_array(hi))
            .ok_or(CollisionError::Unrepresentable)
    }
    /// Bounds the entire spatial translation, including contact tolerance.
    ///
    /// # Errors
    /// Rejects invalid motion or bounds outside the geometry coordinate range.
    pub fn swept_bounds3(&self, a: &dyn Shape<3>, d: [f64; 3]) -> Result<Aabb3> {
        let [lo, hi] = swept(self, a, d)?;
        Aabb3::try_new(Point3::from_array(lo), Point3::from_array(hi))
            .ok_or(CollisionError::Unrepresentable)
    }
    /// Casts A by a full displacement against stationary B.
    ///
    /// # Errors
    /// Propagates errors from [`Self::time_of_impact`].
    pub fn shape_cast<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        d: [f64; D],
        b: &dyn Shape<D>,
    ) -> Result<Option<ShapeHit<D>>> {
        Ok(self.time_of_impact(a, d, b, [0.; D])?.map(|h| ShapeHit {
            fraction: h.time,
            contact: h.contact,
        }))
    }
    /// Casts A against stationary B using a full [`vonk_math::Vector2`] or [`vonk_math::Vector3`] displacement.
    ///
    /// Components widen to `f64` before the query. A miss returns `Ok(None)`.
    ///
    /// # Errors
    /// Propagates [`Self::shape_cast`] failures, including nonfinite displacements.
    pub fn shape_cast_vector<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        displacement: impl Into<[f32; D]>,
        b: &dyn Shape<D>,
    ) -> Result<Option<ShapeHit<D>>> {
        self.shape_cast(a, displacement.into().map(f64::from), b)
    }

    /// Finds first contact under fixed orientations and constant linear motion.
    ///
    /// # Errors
    /// Rejects invalid motion and reports inconclusive iterative casts.
    pub fn time_of_impact<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        da: [f64; D],
        b: &dyn Shape<D>,
        db: [f64; D],
    ) -> Result<Option<TimeOfImpact<D>>> {
        let query = self.validate()?;
        let (da, db) = (V::from(da), V::from(db));
        let v = da - db;
        v.0.into_iter()
            .all(f64::is_finite)
            .ok_or(CollisionError::InvalidInput)?;
        let Some(hit) = analytic(a, b, v) else {
            v.len().is_finite().ok_or(CollisionError::InvalidInput)?;
            return advancement::advance(query, Pair::new(query, a, b)?, v, db);
        };
        let Some(time) = hit else { return Ok(None) };
        let contact = if time == 0. {
            query.penetration(a, b)?
        } else if let (Some((x, r)), Some((y, s))) = (a.ball(), b.ball()) {
            let n = (y - x - v * time)
                .unit()
                .or_else(|| v.unit())
                .ok_or(CollisionError::Stalled)?;
            Some(Penetration {
                a: (x + n * r + da * time).array(),
                b: (y - n * s + db * time).array(),
                normal: n.array(),
                depth: 0.,
            })
        } else {
            a.axis_box()
                .zip(b.axis_box())
                .map(|(x, y)| box_contact(x, y, v * time, db * time))
        };
        Ok(Some(TimeOfImpact { time, contact }))
    }
    /// Selects the lowest pair ID within the time tolerance of the first hit.
    ///
    /// # Errors
    /// Rejects invalid fractions and unordered or repeated object IDs in a pair.
    pub fn earliest_hit<const D: usize>(
        &self,
        hits: impl IntoIterator<Item = (CollisionPair, TimeOfImpact<D>)>,
    ) -> Result<Option<(CollisionPair, TimeOfImpact<D>)>> {
        self.validate()?;
        let hits: Vec<_> = hits.into_iter().collect();
        select_earliest(&hits, self.time_tolerance)
    }
    /// Selects the first impact across candidates, ignoring confirmed misses.
    ///
    /// # Errors
    /// Propagates any failed candidate because it could precede the selected hit.
    pub fn first_impact<const D: usize>(
        &self,
        candidates: impl IntoIterator<Item = (CollisionPair, Result<Option<TimeOfImpact<D>>>)>,
    ) -> Result<Option<(CollisionPair, TimeOfImpact<D>)>> {
        let mut hits = vec![];
        for (p, result) in candidates {
            if let Some(h) = result? {
                hits.push((p, h));
            }
        }
        self.validate()?;
        select_earliest(&hits, self.time_tolerance)
    }
}

/// Selects by pair order among hits within tolerance of the earliest hit time.
///
/// # Errors
///
/// Rejects unordered or repeated object IDs and times outside the finite unit interval.
fn select_earliest<const D: usize>(
    hits: &[(CollisionPair, TimeOfImpact<D>)],
    tolerance: f64,
) -> Result<Option<(CollisionPair, TimeOfImpact<D>)>> {
    let mut first = 1_f64;
    for (pair, hit) in hits {
        if pair.a >= pair.b || !(0.0..=1.).contains(&hit.time) {
            return Err(CollisionError::InvalidInput);
        }
        first = first.min(hit.time);
    }
    Ok(hits
        .iter()
        .filter(|(_, hit)| hit.time - first <= tolerance)
        .min_by_key(|(pair, _)| *pair)
        .copied())
}
