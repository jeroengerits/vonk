use vonk_collision::{CollisionError as Error, SpatialQuery};
use vonk_geometry::{Obb3, Sphere};
use vonk_math::{Point3, Radians, Rotation3, Vector3 as V};

/// Uniform solid centered at the body's center of mass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Collider3 {
    /// Positive radius.
    Sphere(f32),
    /// Positive local half-extents.
    Box(V),
}

/// A rigid body with world-space velocities and loads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body3 {
    /// Center of mass.
    pub position: Point3,
    /// Local-to-world rotation.
    pub orientation: Rotation3,
    /// Linear velocity in units per second.
    pub velocity: V,
    /// World rotation axis times radians per second.
    pub angular_velocity: V,
    /// Force consumed by the next successful step.
    pub force: V,
    /// Torque consumed by the next successful step.
    pub torque: V,
    /// Solid used for contacts and inertia.
    pub collider: Collider3,
    /// Positive mass, or zero for a stationary obstacle.
    pub mass: f32,
    /// Nonnegative Coulomb coefficient. Pairs use the geometric mean.
    pub friction: f32,
    /// Bounce coefficient in `0..=1`. Pairs use the larger value.
    pub restitution: f32,
}

impl Body3 {
    /// Starts at rest with friction 0.5 and no bounce. Validation occurs on use.
    pub fn new(position: Point3, collider: Collider3, mass: f32) -> Self {
        Self {
            position,
            orientation: Rotation3::IDENTITY,
            velocity: V::ZERO,
            angular_velocity: V::ZERO,
            force: V::ZERO,
            torque: V::ZERO,
            collider,
            mass,
            friction: 0.5,
            restitution: 0.,
        }
    }

    fn inertia(&self) -> Result<V, Error> {
        if !self.position.to_vector().is_finite()
            || !self.velocity.is_finite()
            || !self.angular_velocity.is_finite()
            || !self.force.is_finite()
            || !self.torque.is_finite()
            || !self.mass.is_finite()
            || self.mass < 0.
            || !self.friction.is_finite()
            || self.friction < 0.
            || !(0.0..=1.).contains(&self.restitution)
            || (self.mass == 0. && (self.velocity != V::ZERO || self.angular_velocity != V::ZERO))
        {
            return Err(Error::InvalidInput);
        }
        let unit = match self.collider {
            Collider3::Sphere(r) if r > 0. && r.is_finite() => V::ONE * (0.4 * r * r),
            Collider3::Box(h) if h.is_finite() && h.x > 0. && h.y > 0. && h.z > 0. => {
                let s = h.component_mul(h);
                V::new(s.y + s.z, s.x + s.z, s.x + s.y) / 3.
            }
            _ => return Err(Error::InvalidInput),
        };
        if self.mass == 0. {
            return Ok(V::ZERO);
        }
        let inverse = V::ONE.component_div(unit * self.mass);
        if !inverse.is_finite() || !self.inv_mass().is_finite() || inverse.to_array().contains(&0.)
        {
            return Err(Error::Unrepresentable);
        }
        Ok(inverse)
    }

    fn inv_mass(&self) -> f32 {
        if self.mass == 0. {
            0.
        } else {
            self.mass.recip()
        }
    }

    fn spin(&self, inverse: V, momentum: V) -> V {
        self.orientation * inverse.component_mul(self.orientation.inverse() * momentum)
    }

    fn kick(&mut self, inverse: V, r: V, j: V) {
        if self.mass > 0. {
            self.velocity += j * self.inv_mass();
            self.angular_velocity += self.spin(inverse, r.cross(j));
        }
    }

    /// Applies a world impulse at a world point. Fixed obstacles stay still.
    ///
    /// # Errors
    /// Invalid bodies, nonfinite arguments or overflow leave the body unchanged.
    pub fn impulse_at(&mut self, impulse: V, point: Point3) -> Result<(), Error> {
        if !point.to_vector().is_finite() || !impulse.is_finite() {
            return Err(Error::InvalidInput);
        }
        let mut next = *self;
        next.kick(self.inertia()?, point - self.position, impulse);
        let _ = next.inertia()?;
        *self = next;
        Ok(())
    }

    fn integrate(&mut self, g: V, dt: f32, inverse: V) -> Result<(), Error> {
        if self.mass > 0. {
            self.velocity += (g + self.force * self.inv_mass()) * dt;
            self.position = self.position + self.velocity * dt;
            let momentum = self.orientation
                * (self.orientation.inverse() * self.angular_velocity).component_div(inverse)
                + self.torque * dt;
            let w = self.spin(inverse, momentum);
            if w.length() > 0. {
                let delta = Rotation3::try_from_axis_angle(w, Radians::new(w.length() * dt))
                    .ok_or(Error::Unrepresentable)?;
                self.orientation = delta * self.orientation;
            }
            self.angular_velocity = self.spin(inverse, momentum);
        }
        self.force = V::ZERO;
        self.torque = V::ZERO;
        let _ = self.inertia()?;
        Ok(())
    }
}

/// A persistent joint between two distinct indices in the slice passed to [`step3_with_joints`].
///
/// Keep the body order stable or remap both indices. Directly connected
/// bodies do not collide with one another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint3 {
    /// Indices of A and B, in either order.
    pub bodies: [usize; 2],
    /// Anchor offsets from each center of mass, in each body's local space.
    pub anchors: [V; 2],
    /// Motion permitted between the anchors.
    pub kind: JointKind,
}

/// Constraints on a pair of local anchors.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JointKind {
    /// Coincident anchors with all relative rotation locked.
    Fixed {
        /// Target orientation of B in A's frame: `a.orientation.inverse() * b.orientation`.
        relative: Rotation3,
    },
    /// Rigid rod with freely rotating ends.
    Distance {
        /// Nonnegative distance in world units. Zero acts as a ball joint.
        length: f32,
    },
    /// Coincident anchors with one free axis.
    Hinge {
        /// Nonzero rotation axis in A's local frame.
        axis: V,
        /// Orientation of B in A's frame at zero twist.
        relative: Rotation3,
        /// Inclusive signed minimum and maximum twist in radians within `[-π, π]`.
        /// Use `None` for unlimited rotation.
        limits: Option<[f32; 2]>,
    },
    /// Axial spring with viscous damping.
    Spring {
        /// Nonnegative rest length in world units.
        length: f32,
        /// Positive force per unit extension.
        stiffness: f32,
        /// Nonnegative force per unit relative speed.
        damping: f32,
    },
}

impl Joint3 {
    fn validate(&self, len: usize) -> Result<(), Error> {
        let [i, j] = self.bodies;
        if i >= len || j >= len || i == j || !self.anchors.into_iter().all(V::is_finite) {
            return Err(Error::InvalidInput);
        }
        let positive = |x: f32| x.is_finite() && x >= 0.;
        let valid = match self.kind {
            JointKind::Fixed { .. } => true,
            JointKind::Distance { length } => positive(length),
            JointKind::Spring {
                length,
                stiffness,
                damping,
            } => positive(length) && positive(stiffness) && stiffness > 0. && positive(damping),
            JointKind::Hinge { axis, limits, .. } => {
                axis.try_normalize().is_some()
                    && limits.is_none_or(|[lo, hi]| {
                        lo >= -std::f32::consts::PI && hi <= std::f32::consts::PI && lo <= hi
                    })
            }
        };
        if valid {
            Ok(())
        } else {
            Err(Error::InvalidInput)
        }
    }

    fn offsets(&self, a: &Body3, b: &Body3) -> (V, V, V) {
        let ra = a.orientation * self.anchors[0];
        let rb = b.orientation * self.anchors[1];
        (ra, rb, (b.position + rb) - (a.position + ra))
    }

    fn project(&self, bodies: &mut [Body3], inv: &[V]) -> Result<(), Error> {
        let [i, j] = self.bodies;
        let [a, b] = bodies
            .get_disjoint_mut([i, j])
            .map_err(|_| Error::InvalidInput)?;
        let sum = a.inv_mass() + b.inv_mass();
        if sum == 0. {
            return Ok(());
        }
        let relative = match self.kind {
            JointKind::Fixed { relative } => Some(relative),
            JointKind::Hinge {
                axis,
                relative,
                limits,
            } => {
                let axis = axis.normalize();
                let angle = twist(a, b, axis, relative);
                let target = limits.map_or(angle, |[lo, hi]| angle.clamp(lo, hi));
                Some(
                    Rotation3::try_from_axis_angle(axis, Radians::new(target))
                        .ok_or(Error::Unrepresentable)?
                        * relative,
                )
            }
            JointKind::Distance { .. } => None,
            JointKind::Spring { .. } => return Ok(()),
        };
        if let Some(target) = relative {
            let error = a.orientation * target * b.orientation.inverse();
            let [x, y, z, w] = error.to_quaternion().to_array();
            let v = V::new(x, y, z);
            if let Some(axis) = v.try_normalize() {
                let angle = 2. * v.length().atan2(w.abs()) * w.signum();
                let ia = axis.dot(a.spin(inv[i], axis));
                let ib = axis.dot(b.spin(inv[j], axis));
                for (body, weight) in [(a as &mut Body3, -ia), (b as &mut Body3, ib)] {
                    if weight != 0. {
                        let delta = Rotation3::try_from_axis_angle(
                            axis,
                            Radians::new(angle * (weight / (ia + ib))),
                        )
                        .ok_or(Error::Unrepresentable)?;
                        body.orientation = delta * body.orientation;
                    }
                }
            }
        }
        let (_, _, gap) = self.offsets(a, b);
        let correction = match self.kind {
            JointKind::Distance { length } => gap - gap.try_normalize().unwrap_or(V::X) * length,
            _ => gap,
        };
        a.position = a.position + correction * (a.inv_mass() / sum);
        b.position = b.position - correction * (b.inv_mass() / sum);
        Ok(())
    }

    fn solve(&self, bodies: &mut [Body3], inv: &[V], dt: f32, load: &mut f32) -> Result<(), Error> {
        let [i, j] = self.bodies;
        let [a, b] = bodies
            .get_disjoint_mut([i, j])
            .map_err(|_| Error::InvalidInput)?;
        let sum = a.inv_mass() + b.inv_mass();
        if sum == 0. {
            return Ok(());
        }
        let (ia, ib) = (inv[i], inv[j]);
        let (ra, rb, gap) = self.offsets(a, b);
        let mut linear = |axis: V, bias: f32, softness: f32| {
            let (x, y) = (ra.cross(axis), rb.cross(axis));
            let effective = sum + x.dot(a.spin(ia, x)) + y.dot(b.spin(ib, y));
            let speed = (b.velocity + b.angular_velocity.cross(rb)
                - a.velocity
                - a.angular_velocity.cross(ra))
            .dot(axis);
            let impulse = -(speed + bias + softness * *load) / (effective + softness);
            if softness > 0. {
                *load += impulse;
            }
            a.kick(ia, ra, -axis * impulse);
            b.kick(ib, rb, axis * impulse);
        };
        match self.kind {
            JointKind::Spring {
                length,
                stiffness,
                damping,
            } => {
                // Implicit spring compliance is shared across passes, so the
                // force does not multiply with the solver iteration count.
                let soft = (dt * (damping + dt * stiffness)).recip();
                if !soft.is_finite() || soft <= 0. {
                    return Err(Error::Unrepresentable);
                }
                let bias = (gap.length() - length) * dt * stiffness * soft;
                linear(gap.try_normalize().unwrap_or(V::X), bias, soft);
                return Ok(());
            }
            JointKind::Distance { length } if length > 0. => {
                linear(gap.try_normalize().unwrap_or(V::X), 0., 0.);
                return Ok(());
            }
            _ => {
                for axis in [V::X, V::Y, V::Z] {
                    linear(axis, 0., 0.);
                }
            }
        }
        let hinge = if let JointKind::Hinge {
            axis,
            relative,
            limits,
        } = self.kind
        {
            let local = axis.normalize();
            Some((a.orientation * local, twist(a, b, local, relative), limits))
        } else {
            None
        };
        let mut angular = |axis: V, limits: Option<(f32, [f32; 2])>| {
            let speed = (b.angular_velocity - a.angular_velocity).dot(axis);
            if let Some((angle, [lo, hi])) = limits
                && !((angle <= lo + 1e-5 && speed < 0.) || (angle >= hi - 1e-5 && speed > 0.))
            {
                return;
            }
            let (x, y) = (a.spin(ia, axis), b.spin(ib, axis));
            let impulse = speed / axis.dot(x + y);
            a.angular_velocity += x * impulse;
            b.angular_velocity -= y * impulse;
        };
        if let Some((axis, angle, limits)) = hinge {
            let tangent = axis
                .cross(if axis.x.abs() < 0.8 { V::X } else { V::Y })
                .normalize();
            angular(tangent, None);
            angular(axis.cross(tangent), None);
            if let Some(bounds) = limits {
                angular(axis, Some((angle, bounds)));
            }
        } else if matches!(self.kind, JointKind::Fixed { .. }) {
            for axis in [V::X, V::Y, V::Z] {
                angular(axis, None);
            }
        }
        Ok(())
    }
}

fn twist(a: &Body3, b: &Body3, axis: V, relative: Rotation3) -> f32 {
    let q = a.orientation.inverse() * b.orientation * relative.inverse();
    let [x, y, z, w] = q.to_quaternion().to_array();
    let along = V::new(x, y, z).dot(axis);
    2. * (along * w.signum()).atan2(w.abs())
}

struct Hit {
    normal: V,
    depth: f32,
    points: Vec<Point3>,
}

// The closest point is the sphere witness direction except inside the box,
// where the nearest exit face gives a finite normal even at the center.
fn box_ball(a: &Body3, h: V, b: &Body3, r: f32) -> Option<Hit> {
    let p = a.orientation.inverse() * (b.position - a.position);
    let q = p.clamp(-h, h);
    let d = p - q;
    let distance = d.length();
    if distance > r {
        return None;
    }
    let (axis, depth, point) = if distance > 0. {
        (d / distance, r - distance, q)
    } else {
        let gap = h - p.abs();
        let (axis, extra) = if gap.x <= gap.y && gap.x <= gap.z {
            (V::X, gap.x)
        } else if gap.y <= gap.z {
            (V::Y, gap.y)
        } else {
            (V::Z, gap.z)
        };
        let n = if axis.dot(p) < 0. { -axis } else { axis };
        (n, r + extra, p + n * extra)
    };
    Some(Hit {
        normal: a.orientation * axis,
        depth,
        points: vec![a.position + a.orientation * point],
    })
}

fn contact(a: &Body3, b: &Body3) -> Result<Option<Hit>, Error> {
    use Collider3::{Box, Sphere as Ball};
    let query = SpatialQuery::default();
    let manifold = match (a.collider, b.collider) {
        (Box(h), Ball(r)) => return Ok(box_ball(a, h, b, r)),
        (Ball(r), Box(h)) => {
            return Ok(box_ball(b, h, a, r).map(|hit| Hit {
                normal: -hit.normal,
                ..hit
            }));
        }
        (Box(x), Box(y)) => query.manifold(
            &Obb3::try_new(a.position, x, a.orientation).ok_or(Error::InvalidInput)?,
            &Obb3::try_new(b.position, y, b.orientation).ok_or(Error::InvalidInput)?,
        )?,
        (Ball(x), Ball(y)) => query.manifold(
            &Sphere::try_new(a.position, x).ok_or(Error::InvalidInput)?,
            &Sphere::try_new(b.position, y).ok_or(Error::InvalidInput)?,
        )?,
    };
    Ok(manifold.map(|m| Hit {
        normal: V::from_array(m.normal.map(|x| x as f32)),
        depth: m.contacts.iter().map(|p| p.depth as f32).fold(0., f32::max),
        points: m
            .contacts
            .iter()
            .map(|p| {
                Point3::ORIGIN
                    + V::from_array(std::array::from_fn(|i| ((p.a[i] + p.b[i]) * 0.5) as f32))
            })
            .collect(),
    }))
}

struct Constraint {
    i: usize,
    j: usize,
    ra: V,
    rb: V,
    n: V,
    target: f32,
    load: f32,
    drag: V,
}
impl Constraint {
    fn relative(&self, a: &Body3, b: &Body3) -> V {
        b.velocity + b.angular_velocity.cross(self.rb)
            - a.velocity
            - a.angular_velocity.cross(self.ra)
    }
    fn solve(&mut self, bodies: &mut [Body3], inv: &[V]) {
        let (left, right) = bodies.split_at_mut(self.j);
        let (a, b) = (&mut left[self.i], &mut right[0]);
        let (ia, ib) = (inv[self.i], inv[self.j]);
        let effective = |a: &Body3, b: &Body3, axis: V| {
            let x = self.ra.cross(axis);
            let y = self.rb.cross(axis);
            a.inv_mass() + b.inv_mass() + x.dot(a.spin(ia, x)) + y.dot(b.spin(ib, y))
        };
        let change = (self.target - self.relative(a, b).dot(self.n)) / effective(a, b, self.n);
        let load = (self.load + change).max(0.);
        let j = self.n * (load - self.load);
        self.load = load;
        a.kick(ia, self.ra, -j);
        b.kick(ib, self.rb, j);
        let v = self.relative(a, b);
        let slide = v - self.n * v.dot(self.n);
        let tangent = slide.normalize_or_zero();
        let mut drag = self.drag - slide / effective(a, b, tangent);
        let limit = a.friction.sqrt() * b.friction.sqrt() * load;
        if drag.length() > limit {
            drag = drag.normalize_or_zero() * limit;
        }
        let j = drag - self.drag;
        self.drag = drag;
        a.kick(ia, self.ra, -j);
        b.kick(ib, self.rb, j);
    }
}

/// Advances a discrete 3D step and counts touching or overlapping nonfixed pairs.
///
/// Use small fixed intervals in seconds. Fast bodies can tunnel. Twenty-four
/// sequential impulse passes run in slice order. Closing speeds below
/// 0.25 units/s settle without restitution. Fixed-fixed pairs are skipped.
///
/// # Examples
/// ```
/// use vonk_math::{Point3,Vector3};
/// use vonk_physics::{Body3,Collider3,step3};
/// let mut bodies=[Body3::new(Point3::ORIGIN,Collider3::Sphere(1.),1.)];
/// step3(&mut bodies,-Vector3::Y,0.5)?;
/// assert_eq!(bodies[0].position.y,-0.25);
/// # Ok::<(),vonk_collision::CollisionError>(())
/// ```
///
/// # Errors
/// Invalid body properties, nonpositive time, nonfinite inputs, numerical
/// failures and collision errors preserve all bodies and pending loads.
pub fn step3(bodies: &mut [Body3], gravity: V, dt: f32) -> Result<usize, Error> {
    step3_with_joints(bodies, gravity, dt, &[])
}

/// Advances bodies and joints together, returning the number of unlinked contact pairs.
///
/// Use small fixed steps. Anchors are projected after integration and contact
/// correction. Velocity impulses for joints and contacts share 24 passes.
/// Static pairs are skipped. Supply joints in a consistent order each tick.
///
/// # Errors
/// Invalid indices, self-links, invalid parameters and the errors of [`step3`]
/// leave all bodies and pending loads untouched.
pub fn step3_with_joints(
    bodies: &mut [Body3],
    gravity: V,
    dt: f32,
    joints: &[Joint3],
) -> Result<usize, Error> {
    if !dt.is_finite() || dt <= 0. || !gravity.is_finite() {
        return Err(Error::InvalidInput);
    }
    let mut linked = std::collections::BTreeSet::new();
    for joint in joints {
        joint.validate(bodies.len())?;
        let [i, j] = joint.bodies;
        linked.insert((i.min(j), i.max(j)));
    }
    let mut next = bodies.to_vec();
    let inv = next
        .iter()
        .map(Body3::inertia)
        .collect::<Result<Vec<_>, _>>()?;
    for (body, &inverse) in next.iter_mut().zip(&inv) {
        body.integrate(gravity, dt, inverse)?;
    }
    let mut constraints = Vec::new();
    let mut corrections = vec![V::ZERO; next.len()];
    let mut count = 0;
    for (i, a) in next.iter().enumerate() {
        for (j, b) in next.iter().enumerate().skip(i + 1) {
            let sum = a.inv_mass() + b.inv_mass();
            if sum == 0. || linked.contains(&(i, j)) {
                continue;
            }
            let Some(hit) = contact(a, b)? else { continue };
            count += 1;
            let correction = hit.normal * (0.85 * (hit.depth - 0.0001).max(0.) / sum);
            corrections[i] -= correction * a.inv_mass();
            corrections[j] += correction * b.inv_mass();
            let mut points = hit.points;
            // A central constraint carries symmetric loads without introducing
            // a corner-order torque before the edge constraints run.
            if let [w, x, y, z] = points.as_slice() {
                let center = (w.to_vector() + x.to_vector() + y.to_vector() + z.to_vector()) * 0.25;
                points.insert(0, Point3::ORIGIN + center);
            }
            for p in points {
                let mut c = Constraint {
                    i,
                    j,
                    ra: p - a.position,
                    rb: p - b.position,
                    n: hit.normal,
                    target: 0.,
                    load: 0.,
                    drag: V::ZERO,
                };
                let speed = c.relative(a, b).dot(c.n);
                if speed < -0.25 {
                    c.target = -speed * a.restitution.max(b.restitution);
                }
                constraints.push(c);
            }
        }
    }
    if !joints.is_empty() {
        for (b, delta) in next.iter_mut().zip(&mut corrections) {
            b.position = b.position + *delta;
            *delta = V::ZERO;
        }
        for _ in 0..12 {
            for joint in joints {
                joint.project(&mut next, &inv)?;
            }
        }
    }
    let mut loads = vec![0.; joints.len()];
    for _ in 0..24 {
        for c in &mut constraints {
            c.solve(&mut next, &inv);
        }
        for (joint, load) in joints.iter().zip(&mut loads) {
            joint.solve(&mut next, &inv, dt, load)?;
        }
    }
    for (b, delta) in next.iter_mut().zip(corrections) {
        b.position = b.position + delta;
        let _ = b.inertia()?;
    }
    bodies.copy_from_slice(&next);
    Ok(count)
}
