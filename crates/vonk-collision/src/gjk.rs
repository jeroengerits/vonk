use crate::{
    CollisionError,
    math64::V,
    minkowski::{Pair, Vertex},
    query::Result,
};

pub(crate) struct Solution {
    pub closest: Vertex,
    pub simplex: Vec<Vertex>,
    pub axis: V,
    pub gap: f64,
}

// Project onto the affine hull. Outside projections are covered by smaller subsets.
/// Returns barycentric weights when the origin projects inside the simplex face.
fn weights(p: &[Vertex]) -> Option<[f64; 4]> {
    let a = p[0].v;
    if p.len() == 1 {
        return Some([1., 0., 0., 0.]);
    }
    let u = p[1].v - a;
    let mut w = [0.; 4];
    if p.len() == 2 {
        w[1] = -a.dot(u) / u.dot(u);
    } else {
        let v = p[2].v - a;
        let n = u.cross(v);
        if p.len() == 3 {
            w[1] = (-a).cross(v).dot(n) / n.dot(n);
            w[2] = u.cross(-a).dot(n) / n.dot(n);
        } else {
            let z = p[3].v - a;
            let det = n.dot(z);
            w[1] = (-a).dot(v.cross(z)) / det;
            w[2] = u.dot((-a).cross(z)) / det;
            w[3] = n.dot(-a) / det;
        }
    }
    w[0] = 1. - w[1] - w[2] - w[3];
    w.iter().all(|&x| x >= 0. && x.is_finite()).then_some(w)
}

/// Retains the closest simplex feature and interpolates its witnesses on both original shapes.
pub(crate) fn reduce(simplex: &mut Vec<Vertex>) -> Vertex {
    let mut best = f64::INFINITY;
    let mut closest = Vertex::default();
    let mut keep = 0;
    for mask in 1..1usize << simplex.len() {
        let mut subset = [Vertex::default(); 4];
        let mut count = 0;
        for (i, &p) in simplex.iter().enumerate() {
            if mask & (1 << i) != 0 {
                subset[count] = p;
                count += 1;
            }
        }
        let Some(w) = weights(&subset[..count]) else {
            continue;
        };
        let candidate = Vertex::blend(&subset[..count], &w);
        let d = candidate.v.dot(candidate.v);
        if d < best {
            best = d;
            closest = candidate;
            keep = mask;
        }
    }
    let mut i = 0;
    simplex.retain(|_| {
        i += 1;
        keep & (1 << (i - 1)) != 0
    });
    closest
}

/// Bounds separation using the closest simplex feature and an opposing support plane.
///
/// # Errors
///
/// Propagates support errors and reports stalled convergence or iteration exhaustion.
pub(crate) fn solve<const D: usize>(pair: &Pair<D>) -> Result<Solution> {
    let mut axis = (pair.direction - pair.shift).unit().unwrap_or(V::AXES[0]);
    let mut simplex = vec![pair.support(axis)?];
    for _ in 0..pair.limit {
        let closest = reduce(&mut simplex);
        let distance = closest.v.len();
        if distance <= pair.tolerance || simplex.len() > D {
            return Ok(Solution {
                closest,
                simplex,
                axis,
                gap: 0.,
            });
        }
        // Near contact, subtracting nearly coincident witnesses can erase the face normal.
        let perpendicular = match simplex.as_slice() {
            [a, b] if D == 2 => (b.v - a.v).perp().unit(),
            [a, b, c] => (b.v - a.v).cross(c.v - a.v).unit(),
            [a, b] => {
                let edge = b.v - a.v;
                edge.cross(a.v.cross(edge)).unit()
            }
            _ => None,
        };
        axis = perpendicular.map_or(-closest.v * (1. / distance), |n| {
            if n.dot(closest.v) > 0. { -n } else { n }
        });
        let point = pair.support(axis)?;
        let gap = -point.v.dot(axis);
        if distance - gap <= pair.tolerance || simplex.iter().any(|p| p.v == point.v) {
            if distance - gap > pair.tolerance.max(distance * 1e-13) {
                return Err(CollisionError::Stalled);
            }
            return Ok(Solution {
                closest,
                simplex,
                axis,
                gap,
            });
        }
        simplex.push(point);
    }
    Err(CollisionError::IterationLimit)
}
