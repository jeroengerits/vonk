use crate::{Penetration, math64::V};
use vonk_geometry::ConvexPolygon;

pub struct Poly {
    pub vertices: Vec<V>,
    pub faces: Vec<Face>,
}
pub struct Face {
    pub n: V,
    pub points: Vec<V>,
}

/// Enumerates polygon edges in perimeter order, including the closing edge.
fn loop_edges(p: &[V]) -> impl Iterator<Item = [V; 2]> + '_ {
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(&a, &b)| [a, b])
}
/// Orders face vertices counterclockwise and removes redundant collinear corners when possible.
fn outline(mut p: Vec<V>) -> Vec<V> {
    let c = p.iter().fold(V::ZERO, |a, &b| a + b) * (1. / p.len() as f64);
    let x = (p[0] - c).unit().unwrap_or(V::AXES[0]);
    let y = -x.perp();
    let angle = |v: V| (v - c).dot(y).atan2((v - c).dot(x));
    p.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)));
    let len = p.len();
    let filtered: Vec<_> = (0..len)
        .filter_map(|i| {
            let u = p[i] - p[(i + len - 1) % len];
            let v = p[(i + 1) % len] - p[i];
            (u.cross(v).abs() > 1e-12 * u.len() * v.len()).then_some(p[i])
        })
        .collect();
    if filtered.len() >= 3 { filtered } else { p }
}
impl Poly {
    /// Constructs face and edge features in the supplied orthonormal box frame.
    pub fn rectangle(c: V, h: V, axes: [V; 2]) -> Self {
        let mut vertices = vec![c];
        for (i, &axis) in axes.iter().enumerate() {
            let delta = axis * h.0[i];
            let len = vertices.len();
            for j in 0..len {
                vertices.push(vertices[j] + delta);
                vertices[j] = vertices[j] - delta;
            }
        }
        let mut faces = Vec::new();
        for (i, &axis) in axes.iter().enumerate() {
            let bit = 1 << i;
            for sign in [0, bit] {
                let n = if sign == 0 { -axis } else { axis };
                let points = vertices
                    .iter()
                    .enumerate()
                    .filter_map(|(j, &p)| (j & bit == sign).then_some(p))
                    .collect();
                faces.push(Face { n, points });
            }
        }
        Self { vertices, faces }
    }
    /// Selects a vertex maximizing projection along the query direction.
    pub fn extreme(&self, n: V) -> V {
        self.vertices
            .iter()
            .copied()
            .max_by(|a, b| a.dot(n).total_cmp(&b.dot(n)))
            .expect("every rectangle and validated convex hull has vertices")
    }
}
impl From<&ConvexPolygon> for Poly {
    /// Converts the polygon perimeter into planar support vertices, faces and edges.
    fn from(p: &ConvexPolygon) -> Self {
        let vertices = outline(p.vertices().iter().map(|v| V::from(v.to_array())).collect());
        let faces = loop_edges(&vertices)
            .filter_map(|[a, b]| {
                Some(Face {
                    n: (b - a).perp().unit()?,
                    points: vec![a, b],
                })
            })
            .collect();
        Self { vertices, faces }
    }
}
pub struct Overlap {
    pub n: V,
    pub depth: f64,
    pub a: V,
    pub b: V,
}
impl Overlap {
    /// Converts the winning overlap axis and its support witnesses into a contact.
    pub fn penetration(&self) -> Penetration<2> {
        Penetration {
            normal: self.n.array(),
            depth: self.depth,
            a: self.a.array(),
            b: self.b.array(),
        }
    }
}
/// Returns the least overlapping tested axis, or `None` if an axis separates the polytopes.
pub fn test(a: &Poly, b: &Poly) -> Option<Overlap> {
    let mut best: Option<Overlap> = None;
    let mut check = |n: V| {
        for n in [n, -n] {
            let x = a.extreme(n);
            let y = b.extreme(-n);
            let depth = (x - y).dot(n);
            if depth < 0. {
                return false;
            }
            if best.as_ref().is_none_or(|old| depth < old.depth) {
                best = Some(Overlap {
                    n,
                    depth,
                    a: x,
                    b: y,
                });
            }
        }
        true
    };
    for p in [a, b] {
        for f in &p.faces {
            if !check(f.n) {
                return None;
            }
        }
    }
    best
}
