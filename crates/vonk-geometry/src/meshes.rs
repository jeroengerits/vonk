//! Indexed surfaces, closed convex volumes and sampled terrain.
//!
//! A triangle mesh measures distance to a surface. A convex polyhedron includes
//! its interior, so an interior point can have positive distance to the mesh
//! and zero distance to the solid.

use crate::algorithms::orient3;
use crate::faces::nearer;
use crate::paths::Wide;
use crate::paths::Widen;
use crate::traits::adapt;
use crate::{Ray3, Triangle3};
use std::collections::HashMap;
use vonk_math::{Isometry3, Point3};
crate::traits::vertices!(TriangleMesh, Point3, crate::Aabb3, vertices);
crate::traits::vertices!(
    ConvexPolyhedron,
    Point3,
    crate::Aabb3,
    vertices,
    vonk_math::UnitVector3
);
impl ConvexPolyhedron {
    /// Borrows the vertices used by the polyhedron's indexed boundary faces.
    fn vertices(&self) -> &[Point3] {
        self.mesh.vertices()
    }
}
impl crate::Centroid for TriangleMesh {
    type Point = Point3;
    /// Weights triangle centers by boundary area, independent of vertex sampling density.
    fn centroid(&self) -> Point3 {
        Point3::from_array(
            crate::faces::surface_center(self.faces().map(|t| (t.vertex_sum(), t.double_area())))
                .narrow(),
        )
    }
}
impl crate::Centroid for ConvexPolyhedron {
    type Point = Point3;
    /// Computes the center of the enclosed solid rather than the center of its surface.
    fn centroid(&self) -> Point3 {
        let p = self.mesh.vertices[0];
        // Each face and p form a tetrahedron. Its vertex sum is four times
        // its centroid and the signed determinant is six times its volume.
        let sum = self.mesh.faces().fold(Wide([0.; 3]), |sum, t| {
            sum + (p.wide() + t.vertex_sum()) * (-side(t, p))
        });
        Point3::from_array((sum * (1. / (24. * self.signed_volume))).narrow())
    }
}
impl crate::BoundingVolume for HeightField {
    type Bounds = crate::Aabb3;
    /// Encloses the full sampled lattice and its range of terrain heights.
    fn bounding_volume(&self) -> Option<Self::Bounds> {
        let (lo, hi) = self
            .samples
            .iter()
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &h| {
                (lo.min(h), hi.max(h))
            });
        crate::Aabb3::try_new(
            Point3::new(0., lo, 0.),
            Point3::new((self.width - 1) as f32, hi, (self.depth - 1) as f32),
        )
    }
}
adapt!(borrow TriangleMesh,point(Point3),cast(Ray3),pose(Isometry3,TriangleMesh),area());
adapt!(borrow ConvexPolyhedron,point(Point3),contains(Point3),cast(Ray3),pose(Isometry3,ConvexPolyhedron),volume());

impl crate::SurfaceArea for ConvexPolyhedron {
    /// Returns the area of the triangulated boundary of the solid.
    fn surface_area(&self) -> f32 {
        self.mesh.area()
    }
}

/// A nonempty indexed triangle surface, which may have open boundaries.
///
/// Distance and ray queries scan the triangles. Even on a closed mesh,
/// a point inside the shell projects onto the nearest face. Validate the
/// mesh with [`ConvexPolyhedron::try_new`] for solid queries.
///
/// # Examples
///
/// ```
/// use vonk_math::{Point3, Vector3};
/// use vonk_geometry::{SurfaceArea, TriangleMesh};
///
/// let a = Point3::ORIGIN;
/// let vertices = vec![a, a + Vector3::X, a + Vector3::Y];
/// let mesh = TriangleMesh::try_new(vertices, vec![[0, 1, 2]]).ok_or("face")?;
/// assert_eq!(mesh.surface_area(), 0.5);
/// assert_eq!(mesh.distance(Point3::new(0.25, 0.25, 2.0)), 2.0);
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
#[must_use]
pub struct TriangleMesh {
    vertices: Vec<Point3>,
    indices: Vec<[usize; 3]>,
}

impl TriangleMesh {
    /// Rejects nonfinite vertices, empty face lists, bad indices and degenerate faces.
    pub fn try_new(vertices: Vec<Point3>, indices: Vec<[usize; 3]>) -> Option<Self> {
        if indices.is_empty() || vertices.iter().any(|v| !v.to_vector().is_finite()) {
            return None;
        }
        for &[a, b, c] in &indices {
            let _ = Triangle3::try_new(*vertices.get(a)?, *vertices.get(b)?, *vertices.get(c)?)?;
        }
        Some(Self { vertices, indices })
    }
    /// Shared vertex buffer, in input order.
    pub fn vertices(&self) -> &[Point3] {
        &self.vertices
    }
    /// Zero-based triples into the vertex buffer.
    pub fn indices(&self) -> &[[usize; 3]] {
        &self.indices
    }
    /// Decodes one index triple as a triangle of the validated mesh.
    fn face(&self, indices: [usize; 3]) -> Triangle3 {
        Triangle3(indices.map(|i| self.vertices[i]))
    }
    /// Resolves one face, or `None` for an out-of-range face index.
    pub fn triangle(&self, index: usize) -> Option<Triangle3> {
        Some(self.face(*self.indices.get(index)?))
    }
    /// Iterates mesh triangles in index-buffer order.
    fn faces(&self) -> impl Iterator<Item = Triangle3> + '_ {
        self.indices.iter().map(|&indices| self.face(indices))
    }
    /// Sum of triangle areas, counting overlapping faces separately.
    pub fn area(&self) -> f32 {
        (0.5 * self.faces().map(Triangle3::double_area).sum::<f64>()) as f32
    }
    /// Finds a nearest point on the triangle mesh surface in working precision.
    fn closest(&self, p: Point3) -> Wide<3> {
        self.faces()
            .fold(self.vertices[self.indices[0][0]].wide(), |best, t| {
                nearer(p.wide(), best, t.closest(p))
            })
    }
    /// Nearest point on the surface, even for an enclosed query.
    pub fn closest_point(&self, p: Point3) -> Point3 {
        Point3::from_array(self.closest(p).narrow())
    }
    /// Distance to the nearest triangular face.
    pub fn distance(&self, p: Point3) -> f32 {
        (p.wide() - self.closest(p)).length() as f32
    }
    /// Nearest transverse surface hit, testing both sides of each face.
    pub fn ray_intersection(&self, ray: Ray3) -> Option<f32> {
        self.faces()
            .filter_map(|t| t.ray_intersection(ray))
            .min_by(f32::total_cmp)
    }
    /// Transforms vertices while retaining indices and rejecting collapsed faces.
    pub fn transformed(&self, pose: Isometry3) -> Option<Self> {
        Self::try_new(
            self.vertices.iter().map(|&p| pose * p).collect(),
            self.indices.clone(),
        )
    }
}

/// Checks that the triangles form a connected closed shell with a single link around each vertex.
fn closed_surface(mesh: &TriangleMesh) -> bool {
    let n = mesh.vertices.len();
    if n < 4 || mesh.indices.len() != 2 * (n - 2) {
        return false;
    }
    let mut next = HashMap::new();
    let mut degrees = vec![0; n];
    let mut first = vec![0; n];
    for &[a, b, c] in &mesh.indices {
        for (u, v, w) in [(a, b, c), (b, c, a), (c, a, b)] {
            if next.insert((u, v), w).is_some() {
                return false;
            }
            degrees[u] += 1;
            first[u] = v;
        }
    }
    // Each vertex link must be one cycle. This also pairs every directed
    // edge with its reverse and rejects two shells pinched at a vertex.
    let mut seen = vec![false; n];
    let mut stack = vec![0];
    while let Some(u) = stack.pop() {
        if seen[u] {
            continue;
        }
        seen[u] = true;
        let mut v = first[u];
        if degrees[u] < 3 {
            return false;
        }
        for i in 0..degrees[u] {
            stack.push(v);
            let Some(&w) = next.get(&(u, v)) else {
                return false;
            };
            v = w;
            if v == first[u] && i + 1 != degrees[u] {
                return false;
            }
        }
        if v != first[u] {
            return false;
        }
    }
    seen.into_iter().all(|v| v)
}

/// Returns the signed orientation of a point relative to the triangle's winding.
fn side(face: Triangle3, p: Point3) -> f64 {
    let [a, b, c] = face.vertices();
    if p == a || p == b || p == c {
        return 0.;
    }
    orient3(a, b, c, p)
}

/// A filled convex volume bounded by a closed triangular surface.
///
/// The boundary mesh retains its input winding. Distances vanish inside
/// the volume. [`crate::Centroid`] weights the enclosed volume, whereas
/// the centroid of [`Self::mesh`] weights the boundary by face area.
#[derive(Clone, Debug, PartialEq)]
#[must_use]
pub struct ConvexPolyhedron {
    mesh: TriangleMesh,
    signed_volume: f64,
}
impl ConvexPolyhedron {
    /// Validates a connected closed manifold with consistent inward or outward winding.
    ///
    /// Vertices must be unique and used. Every face must support the entire
    /// volume. Plane-side tests use robust signs without a world-space tolerance.
    pub fn try_new(mesh: TriangleMesh) -> Option<Self> {
        if !closed_surface(&mesh) {
            return None;
        }
        for (i, v) in mesh.vertices.iter().enumerate() {
            if mesh.vertices[..i].contains(v) {
                return None;
            }
        }
        let origin = mesh.vertices[0];
        let signed_volume = -mesh.faces().map(|t| side(t, origin)).sum::<f64>() / 6.;
        if signed_volume == 0. {
            return None;
        }
        let sign = signed_volume.signum();
        for t in mesh.faces() {
            if mesh.vertices.iter().any(|&v| side(t, v) * sign > 0.) {
                return None;
            }
        }
        Some(Self {
            mesh,
            signed_volume,
        })
    }
    /// Indexed boundary, preserving the original winding.
    pub const fn mesh(&self) -> &TriangleMesh {
        &self.mesh
    }
    /// Unsigned enclosed volume.
    pub fn volume(&self) -> f32 {
        self.signed_volume.abs() as f32
    }
    /// Requires the point to lie inside or on every supporting plane.
    pub fn contains(&self, p: Point3) -> bool {
        p.to_vector().is_finite()
            && self
                .mesh
                .faces()
                .all(|t| side(t, p) * self.signed_volume.signum() <= 0.)
    }
    /// Nearest point in the filled volume.
    pub fn closest_point(&self, p: Point3) -> Point3 {
        if self.contains(p) {
            p
        } else {
            self.mesh.closest_point(p)
        }
    }
    /// Distance to the solid, zero inside.
    pub fn distance(&self, p: Point3) -> f32 {
        if self.contains(p) {
            0.
        } else {
            self.mesh.distance(p)
        }
    }
    /// Returns zero inside, otherwise the first transverse boundary hit.
    pub fn ray_intersection(&self, ray: Ray3) -> Option<f32> {
        if self.contains(ray.origin()) {
            Some(0.)
        } else {
            self.mesh.ray_intersection(ray)
        }
    }
    /// Revalidates the transformed mesh after rounding its vertices.
    pub fn transformed(&self, pose: Isometry3) -> Option<Self> {
        Self::try_new(self.mesh.transformed(pose)?)
    }
}

/// A unit-spaced XZ grid of Y heights, with X varying fastest.
///
/// [`Self::height_at`] uses the same diagonal as [`Self::to_mesh`].
/// [`crate::BoundingVolume`] scans the samples without constructing triangles.
///
/// # Examples
///
/// ```
/// use vonk_geometry::HeightField;
/// let terrain = HeightField::try_new(2, 2, vec![0., 1., 1., 2.]).ok_or("grid")?;
/// assert_eq!(terrain.height_at(0.25, 0.5), Some(0.75));
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
#[must_use]
pub struct HeightField {
    width: usize,
    depth: usize,
    samples: Vec<f32>,
}
impl HeightField {
    /// Requires exactly `width * depth` finite samples and at least two per axis.
    ///
    /// The last grid coordinate may be at most 2²⁴ so neighboring integers
    /// stay distinct when converted to single-precision mesh vertices.
    pub fn try_new(width: usize, depth: usize, samples: Vec<f32>) -> Option<Self> {
        let range = 2..=(1 << 24) + 1;
        (range.contains(&width)
            && range.contains(&depth)
            && width.checked_mul(depth)? == samples.len()
            && samples.iter().all(|x| x.is_finite()))
        .then_some(Self {
            width,
            depth,
            samples,
        })
    }
    /// Number of samples along X and Z respectively.
    pub const fn dimensions(&self) -> [usize; 2] {
        [self.width, self.depth]
    }
    /// Heights in row-major order.
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }
    /// Interpolates on the mesh triangles, including the last row and column.
    /// Returns `None` outside the grid or for nonfinite coordinates.
    pub fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        /// Returns the containing interval and local fraction, including the final grid endpoint.
        fn cell(x: f32, count: usize) -> Option<(usize, f64)> {
            if !(0.0..=(count - 1) as f32).contains(&x) {
                return None;
            }
            let i = usize::try_from(x as i64).ok()?.min(count - 2);
            Some((i, f64::from(x) - i as f64))
        }
        let (i, u) = cell(x, self.width)?;
        let (j, v) = cell(z, self.depth)?;
        let k = j * self.width + i;
        let [a, b, c, d] =
            [k, k + 1, k + self.width, k + self.width + 1].map(|n| f64::from(self.samples[n]));
        Some(if u >= v {
            (1. - u) * a + (u - v) * b + v * d
        } else {
            (1. - v) * a + (v - u) * c + u * d
        } as f32)
    }
    /// Generates upward-facing triangles, splitting each cell from low XZ to high XZ.
    pub fn to_mesh(&self) -> TriangleMesh {
        let vertices = self
            .samples
            .iter()
            .enumerate()
            .map(|(i, &y)| Point3::new((i % self.width) as f32, y, (i / self.width) as f32))
            .collect();
        let mut indices = Vec::with_capacity(2 * (self.width - 1) * (self.depth - 1));
        for z in 0..self.depth - 1 {
            for x in 0..self.width - 1 {
                let a = z * self.width + x;
                let c = a + self.width;
                indices.extend([[a, c, c + 1], [a, c + 1, a + 1]]);
            }
        }
        TriangleMesh { vertices, indices }
    }
}
