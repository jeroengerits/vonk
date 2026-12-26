use crate::{
    CollisionError, Penetration, gjk,
    math64::V,
    minkowski::{Pair, Vertex},
    query::Result,
};

struct Facet {
    ids: Vec<usize>,
    n: V,
    distance: f64,
}

/// Orients a simplex face away from the interior point, returning `None` for a degenerate normal.
fn facet(vertices: &[Vertex], mut ids: Vec<usize>, inside: V) -> Option<Facet> {
    let a = vertices[ids[0]].v;
    let u = vertices[ids[1]].v - a;
    let mut n = if ids.len() == 2 {
        u.perp()
    } else {
        u.cross(vertices[ids[2]].v - a)
    }
    .unit()?;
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
    let mut horizon: Vec<Vec<usize>> = Vec::new();
    faces.retain(|f| {
        if (point.v - vertices[f.ids[0]].v).dot(f.n) <= 0. {
            return true;
        }
        for i in 0..f.ids.len() {
            let mut edge = vec![f.ids[i]];
            if f.ids.len() == 3 {
                edge.push(f.ids[(i + 1) % 3]);
                edge.sort_unstable();
            }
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
    for mut edge in horizon {
        edge.push(next);
        if let Some(face) = facet(vertices, edge, inside) {
            faces.push(face)
        } else {
            return false;
        }
    }
    true
}

/// Chooses a spatial direction perpendicular to the given simplex edge.
fn perpendicular(u: V) -> V {
    let axis = V::AXES
        .into_iter()
        .min_by(|a, b| a.dot(u).abs().total_cmp(&b.dot(u).abs()))
        .expect("the Cartesian basis contains three axes");
    u.cross(axis)
}

/// Estimates penetration depth and witnesses from a GJK simplex at contact.
///
/// # Errors
///
/// Propagates support errors and reports degenerate geometry, stalled expansion or iteration exhaustion.
pub(crate) fn penetration<const D: usize>(
    pair: &Pair<D>,
    s: gjk::Solution,
) -> Result<Penetration<D>> {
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
    while vertices.len() <= D {
        let u = vertices[1].v - vertices[0].v;
        let axis = if D == 2 {
            u.perp()
        } else if vertices.len() == 2 {
            perpendicular(u)
        } else {
            u.cross(vertices[2].v - vertices[0].v)
        };
        let axis = axis.unit().ok_or(CollisionError::Stalled)?;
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
    for skip in 0..=D {
        let ids = (0..=D).filter(|&j| j != skip).collect();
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
