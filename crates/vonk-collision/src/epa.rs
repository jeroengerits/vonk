use crate::{
    CollisionError, Penetration, gjk,
    math64::V,
    minkowski::{Pair, Vertex},
    query::Result,
};

struct Facet {
    ids: [usize; 2],
    n: V,
    distance: f64,
}

/// Orients a simplex face away from the interior point, returning `None` for a degenerate normal.
fn facet(vertices: &[Vertex], mut ids: [usize; 2], inside: V) -> Option<Facet> {
    let a = vertices[ids[0]].v;
    let u = vertices[ids[1]].v - a;
    let mut n = u.perp().unit()?;
    if n.dot(inside - a) > 0. {
        n = -n;
        ids.swap(0, 1);
    }
    Some(Facet {
        ids,
        n,
        distance: n.dot(a),
    })
}

/// Replaces faces visible from the support point with faces along their horizon; reports whether expansion succeeded.
fn expand(vertices: &mut Vec<Vertex>, faces: &mut Vec<Facet>, point: Vertex, inside: V) -> bool {
    let mut horizon: Vec<usize> = Vec::new();
    faces.retain(|f| {
        if (point.v - vertices[f.ids[0]].v).dot(f.n) <= 0. {
            return true;
        }
        for edge in f.ids {
            if let Some(j) = horizon.iter().position(|e| *e == edge) {
                horizon.swap_remove(j);
            } else {
                horizon.push(edge);
            }
        }
        false
    });
    if horizon.is_empty() {
        return false;
    }
    let next = vertices.len();
    vertices.push(point);
    for edge in horizon {
        if let Some(face) = facet(vertices, [edge, next], inside) {
            faces.push(face)
        } else {
            return false;
        }
    }
    true
}

/// Estimates penetration depth and witnesses from a GJK simplex at contact.
///
/// # Errors
///
/// Propagates support errors and reports degenerate geometry, stalled expansion or iteration exhaustion.
pub(crate) fn penetration(pair: &Pair, s: gjk::Solution) -> Result<Penetration<2>> {
    let touch = |n: V| Penetration {
        a: s.closest.a.array(),
        b: s.closest.b.array(),
        depth: 0.,
        normal: n.array(),
    };
    if s.simplex.len() == 1 {
        return Ok(touch(s.axis));
    }
    let mut vertices = s.simplex;
    // A lower-dimensional GJK simplex can straddle the origin deep inside the hull.
    if vertices.len() == 2 {
        let u = vertices[1].v - vertices[0].v;
        let axis = u.perp().unit().ok_or(CollisionError::Stalled)?;
        let p = pair.support(axis)?;
        let q = pair.support(-axis)?;
        if p.v.dot(axis) <= pair.tolerance {
            return Ok(touch(axis));
        }
        if q.v.dot(-axis) <= pair.tolerance {
            return Ok(touch(-axis));
        }
        vertices.push(if p.v.dot(axis) > q.v.dot(-axis) { p } else { q });
    }
    let inside = vertices.iter().fold(V::ZERO, |a, b| a + b.v) * (1. / vertices.len() as f64);
    let mut faces = Vec::new();
    for ids in [[1, 2], [0, 2], [0, 1]] {
        faces.push(facet(&vertices, ids, inside).ok_or(CollisionError::Stalled)?);
    }
    for _ in 0..pair.limit {
        let face = faces
            .iter()
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .ok_or(CollisionError::Stalled)?;
        let p = pair.support(face.n)?;
        if p.v.dot(face.n) - face.distance <= pair.tolerance {
            let mut closest = None;
            for f in &faces {
                if f.distance > face.distance + pair.tolerance {
                    continue;
                }
                let mut simplex = f.ids.iter().map(|&i| vertices[i]).collect();
                let point = gjk::reduce(&mut simplex);
                if closest.is_none_or(|v: Vertex| point.v.len() < v.v.len()) {
                    closest = Some(point);
                }
            }
            let point = closest.ok_or(CollisionError::Stalled)?;
            let depth = point.v.len();
            if depth <= pair.tolerance {
                return Ok(touch(face.n));
            }
            return Ok(Penetration {
                depth,
                normal: (point.v * (1. / depth)).array(),
                a: point.a.array(),
                b: point.b.array(),
            });
        }
        if vertices.iter().any(|x| x.v == p.v) || !expand(&mut vertices, &mut faces, p, inside) {
            return Err(CollisionError::Stalled);
        }
    }
    Err(CollisionError::IterationLimit)
}
