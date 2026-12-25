//! Simple 2D polygons with an implicit closing edge.
//!
//! Supply vertices in perimeter order. Use `Polygon` for a concave outline and
//! `ConvexPolygon` when a query requires convexity. The closing edge connects
//! the last vertex to the first.

use crate::faces::nearer;
use crate::paths::Widen;
use crate::paths::{Wide, on_segment, orient, perimeter_hit};
use crate::traits::adapt;
use crate::{GeometryError, Obb2, Ray2};
use std::cmp::Ordering;
use vonk_math::{Isometry2, Point2, Radians, Rotation2, Vector2};
crate::traits::vertices!(Polygon, Point2, crate::Aabb2, vertices);
crate::traits::vertices!(
    ConvexPolygon,
    Point2,
    crate::Aabb2,
    vertices,
    vonk_math::UnitVector2
);

impl crate::Centroid for Polygon {
    type Point = Point2;
    /// Weights the filled region by signed triangle area, compensating for perimeter winding.
    fn centroid(&self) -> Point2 {
        let p = self.0[0];
        let sum = edges(&self.0).fold(Wide([0.; 2]), |sum, (a, b)| {
            sum + (p.wide() + a.wide() + b.wide()) * orient(p, a, b)
        });
        Point2::from_array((sum * (1. / (3. * self.double_area()))).narrow())
    }
}
impl crate::Centroid for ConvexPolygon {
    type Point = Point2;
    /// Returns the centroid of the filled convex outline rather than its vertex average.
    fn centroid(&self) -> Point2 {
        self.0.centroid()
    }
}
adapt!(borrow Polygon,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,Polygon));
adapt!(borrow ConvexPolygon,point(Point2),contains(Point2),cast(Ray2),pose(Isometry2,ConvexPolygon));

/// Iterates consecutive vertex pairs including the closing edge.
fn edges(points: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    points
        .iter()
        .copied()
        .zip(points.iter().copied().cycle().skip(1))
}

/// Detects intersections of two closed outline edges.
fn crosses(a: Point2, b: Point2, c: Point2, d: Point2) -> bool {
    on_segment(a, b, c)
        || on_segment(a, b, d)
        || on_segment(c, d, a)
        || on_segment(c, d, b)
        || (orient(a, b, c) * orient(a, b, d) < 0. && orient(c, d, a) * orient(c, d, b) < 0.)
}

/// Sorts finite sites by coordinates and selects one input index per distinct point.
///
/// # Errors
///
/// Rejects nonfinite coordinates.
pub(crate) fn sorted_sites(points: &[Point2]) -> Result<Vec<usize>, GeometryError> {
    if points.iter().any(|p| !p.to_vector().is_finite()) {
        return Err(GeometryError::InvalidInput);
    }
    let mut ids: Vec<_> = (0..points.len()).collect();
    ids.sort_by(|&i, &j| {
        let (a, b) = (points[i], points[j]);
        (a.x, a.y)
            .partial_cmp(&(b.x, b.y))
            .unwrap_or(Ordering::Equal)
    });
    ids.dedup_by(|a, b| points[*a] == points[*b]);
    Ok(ids)
}

/// Returns indices of convex boundary corners in perimeter order.
pub(crate) fn hull_indices(points: &[Point2], mut ids: Vec<usize>) -> Vec<usize> {
    let by_y = |&i: &usize, &j: &usize| {
        let (a, b) = (points[i], points[j]);
        (a.y, a.x)
            .partial_cmp(&(b.y, b.x))
            .unwrap_or(Ordering::Equal)
    };
    let Some(pivot) = ids.iter().copied().min_by(by_y) else {
        return ids;
    };
    ids.sort_unstable_by(|&i, &j| {
        // On each ray from the lowest pivot, (y, x) increases with distance.
        orient(points[pivot], points[j], points[i])
            .partial_cmp(&0.)
            .unwrap_or(Ordering::Equal)
            .then_with(|| by_y(&i, &j))
    });
    let mut count = 0;
    for i in 0..ids.len() {
        while count >= 2
            && orient(
                points[ids[count - 2]],
                points[ids[count - 1]],
                points[ids[i]],
            ) <= 0.
        {
            count -= 1;
        }
        ids[count] = ids[i];
        count += 1;
    }
    ids.truncate(count);
    ids
}

/// Returns the predecessor, tip and successor for a candidate ear.
fn tip_triangle(ring: &[usize], i: usize) -> [usize; 3] {
    let n = ring.len();
    [ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]]
}

/// Tests closed containment for a counterclockwise triangle.
fn in_triangle([a, b, c]: [Point2; 3], q: Point2) -> bool {
    orient(a, b, q) >= 0. && orient(b, c, q) >= 0. && orient(c, a, q) >= 0.
}

pub(crate) struct ClipPolygon {
    points: Vec<Wide<2>>,
    scratch: Vec<Wide<2>>,
}

impl ClipPolygon {
    /// Copies a perimeter into working precision for repeated half-plane clipping.
    ///
    /// # Errors
    ///
    /// Reports size overflow if the working buffer cannot be reserved.
    pub(crate) fn new(vertices: &[Point2]) -> Result<Self, GeometryError> {
        let mut points = Vec::new();
        points
            .try_reserve(vertices.len())
            .map_err(|_| GeometryError::SizeOverflow)?;
        points.extend(vertices.iter().map(|p| p.wide()));
        Ok(Self {
            points,
            scratch: Vec::new(),
        })
    }

    /// Keeps the portion on the nonnegative side of the supplied affine boundary.
    ///
    /// # Errors
    ///
    /// Reports reservation failure or an unrepresentable positive-area remainder.
    pub(crate) fn clip(&mut self, side: impl Fn(Wide<2>) -> f64) -> Result<(), GeometryError> {
        let Some(mut a) = self.points.last().copied() else {
            return Ok(());
        };
        let mut sa = side(a);
        let mut positive = false;
        self.scratch.clear();
        self.scratch
            .try_reserve(self.points.len() + 1)
            .map_err(|_| GeometryError::SizeOverflow)?;
        for &b in &self.points {
            let sb = side(b);
            positive |= sb > 0.;
            if (sa < 0. && sb > 0.) || (sa > 0. && sb < 0.) {
                // Interpolate from the nearer endpoint so a tiny cut survives when 1-t rounds to 1.
                let crossing = if sa.abs() <= sb.abs() {
                    a + (b - a) * (sa / (sa - sb))
                } else {
                    b + (a - b) * (sb / (sb - sa))
                };
                // A long segment can lose a small coordinate through cancellation
                // even at its midpoint. Correct the residual along that segment.
                let corrected = crossing + (b - a) * (side(crossing) / (sa - sb));
                self.scratch.push(corrected);
            }
            if sb >= 0. {
                self.scratch.push(b);
            }
            (a, sa) = (b, sb);
        }
        std::mem::swap(&mut self.points, &mut self.scratch);
        if !positive {
            self.points.clear();
        } else {
            dedup_ring(&mut self.points);
            if self.points.len() < 3 {
                return Err(GeometryError::Unrepresentable);
            }
        }
        Ok(())
    }

    /// Narrows the clipped perimeter, returning `None` when no area remains.
    ///
    /// # Errors
    ///
    /// Reports an unrepresentable polygon if narrowing collapses the perimeter.
    pub(crate) fn finish(self) -> Result<Option<ConvexPolygon>, GeometryError> {
        if self.points.is_empty() {
            return Ok(None);
        }
        let mut vertices = self
            .points
            .into_iter()
            .map(|p| Point2::from_array(p.narrow()))
            .collect();
        dedup_ring(&mut vertices);
        ConvexPolygon::try_new(vertices)
            .map(Some)
            .ok_or(GeometryError::Unrepresentable)
    }
}

/// Removes repeated consecutive vertices, including a duplicate across the closing edge.
fn dedup_ring<T: PartialEq>(v: &mut Vec<T>) {
    v.dedup();
    if v.len() > 1 && v.first() == v.last() {
        v.pop();
    }
}

/// A simple filled polygon without holes, in either winding order.
///
/// # Examples
///
/// ```
/// use vonk_math::Point2;
/// use vonk_geometry::Polygon;
/// let outline = Polygon::try_new(vec![
///     Point2::ORIGIN, Point2::new(4., 0.), Point2::new(0., 2.),
/// ]).ok_or("invalid perimeter")?;
/// assert_eq!(outline.area(), 4.);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
#[must_use]
pub struct Polygon(Vec<Point2>);

impl Polygon {
    /// Validates at least three finite vertices in perimeter order in quadratic time.
    ///
    /// Omit the repeated closing vertex. Rejects zero area, crossings,
    /// backtracking and touching nonadjacent edges.
    pub fn try_new(vertices: Vec<Point2>) -> Option<Self> {
        let n = vertices.len();
        if n < 3 || vertices.iter().any(|p| !p.to_vector().is_finite()) {
            return None;
        }
        for (i, (a, b)) in edges(&vertices).enumerate() {
            let c = vertices[(i + 2) % n];
            if a == b || on_segment(a, b, c) || on_segment(b, c, a) {
                return None;
            }
            for (j, (u, v)) in edges(&vertices).enumerate().skip(i + 2) {
                if !(i == 0 && j == n - 1) && crosses(a, b, u, v) {
                    return None;
                }
            }
        }
        let polygon = Self(vertices);
        (polygon.double_area() != 0.).then_some(polygon)
    }
    /// Perimeter order, without duplicating the first point.
    pub fn vertices(&self) -> &[Point2] {
        &self.0
    }
    /// Returns the signed doubled area used to distinguish polygon winding.
    fn double_area(&self) -> f64 {
        edges(&self.0).map(|(a, b)| orient(self.0[0], a, b)).sum()
    }

    /// Returns perimeter indices after omitting straight intermediate vertices.
    fn corners(&self) -> Vec<usize> {
        let n = self.0.len();
        let mut ring: Vec<_> = (0..n)
            .filter(|&i| orient(self.0[(i + n - 1) % n], self.0[i], self.0[(i + 1) % n]) != 0.)
            .collect();
        if self.double_area() < 0. {
            ring.reverse();
        }
        ring
    }

    /// Counts other corners inside a candidate ear; returns `None` for a nonconvex tip.
    fn blockers(&self, ring: &[usize], i: usize) -> Option<usize> {
        let ids = tip_triangle(ring, i);
        let triangle @ [a, b, c] = ids.map(|id| self.0[id]);
        // A vertex on the proposed diagonal would split the shared edge.
        (orient(a, b, c) > 0.).then(|| {
            ring.iter()
                .filter(|&&id| !ids.contains(&id) && in_triangle(triangle, self.0[id]))
                .count()
        })
    }

    /// Triangulates the interior into counterclockwise triples indexing [`Self::vertices`].
    ///
    /// Either winding is accepted. With m corners after skipping straight
    /// intermediate vertices, the result has m − 2 triangles. Ear clipping
    /// uses O(n²) time and O(n) storage.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_math::Point2;
    /// use vonk_geometry::Polygon;
    /// let outline = Polygon::try_new(vec![
    ///     Point2::ORIGIN, Point2::new(0., 2.), Point2::new(2., 2.), Point2::new(2., 0.),
    /// ]).ok_or(vonk_geometry::GeometryError::InvalidInput)?;
    /// assert_eq!(outline.triangulate()?.len(), 2);
    /// # Ok::<(), vonk_geometry::GeometryError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::SizeOverflow`] if the output is too large
    /// or [`GeometryError::InconsistentTopology`] if no valid ear remains.
    pub fn triangulate(&self) -> Result<Vec<[usize; 3]>, GeometryError> {
        let mut ring = self.corners();
        let mut triangles = Vec::new();
        triangles
            .try_reserve(ring.len() - 2)
            .map_err(|_| GeometryError::SizeOverflow)?;
        let mut blocked: Vec<_> = (0..ring.len()).map(|i| self.blockers(&ring, i)).collect();
        while ring.len() >= 3 {
            let i = blocked
                .iter()
                .position(|&n| n == Some(0))
                .ok_or(GeometryError::InconsistentTopology)?;
            let tri = tip_triangle(&ring, i);
            triangles.push(tri);
            if ring.len() == 3 {
                break;
            }
            ring.remove(i);
            blocked.remove(i);
            // Only the two neighbors change shape. Other ears can lose one blocker.
            for (j, count) in blocked.iter_mut().enumerate() {
                if ring[j] == tri[0] || ring[j] == tri[2] {
                    *count = self.blockers(&ring, j);
                } else if let Some(n) = count
                    && *n > 0
                    && in_triangle(tip_triangle(&ring, j).map(|id| self.0[id]), self.0[tri[1]])
                {
                    *n -= 1;
                }
            }
        }
        Ok(triangles)
    }

    /// Checks that the perimeter turns consistently with the polygon's winding.
    fn is_convex(&self) -> bool {
        let sign = self.double_area().signum();
        edges(&self.0)
            .enumerate()
            .all(|(i, (a, b))| orient(a, b, self.0[(i + 2) % self.0.len()]) * sign >= 0.)
    }

    /// Intersects this polygon with a convex window of either winding.
    ///
    /// A convex subject yields at most one piece. A concave subject yields
    /// pieces in [`Self::triangulate`] order. They may share edges and are
    /// not merged into connected outlines. Point and line contacts are omitted.
    ///
    /// For n subject and w window vertices, clipping and validation cost
    /// O((n + w)²) time for a convex subject, O(n² + n w²) otherwise.
    /// Scratch storage is O(n + w), excluding output.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_geometry::{ConvexPolygon, GeometryError, Polygon};
    /// use vonk_math::Point2;
    /// let outline = Polygon::try_new(vec![
    ///     Point2::ORIGIN, Point2::new(2., 0.), Point2::new(0., 2.),
    /// ]).ok_or(GeometryError::InvalidInput)?;
    /// let window = ConvexPolygon::try_from_points(&[
    ///     Point2::ORIGIN, Point2::new(1., 0.), Point2::new(0., 1.),
    /// ])?;
    /// assert_eq!(outline.clip_by(&window)?[0].area(), 0.5);
    /// # Ok::<(), GeometryError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Propagates triangulation errors. Returns [`GeometryError::SizeOverflow`]
    /// for excessive storage or [`GeometryError::Unrepresentable`] if rounding
    /// loses a positive-area piece or invalidates its convex boundary.
    pub fn clip_by(&self, window: &ConvexPolygon) -> Result<Vec<ConvexPolygon>, GeometryError> {
        let sign = window.0.double_area().signum();
        let clip = |vertices: &[Point2]| {
            let mut piece = ClipPolygon::new(vertices)?;
            for (a, b) in edges(window.vertices()) {
                piece.clip(|q| {
                    let point = Point2::from_array(q.narrow());
                    let distance = if point.wide() == q {
                        orient(a, b, point)
                    } else {
                        (b.wide() - a.wide()).det(q - a.wide())
                    };
                    sign * distance
                })?;
            }
            piece.finish()
        };
        let mut pieces = Vec::new();
        if self.is_convex() {
            pieces.extend(clip(self.vertices())?);
        } else {
            for tri in self.triangulate()? {
                pieces.extend(clip(&tri.map(|i| self.0[i]))?);
            }
        }
        Ok(pieces)
    }
    /// Unsigned area including concave outlines.
    pub fn area(&self) -> f32 {
        (self.double_area().abs() * 0.5) as f32
    }
    /// Includes edges and vertices. Uses a half-open crossing rule at corners.
    pub fn contains(&self, p: Point2) -> bool {
        if !p.to_vector().is_finite() {
            return false;
        }
        let mut inside = false;
        for (a, b) in edges(&self.0) {
            if on_segment(a, b, p) {
                return true;
            }
            if (a.y > p.y) != (b.y > p.y) && (orient(a, b, p) > 0.) == (b.y > a.y) {
                inside.toggle();
            }
        }
        inside
    }
    /// Returns zero inside, otherwise the first forward contact with the perimeter.
    pub fn ray_intersection(&self, ray: Ray2) -> Option<f32> {
        if self.contains(ray.origin()) {
            return Some(0.);
        }
        perimeter_hit(edges(&self.0), ray)
    }
    /// Finds the nearest point of the filled polygon, including the boundary.
    fn closest(&self, p: Point2) -> Wide<2> {
        if self.contains(p) {
            return p.wide();
        }
        let p = p.wide();
        edges(&self.0).fold(self.0[0].wide(), |best, (a, b)| {
            nearer(p, best, p.segment(a.wide(), b.wide()))
        })
    }
    /// Nearest point on or inside the perimeter.
    pub fn closest_point(&self, p: Point2) -> Point2 {
        Point2::from_array(self.closest(p).narrow())
    }
    /// Shortest distance to the filled polygon.
    pub fn distance(&self, p: Point2) -> f32 {
        (p.wide() - self.closest(p)).length() as f32
    }
    /// Transforms all vertices and revalidates the rounded outline.
    pub fn transformed(&self, pose: Isometry2) -> Option<Self> {
        Self::try_new(self.0.iter().map(|&p| pose * p).collect())
    }
}

struct Support {
    index: usize,
    limit: usize,
}

impl Support {
    /// Initializes a rotating support cursor at an extreme vertex along the supplied axis.
    fn new(points: &[Point2], axis: Wide<2>) -> Self {
        let mut index = 0;
        for i in 1..points.len() {
            if axis.dot(points[i].wide() - points[index].wide()) > 0. {
                index = i;
            }
        }
        Self {
            index,
            limit: index + points.len(),
        }
    }

    /// Advances the support cursor to the last maximizer for the next caliper direction.
    fn advance(&mut self, points: &[Point2], axis: Wide<2>) -> Point2 {
        // Take the last maximizer on a flat face. Each support makes at most one turn.
        let vertex = |i: usize| points[i % points.len()];
        while self.index < self.limit
            && axis.dot(vertex(self.index + 1).wide() - vertex(self.index).wide()) >= 0.
        {
            self.index += 1;
        }
        vertex(self.index)
    }
}

/// Returns a planar axis orthogonal to the supplied direction.
fn perpendicular(Wide([x, y]): Wide<2>) -> Wide<2> {
    Wide([-y, x])
}

/// Reduces equivalent rectangle orientations to a common angle for comparison.
fn canonical_angle(Wide([x, y]): Wide<2>) -> f64 {
    if x == 0. || y == 0. {
        0.
    } else if x.is_sign_positive() == y.is_sign_positive() {
        y.abs().atan2(x.abs())
    } else {
        x.abs().atan2(y.abs())
    }
}

/// Rounds the fitted half-extents outward in the representable rotation frame.
///
/// # Errors
///
/// Reports an unrepresentable orientation, center or extent, including collapsed dimensions.
fn enclosing_box(points: &[Point2], center: Point2, angle: f64) -> Result<Obb2, GeometryError> {
    let rotation =
        Rotation2::try_new(Radians::new(angle as f32)).ok_or(GeometryError::Unrepresentable)?;
    let extents = rotation.to_matrix2().transpose().rows.map(|axis| {
        let radius = points
            .iter()
            .map(|p| axis.wide().dot(p.wide() - center.wide()).abs())
            .fold(0., f64::max);
        let rounded = radius as f32;
        if f64::from(rounded) < radius {
            rounded.next_up()
        } else {
            rounded
        }
    });
    if extents.contains(&0.) {
        return Err(GeometryError::Unrepresentable);
    }
    Obb2::try_new(center, Vector2::from_array(extents), rotation)
        .ok_or(GeometryError::Unrepresentable)
}

/// A simple convex polygon, allowing collinear vertices along an edge.
#[derive(Clone, Debug, PartialEq)]
#[must_use]
pub struct ConvexPolygon(Polygon);
impl ConvexPolygon {
    /// Encloses every vertex in a minimum-area rectangle, rounded outward.
    ///
    /// Equal areas favor the smallest axis angle in `[0, π/2)`. Rounding the
    /// center and rotation can increase the final area. Rotating calipers take
    /// O(n) time and O(n) scratch storage for either winding.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_geometry::ConvexPolygon;
    /// use vonk_math::Point2;
    /// let points = [Point2::ORIGIN, Point2::new(2., 0.), Point2::new(1., 1.)];
    /// let rectangle = ConvexPolygon::try_from_points(&points)?.minimum_area_rectangle()?;
    /// assert!(points.into_iter().all(|p| rectangle.contains(p)));
    /// # Ok::<(), vonk_geometry::GeometryError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::Unrepresentable`] if the center or positive
    /// half-extents cannot be stored.
    pub fn minimum_area_rectangle(&self) -> Result<Obb2, GeometryError> {
        let hull: Vec<_> = self
            .0
            .corners()
            .into_iter()
            .map(|i| self.vertices()[i])
            .collect();
        let first = hull[1].wide() - hull[0].wide();
        let mut right = Support::new(&hull, first);
        let mut left = Support::new(&hull, first * -1.);
        let mut top = Support::new(&hull, perpendicular(first));
        let mut best = (f64::INFINITY, f64::INFINITY);
        let mut center = Point2::ORIGIN;
        for (a, b) in edges(&hull) {
            let d = b.wide() - a.wide();
            let normal = perpendicular(d);
            let lo = left.advance(&hull, d * -1.).wide();
            let hi = right.advance(&hull, d).wide();
            let height = orient(a, b, top.advance(&hull, normal));
            let norm = d.dot(d);
            let candidate = (d.dot(hi - lo) * height / norm, canonical_angle(d));
            if candidate < best {
                best = candidate;
                let offset = d.dot(lo - a.wide()) + d.dot(hi - a.wide());
                center = Point2::from_array(
                    (a.wide() + (d * offset + normal * height) * (0.5 / norm)).narrow(),
                );
            }
        }
        enclosing_box(self.vertices(), center, best.1)
    }

    /// Returns the strict counterclockwise hull starting at the lowest `(y, x)`.
    ///
    /// Duplicate sites and intermediate points on straight edges are omitted.
    /// Graham scan including sorting takes O(n log n) time and O(n) storage.
    /// [`Self::try_new`] adds O(h²) validation for h hull corners.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_geometry::ConvexPolygon;
    /// use vonk_math::Point2;
    /// let hull = ConvexPolygon::try_from_points(&[
    ///     Point2::new(1., 0.), Point2::new(2., 0.), Point2::ORIGIN, Point2::new(0., 2.),
    /// ])?;
    /// assert_eq!(hull.vertices().len(), 3);
    /// assert_eq!(hull.vertices()[0], Point2::ORIGIN);
    /// # Ok::<(), vonk_geometry::GeometryError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::InvalidInput`] for nonfinite coordinates,
    /// [`GeometryError::InsufficientDimension`] without three noncollinear sites,
    /// or [`GeometryError::InconsistentTopology`] if validation fails.
    pub fn try_from_points(points: &[Point2]) -> Result<Self, GeometryError> {
        let hull = hull_indices(points, sorted_sites(points)?);
        if hull.len() < 3 {
            return Err(GeometryError::InsufficientDimension);
        }
        Self::try_new(hull.into_iter().map(|i| points[i]).collect())
            .ok_or(GeometryError::InconsistentTopology)
    }

    /// Requires a valid [`Polygon`] with no reflex corners.
    pub fn try_new(vertices: Vec<Point2>) -> Option<Self> {
        let p = Polygon::try_new(vertices)?;
        p.is_convex().then_some(Self(p))
    }
    /// Perimeter vertices in the supplied winding.
    pub fn vertices(&self) -> &[Point2] {
        self.0.vertices()
    }
    /// Unsigned enclosed area.
    pub fn area(&self) -> f32 {
        self.0.area()
    }
    /// Includes the polygon's edges and corners.
    pub fn contains(&self, p: Point2) -> bool {
        self.0.contains(p)
    }
    /// First forward hit distance, including zero for an inside start.
    pub fn ray_intersection(&self, ray: Ray2) -> Option<f32> {
        self.0.ray_intersection(ray)
    }
    /// Euclidean projection onto the convex set.
    pub fn closest_point(&self, p: Point2) -> Point2 {
        self.0.closest_point(p)
    }
    /// Distance to the filled polygon.
    pub fn distance(&self, p: Point2) -> f32 {
        self.0.distance(p)
    }
    /// Transforms and revalidates the rounded convex outline.
    pub fn transformed(&self, pose: Isometry2) -> Option<Self> {
        Self::try_new(self.vertices().iter().map(|&p| pose * p).collect())
    }
}
