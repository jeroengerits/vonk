use crate::{math64::V, sat::Poly};
use vonk_geometry::{
    Aabb2, Aabb3, BoundingVolume, Capsule2, Capsule3, Circle, Cone, ConvexPolygon,
    ConvexPolyhedron, Cylinder, Ellipse, Ellipsoid, Obb2, Obb3, Ray2, Ray3, Sphere, SupportMap,
};
use vonk_math::{UnitVector2, UnitVector3, Vector2, Vector3};

pub enum Kind {
    Poly(Poly),
    Ball(V, f64),
    Smooth,
}
#[derive(Clone, Copy)]
pub enum Bounds {
    Two(Aabb2),
    Three(Aabb3),
}
impl Bounds {
    /// Tests closed-box intersection; both bounds must belong to the same query dimension.
    pub fn overlaps(self, b: Self) -> bool {
        match (self, b) {
            (Self::Two(a), Self::Two(b)) => a.intersects(b),
            (Self::Three(a), Self::Three(b)) => a.intersects(b),
            _ => unreachable!(),
        }
    }
    /// Widens the minimum and maximum corners to the common collision coordinate type.
    pub fn limits(self) -> [V; 2] {
        match self {
            Self::Two(b) => [V::from(b.min().to_array()), V::from(b.max().to_array())],
            Self::Three(b) => [V::from(b.min().to_array()), V::from(b.max().to_array())],
        }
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
/// A supported convex geometry type in the specified dimension.
pub trait Shape<const D: usize>: Data {}

/// A validated ray from the geometry library.
pub trait CollisionRay<const D: usize>: Copy {
    /// Evaluates a point at the given signed world distance.
    fn at(self, distance: f64) -> [f64; D];
}
macro_rules! mapped_support {
    ($vector:ident, $unit:ident) => {
        /// Converts a working-precision direction to the geometry type's validated support direction.
        fn support(&self, n: V) -> Option<V> {
            let direction = $vector::from_array(n.array().map(|x| x as f32));
            let unit = $unit::try_new(direction)?;
            self.support_point(unit).map(|p| V::from(p.to_array()))
        }
    };
}

macro_rules! shapes {
    (
        $d:literal, $v:ident, $u:ident, $ray:ident, $a:ident, $o:ident,
        $ball:ident, $bounds:ident, $matrix:ident, $hull:ident, $($smooth:ident),+
    ) => {
        impl CollisionRay<$d> for $ray {
            /// Evaluates a ray witness at signed world distance before narrowing any coordinates.
            fn at(self, distance: f64) -> [f64; $d] {
                let origin = V::from(self.origin().to_array());
                let direction = V::from(self.direction().to_array());
                (origin + direction * distance).array()
            }
        }
        impl Shape<$d> for $a {}
        impl Shape<$d> for $o {}
        impl Shape<$d> for $ball {}
        impl Shape<$d> for $hull {}

        impl Data for $a {
            /// Exposes the exact axis-aligned box to analytic query dispatch.
            fn axis_box(&self) -> Option<Bounds> {
                Some(Bounds::$bounds(*self))
            }
            /// Uses the box itself as its enclosing bound.
            fn bounds(&self) -> Option<Bounds> {
                self.axis_box()
            }
            /// Uses the coordinate axes as face normals when building box contact features.
            fn kind(&self) -> Kind {
                let [lo, hi] = Bounds::$bounds(*self).limits();
                Kind::Poly(Poly::cuboid((lo + hi) * 0.5, (hi - lo) * 0.5, V::AXES, $d))
            }
            /// Selects a corner by the sign of each directional component.
            fn support(&self, n: V) -> Option<V> {
                let [lo, hi] = Bounds::$bounds(*self).limits();
                Some(V(std::array::from_fn(|i| {
                    if n.0[i] > 0. { hi.0[i] } else { lo.0[i] }
                })))
            }
        }

        impl Data for $o {
            /// Returns world-axis bounds when all rotated extrema are representable.
            fn bounds(&self) -> Option<Bounds> {
                self.bounding_volume().map(Bounds::$bounds)
            }
            /// Builds box support features in the shape's rotated local frame.
            fn kind(&self) -> Kind {
                let rows = self.rotation().$matrix().to_array();
                let mut axes = V::AXES;
                for i in 0..$d {
                    let column: [f32; $d] = std::array::from_fn(|j| rows[j][i]);
                    axes[i] = V::from(column).unit().unwrap_or(V::AXES[i]);
                }
                let center = V::from(self.center().to_array());
                let half_extents = V::from(self.half_extents().to_array());
                Kind::Poly(Poly::cuboid(center, half_extents, axes, $d))
            }
            mapped_support!($v, $u);
        }

        impl Data for $ball {
            /// Encloses the center and radius when the extrema fit in geometry coordinates.
            fn bounds(&self) -> Option<Bounds> {
                self.bounding_volume().map(Bounds::$bounds)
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

        impl Data for $hull {
            /// Encloses all hull vertices for tolerance and candidate calculations.
            fn bounds(&self) -> Option<Bounds> {
                self.bounding_volume().map(Bounds::$bounds)
            }
            /// Exposes convex boundary features to the separating-axis and clipping queries.
            fn kind(&self) -> Kind {
                Kind::Poly(Poly::from(self))
            }
            mapped_support!($v, $u);
        }
        $(
            impl Shape<$d> for $smooth {}
            impl Data for $smooth {
                /// Uses the smooth primitive's enclosing geometry box when representable.
                fn bounds(&self) -> Option<Bounds> {
                    self.bounding_volume().map(Bounds::$bounds)
                }
                /// Selects support-based queries for a primitive without polyhedral features.
                fn kind(&self) -> Kind {
                    Kind::Smooth
                }
                mapped_support!($v, $u);
            }
        )+
    };
}
shapes!(
    2,
    Vector2,
    UnitVector2,
    Ray2,
    Aabb2,
    Obb2,
    Circle,
    Two,
    to_matrix2,
    ConvexPolygon,
    Capsule2,
    Ellipse
);
shapes!(
    3,
    Vector3,
    UnitVector3,
    Ray3,
    Aabb3,
    Obb3,
    Sphere,
    Three,
    to_matrix3,
    ConvexPolyhedron,
    Capsule3,
    Ellipsoid,
    Cylinder,
    Cone
);
