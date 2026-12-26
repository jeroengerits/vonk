use crate::{CollisionRay, Shape, math64::V, sat, shapes::Kind};
use crate::{clipping, manifold};
use crate::{epa, gjk, minkowski::Pair};
use vonk_geometry::RayCast;

/// A query failure carries no conclusion about separation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionError {
    /// Invalid tolerances, coordinates or displacements.
    InvalidInput,
    /// A support point, bound or converted coordinate was outside the finite range.
    Unrepresentable,
    /// No reliable improvement was possible.
    Stalled,
    /// The configured iteration budget ran out.
    IterationLimit,
}
impl std::fmt::Display for CollisionError {
    /// Describes why the query could not establish a geometric result.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidInput => "invalid collision query input",
            Self::Unrepresentable => "collision result exceeds the representable range",
            Self::Stalled => "collision solver could not make progress",
            Self::IterationLimit => "collision solver exhausted its iteration budget",
        })
    }
}
impl std::error::Error for CollisionError {}
pub(crate) type Result<T> = std::result::Result<T, CollisionError>;

/// Query settings in world units, dimensionless ratios and normalized time.
#[derive(Debug, Clone, Copy)]
pub struct Query {
    /// Minimum distance tolerance in world units.
    pub absolute: f64,
    /// Additional tolerance per unit of shape extent.
    pub relative: f64,
    /// Threshold for parallel unit directions.
    pub angular: f64,
    /// Fractional tolerance for simultaneous impacts.
    pub time_tolerance: f64,
    /// Maximum steps per iterative algorithm.
    pub max_iterations: usize,
}
impl Default for Query {
    /// Supplies the tolerances and iteration budget used by an unconfigured query.
    fn default() -> Self {
        Self {
            absolute: 1e-10,
            relative: 2e-7,
            angular: 1e-10,
            time_tolerance: 1e-12,
            max_iterations: 128,
        }
    }
}

/// World-space entry point and distance along a unit ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit<const D: usize> {
    /// Distance from the ray origin.
    pub distance: f64,
    /// World-space hit location.
    pub point: [f64; D],
}
/// First hit of a shape against a stationary target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapeHit<const D: usize> {
    /// Fraction of the input displacement.
    pub fraction: f64,
    /// Contact geometry at impact when available.
    pub contact: Option<Penetration<D>>,
}
/// The first contact of two linearly moving shapes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeOfImpact<const D: usize> {
    /// Normalized time in the closed interval from zero to one.
    pub time: f64,
    /// Contact in the world frame at this time.
    pub contact: Option<Penetration<D>>,
}
/// Object identifiers in ascending order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CollisionPair {
    /// First object ID.
    pub a: u64,
    /// Second object ID.
    pub b: u64,
}
/// A pair of nearest world-space witnesses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosestPoints<const D: usize> {
    /// Nonnegative gap, zero for contact.
    pub distance: f64,
    /// Witness on or in A.
    pub a: [f64; D],
    /// Witness on or in B.
    pub b: [f64; D],
}
/// Minimum translation of B to contact, with paired surface witnesses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Penetration<const D: usize> {
    /// Unit direction in which B can exit A.
    pub normal: [f64; D],
    /// Translation magnitude, zero when touching.
    pub depth: f64,
    /// Surface point on A.
    pub a: [f64; D],
    /// Surface point on B.
    pub b: [f64; D],
}
impl<const D: usize> Penetration<D> {
    /// Returns the world-space displacement that moves B to contact with A.
    #[must_use]
    pub fn translation(&self) -> [f64; D] {
        self.normal.map(|component| component * self.depth)
    }
}

/// Converts a query witness to finite single-precision coordinates if representable.
fn narrow<const D: usize>(values: [f64; D]) -> Result<[f32; D]> {
    if values.iter().all(|v| v.abs() <= f64::from(f32::MAX)) {
        Ok(values.map(|v| v as f32))
    } else {
        Err(CollisionError::Unrepresentable)
    }
}

macro_rules! scene_results {
    ($d:literal, $point:ty, $vector:ty) => {
        impl Penetration<$d> {
            /// Rounds the displacement of B to scene precision after scaling the normal.
            ///
            /// # Errors
            /// Returns [`CollisionError::Unrepresentable`] outside the finite `f32` range.
            pub fn try_translation_vector(&self) -> Result<$vector> {
                narrow(self.translation()).map(<$vector>::from_array)
            }
        }

        impl RayHit<$d> {
            /// Rounds the world-space hit location to scene precision.
            ///
            /// # Errors
            /// Returns [`CollisionError::Unrepresentable`] outside the finite `f32` range.
            pub fn try_point(&self) -> Result<$point> {
                narrow(self.point).map(<$point>::from_array)
            }
        }

        impl ClosestPoints<$d> {
            /// Rounds both witnesses to scene precision in operand order (A, B).
            ///
            /// # Errors
            /// Returns [`CollisionError::Unrepresentable`] if either point exceeds the finite `f32` range.
            pub fn try_points(&self) -> Result<($point, $point)> {
                Ok((
                    <$point>::from_array(narrow(self.a)?),
                    <$point>::from_array(narrow(self.b)?),
                ))
            }
        }
    };
}

scene_results!(2, vonk_math::Point2, vonk_math::Vector2);
scene_results!(3, vonk_math::Point3, vonk_math::Vector3);

/// Classification of a closed shape pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IntersectionResult<const D: usize> {
    /// Includes boundary contact.
    pub intersects: bool,
    /// Present exactly for intersecting pairs.
    pub penetration: Option<Penetration<D>>,
}
/// One pair of world-space anchors on a contact patch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContactPoint<const D: usize> {
    /// Anchor on A.
    pub a: [f64; D],
    /// Anchor on B.
    pub b: [f64; D],
    /// Local overlap along the shared normal.
    pub depth: f64,
    /// Shape-local feature indices in operand order.
    pub features: [usize; 2],
}
/// A bounded set of contacts with a common separation direction.
#[derive(Debug, Clone, PartialEq)]
pub struct ContactManifold<const D: usize> {
    /// Unit separation direction for B.
    pub normal: [f64; D],
    /// At most two anchors in 2D and four in 3D.
    pub contacts: Vec<ContactPoint<D>>,
}

#[derive(Clone, Copy)]
pub(crate) struct ValidatedQuery<'a>(&'a Query);

impl<'a> ValidatedQuery<'a> {
    /// Borrows the settings whose ranges have already been checked for this query.
    pub(crate) fn settings(self) -> &'a Query {
        self.0
    }
}

impl Query {
    /// Checks that tolerances are finite and within their supported ranges.
    ///
    /// # Errors
    ///
    /// Returns an invalid-input error for unsupported tolerances.
    pub(crate) fn validate(&self) -> Result<ValidatedQuery<'_>> {
        if [
            self.absolute,
            self.relative,
            self.angular,
            self.time_tolerance,
        ]
        .iter()
        .any(|&v| !v.is_finite() || v < 0.)
            || self.angular >= 1.
            || self.relative >= 1.
            || self.time_tolerance > 1.
        {
            return Err(CollisionError::InvalidInput);
        }
        Ok(ValidatedQuery(self))
    }
    /// Tests closed shapes for overlap, including touching boundaries.
    ///
    /// # Errors
    /// Returns a query error on invalid settings or inconclusive geometry.
    pub fn intersects<const D: usize>(&self, a: &dyn Shape<D>, b: &dyn Shape<D>) -> Result<bool> {
        self.validate()?.intersects(a, b)
    }
}

impl ValidatedQuery<'_> {
    /// Tests closed overlap, counting touching boundaries as intersecting.
    ///
    /// # Errors
    ///
    /// Propagates errors from support mapping or an inconclusive iterative query.
    fn intersects<const D: usize>(self, a: &dyn Shape<D>, b: &dyn Shape<D>) -> Result<bool> {
        if let (Some(x), Some(y)) = (a.axis_box(), b.axis_box()) {
            return Ok(x.overlaps(y));
        }
        match (a.kind(), b.kind()) {
            (Kind::Poly(x), Kind::Poly(y)) => Ok(sat::test(&x, &y, D, self.0.angular).is_some()),
            (Kind::Circle(x), Kind::Circle(y)) => Ok(x.intersects(y)),
            (Kind::Sphere(x), Kind::Sphere(y)) => Ok(x.intersects(y)),
            _ => {
                let pair = Pair::new(self, a, b)?;
                Ok(gjk::solve(&pair)?.closest.v.len() <= pair.tolerance)
            }
        }
    }
}

impl Query {
    /// Returns the overlap state and its minimum translation when intersecting.
    ///
    /// # Errors
    /// Propagates errors from [`Self::penetration`].
    pub fn intersection<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        b: &dyn Shape<D>,
    ) -> Result<IntersectionResult<D>> {
        let penetration = self.penetration(a, b)?;
        Ok(IntersectionResult {
            intersects: penetration.is_some(),
            penetration,
        })
    }
    /// Finds the first ray entry in world units using the shape's ray query.
    ///
    /// # Errors
    /// Rejects invalid settings and nonfinite hits.
    pub fn ray_cast<const D: usize, R: CollisionRay<D>>(
        &self,
        shape: &impl RayCast<Ray = R>,
        ray: R,
    ) -> Result<Option<RayHit<D>>> {
        self.validate()?;
        let Some(t) = shape.ray_cast(ray) else {
            return Ok(None);
        };
        if !t.is_finite() {
            return Err(CollisionError::Unrepresentable);
        }
        let distance = f64::from(t);
        Ok(Some(RayHit {
            distance,
            point: ray.at(distance),
        }))
    }
    /// Computes the displacement needed to move B out of A.
    ///
    /// # Errors
    /// Reports invalid settings, unavailable support or inconclusive iterations.
    pub fn penetration<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        b: &dyn Shape<D>,
    ) -> Result<Option<Penetration<D>>> {
        self.validate()?.penetration(a, b)
    }
}

impl ValidatedQuery<'_> {
    /// Returns a contact witness for overlapping shapes and `None` for separation.
    ///
    /// # Errors
    ///
    /// Propagates errors from support mapping, clipping or iterative refinement.
    pub(crate) fn penetration<const D: usize>(
        self,
        a: &dyn Shape<D>,
        b: &dyn Shape<D>,
    ) -> Result<Option<Penetration<D>>> {
        match (a.kind(), b.kind()) {
            (Kind::Poly(x), Kind::Poly(y)) => {
                let Some(h) = sat::test(&x, &y, D, self.0.angular) else {
                    return Ok(None);
                };
                let mut p = h.penetration();
                let contacts = clipping::contacts::<D>(&x, &y, &h, self.0.absolute)?;
                if let Some(c) = contacts.iter().max_by(|x, y| x.depth.total_cmp(&y.depth)) {
                    p.a = c.a;
                    p.b = c.b;
                }
                Ok(Some(p))
            }
            (Kind::Circle(_), Kind::Circle(_)) | (Kind::Sphere(_), Kind::Sphere(_)) => {
                if !self.intersects(a, b)? {
                    return Ok(None);
                }
                let (x, r) = a.ball().ok_or(CollisionError::InvalidInput)?;
                let (y, s) = b.ball().ok_or(CollisionError::InvalidInput)?;
                let delta = y - x;
                let depth = (r + s - delta.len()).max(0.);
                let n = delta.unit().unwrap_or(V::AXES[0]);
                Ok(Some(Penetration {
                    depth,
                    normal: n.array(),
                    a: (x + n * r).array(),
                    b: (y - n * s).array(),
                }))
            }
            _ => {
                let pair = Pair::new(self, a, b)?;
                let s = gjk::solve(&pair)?;
                if s.closest.v.len() > pair.tolerance {
                    return Ok(None);
                }
                epa::penetration(&pair, s).map(Some)
            }
        }
    }
}

impl Query {
    /// Returns closest witnesses, coincident within tolerance for overlapping shapes.
    ///
    /// # Errors
    /// Reports invalid settings, unavailable support or inconclusive iterations.
    pub fn distance<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        b: &dyn Shape<D>,
    ) -> Result<ClosestPoints<D>> {
        let query = self.validate()?;
        let mut pair = Pair::new(query, a, b)?;
        let mut s = gjk::solve(&pair)?;
        if s.closest.v.len() <= pair.tolerance && !query.intersects(a, b)? {
            pair.tolerance = s.closest.v.len() * 0.5;
            s = gjk::solve(&pair)?;
            if s.gap <= 0. {
                return Err(CollisionError::Stalled);
            }
        }
        let gap = s.closest.v.len();
        Ok(ClosestPoints {
            distance: if gap <= pair.tolerance { 0. } else { gap },
            a: s.closest.a.array(),
            b: s.closest.b.array(),
        })
    }
    /// Generates a clipped contact patch or one support-based contact.
    ///
    /// # Errors
    /// Reports an inconclusive overlap query or an unrepresentable contact.
    pub fn manifold<const D: usize>(
        &self,
        a: &dyn Shape<D>,
        b: &dyn Shape<D>,
    ) -> Result<Option<ContactManifold<D>>> {
        let query = self.validate()?;
        if let (Kind::Poly(x), Kind::Poly(y)) = (a.kind(), b.kind()) {
            let Some(h) = sat::test(&x, &y, D, self.angular) else {
                return Ok(None);
            };
            let contacts = manifold::reduce(clipping::contacts(
                &x,
                &y,
                &h,
                Pair::new(query, a, b)?.tolerance,
            )?);
            if contacts.is_empty() {
                return Err(CollisionError::Stalled);
            }
            return Ok(Some(ContactManifold {
                normal: h.n.array(),
                contacts,
            }));
        }
        Ok(query.penetration(a, b)?.map(|p| ContactManifold {
            normal: p.normal,
            contacts: vec![ContactPoint {
                a: p.a,
                b: p.b,
                depth: p.depth,
                features: [0, 0],
            }],
        }))
    }
}
