use crate::{
    CollisionError, ContactPoint,
    math64::V,
    query::Result,
    sat::{Axis, Face, Overlap, Poly},
};

/// Chooses the face whose outward normal is most aligned with the supplied direction.
///
/// # Errors
///
/// Returns a stalled query if the polytope has no face to select.
fn select(poly: &Poly, n: V) -> Result<(usize, &Face)> {
    poly.faces
        .iter()
        .enumerate()
        .max_by(|(_, x), (_, y)| x.n.dot(n).total_cmp(&y.n.dot(n)))
        .ok_or(CollisionError::Stalled)
}

/// Keeps the polygon on the inward side of a plane, including points within tolerance.
fn clip(points: &mut Vec<V>, out: &mut Vec<V>, origin: V, n: V, eps: f64) {
    let Some(mut start) = points.last().copied() else {
        return;
    };
    out.clear();
    let mut a = (start - origin).dot(n);
    for &end in points.iter() {
        let b = (end - origin).dot(n);
        if (a > eps) != (b > eps) {
            out.push(start + (end - start) * (a / (a - b)).clamp(0., 1.));
        }
        if b <= eps {
            out.push(end);
        }
        start = end;
        a = b;
    }
    std::mem::swap(points, out);
}

/// Finds the supporting edge parallel to the selected separating-axis edge.
///
/// # Errors
///
/// Reports a stalled query if the selected edge has no direction or no parallel candidate exists.
fn support_edge(p: &Poly, index: usize, n: V) -> Result<(usize, [V; 2])> {
    let [a, b] = p.edges[index];
    let dir = (b - a).unit().ok_or(CollisionError::Stalled)?;
    let score = |[a, b]: [V; 2]| a.dot(n).min(b.dot(n));
    p.edges
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, [x, y])| (*y - *x).unit().is_some_and(|u| u.cross(dir).len() < 1e-8))
        .max_by(|(_, x), (_, y)| score(*x).total_cmp(&score(*y)))
        .ok_or(CollisionError::Stalled)
}

/// Returns a closest pair of witnesses on the two finite edge segments.
fn closest_edges([a, b]: [V; 2], [c, d]: [V; 2]) -> (V, V) {
    let u = b - a;
    let v = d - c;
    let w = c - a;
    let n = u.cross(v);
    let s = (w.cross(v).dot(n) / n.dot(n)).clamp(0., 1.);
    let t = ((u * s - w).dot(v) / v.dot(v)).clamp(0., 1.);
    let s = ((w + v * t).dot(u) / u.dot(u)).clamp(0., 1.);
    (a + u * s, c + v * t)
}

/// Computes edge witnesses or clips the incident face against the reference face.
///
/// # Errors
///
/// Propagates errors when a supporting edge or face cannot be selected.
pub(crate) fn contacts<const D: usize>(
    a: &Poly,
    b: &Poly,
    h: &Overlap,
    eps: f64,
) -> Result<Vec<ContactPoint<D>>> {
    if let Axis::Edges(i, j) = h.axis {
        let (i, x) = support_edge(a, i, h.n)?;
        let (j, y) = support_edge(b, j, -h.n)?;
        let (p, q) = closest_edges(x, y);
        return Ok(vec![ContactPoint {
            a: p.array(),
            b: q.array(),
            features: [i, j],
            depth: h.depth,
        }]);
    }
    let (i, x) = select(a, h.n)?;
    let (j, y) = select(b, -h.n)?;
    let flip = x.n.dot(h.n) < y.n.dot(-h.n);
    let (reference, incident, n) = if flip { (y, x, -h.n) } else { (x, y, h.n) };
    let mut points = incident.points.clone();
    let mut scratch = Vec::with_capacity(points.len() + 1);
    let r = &reference.points;
    if D == 2 {
        let tangent = n.perp();
        let t = if (r[1] - r[0]).dot(tangent) < 0. {
            -tangent
        } else {
            tangent
        };
        clip(&mut points, &mut scratch, r[0], -t, eps);
        clip(&mut points, &mut scratch, r[1], t, eps);
    } else {
        for (&p, &q) in r.iter().zip(r.iter().cycle().skip(1)) {
            if let Some(side) = (q - p).cross(n).unit() {
                clip(&mut points, &mut scratch, p, side, eps);
            }
        }
    }
    let mut out: Vec<ContactPoint<D>> = vec![];
    for p in points {
        let depth = (r[0] - p).dot(n);
        if depth < -eps {
            continue;
        }
        let projected = p + n * depth;
        let (u, v) = if flip { (p, projected) } else { (projected, p) };
        if out.iter().all(|c| (V::from(c.a) - u).len() > eps) {
            out.push(ContactPoint {
                a: u.array(),
                b: v.array(),
                depth: depth.max(0.),
                features: [i, j],
            });
        }
    }
    Ok(out)
}
