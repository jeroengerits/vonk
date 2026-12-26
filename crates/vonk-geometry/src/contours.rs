//! Level sets of unit-spaced scalar samples.
//!
//! Use marching squares for planar contours and marching cubes for an indexed
//! surface. Shared crossings must agree across neighboring cells to keep the
//! extracted boundary connected.

use crate::paths::Wide;
use crate::{GeometryError, LineSegment2, TriangleMesh};
use std::collections::{HashMap, HashSet};
use vonk_math::{Point2, Point3, Scalar};

struct Grid<'a, const D: usize> {
    samples: &'a [Scalar],
    size: [usize; D],
    iso: f64,
    crossings: HashMap<[usize; 2], usize>,
    points: Vec<Wide<D>>,
    positions: HashSet<[u32; D]>,
}

impl<'a, const D: usize> Grid<'a, D> {
    /// Validates lattice shape and scalar samples before extracting crossings.
    ///
    /// # Errors
    ///
    /// Rejects invalid dimensions, sample counts, nonfinite data or an unrepresentable lattice size.
    fn new(samples: &'a [Scalar], size: [usize; D], iso: Scalar) -> Result<Self, GeometryError> {
        if size.iter().any(|&n| n < 2) || !iso.is_finite() {
            return Err(GeometryError::InvalidInput);
        }
        let count = size
            .into_iter()
            .try_fold(1usize, usize::checked_mul)
            .ok_or(GeometryError::SizeOverflow)?;
        if count != samples.len() || samples.iter().any(|s| !s.is_finite()) {
            return Err(GeometryError::InvalidInput);
        }
        Ok(Self {
            samples,
            size,
            iso: f64::from(iso),
            crossings: HashMap::new(),
            points: Vec::new(),
            positions: HashSet::new(),
        })
    }

    /// Returns the signed sample height relative to the isovalue.
    fn value(&self, index: usize) -> f64 {
        f64::from(self.samples[index]) - self.iso
    }

    /// Decodes a flat sample index into lattice coordinates, first axis varying fastest.
    fn position(&self, mut index: usize) -> Wide<D> {
        Wide(self.size.map(|n| {
            let coordinate = index % n;
            index /= n;
            coordinate as f64
        }))
    }

    /// Allocates a distinct output vertex at a working-precision position.
    ///
    /// # Errors
    ///
    /// Reports an unrepresentable result when narrowing makes positions coincide.
    fn insert(&mut self, p: Wide<D>) -> Result<usize, GeometryError> {
        if !self.positions.insert(p.narrow().map(Scalar::to_bits)) {
            return Err(GeometryError::Unrepresentable);
        }
        let id = self.points.len();
        self.points.push(p);
        Ok(id)
    }

    /// Returns the shared vertex index for an edge crossing, including exact endpoint hits.
    ///
    /// # Errors
    ///
    /// Propagates an unrepresentable interpolated position.
    fn crossing(&mut self, i: usize, j: usize) -> Result<usize, GeometryError> {
        let (a, b) = (i.min(j), i.max(j));
        let (u, v) = (self.value(a), self.value(b));
        let key = if u == 0. {
            [a, a]
        } else if v == 0. {
            [b, b]
        } else {
            [a, b]
        };
        if let Some(&id) = self.crossings.get(&key) {
            return Ok(id);
        }
        let p = self.position(a);
        let point = p + (self.position(b) - p) * (u / (u - v));
        let id = self.insert(point)?;
        self.crossings.insert(key, id);
        Ok(id)
    }
}

// Face corners run counterclockwise from (0,0). Edge i runs from i to i+1.
// Directed arcs keep the high region on the left. At a bilinear saddle the
// determinant chooses which diagonal's corners share a region.
/// Pairs crossing edges of a square using its bilinear saddle to resolve ambiguity.
fn face_arcs(values: [f64; 4]) -> impl Iterator<Item = [usize; 2]> {
    let high = values.map(|v| v >= 0.);
    let mut edges = [0; 4];
    let mut n = 0;
    for i in 0..4 {
        if high[i] != high[(i + 1) % 4] {
            edges[n] = i;
            n += 1;
        }
    }
    if n == 4 && values[0] * values[2] < values[1] * values[3] {
        edges.rotate_left(1);
    }
    let [a, b, c, d] = edges;
    let directed = move |[u, v]: [usize; 2]| if high[u] { [u, v] } else { [v, u] };
    [[a, b], [c, d]].into_iter().take(n / 2).map(directed)
}

/// Extracts unstitched level segments in X-fastest cell order.
///
/// Sample `(x,y)` is at index `x + size[0] * y` on a unit grid starting at
/// the origin. Values at least `iso` lie on the left of each directed segment.
/// Alternating corners use the bilinear saddle, connecting the low-coordinate
/// corner to the high-coordinate corner on a tie. Exact endpoint contacts,
/// duplicate segments and uniform fields add no segments.
///
/// For `n` samples, validation and extraction take expected O(n) time and
/// use O(n) space for shared crossings and output.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{GeometryError, marching_squares};
/// let lines = marching_squares(&[0., 2., 0., 2.], [2, 2], 1.)?;
/// assert_eq!(lines[0].start().x, 0.5);
/// # Ok::<(), GeometryError>(())
/// ```
///
/// # Errors
///
/// Returns [`GeometryError::InvalidInput`] for nonfinite values, fewer than two
/// samples per axis or a buffer length mismatch, [`GeometryError::SizeOverflow`]
/// for a dimension product overflow, or [`GeometryError::Unrepresentable`] if
/// distinct crossings coincide after rounding.
pub fn marching_squares(
    samples: &[Scalar],
    size: [usize; 2],
    iso: Scalar,
) -> Result<Vec<LineSegment2>, GeometryError> {
    let mut grid = Grid::new(samples, size, iso)?;
    let [nx, ny] = size;
    let mut seen = HashSet::new();
    let mut segments = Vec::new();
    for y in 0..ny - 1 {
        for x in 0..nx - 1 {
            let i = x + nx * y;
            let corners = [i, i + 1, i + nx + 1, i + nx];
            for [a, b] in face_arcs(corners.map(|j| grid.value(j))) {
                let mut hit = |e| grid.crossing(corners[e], corners[(e + 1) % 4]);
                let (u, v) = (hit(a)?, hit(b)?);
                if u != v && seen.insert([u.min(v), u.max(v)]) {
                    let [p, q] = [u, v].map(|j| Point2::from_array(grid.points[j].narrow()));
                    segments
                        .push(LineSegment2::try_new(p, q).ok_or(GeometryError::Unrepresentable)?);
                }
            }
        }
    }
    Ok(segments)
}

// Edges 0..4, 4..8, 8..12 run along +X, +Y, +Z respectively.
const EDGES: [[usize; 2]; 12] = [
    [0, 1],
    [2, 3],
    [4, 5],
    [6, 7],
    [0, 2],
    [1, 3],
    [4, 6],
    [5, 7],
    [0, 4],
    [1, 5],
    [2, 6],
    [3, 7],
];

// Each pair uses identical in-plane coordinates on both faces: YZ, ZX, XY.
// The directed contour on the low face bounds the decreasing-value surface;
// the high face needs the opposite direction.
const FACES: [([usize; 4], [usize; 4]); 6] = [
    ([0, 2, 6, 4], [4, 10, 6, 8]),
    ([1, 3, 7, 5], [5, 11, 7, 9]),
    ([0, 4, 5, 1], [8, 2, 9, 0]),
    ([2, 6, 7, 3], [10, 3, 11, 1]),
    ([0, 1, 3, 2], [0, 5, 1, 4]),
    ([4, 5, 7, 6], [2, 7, 3, 6]),
];

struct Regions([usize; 8]);

impl Regions {
    /// Marks the two corner components as connected within the cell.
    fn join(&mut self, a: usize, b: usize) {
        let [from, to] = [a, b].map(|i| self.0[i]);
        for component in &mut self.0 {
            if *component == from {
                *component = to;
            }
        }
    }

    // At depth t the four corner values are linear, so the bilinear
    // determinant AC-BD is a quadratic. A new connection between opposite
    // regions requires a strict interior extremum favoring that diagonal.
    // A double root is a point contact, which leaves the two disks separate.
    /// Resolves connectivity through the cell interior from the trilinear sample values.
    fn interior(&mut self, values: [f64; 8]) {
        for &[(lo, _), (hi, _)] in FACES.as_chunks::<2>().0 {
            let base = lo.map(|i| values[i]);
            let delta: [_; 4] = std::array::from_fn(|i| values[hi[i]] - base[i]);
            let [a, b, c, d] = base;
            let [da, db, dc, dd] = delta;
            let quadratic = da * dc - db * dd;
            let linear = a * dc + c * da - b * dd - d * db;
            let constant = a * c - b * d;
            if quadratic == 0. || linear * linear <= 4. * quadratic * constant {
                continue;
            }
            let t = -linear / (2. * quadratic);
            if t <= 0. || t >= 1. {
                continue;
            }
            let diagonal = usize::from(quadratic > 0.);
            let [i, j] = [diagonal, diagonal + 2].map(|k| {
                let high = base[k] + t * delta[k] >= 0.;
                if (base[k] >= 0.) == high {
                    lo[k]
                } else {
                    hi[k]
                }
            });
            if (values[i] >= 0.) == (values[j] >= 0.) {
                self.join(i, j);
            }
        }
    }
}

struct Loop {
    vertices: Vec<usize>,
    regions: [usize; 2],
}

/// Collects oriented crossing loops and the adjacent corner regions on a cube boundary.
fn boundary(values: [f64; 8], hits: [usize; 12]) -> Vec<Loop> {
    let high = values.map(|s| s >= 0.);
    let mut regions = Regions(std::array::from_fn(|i| i));
    for [a, b] in EDGES {
        if high[a] == high[b] {
            regions.join(a, b);
        }
    }
    let mut next = [None; 12];
    for (face, (corners, edges)) in FACES.into_iter().enumerate() {
        for [s, t] in face_arcs(corners.map(|i| values[i])) {
            let [a, b] = [s, t].map(|i| edges[i]);
            if face % 2 == 0 {
                next[a] = Some(b);
            } else {
                next[b] = Some(a);
            }
            // The arc separates two regions. The endpoints of its two
            // crossed edges on each side must belong to the same region.
            regions.join(corners[s], corners[(t + 1) % 4]);
            regions.join(corners[t], corners[(s + 1) % 4]);
        }
    }
    let mut loops = Vec::new();
    for (start, edge) in EDGES.into_iter().enumerate() {
        if next[start].is_none() {
            continue;
        }
        let mut vertices = Vec::new();
        let mut e = start;
        while let Some(successor) = next[e].take() {
            let v = hits[e];
            if let Some(i) = vertices.iter().position(|&id| id == v) {
                // Multiple grid edges meeting at an exact sample can pinch
                // a loop into separate cycles or a zero-area contact.
                let cycle = vertices.split_off(i);
                if cycle.len() >= 3 {
                    loops.push(Loop {
                        vertices: cycle,
                        regions: edge,
                    });
                }
            }
            vertices.push(v);
            e = successor;
        }
        if vertices.len() >= 3 {
            loops.push(Loop {
                vertices,
                regions: edge,
            });
        }
    }
    if loops.len() > 1 {
        regions.interior(values);
        for ring in &mut loops {
            ring.regions = ring.regions.map(|i| regions.0[i]);
            ring.regions.sort_unstable();
        }
    }
    loops
}

#[derive(Default)]
struct Surface {
    faces: Vec<[usize; 3]>,
    seen: HashSet<[usize; 3]>,
}

impl Surface {
    /// Records a face once, preserving the winding of the first occurrence.
    fn triangle(&mut self, face: [usize; 3]) {
        let mut key = face;
        key.sort_unstable();
        if self.seen.insert(key) {
            self.faces.push(face);
        }
    }

    /// Fills a single boundary loop without introducing inconsistent diagonals on shared faces.
    ///
    /// # Errors
    ///
    /// Reports an invalid ring or a new vertex that cannot be represented distinctly.
    fn disk(&mut self, grid: &mut Grid<'_, 3>, ring: &mut [usize]) -> Result<(), GeometryError> {
        // A canonical start and traversal make the same diagonals survive
        // sign reversal, including coincident all-iso faces in adjacent cells.
        let start = (0..ring.len())
            .min_by_key(|&i| ring[i])
            .ok_or(GeometryError::InconsistentTopology)?;
        ring.rotate_left(start);
        let reverse = ring[1] > ring[ring.len() - 1];
        if reverse {
            ring[1..].reverse();
        }
        let mut emit = |a, b, c| self.triangle(if reverse { [a, c, b] } else { [a, b, c] });
        if ring.len() == 3 {
            emit(ring[0], ring[1], ring[2]);
            return Ok(());
        }
        if ring.len() == 4 {
            let distance = |i: usize, j: usize| {
                let d = grid.points[ring[i]] - grid.points[ring[j]];
                d.dot(d)
            };
            if distance(1, 3) < distance(0, 2) {
                ring.rotate_left(1);
            }
            emit(ring[0], ring[1], ring[2]);
            emit(ring[0], ring[2], ring[3]);
            return Ok(());
        }
        // A fan through a cell-local vertex avoids placing extra chords
        // on ambiguous faces, where adjacent cells could reuse them.
        let sum = ring
            .iter()
            .fold(Wide([0.; 3]), |sum, &i| sum + grid.points[i]);
        let center = grid.insert(sum * (1. / ring.len() as f64))?;
        for i in 0..ring.len() {
            emit(ring[i], ring[(i + 1) % ring.len()], center);
        }
        Ok(())
    }

    // Enumerate monotone strips between oppositely traversed loops.
    // The entire cube has at most twelve crossings. A repeated bridge
    // before closing would give one edge four incident triangles.
    /// Connects two oppositely traversed loops with the shortest admissible strip of triangles.
    ///
    /// # Errors
    ///
    /// Reports inconsistent topology if no strip closes without repeating a bridge.
    fn shortest_strip(
        points: &[Wide<3>],
        a: &[usize],
        b: &[usize],
    ) -> Result<Vec<[usize; 3]>, GeometryError> {
        let mut best = Vec::new();
        let mut cost = f64::INFINITY;
        let mut strip: Vec<[usize; 3]> = Vec::new();
        let n = a.len() + b.len();
        for offset in 0..b.len() {
            for mask in 0usize..1 << n {
                if mask.count_ones() as usize != a.len() {
                    continue;
                }
                strip.clear();
                let (mut i, mut j) = (0, offset);
                let mut length = 0.;
                for step in 0..n {
                    let (p, q) = (a[i], b[j]);
                    let delta = points[p] - points[q];
                    length += delta.dot(delta);
                    if length >= cost || strip.iter().any(|&[u, _, v]| (u, v) == (p, q)) {
                        break;
                    }
                    if mask & (1 << step) == 0 {
                        j = (j + b.len() - 1) % b.len();
                        strip.push([p, b[j], q]);
                    } else {
                        i = (i + 1) % a.len();
                        strip.push([p, a[i], q]);
                    }
                }
                if strip.len() == n {
                    cost = length;
                    best.clone_from(&strip);
                }
            }
        }
        if best.is_empty() {
            return Err(GeometryError::InconsistentTopology);
        }
        Ok(best)
    }

    /// Joins two rings while keeping new bridge edges away from neighboring cells.
    ///
    /// # Errors
    ///
    /// Propagates strip topology errors and coordinate collapse.
    fn tunnel(
        &mut self,
        grid: &mut Grid<'_, 3>,
        a: &mut [usize],
        b: &mut [usize],
    ) -> Result<(), GeometryError> {
        let reverse = a[1] > a[a.len() - 1];
        if reverse {
            a[1..].reverse();
            b[1..].reverse();
        }
        let strip = Self::shortest_strip(&grid.points, a, b)?;
        let n = strip.len();
        // A bridge between crossings on a common face cannot lie on that
        // face: a neighboring tunnel may choose the same edge. Split it
        // once, moving its midpoint a quarter of the way toward the mean
        // to keep it on its side of the tunnel but inside the open cube.
        let mean = a
            .iter()
            .chain(b.iter())
            .fold(Wide([0.; 3]), |sum, &i| sum + grid.points[i])
            * (1. / n as f64);
        let mut bridges = Vec::with_capacity(n);
        for &[p, _, q] in &strip {
            let [u, v] = [p, q].map(|i| grid.points[i]);
            let common_face = (0..3).any(|axis| u.0[axis] == v.0[axis] && u.0[axis].fract() == 0.);
            bridges.push(if common_face {
                grid.insert((u + v) * 0.375 + mean * 0.25)?
            } else {
                p
            });
        }
        let mut emit = |p, q, r| {
            if p != q && q != r && r != p {
                self.triangle(if reverse { [p, r, q] } else { [p, q, r] });
            }
        };
        for (i, &[p, r, q]) in strip.iter().enumerate() {
            let j = (i + 1) % n;
            let (m, k) = (bridges[i], bridges[j]);
            emit(p, k, m);
            if strip[j][0] == r {
                emit(p, r, k);
                emit(m, k, q);
            } else if m == p {
                emit(p, k, q);
                emit(k, r, q);
            } else {
                emit(m, k, r);
                emit(m, r, q);
            }
        }
        Ok(())
    }

    /// Adds the isosurface patch for one cube to the shared mesh.
    ///
    /// # Errors
    ///
    /// Propagates errors constructing crossings or joining their boundary loops.
    fn cell(&mut self, grid: &mut Grid<'_, 3>, corners: [usize; 8]) -> Result<(), GeometryError> {
        let values = corners.map(|i| grid.value(i));
        if values.iter().all(|&s| s >= 0.) || values.iter().all(|&s| s < 0.) {
            return Ok(());
        }
        let mut hits = [usize::MAX; 12];
        for (i, [a, b]) in EDGES.into_iter().enumerate() {
            if (values[a] >= 0.) != (values[b] >= 0.) {
                hits[i] = grid.crossing(corners[a], corners[b])?;
            }
        }
        let mut loops = boundary(values, hits);
        while let Some(mut ring) = loops.pop() {
            // Two boundary cycles separating the same pair of connected
            // regions bound one annulus. Every other cycle caps a disk.
            if let Some(i) = loops.iter().position(|other| {
                other.regions == ring.regions
                    && !other.vertices.iter().any(|v| ring.vertices.contains(v))
            }) {
                let mut other = loops.remove(i);
                self.tunnel(grid, &mut ring.vertices, &mut other.vertices)?;
            } else {
                self.disk(grid, &mut ring.vertices)?;
            }
        }
        Ok(())
    }

    /// Compacts referenced vertices into a mesh, returning `None` for an empty surface.
    ///
    /// # Errors
    ///
    /// Reports an unrepresentable or invalid output mesh.
    fn finish(mut self, points: &[Wide<3>]) -> Result<Option<TriangleMesh>, GeometryError> {
        if self.faces.is_empty() {
            return Ok(None);
        }
        let mut indices = vec![usize::MAX; points.len()];
        let mut vertices = Vec::new();
        for id in self.faces.iter_mut().flatten() {
            if indices[*id] == usize::MAX {
                indices[*id] = vertices.len();
                vertices.push(Point3::from_array(points[*id].narrow()));
            }
            *id = indices[*id];
        }
        TriangleMesh::try_new(vertices, self.faces)
            .map(Some)
            .ok_or(GeometryError::Unrepresentable)
    }
}

/// Extracts an indexed isosurface with normals toward decreasing sample values.
///
/// The unit lattice starts at the origin. Sample `(x,y,z)` is at index
/// `x + nx * (y + ny * z)` for size `[nx, ny, nz]`. Values at least `iso`
/// are inside. Cells are visited X first, then Y, then Z. Crossings share
/// indices, and coincident threshold faces are retained once. Empty surfaces,
/// including uniform fields, return `None`.
///
/// The cases follow Chernyaev, *Marching Cubes 33: Construction of Topologically
/// Correct Isosurfaces* (CERN CN/95-17, 1995). Local corners use `x + 2y + 4z`;
/// edges are numbered in groups of four along X, Y and Z, in order of their
/// lower corner. The implementation derives boundary loops from the same
/// face saddles as [`marching_squares`]. It connects loops through the cell
/// when a quadratic test on parallel slices of the trilinear interpolant
/// joins their regions. A point contact leaves the two patches separate.
/// Larger loops and tunnels can use interior vertices to keep the shared
/// face contours unchanged. These approximate the curved surface.
///
/// Validation, extraction and mesh construction take expected O(n) time
/// and O(n) space for `n` samples.
///
/// # Examples
///
/// ```
/// use vonk_geometry::{GeometryError, marching_cubes};
/// let samples = [0., 1., 0., 1., 0., 1., 0., 1.];
/// let mesh = marching_cubes(&samples, [2; 3], 0.5)?;
/// assert_eq!(mesh.map(|m| m.area()), Some(1.));
/// # Ok::<(), GeometryError>(())
/// ```
///
/// # Errors
///
/// Returns [`GeometryError::InvalidInput`] for nonfinite values, fewer than two
/// samples per axis or a buffer length mismatch, [`GeometryError::SizeOverflow`]
/// for an overflowing dimension product, [`GeometryError::InconsistentTopology`]
/// if no valid triangulation exists, or [`GeometryError::Unrepresentable`]
/// if rounding merges distinct vertices or collapses a triangle.
pub fn marching_cubes(
    samples: &[Scalar],
    size: [usize; 3],
    iso: Scalar,
) -> Result<Option<TriangleMesh>, GeometryError> {
    let mut grid = Grid::new(samples, size, iso)?;
    let [nx, ny, nz] = size;
    let mut surface = Surface::default();
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let base = x + nx * (y + ny * z);
                let corners =
                    std::array::from_fn(|i| base + i % 2 + nx * (i / 2 % 2 + ny * (i / 4)));
                surface.cell(&mut grid, corners)?;
            }
        }
    }
    surface.finish(&grid.points)
}
