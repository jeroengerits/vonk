use super::{Gpu3, GpuBatch, GpuError, GpuMaterial, GpuMesh, IndexedMesh, Matrix4, PbrView, error};
use std::{collections::BTreeMap, ops::Range, sync::Arc};

struct Object {
    source: usize,
    detail: IndexedMesh,
    proxy: IndexedMesh,
    min: [f64; 3],
    max: [f64; 3],
}

fn position(v: &[u8; 44]) -> [f64; 3] {
    let words = v.as_chunks::<4>().0;
    std::array::from_fn(|i| f64::from(f32::from_le_bytes(words[i])))
}

impl Object {
    fn new(source: usize, detail: IndexedMesh, proxy: IndexedMesh) -> Self {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for mesh in [&detail, &proxy] {
            for vertex in mesh.vertices.as_chunks::<44>().0 {
                for (i, p) in position(vertex).into_iter().enumerate() {
                    min[i] = min[i].min(p);
                    max[i] = max[i].max(p);
                }
            }
        }
        Self {
            source,
            detail,
            proxy,
            min,
            max,
        }
    }
}

fn planar_fan(
    center: usize,
    edges: &[(usize, u32, u32)],
    vertices: &[[u8; 44]],
) -> Option<Vec<u32>> {
    use vonk_math::Vector3;
    let mut next = BTreeMap::new();
    for &(_, a, b) in edges {
        if next.insert(a, b).is_some() {
            return None;
        }
    }
    let start = *next.keys().next()?;
    let mut current = start;
    let mut ring = Vec::with_capacity(edges.len());
    while let Some(to) = next.remove(&current) {
        if vertices[current as usize][24..] != vertices[center][24..] {
            return None;
        }
        ring.push(current);
        current = to;
    }
    if current != start || !next.is_empty() {
        return None;
    }
    let origin = position(&vertices[center]);
    let points: Vec<[f64; 3]> = ring
        .iter()
        .map(|&i| {
            let p = position(&vertices[i as usize]);
            std::array::from_fn(|k| p[k] - origin[k])
        })
        .collect();
    let normal = Vector3::cross_f64(points[0], points[1]);
    let dot = |v: [f64; 3]| normal[0] * v[0] + normal[1] * v[1] + normal[2] * v[2];
    let sub = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|k| a[k] - b[k]);
    for (i, &a) in points.iter().enumerate() {
        let j = (i + 1) % points.len();
        let b = points[j];
        if dot(a) != 0. || dot(Vector3::cross_f64(a, b)) <= 0. {
            return None;
        }
        for (k, &p) in points.iter().enumerate() {
            if k != i && k != j && dot(Vector3::cross_f64(sub(b, a), sub(p, a))) <= 0. {
                return None;
            }
        }
    }
    Some(ring)
}

fn simplify(mesh: &IndexedMesh) -> IndexedMesh {
    let vertices = mesh.vertices.as_chunks::<44>().0;
    let mut fans = vec![Vec::new(); vertices.len()];
    let mut triangles: Vec<_> = mesh
        .indices
        .as_chunks::<12>()
        .0
        .iter()
        .enumerate()
        .map(|(i, bytes)| {
            let words = bytes.as_chunks::<4>().0;
            let face: [u32; 3] = std::array::from_fn(|k| u32::from_le_bytes(words[k]));
            for k in 0..3 {
                let edges = &mut fans[face[k] as usize];
                if edges.len() <= 16 {
                    edges.push((i, face[(k + 1) % 3], face[(k + 2) % 3]));
                }
            }
            Some(face)
        })
        .collect();
    let mut used = vec![false; triangles.len()];
    for (center, edges) in fans.iter().enumerate() {
        if !(3..=16).contains(&edges.len()) || edges.iter().any(|&(i, _, _)| used[i]) {
            continue;
        }
        let Some(ring) = planar_fan(center, edges, vertices) else {
            continue;
        };
        for (k, &(i, _, _)) in edges.iter().enumerate() {
            used[i] = true;
            triangles[i] = (k + 2 < ring.len()).then(|| [ring[0], ring[k + 1], ring[k + 2]]);
        }
    }
    let mut remap = vec![None; vertices.len()];
    let mut proxy = IndexedMesh {
        vertices: vec![],
        indices: vec![],
        count: 0,
    };
    for i in triangles.into_iter().flatten().flatten() {
        let index = remap[i as usize].get_or_insert_with(|| {
            let index = proxy.vertex_count() as u32;
            proxy.vertices.extend(vertices[i as usize]);
            index
        });
        proxy.indices.extend(index.to_le_bytes());
        proxy.count += 1;
    }
    proxy
}

struct Cluster {
    min: [f64; 3],
    max: [f64; 3],
    objects: Range<usize>,
    children: Vec<usize>,
    triangles: u64,
}

impl Cluster {
    fn build(nodes: &mut Vec<Self>, items: &mut [Object], offset: usize) -> usize {
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for item in items.iter() {
            for i in 0..3 {
                min[i] = min[i].min(item.min[i]);
                max[i] = max[i].max(item.max[i]);
            }
        }
        let (children, triangles) = if items.len() == 1 {
            (vec![], u64::from(items[0].detail.count / 3))
        } else {
            let mut axis = 0;
            for i in 1..3 {
                if max[i] - min[i] > max[axis] - min[axis] {
                    axis = i;
                }
            }
            let center = |o: &Object| o.min[axis] + o.max[axis];
            items.sort_by(|a, b| center(a).total_cmp(&center(b)));
            let (left, right) = items.split_at_mut(items.len() / 2);
            let ids = vec![
                Self::build(nodes, left, offset),
                Self::build(nodes, right, offset + left.len()),
            ];
            (
                ids,
                items.iter().map(|o| u64::from(o.proxy.count / 3)).sum(),
            )
        };
        nodes.push(Self {
            min,
            max,
            objects: offset..offset + items.len(),
            children,
            triangles,
        });
        nodes.len() - 1
    }
}

/// World-space object hierarchy for one opaque PBR material.
///
/// Objects use supplied proxies or proxies generated from indexed geometry.
/// Internal nodes combine proxies on demand. Only the current selection
/// retains GPU buffers; the source meshes stay on the CPU for future visits.
pub struct Hlod {
    objects: Vec<Object>,
    nodes: Vec<Cluster>,
    distance: f64,
    resident: BTreeMap<usize, GpuMesh>,
}

/// Work submitted by one successful [`Hlod::render`] call, including transitions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HlodStats {
    /// Nonempty indexed draws in the color pass.
    pub draws: usize,
    /// Submitted triangles before depth testing and screen-door masking.
    pub triangles: u64,
    /// Newly uploaded meshes.
    pub uploads: usize,
    /// Previously resident meshes released after rendering.
    pub evictions: usize,
}

impl Hlod {
    /// Generates proxies from world-space detail meshes in input order.
    ///
    /// Removes centers of disjoint convex planar fans of 3–16 triangles
    /// with shared indices, consistent winding and constant normals and UVs.
    /// Boundary attributes survive; interior tint detail can fade away.
    ///
    /// # Errors
    /// Returns the same validation errors as [`Self::new`].
    pub fn generate(meshes: Vec<IndexedMesh>, distance: f32) -> Result<Self, GpuError> {
        let mut tree = Self::new(
            meshes
                .into_iter()
                .map(|detail| {
                    let proxy = simplify(&detail);
                    (detail, proxy)
                })
                .collect(),
            distance,
        )?;
        tree.single_proxy();
        Ok(tree)
    }

    fn single_proxy(&mut self) {
        if self.objects.len() == 1 && self.objects[0].proxy.count < self.objects[0].detail.count {
            let o = &self.objects[0];
            self.nodes.push(Cluster {
                min: o.min,
                max: o.max,
                objects: 0..1,
                children: vec![0],
                triangles: u64::from(o.proxy.count / 3),
            });
        }
    }

    /// Replaces one detail mesh by its original input index and generates its proxy.
    ///
    /// Rebuilds spatial clusters and drops resident buffers after validation.
    /// Other objects keep their existing proxies, including authored ones.
    ///
    /// # Errors
    /// Unknown indices and oversized merged proxies leave the tree untouched.
    pub fn replace(&mut self, index: usize, detail: IndexedMesh) -> Result<(), GpuError> {
        if index >= self.objects.len() {
            return Err(error("unknown LOD source"));
        }
        let proxy = simplify(&detail);
        let mut vertices = proxy.vertex_count() as u64;
        let mut indices = u64::from(proxy.count);
        for o in &self.objects {
            if o.source != index {
                vertices += o.proxy.vertex_count() as u64;
                indices += u64::from(o.proxy.count);
            }
        }
        if vertices > u64::from(u32::MAX) || indices > u64::from(u32::MAX) {
            return Err(error("oversized merged proxy"));
        }
        self.objects.sort_unstable_by_key(|o| o.source);
        self.objects[index] = Object::new(index, detail, proxy);
        self.nodes.clear();
        Cluster::build(&mut self.nodes, &mut self.objects, 0);
        self.single_proxy();
        self.resident.clear();
        Ok(())
    }
    /// Splits object bounds at the median along the longest axis.
    ///
    /// `distance` is the transition midpoint for a pair. A cluster of `n`
    /// objects switches at `distance * sqrt(n / 2)` from its bounding box,
    /// with a 20% fade on either side. A single object always uses detail.
    ///
    /// # Errors
    /// Rejects empty input, invalid distance and proxies exceeding the combined index range.
    pub fn new(meshes: Vec<(IndexedMesh, IndexedMesh)>, distance: f32) -> Result<Self, GpuError> {
        if meshes.is_empty() || !distance.is_finite() || distance <= 0. {
            return Err(error("expected objects and a positive finite LOD distance"));
        }
        let mut vertices = 0u32;
        let mut indices = 0u32;
        let mut objects = Vec::with_capacity(meshes.len());
        for (detail, proxy) in meshes {
            vertices = vertices
                .checked_add(u32::try_from(proxy.vertices.len() / 44).map_err(error)?)
                .ok_or_else(|| error("too many proxy vertices"))?;
            indices = indices
                .checked_add(proxy.count)
                .ok_or_else(|| error("too many proxy indices"))?;
            objects.push(Object::new(objects.len(), detail, proxy));
        }
        let mut nodes = Vec::new();
        Cluster::build(&mut nodes, &mut objects, 0);
        Ok(Self {
            objects,
            nodes,
            distance: f64::from(distance),
            resident: BTreeMap::new(),
        })
    }

    fn visit(&self, id: usize, eye: [f64; 3], mask: [u8; 2], out: &mut Vec<(usize, [u8; 2])>) {
        let node = &self.nodes[id];
        let [lo, hi] = mask;
        let children = &node.children;
        if !children.is_empty() {
            let distance = eye
                .iter()
                .enumerate()
                .map(|(i, &v)| (v - v.clamp(node.min[i], node.max[i])).powi(2))
                .sum::<f64>()
                .sqrt();
            let midpoint = self.distance * (node.objects.len().max(2) as f64 / 2.).sqrt();
            let both_coarse = children.iter().all(|&child| {
                let count = self.nodes[child].objects.len();
                count > 1 && distance >= 1.2 * self.distance * (count as f64 / 2.).sqrt()
            });
            let split = if both_coarse {
                if distance >= midpoint { hi } else { lo }
            } else {
                let fade = ((distance / midpoint - 0.8) / 0.4).clamp(0., 1.);
                lo + ((f64::from(hi - lo) * fade).round() as i8).unsigned_abs()
            };
            if split > lo {
                out.push((id, [lo, split]));
            }
            if split < hi {
                for &child in children {
                    self.visit(child, eye, [split, hi], out);
                }
            }
        } else {
            out.push((id, mask));
        }
    }

    fn selection(&self, eye: [f32; 3]) -> Result<Vec<(usize, [u8; 2])>, GpuError> {
        if !eye.iter().all(|v| v.is_finite()) {
            return Err(error("nonfinite LOD eye"));
        }
        let mut out = Vec::new();
        self.visit(self.nodes.len() - 1, eye.map(f64::from), [0, 64], &mut out);
        Ok(out)
    }

    /// Predicts (indexed draws, submitted triangles) without allocating GPU resources.
    ///
    /// # Errors
    /// Rejects a nonfinite eye.
    pub fn cost(&self, eye: [f32; 3]) -> Result<(usize, u64), GpuError> {
        let selected = self.selection(eye)?;
        Ok((
            selected.len(),
            selected.iter().map(|&(i, _)| self.nodes[i].triangles).sum(),
        ))
    }

    fn upload(&self, gpu: &Gpu3, id: usize) -> Result<GpuMesh, GpuError> {
        let node = &self.nodes[id];
        if node.children.is_empty() {
            return gpu.upload_mesh(&self.objects[node.objects.start].detail);
        }
        let mut merged = IndexedMesh {
            vertices: vec![],
            indices: vec![],
            count: 0,
        };
        for o in &self.objects[node.objects.clone()] {
            let base = u32::try_from(merged.vertices.len() / 44).map_err(error)?;
            merged.vertices.extend_from_slice(&o.proxy.vertices);
            for &bytes in o.proxy.indices.as_chunks::<4>().0 {
                merged
                    .indices
                    .extend_from_slice(&(base + u32::from_le_bytes(bytes)).to_le_bytes());
            }
            merged.count += o.proxy.count;
        }
        gpu.upload_mesh(&merged)
    }

    /// Renders selected clusters using complementary 8×8 screen-door masks.
    ///
    /// Returns RGBA8 pixels and submission counts. A successful draw replaces
    /// the resident set. Call [`Self::clear`] before changing devices.
    ///
    /// # Errors
    /// Rejects shadows, foreign resources, invalid views and upload or draw
    /// failures. Failed submissions preserve the previous resident set.
    pub fn render(
        &mut self,
        gpu: &Gpu3,
        material: &GpuMaterial,
        view: PbrView,
    ) -> Result<(Vec<u8>, HlodStats), GpuError> {
        if view.shadow.is_some() {
            return Err(error("LOD transitions require an unshadowed view"));
        }
        if !Arc::ptr_eq(&material.owner, &gpu.owner)
            || self
                .resident
                .values()
                .next()
                .is_some_and(|m| !Arc::ptr_eq(&m.owner, &gpu.owner))
        {
            return Err(error("LOD resources belong to another renderer"));
        }
        let selected = self.selection(view.eye)?;
        let mut pending = BTreeMap::new();
        for &(id, _) in &selected {
            if !self.resident.contains_key(&id) {
                pending.insert(id, self.upload(gpu, id)?);
            }
        }
        let batches: Vec<_> = selected
            .iter()
            .map(|&(id, _)| GpuBatch {
                mesh: self.resident.get(&id).unwrap_or_else(|| &pending[&id]),
                material,
                transforms: &[Matrix4::IDENTITY],
            })
            .collect();
        let masks: Vec<_> = selected
            .iter()
            .map(|(_, mask)| std::slice::from_ref(mask))
            .collect();
        let pixels = gpu.render_faded(&batches, view, &masks)?;
        let stats = HlodStats {
            draws: batches.len(),
            triangles: batches.iter().map(|b| u64::from(b.mesh.count / 3)).sum(),
            uploads: pending.len(),
            evictions: self.resident.len() + pending.len() - selected.len(),
        };
        for (id, _) in selected {
            if let Some(mesh) = self.resident.remove(&id) {
                pending.insert(id, mesh);
            }
        }
        self.resident = pending;
        Ok((pixels, stats))
    }

    /// Releases resident meshes and returns their count, preserving CPU geometry.
    pub fn clear(&mut self) -> usize {
        let n = self.resident.len();
        self.resident.clear();
        n
    }
}
