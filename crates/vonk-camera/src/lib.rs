#![doc = include_str!("../README.md")]

use vonk_math::{Matrix4, Point3, Projection3, Radians, Vector3};

/// Selects how an orbit distance determines the visible area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Projection {
    /// Full vertical span equals the camera's distance in world units.
    Orthographic,
    /// Vertical field of view, strictly between zero and π radians.
    Perspective(Radians),
}

/// A right-handed camera orbiting a world-space target with Y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrbitCamera {
    target: Point3,
    yaw: Radians,
    pitch: Radians,
    distance: f32,
    min: f32,
    max: f32,
}

impl OrbitCamera {
    /// Starts on the target's positive Z axis, looking along negative Z.
    ///
    /// Returns `None` unless all inputs are finite and `0 < min ≤ distance ≤ max`.
    pub fn new(target: Point3, distance: f32, min: f32, max: f32) -> Option<Self> {
        (target.to_vector().is_finite()
            && min > 0.
            && min <= distance
            && distance <= max
            && max.is_finite())
        .then_some(Self {
            target,
            yaw: Radians::ZERO,
            pitch: Radians::ZERO,
            distance,
            min,
            max,
        })
    }

    /// Returns the world-space point at the center of the view.
    pub const fn target(&self) -> Point3 {
        self.target
    }

    /// Returns the eye-to-target distance in world units.
    pub const fn distance(&self) -> f32 {
        self.distance
    }

    /// Moves the target and eye together by a world-space displacement.
    ///
    /// Returns `None` without moving if the new target is nonfinite.
    pub fn pan(&mut self, offset: Vector3) -> Option<()> {
        let target = self.target + offset;
        if !target.to_vector().is_finite() {
            return None;
        }
        self.target = target;
        Some(())
    }

    /// Adds angular deltas, clamping elevation to ±89 degrees to avoid the poles.
    ///
    /// Positive yaw turns the eye from +Z toward +X. Positive pitch raises it.
    /// Returns `None` without changing either angle for nonfinite deltas or yaw overflow.
    pub fn orbit(&mut self, yaw: Radians, pitch: Radians) -> Option<()> {
        let yaw = self.yaw.to_radians() + yaw.to_radians();
        if !yaw.is_finite() || !pitch.to_radians().is_finite() {
            return None;
        }
        let limit = Radians::from_degrees(89.).to_radians();
        self.yaw = Radians::new(yaw);
        self.pitch =
            Radians::new((self.pitch.to_radians() + pitch.to_radians()).clamp(-limit, limit));
        Some(())
    }

    /// Adds world units to the distance, clamping to the inclusive bounds.
    ///
    /// Negative deltas zoom in. Nonfinite deltas return `None` without moving.
    pub fn zoom(&mut self, delta: f32) -> Option<()> {
        if !delta.is_finite() {
            return None;
        }
        self.distance = (self.distance + delta).clamp(self.min, self.max);
        Some(())
    }

    /// Maps the target to `(0, 0, -distance)` in camera space.
    ///
    /// Returns `None` if the translation overflows the matrix's `f32` range.
    pub fn view(&self) -> Option<Matrix4> {
        let view = Matrix4::from_translation(Vector3::new(0., 0., -self.distance))
            * Matrix4::from_angle_x(self.pitch)
            * Matrix4::from_angle_y(Radians::new(-self.yaw.to_radians()))
            * Matrix4::from_translation(-self.target.to_vector());
        view.is_finite().then_some(view)
    }

    /// Maps camera space to clip space with depth from zero to W.
    ///
    /// Requires positive `aspect` (width / height) and `0 ≤ near < far` in world
    /// units. Perspective also requires `near > 0` and a field of view in `(0, π)`.
    /// Returns `None` for invalid or nonfinite inputs or unrepresentable projections.
    pub fn projection(
        &self,
        mode: Projection,
        aspect: f32,
        near: f32,
        far: f32,
    ) -> Option<Matrix4> {
        if !aspect.is_finite() || aspect <= 0. || !far.is_finite() {
            return None;
        }
        let projection = match mode {
            Projection::Perspective(fov) => Projection3::perspective(fov, aspect, near, far),
            Projection::Orthographic => {
                let h = self.distance * 0.5;
                let w = h * aspect;
                Projection3::orthographic(-w, w, -h, h, near, far)
            }
        };
        projection.map(Projection3::to_matrix4)
    }
}
