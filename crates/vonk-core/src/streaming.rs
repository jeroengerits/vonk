//! Camera-driven terrain with bounded background generation and caller-owned uploads.
//!
//! ```
//! use vonk_core::{math::Point3, streaming::TerrainStream};
//! let mut terrain = TerrainStream::new(72, 1, 2)?;
//! terrain.track(Point3::ORIGIN)?;
//! terrain.settle(Ok)?;
//! assert_eq!(terrain.stats().resident, 9);
//! # Ok::<(),std::io::Error>(())
//! ```
use crate::{
    chunk::{ChunkKey, ChunkMap},
    ecs::Tasks,
    math::{Point3, Vector3},
    noise::{Fractal, Noise2},
    terrain::HeightMap,
};
use std::{collections::VecDeque, io};

const SIDE: i32 = 32;
type Request = (ChunkKey, u8);

/// One world-space sample with a unit normal pointing toward positive Y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// X and Z are horizontal coordinates.
    pub position: [f32; 3],
    /// Central differences sampled across chunk boundaries.
    pub normal: [f32; 3],
}

/// Indexed terrain with a full-resolution perimeter at every detail level.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// Shared samples in world space.
    pub vertices: Vec<Sample>,
    /// Upward facing triangle triples.
    pub indices: Vec<u32>,
}

impl Tile {
    #[cfg(feature = "gpu3d")]
    /// Uploads a height-tinted mesh for use in scene batches.
    ///
    /// # Errors
    /// Returns a GPU error for invalid geometry or unsupported buffer sizes.
    pub fn upload(
        self,
        gpu: &crate::render::Gpu3,
    ) -> Result<crate::render::GpuMesh, crate::render::GpuError> {
        use crate::render::{GpuVertex, IndexedMesh, LitVertex};
        let vertices = self
            .vertices
            .into_iter()
            .map(|Sample { position, normal }| {
                let t = ((position[1] + 4.) / 8.).clamp(0., 1.);
                LitVertex {
                    vertex: GpuVertex {
                        position,
                        color: [0.05 + t * t * 0.68, 0.26 + 0.38 * t, 0.22 + 0.1 * t],
                    },
                    normal,
                    uv: [position[0], position[2]],
                }
            })
            .collect();
        gpu.upload_mesh(&IndexedMesh::lit(vertices, self.indices)?)
    }
}

#[derive(Clone)]
enum Source {
    Noise(u64),
    #[cfg(feature = "procedural")]
    Graph(std::sync::Arc<crate::procedural::TerrainSource>),
}

impl Source {
    fn contains(&self, key: ChunkKey) -> bool {
        match (self, key) {
            (Self::Noise(_), _) => true,
            #[cfg(feature = "procedural")]
            (Self::Graph(source), (x, z)) => [x, z]
                .into_iter()
                .zip(source.dimensions())
                .all(|(k, n)| (0..(n as i32 / SIDE)).contains(&k)),
        }
    }

    fn generate(&self, request: Request) -> Option<Tile> {
        let ((cx, cz), _) = request;
        match self {
            Self::Noise(seed) => {
                let map = noise_map(*seed, cx, cz)?;
                mesh(request, |x, z| map.samples()[z * 35 + x])
            }
            #[cfg(feature = "procedural")]
            Self::Graph(source) => {
                let x = usize::try_from(cx * SIDE).ok()?;
                let z = usize::try_from(cz * SIDE).ok()?;
                let [w, h] = source.dimensions();
                let min = [x.saturating_sub(1), z.saturating_sub(1)];
                let max = [(x + 33).min(w - 1), (z + 33).min(h - 1)];
                let map = source.heights(min, max).ok()?;
                let stride = map.dimensions().0;
                mesh(request, |u, v| {
                    let col = (x + u).saturating_sub(1).min(max[0]) - min[0];
                    let row = (z + v).saturating_sub(1).min(max[1]) - min[1];
                    map.samples()[row * stride + col]
                })
            }
        }
    }
}

fn noise_map(seed: u64, cx: i32, cz: i32) -> Option<HeightMap> {
    let noise = Noise2::Perlin(seed);
    let settings = Fractal {
        octaves: 4,
        frequency: 0.038,
        lacunarity: 2.,
        persistence: 0.5,
    };
    let mut heights = Vec::with_capacity(35 * 35);
    for z in -1..=SIDE + 1 {
        for x in -1..=SIDE + 1 {
            heights.push(
                (12. * noise.fractal(
                    f64::from(cx * SIDE + x),
                    f64::from(cz * SIDE + z),
                    settings,
                )?) as f32,
            );
        }
    }
    HeightMap::new(35, 35, heights).ok()
}

fn mesh(((cx, cz), level): Request, h: impl Fn(usize, usize) -> f32) -> Option<Tile> {
    let stride = 1usize << level;
    let mut vertices = Vec::with_capacity(1089);
    let mut lookup = [[0u32; 33]; 33];
    for (z, row) in lookup.iter_mut().enumerate() {
        for (x, id) in row.iter_mut().enumerate() {
            if x != 0 && x != 32 && z != 0 && z != 32 && (x % stride != 0 || z % stride != 0) {
                continue;
            }
            *id = u32::try_from(vertices.len()).ok()?;
            let normal = Vector3::new(
                h(x, z + 1) - h(x + 2, z + 1),
                2.,
                h(x + 1, z) - h(x + 1, z + 2),
            )
            .normalize();
            vertices.push(Sample {
                position: [
                    (cx * SIDE) as f32 + x as f32,
                    h(x + 1, z + 1),
                    (cz * SIDE) as f32 + z as f32,
                ],
                normal: normal.to_array(),
            });
        }
    }
    let mut indices = Vec::with_capacity(6144);
    for z in (0..32).step_by(stride) {
        for x in (0..32).step_by(stride) {
            let (r, b) = (x + stride, z + stride);
            let [a, d, c, e] = [lookup[z][x], lookup[b][x], lookup[b][r], lookup[z][r]];
            if stride == 1 || (x > 0 && z > 0 && r < 32 && b < 32) {
                indices.extend([a, d, c, a, c, e]);
                continue;
            }
            // Fan to each unit edge on the perimeter so neighboring LODs need no skirts.
            let center = u32::try_from(vertices.len()).ok()?;
            let (u, v) = (x + stride / 2, z + stride / 2);
            vertices.push(Sample {
                position: [
                    (cx * SIDE) as f32 + u as f32,
                    h(u + 1, v + 1),
                    (cz * SIDE) as f32 + v as f32,
                ],
                normal: Vector3::new(
                    h(u, v + 1) - h(u + 2, v + 1),
                    2.,
                    h(u + 1, v) - h(u + 1, v + 2),
                )
                .normalize()
                .to_array(),
            });
            let mut edge = |outer: bool, at: &dyn Fn(usize) -> u32| {
                let step = if outer { 1 } else { stride };
                for i in (0..stride).step_by(step) {
                    indices.extend([center, at(i), at(i + step)]);
                }
            };
            edge(x == 0, &|i| lookup[z + i][x]);
            edge(b == 32, &|i| lookup[b][x + i]);
            edge(r == 32, &|i| lookup[b - i][r]);
            edge(z == 0, &|i| lookup[z][r - i]);
        }
    }
    vertices.shrink_to_fit();
    indices.shrink_to_fit();
    Some(Tile { vertices, indices })
}

/// Counts include obsolete work until it is collected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamStats {
    /// Signed chunk under the camera, absent before tracking or after clearing.
    pub center: Option<ChunkKey>,
    /// Payloads available for rendering.
    pub resident: usize,
    /// Queued, generating and completed but uncollected tiles.
    pub pending: usize,
}

/// A square of 32-unit chunks with up to three distance-based detail levels.
///
/// The stream owns at most `(2 * radius + 1)^2` resident payloads and
/// `capacity` outstanding tiles. The caller controls the size of each payload.
/// Dropping the stream joins its workers.
pub struct TerrainStream<T> {
    source: Source,
    radius: u8,
    capacity: usize,
    center: Option<ChunkKey>,
    desired: Vec<Request>,
    loaded: ChunkMap<T>,
    tasks: Tasks<Option<Tile>>,
    pending: VecDeque<Request>,
}

impl<T> TerrainStream<T> {
    /// Starts up to four workers with a shared outstanding tile limit.
    ///
    /// # Errors
    /// Rejects radii above four, capacities outside 1..=16 and worker startup failures.
    pub fn new(seed: u64, radius: u8, capacity: usize) -> io::Result<Self> {
        Self::start(Source::Noise(seed), radius, capacity)
    }

    #[cfg(feature = "procedural")]
    /// Streams a finite terrain graph in 32-unit chunks starting at the origin.
    ///
    /// Each field spans two chunks per axis. The target square is clipped to
    /// the graph. Normals use neighboring samples and repeat outer edge heights.
    ///
    /// # Examples
    ///
    /// ```
    /// use vonk_core::{math::Point3, procedural::Graph, streaming::TerrainStream};
    /// let mut stream = TerrainStream::from_graph(Graph::default(), 1, 2)?;
    /// stream.track(Point3::ORIGIN)?;
    /// stream.settle(Ok)?;
    /// assert_eq!(stream.stats().resident, 4);
    /// # Ok::<(),std::io::Error>(())
    /// ```
    ///
    /// # Errors
    /// Rejects invalid recipes and reports the startup errors of [`Self::new`].
    pub fn from_graph(
        graph: crate::procedural::Graph,
        radius: u8,
        capacity: usize,
    ) -> io::Result<Self> {
        let source = crate::procedural::TerrainSource::new(graph)?;
        Self::start(Source::Graph(std::sync::Arc::new(source)), radius, capacity)
    }

    fn start(source: Source, radius: u8, capacity: usize) -> io::Result<Self> {
        if radius > 4 || !(1..=16).contains(&capacity) {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        Ok(Self {
            source,
            radius,
            capacity,
            center: None,
            desired: Vec::new(),
            loaded: ChunkMap::new(SIDE).ok_or(io::ErrorKind::InvalidInput)?,
            tasks: Tasks::new(capacity.min(4), capacity)?,
            pending: VecDeque::new(),
        })
    }

    /// Changes the target square, drops obsolete payloads and queues nearest tiles first.
    ///
    /// # Errors
    /// Rejects nonfinite cameras and horizontal coordinates beyond ±8 million
    /// before changing the target. Reports worker submission errors.
    pub fn track(&mut self, camera: Point3) -> io::Result<()> {
        if !camera.to_vector().is_finite()
            || camera.x.abs() > 8_000_000.
            || camera.z.abs() > 8_000_000.
        {
            return Err(io::Error::from(io::ErrorKind::InvalidInput));
        }
        let (key, _) = self
            .loaded
            .locate((camera.x.floor() as i32, camera.z.floor() as i32));
        if self.center != Some(key) {
            let mut desired = Vec::new();
            for distance in 0..=self.radius {
                let ring = i32::from(distance);
                for z in -ring..=ring {
                    for x in -ring..=ring {
                        let candidate = (key.0 + x, key.1 + z);
                        if x.abs().max(z.abs()) == ring && self.source.contains(candidate) {
                            desired.push((candidate, distance.min(2)));
                        }
                    }
                }
            }
            for old in &self.desired {
                if !desired.contains(old) {
                    self.loaded.unload(old.0);
                }
            }
            drop(self.loaded.drain_dirty());
            self.center = Some(key);
            self.desired = desired;
        }
        self.fill()
    }

    fn fill(&mut self) -> io::Result<()> {
        for &request in &self.desired {
            if self.pending.len() == self.capacity {
                break;
            }
            if self.loaded.get(request.0).is_none() && !self.pending.contains(&request) {
                let source = self.source.clone();
                self.tasks
                    .submit(move || source.generate(request))
                    .map_err(io::Error::other)?;
                self.pending.push_back(request);
            }
        }
        Ok(())
    }

    fn collect(
        &mut self,
        wait: bool,
        mut upload: impl FnMut(Tile) -> io::Result<T>,
    ) -> io::Result<()> {
        self.fill()?;
        let mut budget = if wait { usize::MAX } else { self.capacity };
        while !self.pending.is_empty() && budget > 0 {
            let result = if wait {
                self.tasks.wait_next()
            } else {
                self.tasks.try_next()
            };
            if matches!(result, Ok(None)) {
                break;
            }
            let request = self.pending.pop_front().ok_or(io::ErrorKind::InvalidData)?;
            let tile = result
                .map_err(io::Error::other)?
                .flatten()
                .ok_or(io::ErrorKind::InvalidData)?;
            if self.desired.contains(&request) {
                self.loaded.load(request.0, upload(tile)?);
            }
            self.fill()?;
            budget -= 1;
        }
        Ok(())
    }

    /// Collects up to one queue's worth of ready results without waiting on workers.
    ///
    /// # Errors
    /// Generation, queue and caller upload errors propagate. Retry to requeue failed tiles.
    pub fn pump(&mut self, upload: impl FnMut(Tile) -> io::Result<T>) -> io::Result<()> {
        self.collect(false, upload)
    }

    /// Waits for the entire target square and discards stale results.
    ///
    /// # Errors
    /// Reports the same failures as [`Self::pump`].
    pub fn settle(&mut self, upload: impl FnMut(Tile) -> io::Result<T>) -> io::Result<()> {
        self.collect(true, upload)
    }

    /// Iterates resident payloads in ring order, with level zero at the center.
    pub fn residents(&self) -> impl Iterator<Item = (ChunkKey, u8, &T)> {
        self.desired
            .iter()
            .filter_map(|&(key, level)| Some((key, level, self.loaded.get(key)?)))
    }

    /// Reports queue occupancy without collecting completed jobs.
    pub fn stats(&self) -> StreamStats {
        StreamStats {
            center: self.center,
            resident: self.residents().count(),
            pending: self.pending.len(),
        }
    }

    /// Drops resident payloads and waits for outstanding work without publishing it.
    ///
    /// # Errors
    /// Reports worker failures while draining the queue.
    pub fn clear(&mut self) -> io::Result<()> {
        self.center = None;
        for (key, _) in self.desired.drain(..) {
            self.loaded.unload(key);
        }
        drop(self.loaded.drain_dirty());
        while self.pending.pop_front().is_some() {
            self.tasks.wait_next().map_err(io::Error::other)?;
        }
        Ok(())
    }
}
