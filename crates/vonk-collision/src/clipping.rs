use crate::{
    CollisionError, ContactPoint,
    math64::V,
    query::Result,
    sat::{Face, Overlap, Poly},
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

/// Clips the incident edge against the reference edge.
///
/// # Errors
///
/// Propagates errors when a supporting edge or face cannot be selected.
pub(crate) fn contacts(a: &Poly, b: &Poly, h: &Overlap, eps: f64) -> Result<Vec<ContactPoint<2>>> {
    let (i, x) = select(a, h.n)?;
    let (j, y) = select(b, -h.n)?;
    let flip = x.n.dot(h.n) < y.n.dot(-h.n);
    let (reference, incident, n) = if flip { (y, x, -h.n) } else { (x, y, h.n) };
    let mut points = incident.points.clone();
    let mut scratch = Vec::with_capacity(points.len() + 1);
    let r = &reference.points;
    let tangent = n.perp();
    let t = if (r[1] - r[0]).dot(tangent) < 0. {
        -tangent
    } else {
        tangent
    };
    clip(&mut points, &mut scratch, r[0], -t, eps);
    clip(&mut points, &mut scratch, r[1], t, eps);
    let mut out: Vec<ContactPoint<2>> = vec![];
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
