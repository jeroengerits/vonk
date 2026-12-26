use crate::{Penetration, math64::V};
use vonk_geometry::{ConvexPolygon, ConvexPolyhedron};

pub struct Poly {
    pub vertices: Vec<V>,
    pub faces: Vec<Face>,
    pub edges: Vec<[V; 2]>,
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
/// Orders face vertices around the supplied normal and removes redundant collinear corners when possible.
fn outline(mut p: Vec<V>, n: V) -> Vec<V> {
    let c = p.iter().fold(V::ZERO, |a, &b| a + b) * (1. / p.len() as f64);
    let x = (p[0] - c).unit().unwrap_or(V::AXES[0]);
    let y = n.cross(x);
    let angle = |v: V| (v - c).dot(y).atan2((v - c).dot(x));
    p.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)));
    let len = p.len();
    let filtered: Vec<_> = (0..len)
        .filter_map(|i| {
            let u = p[i] - p[(i + len - 1) % len];
            let v = p[(i + 1) % len] - p[i];
            (u.cross(v).len() > 1e-12 * u.len() * v.len()).then_some(p[i])
        })
        .collect();
    if filtered.len() >= 3 { filtered } else { p }
}
impl Poly {
    /// Constructs face and edge features in the supplied orthonormal box frame.
    pub fn cuboid(c: V, h: V, axes: [V; 3], d: usize) -> Self {
        let mut vertices = vec![c];
        for (i, &axis) in axes.iter().take(d).enumerate() {
            let delta = axis * h.0[i];
            let len = vertices.len();
            for j in 0..len {
                vertices.push(vertices[j] + delta);
                vertices[j] = vertices[j] - delta;
            }
        }
        let mut faces = Vec::new();
        let mut edges = Vec::new();
        for (i, &axis) in axes.iter().take(d).enumerate() {
            let bit = 1 << i;
            for (j, &v) in vertices.iter().enumerate() {
                if j & bit == 0 {
                    edges.push([v, vertices[j | bit]]);
                }
            }
            for sign in [0, bit] {
                let n = if sign == 0 { -axis } else { axis };
                let points = vertices
                    .iter()
                    .enumerate()
                    .filter_map(|(j, &p)| (j & bit == sign).then_some(p))
                    .collect();
                faces.push(Face {
                    n,
                    points: if d == 3 { outline(points, n) } else { points },
                });
            }
        }
        Self {
            vertices,
            faces,
            edges,
        }
    }
    /// Selects a vertex maximizing projection along the query direction.
    pub fn extreme(&self, n: V) -> V {
        self.vertices
            .iter()
            .copied()
            .max_by(|a, b| a.dot(n).total_cmp(&b.dot(n)))
            .expect("every cuboid and validated convex hull has vertices")
    }
}
impl From<&ConvexPolygon> for Poly {
    /// Converts the polygon perimeter into planar support vertices, faces and edges.
    fn from(p: &ConvexPolygon) -> Self {
        let vertices = outline(
            p.vertices().iter().map(|v| V::from(v.to_array())).collect(),
            V::AXES[2],
        );
        let edges: Vec<_> = loop_edges(&vertices).collect();
        let faces = edges
            .iter()
            .filter_map(|&[a, b]| {
                Some(Face {
                    n: (b - a).perp().unit()?,
                    points: vec![a, b],
                })
            })
            .collect();
        Self {
            vertices,
            faces,
            edges,
        }
    }
}
impl From<&ConvexPolyhedron> for Poly {
    /// Builds support features from a closed shell, orienting face normals away from its center.
    fn from(p: &ConvexPolyhedron) -> Self {
        let mesh = p.mesh();
        let vertices: Vec<_> = mesh
            .vertices()
            .iter()
            .map(|v| V::from(v.to_array()))
            .collect();
        let center = vertices.iter().fold(V::ZERO, |a, &b| a + b) * (1. / vertices.len() as f64);
        let mut faces: Vec<Face> = Vec::new();
        for &[i, j, k] in mesh.indices() {
            let [a, b, c] = [vertices[i], vertices[j], vertices[k]];
            let Some(mut n) = (b - a).cross(c - a).unit() else {
                continue;
            };
            if n.dot(a - center) < 0. {
                n = -n;
            }
            if let Some(face) = faces.iter_mut().find(|f| {
                (f.n - n).len() < 1e-10
                    && (a - f.points[0]).dot(n).abs() < 1e-10 * (a - center).len()
            }) {
                for v in [a, b, c] {
                    if !face.points.contains(&v) {
                        face.points.push(v);
                    }
                }
            } else {
                faces.push(Face {
                    n,
                    points: vec![a, b, c],
                });
            }
        }
        let mut edges = vec![];
        for f in &mut faces {
            f.points = outline(std::mem::take(&mut f.points), f.n);
            edges.extend(loop_edges(&f.points));
        }
        Self {
            vertices,
            faces,
            edges,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Axis {
    FaceA,
    FaceB,
    Edges(usize, usize),
}
pub struct Overlap {
    pub n: V,
    pub depth: f64,
    pub axis: Axis,
    pub a: V,
    pub b: V,
}
impl Overlap {
    /// Converts the winning overlap axis and its support witnesses into a contact.
    pub fn penetration<const D: usize>(&self) -> Penetration<D> {
        Penetration {
            normal: self.n.array(),
            depth: self.depth,
            a: self.a.array(),
            b: self.b.array(),
        }
    }
}
/// Returns the least overlapping tested axis, or `None` if an axis separates the polytopes.
pub fn test(a: &Poly, b: &Poly, d: usize, angular: f64) -> Option<Overlap> {
    let mut best: Option<Overlap> = None;
    let mut check = |axis: Axis, n: V| {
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
                    axis,
                    a: x,
                    b: y,
                });
            }
        }
        true
    };
    for (p, axis) in [(a, Axis::FaceA), (b, Axis::FaceB)] {
        for f in &p.faces {
            if !check(axis, f.n) {
                return None;
            }
        }
    }
    if d == 3 {
        for (i, &[p, q]) in a.edges.iter().enumerate() {
            let Some(u) = (q - p).unit() else { continue };
            for (j, &[r, s]) in b.edges.iter().enumerate() {
                let Some(v) = (s - r).unit() else { continue };
                let cross = u.cross(v);
                if cross.len() > angular && !check(Axis::Edges(i, j), cross.unit()?) {
                    return None;
                }
            }
        }
    }
    best
}
