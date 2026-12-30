//! Advance planar bodies with [`step`] or rotating 3D bodies with [`step3`].
//!
//! Use one impulse for a jump and reapply a sustained force on each step. After
//! a rejected step, correct the inputs before retrying because the pending
//! forces remain on the bodies.
//!
//! ```
//! use vonk_physics::{step, Body, Collider};
//! use vonk_math::{Point2, Vector2};
//! let mut bodies = [Body::new(Point2::ORIGIN, Collider::Circle(1.), 2.)];
//! step(&mut bodies, Vector2::new(0., 8.), 0.5)?;
//! assert_eq!(bodies[0].position, Point2::new(0., 2.));
//! # Ok::<(), vonk_collision::CollisionError>(())
//! ```
#![forbid(unsafe_code)]

mod character;
pub use character::{Character3, CharacterConfig, CharacterInput};
mod rigid;
pub use rigid::{Body3, Collider3, Joint3, JointKind, step3, step3_with_joints};
use vonk_collision::{CollisionError, Query, Shape};
use vonk_geometry::{Aabb2, Circle};
use vonk_math::{Point2, Vector2};

/// Geometry centered on a body's position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Collider {
    /// Positive radius.
    Circle(f32),
    /// Positive half-width and half-height of an axis-aligned box.
    Box(Vector2),
}

/// Translational state in world units, seconds and units of mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Center of the collider.
    pub position: Point2,
    /// World units per second. Fixed bodies must have zero velocity.
    pub velocity: Vector2,
    /// Accumulated force cleared after a successful step.
    pub force: Vector2,
    /// Zero fixes the body in place. Positive values enable motion.
    pub mass: f32,
    /// Bounce coefficient in `0..=1`. Contacts use the smaller coefficient.
    pub restitution: f32,
    /// Local dimensions, unaffected by motion.
    pub collider: Collider,
}

enum Geometry {
    Disk(Circle),
    Bounds(Aabb2),
}
impl Geometry {
    fn shape(&self) -> &dyn Shape<2> {
        match self {
            Self::Disk(c) => c,
            Self::Bounds(b) => b,
        }
    }
}

fn finite(v: Vector2) -> bool {
    v.x.is_finite() && v.y.is_finite()
}

impl Body {
    /// Creates a stationary inelastic body. [`step`] validates the complete state.
    pub fn new(position: Point2, collider: Collider, mass: f32) -> Self {
        Self {
            position,
            collider,
            mass,
            velocity: Vector2::ZERO,
            force: Vector2::ZERO,
            restitution: 0.,
        }
    }

    /// Applies an immediate momentum change to a movable body.
    ///
    /// Adds `impulse / mass` to velocity without scaling by the time step.
    /// Fixed bodies ignore impulses. For an acceleration that acts over a
    /// simulation interval, accumulate [`Self::force`] before calling [`step`].
    pub fn impulse(&mut self, impulse: Vector2) {
        if self.mass > 0. {
            self.velocity += impulse / self.mass;
        }
    }

    fn inverse_mass(&self) -> f64 {
        if self.mass == 0. {
            0.
        } else {
            1. / f64::from(self.mass)
        }
    }

    fn geometry(&self) -> Result<Geometry, CollisionError> {
        let p = self.position;
        match self.collider {
            Collider::Circle(r) if r > 0. && r.is_finite() => {
                Circle::try_new(p, r).map(Geometry::Disk)
            }
            Collider::Box(h) if h.x > 0. && h.y > 0. && finite(h) => {
                Aabb2::try_new(p - h, p + h).map(Geometry::Bounds)
            }
            _ => return Err(CollisionError::InvalidInput),
        }
        .ok_or(CollisionError::Unrepresentable)
    }

    fn advance(&mut self, gravity: Vector2, dt: f32) -> Result<(), CollisionError> {
        if !self.mass.is_finite()
            || self.mass < 0.
            || !(0. ..=1.).contains(&self.restitution)
            || !finite(self.velocity)
            || !finite(self.force)
            || !finite(self.position - Point2::ORIGIN)
            || (self.mass == 0. && self.velocity != Vector2::ZERO)
        {
            return Err(CollisionError::InvalidInput);
        }
        if self.mass > 0. {
            self.velocity += (gravity + self.force / self.mass) * dt;
            self.position = self.position + self.velocity * dt;
        }
        self.force = Vector2::ZERO;
        self.geometry()?;
        Ok(())
    }
}

fn resolve(a: &mut Body, b: &mut Body, query: &Query) -> Result<bool, CollisionError> {
    let (ia, ib) = (a.inverse_mass(), b.inverse_mass());
    let inverse_mass_sum = ia + ib;
    if inverse_mass_sum == 0. {
        return Ok(false);
    }
    let Some(hit) = query.penetration(a.geometry()?.shape(), b.geometry()?.shape())? else {
        return Ok(false);
    };
    let [x, y] = hit.normal;
    let speed = (f64::from(b.velocity.x) - f64::from(a.velocity.x)) * x
        + (f64::from(b.velocity.y) - f64::from(a.velocity.y)) * y;
    let bounce = 1. + f64::from(a.restitution.min(b.restitution));
    for (body, weight) in [(a, -ia), (b, ib)] {
        if weight == 0. {
            continue;
        }
        let share = weight / inverse_mass_sum;
        let distance = hit.depth * share;
        body.position = Point2::new(
            (f64::from(body.position.x) + x * distance) as f32,
            (f64::from(body.position.y) + y * distance) as f32,
        );
        if speed < 0. {
            let change = -speed * bounce * share;
            body.velocity = Vector2::new(
                (f64::from(body.velocity.x) + x * change) as f32,
                (f64::from(body.velocity.y) + y * change) as f32,
            );
        }
        if !finite(body.velocity) {
            return Err(CollisionError::Unrepresentable);
        }
        body.geometry()?;
    }
    Ok(true)
}

/// Integrates velocity before position and resolves contacts in slice order.
///
/// Returns the number of touching or overlapping pairs with at least one
/// movable body. Each pair sees the corrections from earlier pairs, so keep
/// slice order stable when replaying a simulation.
///
/// One discrete all-pairs pass suits small scenes. Fast bodies can tunnel and
/// stacked bodies can retain overlap. Use smaller steps for fast motion.
///
/// # Examples
///
/// A successful step clears accumulated forces. Velocity persists into the
/// next step even when no further force is applied.
///
/// ```
/// use vonk_math::{Point2, Vector2};
/// use vonk_physics::{Body, Collider, step};
///
/// let mut bodies = [Body::new(Point2::ORIGIN, Collider::Circle(1.0), 2.0)];
/// bodies[0].force = Vector2::new(8.0, 0.0);
/// step(&mut bodies, Vector2::ZERO, 0.5)?;
/// assert_eq!(bodies[0].force, Vector2::ZERO);
/// step(&mut bodies, Vector2::ZERO, 0.5)?;
/// assert_eq!(bodies[0].position, Point2::new(2.0, 0.0));
/// # Ok::<(), vonk_collision::CollisionError>(())
/// ```
///
/// # Errors
/// Rejects nonfinite state, nonpositive time or dimensions, negative mass,
/// moving fixed bodies and invalid restitution. Geometry and query errors
/// propagate. All bodies retain their original state on error.
pub fn step(bodies: &mut [Body], gravity: Vector2, dt: f32) -> Result<usize, CollisionError> {
    if !finite(gravity) || !dt.is_finite() || dt <= 0. {
        return Err(CollisionError::InvalidInput);
    }
    let mut next = bodies.to_vec();
    for body in &mut next {
        body.advance(gravity, dt)?;
    }
    let query = Query::default();
    let mut contacts = 0;
    let mut remaining = next.as_mut_slice();
    while let Some((a, rest)) = remaining.split_first_mut() {
        for b in &mut *rest {
            contacts += usize::from(resolve(a, b, &query)?);
        }
        remaining = rest;
    }
    bodies.copy_from_slice(&next);
    Ok(contacts)
}
