//! Level sets of unit-spaced scalar samples.
//!
//! Marching squares extracts planar contours. Shared crossings must agree
//! across neighboring cells to keep the
//! extracted boundary connected.

use crate::paths::Wide;
use crate::{GeometryError, LineSegment2};
use std::collections::{HashMap, HashSet};
use vonk_math::{Point2, Scalar};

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
