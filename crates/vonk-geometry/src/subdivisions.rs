//! Planar subdivisions with ties resolved by site coordinates.
//!
//! Delaunay faces identify triples of sites. Voronoi cells partition a bounded
//! region by nearest site. Duplicate coordinates share a location, so callers
//! should retain the input order when mapping results back to data.

use crate::algorithms::incircle;
use crate::paths::Widen;
use crate::paths::orient;
use crate::polygons::{ClipPolygon, hull_indices, sorted_sites};
use crate::{Aabb2, ConvexPolygon, GeometryError};
use std::collections::{BTreeMap, BTreeSet};
use vonk_math::Point2;

type Face = [usize; 3];
type Edge = [usize; 2];

/// Canonicalizes an undirected edge for diagonal comparisons and pending flips.
fn diagonal(a: usize, b: usize) -> Edge {
    [a.min(b), a.max(b)]
}

/// Associates each oriented triangle edge with its opposite vertex.
fn sides([a, b, c]: Face) -> [(Edge, usize); 3] {
    [([a, b], c), ([b, c], a), ([c, a], b)]
}

// Each directed edge names the opposite vertex of its incident left face.
#[derive(Default)]
struct Triangulation {
    opposite: BTreeMap<Edge, usize>,
}

impl Triangulation {
    /// Yields each oriented face once despite its three directed edge records.
    fn faces(&self) -> impl Iterator<Item = Face> + '_ {
        self.opposite
            .iter()
            .filter_map(|(&[a, b], &c)| (a < b && a < c).then_some([a, b, c]))
    }

    /// Records an oriented triangle in the adjacency map.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology when a directed edge already has an incident face.
    fn add(&mut self, face: Face) -> Result<(), GeometryError> {
        for (edge, vertex) in sides(face) {
            if self.opposite.insert(edge, vertex).is_some() {
                return Err(GeometryError::InconsistentTopology);
            }
        }
        Ok(())
    }

    /// Erases all three directed incidences of the supplied face.
    fn remove(&mut self, face: Face) {
        for (edge, _) in sides(face) {
            self.opposite.remove(&edge);
        }
    }

    /// Splits the face containing a site, also splitting its neighbor for an edge insertion.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology if the site has no containing face or replacement edges conflict.
    fn insert(&mut self, points: &[Point2], i: usize) -> Result<(), GeometryError> {
        let side = |[a, b]: Edge| orient(points[a], points[b], points[i]);
        let face = self
            .faces()
            .find(|&f| sides(f).iter().all(|&(e, _)| side(e) >= 0.))
            .ok_or(GeometryError::InconsistentTopology)?;
        self.remove(face);
        for ([a, b], _) in sides(face) {
            if side([a, b]) > 0. {
                self.add([a, b, i])?;
            } else if let Some(&d) = self.opposite.get(&[b, a]) {
                // A point on an interior edge must split its other incident face too.
                self.remove([b, a, d]);
                self.add([b, i, d])?;
                self.add([i, a, d])?;
            }
        }
        Ok(())
    }

    /// Flips interior diagonals to satisfy the empty-circle test with deterministic cocircular ties.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology for a nonconvex replacement or conflicting adjacency.
    fn legalize(&mut self, points: &[Point2]) -> Result<(), GeometryError> {
        let mut pending: BTreeSet<_> = self
            .opposite
            .keys()
            .copied()
            .filter(|[a, b]| a < b)
            .collect();
        while let Some([a, b]) = pending.pop_first() {
            let (Some(&c), Some(&d)) = (self.opposite.get(&[a, b]), self.opposite.get(&[b, a]))
            else {
                continue;
            };
            let test = incircle(points[a], points[b], points[c], points[d]);
            if test < 0. || (test == 0. && [a, b] < diagonal(c, d)) {
                continue;
            }
            if orient(points[c], points[d], points[b]) <= 0.
                || orient(points[d], points[c], points[a]) <= 0.
            {
                return Err(GeometryError::InconsistentTopology);
            }
            self.remove([a, b, c]);
            self.remove([b, a, d]);
            self.add([c, d, b])?;
            self.add([d, c, a])?;
            pending.extend([
                diagonal(a, c),
                diagonal(b, c),
                diagonal(a, d),
                diagonal(b, d),
            ]);
        }
        Ok(())
    }
}

/// Builds triangles whose indices are ranks in the sorted, deduplicated site order.
///
/// # Errors
///
/// Propagates capacity and adjacency errors during construction.
fn triangulate(sites: &[Point2], order: &[usize]) -> Result<Vec<Face>, GeometryError> {
    // Ranks in coordinate order make diagonal and triangle comparisons independent of input order.
    let points: Vec<_> = order.iter().map(|&i| sites[i]).collect();
    let hull = hull_indices(&points, (0..points.len()).collect());
    if hull.len() < 3 {
        return Ok(Vec::new());
    }
    let mut faces = Vec::new();
    let capacity = points
        .len()
        .checked_mul(2)
        .ok_or(GeometryError::SizeOverflow)?
        - 2
        - hull.len();
    faces
        .try_reserve(capacity)
        .map_err(|_| GeometryError::SizeOverflow)?;
    let mut mesh = Triangulation::default();
    for &[a, b] in hull[1..].array_windows() {
        mesh.add([hull[0], a, b])?;
    }
    let mut used = vec![false; points.len()];
    for i in hull {
        used[i] = true;
    }
    for (i, used) in used.into_iter().enumerate() {
        if !used {
            mesh.insert(&points, i)?;
        }
    }
    mesh.legalize(&points)?;
    faces.extend(mesh.faces());
    Ok(faces)
}

/// Returns counterclockwise Delaunay triangles indexing the original sites.
///
/// The first duplicate owns each position. Lower-dimensional input gives an
/// empty list. Each triangle starts at its least `(x, y)` coordinate and the
/// list is sorted by coordinate triples. Cocircular ties favor the smaller
/// diagonal in lexicographic endpoint order.
///
/// For n sites and f flips, construction takes O(n² + f log n) time and O(n)
/// storage, including validation, sorting and searching for containing faces.
///
/// # Examples
///
/// ```
/// use vonk_math::Point2;
/// use vonk_geometry::delaunay2;
/// let sites = [Point2::ORIGIN, Point2::new(0., 1.), Point2::new(1., 0.), Point2::ORIGIN];
/// assert_eq!(delaunay2(&sites)?, [[0, 2, 1]]);
/// # Ok::<(), vonk_geometry::GeometryError>(())
/// ```
///
/// # Errors
///
/// Returns [`GeometryError::InvalidInput`] for nonfinite coordinates,
/// [`GeometryError::SizeOverflow`] for excessive output storage or
/// [`GeometryError::InconsistentTopology`] if a face cannot be located or
/// replaced consistently.
pub fn delaunay2(sites: &[Point2]) -> Result<Vec<[usize; 3]>, GeometryError> {
    let order = sorted_sites(sites)?;
    let mut faces = triangulate(sites, &order)?;
    for face in &mut faces {
        *face = face.map(|i| order[i]);
    }
    Ok(faces)
}

/// Returns adjacent site ranks; for collinear sites only consecutive ranks bound each cell.
fn neighbors(count: usize, faces: &[Face]) -> Vec<BTreeSet<usize>> {
    let mut adjacent = vec![BTreeSet::new(); count];
    if faces.is_empty() {
        // On a line only the immediate predecessor and successor bound a cell.
        for i in 1..count {
            adjacent[i - 1].insert(i);
            adjacent[i].insert(i - 1);
        }
    } else {
        for &face in faces {
            for ([a, b], _) in sides(face) {
                adjacent[a].insert(b);
                adjacent[b].insert(a);
            }
        }
    }
    adjacent
}

/// Returns the nearest-site cells clipped to a positive-area box, in input order.
///
/// Sites may lie outside the box. Only the first copy of a site owns a
/// cell. Later duplicates and cells without positive area yield `None`.
/// Adjacent cells share their boundaries before rounding.
///
/// In addition to [`delaunay2`], clipping and validation take O(n²) worst-case
/// time and O(n) storage for n sites. Collinear sites use sorted neighbors.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{Aabb2, GeometryError, voronoi2};
/// use vonk_math::Point2;
/// let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 1.))
///     .ok_or(GeometryError::InvalidInput)?;
/// let cells = voronoi2(&[Point2::ORIGIN, Point2::new(2., 0.)], bounds)?;
/// assert!(cells.iter().all(|cell| cell.as_ref().is_some_and(|c| c.area() == 1.)));
/// # Ok::<(), GeometryError>(())
/// ```
///
/// # Errors
///
/// Propagates [`delaunay2`] errors. Returns [`GeometryError::InvalidInput`]
/// for a flat box, [`GeometryError::SizeOverflow`] for excessive storage,
/// or [`GeometryError::Unrepresentable`] if a rounded cell loses positive
/// area or fails convex polygon validation.
pub fn voronoi2(
    sites: &[Point2],
    bounds: Aabb2,
) -> Result<Vec<Option<ConvexPolygon>>, GeometryError> {
    let (lo, hi) = (bounds.min(), bounds.max());
    if lo.x == hi.x || lo.y == hi.y {
        return Err(GeometryError::InvalidInput);
    }
    let corners = [lo, Point2::new(hi.x, lo.y), hi, Point2::new(lo.x, hi.y)];
    let order = sorted_sites(sites)?;
    let mut cells = Vec::new();
    cells
        .try_reserve(sites.len())
        .map_err(|_| GeometryError::SizeOverflow)?;
    cells.resize_with(sites.len(), || None);
    let adjacent = neighbors(order.len(), &triangulate(sites, &order)?);
    for (&i, neighbors) in order.iter().zip(adjacent) {
        let owner = sites[i].wide();
        let mut cell = ClipPolygon::new(&corners)?;
        for rank in neighbors {
            let other = sites[order[rank]].wide();
            let midpoint = (owner + other) * 0.5;
            cell.clip(|q| (q - midpoint).dot(owner - other))?;
        }
        cells[i] = cell.finish()?;
    }
    Ok(cells)
}
