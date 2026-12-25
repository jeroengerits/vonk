//! Three-dimensional convex hulls with triangulated planar facets.
//!
//! Use `ConvexPolyhedron::try_from_points` when only the outer boundary
//! matters. Interior samples do not become vertices, and a coplanar cloud
//! cannot enclose a volume.

use crate::GeometryError::{InconsistentTopology, InsufficientDimension, Unrepresentable};
use crate::algorithms::orient3;
use crate::paths::Widen;
use crate::paths::{Wide, orient};
use crate::{ConvexPolyhedron, GeometryError, TriangleMesh};
use std::collections::{BTreeMap, BTreeSet};
use vonk_math::{Point2, Point3};

type Face = [usize; 3];

/// Enumerates the three directed edges in face winding order.
fn edges([a, b, c]: Face) -> [(usize, usize); 3] {
    [(a, b), (b, c), (c, a)]
}

/// Classifies a site relative to an oriented face using signed volume.
fn side(points: &[Point3], [a, b, c]: Face, p: usize) -> f64 {
    if p == a || p == b || p == c {
        return 0.;
    }
    orient3(points[a], points[b], points[c], points[p])
}

/// Returns the squared magnitude of the triangle's unnormalized area vector.
fn area_squared(a: Point3, b: Point3, c: Point3) -> f64 {
    let normal = Wide([(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
        let [p, q, r] = [a, b, c].map(|v| Point2::new(v.to_array()[i], v.to_array()[j]));
        orient(p, q, r)
    }));
    normal.dot(normal)
}

/// Selects the greatest positive score, preferring the lower site index on a tie.
fn farthest(
    indices: impl Iterator<Item = usize>,
    distance: impl Fn(usize) -> f64,
) -> Option<usize> {
    indices
        .map(|i| (i, distance(i)))
        .filter(|&(_, d)| d > 0.)
        .max_by(|(i, a), (j, b)| a.total_cmp(b).then(j.cmp(i)))
        .map(|(i, _)| i)
}

/// Selects four outward-facing triangles enclosing a noncoplanar subset of the input.
///
/// # Errors
///
/// Returns insufficient dimension if the sites cannot span a tetrahedron.
fn seed(points: &[Point3]) -> Result<[Face; 4], GeometryError> {
    if points.len() < 4 {
        return Err(InsufficientDimension);
    }
    let (mut a, mut b, mut span) = (0, 0, 0.);
    for axis in 0..3 {
        let coord = |i: usize| points[i].wide().0[axis];
        let (mut low, mut high) = (0, 0);
        for i in 1..points.len() {
            if coord(i) < coord(low) {
                low = i;
            }
            if coord(i) > coord(high) {
                high = i;
            }
        }
        let width = coord(high) - coord(low);
        if width > span {
            (a, b, span) = (low, high, width);
        }
    }
    let c = farthest(0..points.len(), |i| {
        area_squared(points[a], points[b], points[i])
    })
    .ok_or(InsufficientDimension)?;
    let d = farthest(0..points.len(), |i| side(points, [a, b, c], i).abs())
        .ok_or(InsufficientDimension)?;
    if side(points, [a, b, c], d) > 0. {
        std::mem::swap(&mut a, &mut b);
    }
    Ok([[a, b, c], [b, a, d], [c, b, d], [a, c, d]])
}

#[derive(Default)]
struct Surface {
    outside: BTreeMap<Face, Vec<usize>>,
    incident: BTreeMap<(usize, usize), Face>,
}

impl Surface {
    /// Registers directed face edges and assigns each exterior candidate a witness face.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology for duplicate edges or missing face records.
    fn attach(
        &mut self,
        points: &[Point3],
        faces: &[Face],
        candidates: impl IntoIterator<Item = usize>,
    ) -> Result<(), GeometryError> {
        for &face in faces {
            for edge in edges(face) {
                if self.incident.insert(edge, face).is_some() {
                    return Err(InconsistentTopology);
                }
            }
            self.outside.insert(face, Vec::new());
        }
        // A single witness face suffices until it is removed.
        for i in candidates {
            if let Some(face) = faces.iter().find(|&&face| side(points, face, i) > 0.) {
                self.outside
                    .get_mut(face)
                    .ok_or(InconsistentTopology)?
                    .push(i);
            }
        }
        Ok(())
    }

    /// Returns an exterior site and its witness face, or `None` when the hull encloses all sites.
    fn next_eye(&self, points: &[Point3]) -> Option<(Face, usize)> {
        let (&face, outside) = self.outside.iter().find(|(_, set)| !set.is_empty())?;
        farthest(outside.iter().copied(), |i| side(points, face, i)).map(|eye| (face, eye))
    }

    // Both a visible patch and a planar facet are disks with one directed boundary.
    /// Finds a connected patch and walks its directed boundary once.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology for missing adjacency or a boundary that is not one closed ring.
    fn patch(
        &self,
        start: Face,
        include: impl Fn(Face) -> bool,
    ) -> Result<(BTreeSet<Face>, Vec<usize>), GeometryError> {
        let mut visited = BTreeSet::from([start]);
        let mut stack = vec![start];
        let mut next = BTreeMap::new();
        while let Some(face) = stack.pop() {
            for (u, v) in edges(face) {
                let &neighbor = self.incident.get(&(v, u)).ok_or(InconsistentTopology)?;
                if visited.contains(&neighbor) {
                    continue;
                }
                if include(neighbor) {
                    visited.insert(neighbor);
                    stack.push(neighbor);
                } else if next.insert(u, v).is_some() {
                    return Err(InconsistentTopology);
                }
            }
        }
        if next.len() < 3 {
            return Err(InconsistentTopology);
        }
        let mut ring = Vec::with_capacity(next.len());
        let mut current = *next.keys().next().ok_or(InconsistentTopology)?;
        while !next.is_empty() {
            ring.push(current);
            current = next.remove(&current).ok_or(InconsistentTopology)?;
        }
        if current != ring[0] {
            return Err(InconsistentTopology);
        }
        Ok((visited, ring))
    }

    /// Replaces faces visible from the eye with a fan over their horizon.
    ///
    /// # Errors
    ///
    /// Propagates topology errors finding the horizon or attaching the replacement faces.
    fn expand(&mut self, points: &[Point3], start: Face, eye: usize) -> Result<(), GeometryError> {
        let (visible, horizon) = self.patch(start, |f| side(points, f, eye) > 0.)?;
        let mut candidates = Vec::new();
        for face in visible {
            for edge in edges(face) {
                self.incident.remove(&edge);
            }
            candidates.extend(self.outside.remove(&face).ok_or(InconsistentTopology)?);
        }
        let faces: Vec<_> = (0..horizon.len())
            .map(|i| [horizon[i], horizon[(i + 1) % horizon.len()], eye])
            .collect();
        self.attach(points, &faces, candidates)
    }

    /// Merges coplanar faces and triangulates each facet using its noncollinear corners.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology for invalid facet boundaries or insufficient corners.
    fn triangulate(&self, points: &[Point3]) -> Result<Vec<Face>, GeometryError> {
        let mut triangles = Vec::with_capacity(self.outside.len());
        let mut done = BTreeSet::new();
        for &face in self.outside.keys() {
            if done.contains(&face) {
                continue;
            }
            let (facet, ring) = self.patch(face, |adjacent| {
                adjacent.into_iter().all(|i| side(points, face, i) == 0.)
            })?;
            done.extend(facet);
            let n = ring.len();
            let mut corners = Vec::with_capacity(n);
            for i in 0..n {
                let [a, b, c] = [(i + n - 1) % n, i, (i + 1) % n].map(|j| points[ring[j]]);
                if area_squared(a, b, c) > 0. {
                    corners.push(ring[i]);
                }
            }
            if corners.len() < 3 {
                return Err(InconsistentTopology);
            }
            let pivot = corners
                .iter()
                .enumerate()
                .min_by_key(|&(_, i)| i)
                .ok_or(InconsistentTopology)?
                .0;
            corners.rotate_left(pivot);
            for &[a, b] in corners[1..].array_windows() {
                triangles.push([corners[0], a, b]);
            }
        }
        triangles.sort_unstable();
        Ok(triangles)
    }
}

/// Remaps boundary indices to a compact vertex buffer.
///
/// # Errors
///
/// Reports inconsistent topology for an unmapped index or an unrepresentable mesh.
fn compact(points: &[Point3], mut faces: Vec<Face>) -> Result<TriangleMesh, GeometryError> {
    let mut remap = vec![None; points.len()];
    for &i in faces.iter().flatten() {
        remap[i] = Some(0);
    }
    let mut vertices = Vec::new();
    for (&p, slot) in points.iter().zip(&mut remap) {
        if slot.is_some() {
            *slot = Some(vertices.len());
            vertices.push(p);
        }
    }
    for i in faces.iter_mut().flatten() {
        *i = remap[*i].ok_or(InconsistentTopology)?;
    }
    TriangleMesh::try_new(vertices, faces).ok_or(Unrepresentable)
}

impl ConvexPolyhedron {
    /// Builds the convex hull of a finite, noncoplanar point cloud using `QuickHull`.
    ///
    /// Exact duplicates, including signed zeros, share a site. Only extreme
    /// vertices remain, sorted by `(x, y, z)`. Each planar facet forms an
    /// outward fan from its least vertex. Index triples are sorted lexicographically.
    ///
    /// For `n` inputs and `h` output vertices, sorting costs `O(n log n)`,
    /// validation and enclosure cost `O(h² + nh)`, and storage is `O(n)`.
    /// In the worst case each of `O(n)` expansions can test `O(n)` points
    /// against `O(n)` new faces, giving an `O(n³)` upper bound.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_geometry::{ConvexPolyhedron, GeometryError};
    /// use vonk_math::{Point3, Vector3};
    /// let o = Point3::ORIGIN;
    /// let hull = ConvexPolyhedron::try_from_points(&[o, o + Vector3::X, o + Vector3::Y, o + Vector3::Z])?;
    /// assert!(hull.contains(Point3::new(0.25, 0.25, 0.25)));
    /// # Ok::<(), GeometryError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`GeometryError::InvalidInput`] for nonfinite coordinates,
    /// [`GeometryError::InsufficientDimension`] for clouds without a tetrahedron,
    /// or [`GeometryError::SizeOverflow`] for unaddressable buffers.
    /// [`GeometryError::Unrepresentable`] indicates a collapsed face or a volume
    /// that rounds to zero or infinity. [`GeometryError::InconsistentTopology`]
    /// indicates a broken surface or a point outside the validated hull.
    pub fn try_from_points(points: &[Point3]) -> Result<Self, GeometryError> {
        if points.iter().any(|p| !p.to_vector().is_finite()) {
            return Err(GeometryError::InvalidInput);
        }
        // A triangulated convex boundary has at most 2n - 4 faces.
        if points.len() > isize::MAX as usize / (2 * size_of::<Face>()) {
            return Err(GeometryError::SizeOverflow);
        }
        let mut sites: Vec<_> = points
            .iter()
            .map(|p| Point3::from_array(p.to_array().map(|v| if v == 0. { 0. } else { v })))
            .collect();
        sites.sort_by(|a, b| {
            a.x.total_cmp(&b.x)
                .then(a.y.total_cmp(&b.y))
                .then(a.z.total_cmp(&b.z))
        });
        sites.dedup();
        let mut surface = Surface::default();
        surface.attach(&sites, &seed(&sites)?, 0..sites.len())?;
        while let Some((face, eye)) = surface.next_eye(&sites) {
            surface.expand(&sites, face, eye)?;
        }
        let mesh = compact(&sites, surface.triangulate(&sites)?)?;
        let hull = Self::try_new(mesh).ok_or(InconsistentTopology)?;
        if !hull.volume().is_finite() || hull.volume() == 0. {
            return Err(Unrepresentable);
        }
        if points.iter().any(|&p| !hull.contains(p)) {
            return Err(InconsistentTopology);
        }
        Ok(hull)
    }
}
