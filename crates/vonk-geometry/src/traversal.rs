//! Lazy traversal of integer lines and bounded unit grids.
//!
//! Bresenham chooses pixel centers between endpoints. Grid traversal follows a
//! ray through half-open cells and skips contacts that occupy zero distance,
//! including isolated corner touches.

use crate::paths::Widen;
use crate::{
    GeometryError, Ray2, Ray3, algorithms::cross_difference, bounds::slab_interval, paths::Wide,
};
use std::cmp::Ordering;

/// Rasterizes a line between integer centers, including both endpoints.
///
/// At a midpoint, the minor axis advances when walking from the
/// lexicographically smaller endpoint. Reversing the arguments reverses
/// exactly the same path. Each cell takes constant time and space.
///
/// # Examples
///
/// ```
/// use vonk_geometry::bresenham;
///
/// let pixels: Vec<_> = bresenham([2, 0], [0, 2]).collect();
/// assert_eq!(pixels, [[2, 0], [1, 1], [0, 2]]);
/// ```
pub fn bresenham(start: [i32; 2], end: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    let mut cell = start;
    let delta = [
        i64::from(start[0].abs_diff(end[0])),
        i64::from(start[1].abs_diff(end[1])),
    ];
    let major = usize::from(delta[1] > delta[0]);
    let minor = 1 - major;
    let step = [0, 1].map(|i| if start[i] < end[i] { 1 } else { -1 });
    let mut error = 0;
    (0..=delta[major]).map(move |_| {
        let out = cell;
        if cell != end {
            cell[major] += step[major];
            error += 2 * delta[minor];
            if error > delta[major] || (error == delta[major] && start < end) {
                cell[minor] += step[minor];
                error -= 2 * delta[major];
            }
        }
        out
    })
}

/// A crossing time represented as `(plane - origin) / speed` in the
/// direction of travel. Distant origins can round many crossings to one time.
#[derive(Clone, Copy)]
struct Crossing {
    plane: f64,
    origin: f64,
    speed: f64,
}

impl Crossing {
    /// Orders plane-crossing times without first rounding their quotients.
    fn compare(self, b: Self) -> Ordering {
        let diff = cross_difference(
            self.plane,
            self.origin,
            b.speed,
            b.plane,
            b.origin,
            self.speed,
        );
        if diff < 0. {
            Ordering::Less
        } else if diff > 0. {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    }
}

/// Visits cells for positive-length ray intervals in entry order.
///
/// # Errors
///
/// Rejects zero dimensions and grids too large for exact plane coordinates or traversal counts.
fn traverse<const D: usize>(
    origin: Wide<D>,
    direction: Wide<D>,
    size: [usize; D],
) -> Result<impl Iterator<Item = [usize; D]>, GeometryError> {
    if size.contains(&0) {
        return Err(GeometryError::InvalidInput);
    }
    let mut budget = size
        .iter()
        .try_fold(0_usize, |n, &s| n.checked_add(s))
        .ok_or(GeometryError::SizeOverflow)?;
    if size.iter().any(|&s| s as u128 > 1_u128 << 53) {
        return Err(GeometryError::SizeOverflow);
    }
    let limit = Wide(size.map(|s| s as f64));
    let interval = slab_interval(origin, direction, Wide([0.; D]), limit);
    let (o, d) = (origin.0, direction.0);
    let crossing = move |i: usize, step: usize| {
        let (plane, origin) = if d[i] < 0. {
            (-((size[i] - step) as f64), -o[i])
        } else {
            (step as f64, o[i])
        };
        Crossing {
            plane,
            origin,
            speed: d[i].abs(),
        }
    };
    let moving = move || (0..D).filter(move |&i| d[i] != 0.);
    let mut entry = Crossing {
        plane: 0.,
        origin: 0.,
        speed: 1.,
    };
    for i in moving() {
        let first = crossing(i, 0);
        if first.compare(entry).is_gt() {
            entry = first;
        }
    }
    let mut travel = [0; D];
    for i in 0..D {
        if d[i] == 0. {
            if o[i] < 0. || o[i] >= limit.0[i] {
                budget = 0;
                break;
            }
            travel[i] =
                usize::try_from(o[i].floor() as i64).map_err(|_| GeometryError::SizeOverflow)?;
            continue;
        }
        if !crossing(i, size[i]).compare(entry).is_gt() {
            budget = 0;
            break;
        }
        // Use the slab parameter as a hint only. Check both faces exactly
        // before accepting the cell, including ties on negative-going axes.
        let mut lo = 0;
        let mut hi = size[i];
        if let Some((t, _)) = interval {
            let p = d[i].mul_add(t, o[i]);
            let s = if d[i] < 0. { limit.0[i] - p } else { p };
            let candidate = usize::try_from(s.clamp(0., limit.0[i]).floor() as i64)
                .map_err(|_| GeometryError::SizeOverflow)?
                .min(hi - 1);
            if crossing(i, candidate).compare(entry).is_le() {
                lo = candidate;
            } else {
                hi = candidate;
            }
            if crossing(i, lo + 1).compare(entry).is_gt() {
                hi = lo + 1;
            }
        }
        while hi - lo > 1 {
            let mid = lo + (hi - lo) / 2;
            if crossing(i, mid).compare(entry).is_gt() {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        travel[i] = lo;
    }
    Ok(std::iter::from_fn(move || {
        if budget == 0 {
            return None;
        }
        budget -= 1;
        let cell = std::array::from_fn(|i| {
            if d[i] < 0. {
                size[i] - 1 - travel[i]
            } else {
                travel[i]
            }
        });
        let next = moving()
            .map(|i| crossing(i, travel[i] + 1))
            .min_by(|a, b| a.compare(*b))?;
        for i in moving() {
            if crossing(i, travel[i] + 1).compare(next).is_eq() {
                travel[i] += 1;
                if travel[i] == size[i] {
                    budget = 0;
                }
            }
        }
        Some(cell)
    }))
}

macro_rules! dda {
    ($name:ident,$ray:ident,$d:literal) => {
        /// Visits unit cells occupied for a positive distance by the forward ray.
        ///
        /// The grid begins at zero. Lower faces belong to the cell, upper
        /// faces to its neighbor. Tied axes advance together. A miss is empty.
        /// Uses constant storage, at most logarithmic setup time in the largest
        /// dimension, and constant time per visited cell.
        ///
        /// # Errors
        /// Rejects zero dimensions, a sum exceeding `usize`, or planes above 2⁵³.
        pub fn $name(
            ray: $ray,
            size: [usize; $d],
        ) -> Result<impl Iterator<Item = [usize; $d]>, GeometryError> {
            traverse(ray.origin().wide(), ray.direction().wide(), size)
        }
    };
}
dda!(dda2, Ray2, 2);
dda!(dda3, Ray3, 3);
