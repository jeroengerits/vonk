use crate::{math64::V, sat::Poly};
use vonk_geometry::{
    Aabb2, BoundingVolume, Capsule2, Circle, ConvexPolygon, Ellipse, Obb2, Ray2, SupportMap,
};
use vonk_math::{UnitVector2, Vector2};

pub trait Planar {}
impl Planar for [(); 2] {}

pub enum Kind {
    Poly(Poly),
    Ball(V, f64),
    Smooth,
}
#[derive(Clone, Copy)]
pub struct Bounds(Aabb2);
impl Bounds {
    pub fn overlaps(self, b: Self) -> bool {
        self.0.intersects(b.0)
    }
    pub fn limits(self) -> [V; 2] {
        [
            V::from(self.0.min().to_array()),
            V::from(self.0.max().to_array()),
        ]
    }
}
pub trait Data: std::any::Any {
    /// Selects the narrow-phase representation used for this shape.
    fn kind(&self) -> Kind;
    /// Returns exact axis-aligned box geometry when available for an analytic query.
    fn axis_box(&self) -> Option<Bounds> {
        None
    }
    /// Returns an enclosing box if its coordinates are representable.
    fn bounds(&self) -> Option<Bounds>;
    /// Returns a farthest point along the supplied unit direction when representable.
    fn support(&self, n: V) -> Option<V>;
    /// Returns exact center and radius for shapes that support analytic ball queries.
    fn ball(&self) -> Option<(V, f64)> {
        None
    }
}
/// A supported convex geometry type in the plane.
pub trait Shape<const D: usize>: Data
where
    [(); D]: Planar,
{
}

/// A validated ray from the geometry library.
pub trait CollisionRay<const D: usize>: Copy
where
    [(); D]: Planar,
{
    /// Evaluates a point at the given signed world distance.
    fn at(self, distance: f64) -> [f64; D];
}
macro_rules! mapped_support {
    () => {
        /// Converts a working-precision direction to the geometry type's validated support direction.
        fn support(&self, n: V) -> Option<V> {
            let direction = Vector2::from_array(n.array().map(|x| x as f32));
            let unit = UnitVector2::try_new(direction)?;
            self.support_point(unit).map(|p| V::from(p.to_array()))
        }
    };
}

impl CollisionRay<2> for Ray2 {
    /// Evaluates a ray witness at signed world distance before narrowing any coordinates.
    fn at(self, distance: f64) -> [f64; 2] {
        let origin = V::from(self.origin().to_array());
        let direction = V::from(self.direction().to_array());
        (origin + direction * distance).array()
    }
}
impl Shape<2> for Aabb2 {}
impl Shape<2> for Obb2 {}
impl Shape<2> for Circle {}
impl Shape<2> for ConvexPolygon {}

impl Data for Aabb2 {
    /// Exposes the exact axis-aligned box to analytic query dispatch.
    fn axis_box(&self) -> Option<Bounds> {
        Some(Bounds(*self))
    }
    /// Uses the box itself as its enclosing bound.
    fn bounds(&self) -> Option<Bounds> {
        self.axis_box()
    }
    /// Uses the coordinate axes as face normals when building box contact features.
    fn kind(&self) -> Kind {
        let [lo, hi] = Bounds(*self).limits();
        Kind::Poly(Poly::rectangle((lo + hi) * 0.5, (hi - lo) * 0.5, V::AXES))
    }
    /// Selects a corner by the sign of each directional component.
    fn support(&self, n: V) -> Option<V> {
        let [lo, hi] = Bounds(*self).limits();
        Some(V(std::array::from_fn(|i| {
            if n.0[i] > 0. { hi.0[i] } else { lo.0[i] }
        })))
    }
}

impl Data for Obb2 {
    /// Returns world-axis bounds when all rotated extrema are representable.
    fn bounds(&self) -> Option<Bounds> {
        self.bounding_volume().map(Bounds)
    }
    /// Builds box support features in the shape's rotated local frame.
    fn kind(&self) -> Kind {
        let rows = self.rotation().to_matrix2().to_array();
        let mut axes = V::AXES;
        for i in 0..2 {
            let column: [f32; 2] = std::array::from_fn(|j| rows[j][i]);
            axes[i] = V::from(column).unit().unwrap_or(V::AXES[i]);
        }
        let center = V::from(self.center().to_array());
        let half_extents = V::from(self.half_extents().to_array());
        Kind::Poly(Poly::rectangle(center, half_extents, axes))
    }
    mapped_support!();
}

impl Data for Circle {
    /// Encloses the center and radius when the extrema fit in geometry coordinates.
    fn bounds(&self) -> Option<Bounds> {
        self.bounding_volume().map(Bounds)
    }
    /// Retains the exact center and radius for ball-specific narrow-phase queries.
    fn kind(&self) -> Kind {
        Kind::Ball(V::from(self.center().to_array()), f64::from(self.radius()))
    }
    /// Supplies center and radius without allocating a support polytope.
    fn ball(&self) -> Option<(V, f64)> {
        Some((V::from(self.center().to_array()), f64::from(self.radius())))
    }
    /// Offsets the center by one radius along the unit query direction.
    fn support(&self, n: V) -> Option<V> {
        Some(V::from(self.center().to_array()) + n * f64::from(self.radius()))
    }
}

impl Data for ConvexPolygon {
    /// Encloses all hull vertices for tolerance and candidate calculations.
    fn bounds(&self) -> Option<Bounds> {
        self.bounding_volume().map(Bounds)
    }
    /// Exposes convex boundary features to the separating-axis and clipping queries.
    fn kind(&self) -> Kind {
        Kind::Poly(Poly::from(self))
    }
    mapped_support!();
}
macro_rules! smooth {
    ($smooth:ident) => {
        impl Shape<2> for $smooth {}
        impl Data for $smooth {
            /// Uses the smooth primitive's enclosing geometry box when representable.
            fn bounds(&self) -> Option<Bounds> {
                self.bounding_volume().map(Bounds)
            }
            /// Selects support-based queries for a primitive without polygonal features.
            fn kind(&self) -> Kind {
                Kind::Smooth
            }
            mapped_support!();
        }
    };
}
smooth!(Capsule2);
smooth!(Ellipse);
