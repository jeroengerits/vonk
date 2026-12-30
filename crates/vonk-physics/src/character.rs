//! Kinematic motion against stationary snapshots of oriented box colliders.
use crate::{Body3, Collider3};
use vonk_collision::CollisionError as Error;
use vonk_math::{Point3, Vector3 as V};

/// Dimensions and movement limits in world units and seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterConfig {
    /// Half width along both horizontal axes.
    pub radius: f32,
    /// Total height of the upright box.
    pub height: f32,
    /// Maximum step up or down while supported.
    pub step_height: f32,
    /// Maximum walkable inclination from horizontal in degrees, below 90.
    pub slope_degrees: f32,
    /// Positive downward acceleration.
    pub gravity: f32,
    /// Initial upward speed of a grounded jump.
    pub jump_speed: f32,
}
impl Default for CharacterConfig {
    fn default() -> Self {
        Self {
            radius: 0.3,
            height: 1.8,
            step_height: 0.35,
            slope_degrees: 45.,
            gravity: 20.,
            jump_speed: 6.,
        }
    }
}

/// One fixed tick of game input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharacterInput {
    /// Requested world-space velocity in the XZ plane, with zero Y.
    pub velocity: V,
    /// A jump press for this tick. Ignored in flight.
    pub jump: bool,
}

/// Replay state for an upright, Y-up character.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Character3 {
    /// Center of the bottom face.
    pub feet: Point3,
    /// Signed upward velocity.
    pub vertical_speed: f32,
    /// Walkable support detected at the end of the last step.
    pub grounded: bool,
}

const EPS: f32 = 0.00002;
#[derive(Clone, Copy)]
struct Hit {
    fraction: f32,
    normal: V,
}
struct Course<'a> {
    bodies: &'a [Body3],
    half: V,
    minimum_y: f32,
}
impl Course<'_> {
    fn sweep(&self, feet: Point3, delta: V) -> Result<Option<Hit>, Error> {
        let center = feet + V::Y * self.half.y;
        if !center.to_vector().is_finite() || !(center + delta).to_vector().is_finite() {
            return Err(Error::Unrepresentable);
        }
        let mut nearest = None;
        for body in self.bodies {
            let Collider3::Box(h) = body.collider else {
                return Err(Error::InvalidInput);
            };
            if !h.is_finite()
                || h.x <= 0.
                || h.y <= 0.
                || h.z <= 0.
                || !body.position.to_vector().is_finite()
            {
                return Err(Error::InvalidInput);
            }
            let offset = center - body.position;
            let basis = [V::X, V::Y, V::Z];
            let axes = basis.map(|v| body.orientation * v);
            let mut enter = f32::NEG_INFINITY;
            let mut exit = f32::INFINITY;
            let mut normal = V::ZERO;
            let mut embedded = true;
            // Translation leaves all separating axes fixed throughout the sweep.
            let cross = basis.into_iter().flat_map(|u| axes.map(|v| u.cross(v)));
            for axis in basis.into_iter().chain(axes).chain(cross) {
                if axis.dot(axis) < 1e-12 {
                    continue;
                }
                let n = axis.normalize();
                let extent = self.half.x * n.x.abs()
                    + self.half.y * n.y.abs()
                    + self.half.z * n.z.abs()
                    + h.x * n.dot(axes[0]).abs()
                    + h.y * n.dot(axes[1]).abs()
                    + h.z * n.dot(axes[2]).abs();
                let d = n.dot(offset);
                let v = n.dot(delta);
                if !extent.is_finite() || !d.is_finite() || !v.is_finite() {
                    return Err(Error::Unrepresentable);
                }
                let gap = d.abs() - extent;
                if gap >= -EPS {
                    embedded = false;
                    if d.signum() * v >= -1e-7 {
                        exit = -1.;
                        break;
                    }
                }
                if v == 0. {
                    continue;
                }
                let sign = v.signum();
                let start = (-sign * extent - d) / v;
                if start > enter {
                    enter = start;
                    normal = -sign * n;
                }
                exit = exit.min((sign * extent - d) / v);
            }
            if embedded {
                return Err(Error::InvalidInput);
            }
            if exit > 0.
                && enter < exit
                && enter <= 1.
                && nearest.is_none_or(|hit: Hit| enter.max(0.) < hit.fraction)
            {
                nearest = Some(Hit {
                    fraction: enter.max(0.),
                    normal,
                });
            }
        }
        Ok(nearest)
    }

    fn ground(&self, p: Point3, drop: f32) -> Result<Option<Point3>, Error> {
        let down = -V::Y * drop;
        Ok(self
            .sweep(p, down)?
            .filter(|h| h.normal.y >= self.minimum_y)
            .map(|h| p + down * h.fraction))
    }

    fn walk(&self, mut p: Point3, mut motion: V, step: f32) -> Result<Point3, Error> {
        for _ in 0..6 {
            if motion.length() < 1e-7 {
                break;
            }
            let Some(hit) = self.sweep(p, motion)? else {
                return Ok(p + motion);
            };
            p = p + motion * hit.fraction;
            motion *= 1. - hit.fraction;
            let n = hit.normal;
            if n.y >= self.minimum_y {
                motion.y = -(n.x * motion.x + n.z * motion.z) / n.y;
                continue;
            }
            if step > 0. && n.y.abs() < EPS && self.sweep(p, V::Y * step)?.is_none() {
                let raised = p + V::Y * step;
                let across = V::new(motion.x, 0., motion.z);
                if self.sweep(raised, across)?.is_none()
                    && let Some(top) = self.ground(raised + across, step + EPS)?
                    && top.y > p.y + EPS
                {
                    return Ok(top);
                }
            }
            let Some(wall) = V::new(n.x, 0., n.z).try_normalize() else {
                break;
            };
            motion = motion - wall * motion.dot(wall);
            motion.y = 0.;
        }
        Ok(p)
    }
}

impl Character3 {
    /// Sweeps against box bodies in slice order and commits one fixed tick.
    ///
    /// Supply the same ordered snapshots, configuration, commands and step
    /// duration for replay. Bodies receive no impulses. Up to six horizontal
    /// contacts are resolved per tick; leftover motion is then discarded.
    ///
    /// # Errors
    /// Invalid dimensions, unsupported colliders, initial penetration, invalid
    /// commands and unrepresentable motion leave the character unchanged.
    pub fn step(
        &mut self,
        bodies: &[Body3],
        config: CharacterConfig,
        input: CharacterInput,
        dt: f32,
    ) -> Result<(), Error> {
        let CharacterConfig {
            radius,
            height,
            step_height,
            slope_degrees,
            gravity,
            jump_speed,
        } = config;
        if ![dt, radius, height, gravity]
            .into_iter()
            .all(|v| v > 0. && v.is_finite())
            || ![step_height, jump_speed]
                .into_iter()
                .all(|v| v >= 0. && v.is_finite())
            || !(0.0..90.).contains(&slope_degrees)
            || !self.vertical_speed.is_finite()
            || !input.velocity.is_finite()
            || input.velocity.y != 0.
        {
            return Err(Error::InvalidInput);
        }
        let course = Course {
            bodies,
            half: V::new(radius, height * 0.5, radius),
            minimum_y: slope_degrees.to_radians().cos(),
        };
        let mut p = self.feet;
        let mut speed = self.vertical_speed;
        let supported = speed <= 0. && course.ground(p, EPS * 4.)?.is_some();
        if supported {
            speed = if input.jump { jump_speed } else { 0. };
        }
        let step = if supported && speed == 0. {
            step_height
        } else {
            0.
        };
        p = course.walk(p, input.velocity * dt, step)?;
        let mut grounded = false;
        if supported
            && speed == 0.
            && let Some(surface) = course.ground(p, step + 4. * EPS)?
        {
            p = surface;
            grounded = true;
        } else {
            speed -= gravity * dt;
            let vertical = V::Y * (speed * dt);
            if let Some(hit) = course.sweep(p, vertical)? {
                p = p + vertical * hit.fraction;
                grounded = hit.normal.y >= course.minimum_y;
                if speed < 0. && !grounded {
                    let slide =
                        (vertical - hit.normal * vertical.dot(hit.normal)) * (1. - hit.fraction);
                    let next = course.sweep(p, slide)?;
                    p = p + slide * next.map_or(1., |h| h.fraction);
                    grounded = next.is_some_and(|h| h.normal.y >= course.minimum_y);
                }
                if grounded || speed > 0. {
                    speed = 0.;
                }
            } else {
                p = p + vertical;
            }
        }
        course.sweep(p, V::ZERO)?;
        *self = Self {
            feet: p,
            vertical_speed: speed,
            grounded,
        };
        Ok(())
    }
}
