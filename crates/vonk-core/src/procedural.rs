//! Versioned terrain graphs with deterministic, row-major height fields.
use crate::{
    noise::{Fractal, Noise2},
    terrain::HeightMap,
};
use serde::{Deserialize, Serialize};
use std::io;

/// One scalar field operation. Links use zero-based indices of earlier nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Node {
    /// Four octaves of seeded Perlin noise.
    Noise {
        /// Base cycles across the map, from 1 to 16.
        frequency: u8,
    },
    /// A radial falloff with its peak at the map center.
    Island {
        /// Radius at zero elevation, from 1 to 64 grid intervals.
        radius: u8,
    },
    /// Weighted linear interpolation between two fields.
    Mix {
        /// First source.
        a: usize,
        /// Second source.
        b: usize,
        /// Weight of the second source, from 0 to 100.
        percent: u8,
    },
    /// Quantize elevation to evenly spaced terraces.
    Terrace {
        /// Source field.
        input: usize,
        /// Steps per height unit, from 1 to 32.
        steps: u8,
    },
    /// Connects two rectangular regions with one shared row or column.
    Join {
        /// Region at the lower coordinates.
        a: usize,
        /// Region at the higher coordinates.
        b: usize,
        /// Append rows along Z when true, columns along X otherwise.
        along_z: bool,
        /// Blend width on each side of the common edge, 1–16 samples.
        blend: u8,
    },
}

/// A bounded terrain recipe. Evaluate with [`Self::generate`] after editing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Graph {
    /// Version 1 accepts eight scalar operations. Version 2 also accepts joins.
    pub version: u8,
    /// World seed. Each noise node gets a stream keyed by its index.
    pub seed: u64,
    /// Operations in topological order, up to 64 in version 2.
    pub nodes: Vec<Node>,
    /// Index of the field returned to the caller.
    pub output: usize,
}

impl Default for Graph {
    fn default() -> Self {
        Self {
            version: 1,
            seed: 42,
            nodes: vec![
                Node::Noise { frequency: 4 },
                Node::Island { radius: 26 },
                Node::Mix {
                    a: 1,
                    b: 0,
                    percent: 48,
                },
                Node::Terrace {
                    input: 2,
                    steps: 12,
                },
            ],
            output: 3,
        }
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned())
}

#[derive(Clone, Copy)]
struct Window {
    min: [usize; 2],
    max: [usize; 2],
}

impl Window {
    fn include(self, target: &mut Option<Self>) {
        let bounds = target.get_or_insert(self);
        for axis in 0..2 {
            bounds.min[axis] = bounds.min[axis].min(self.min[axis]);
            bounds.max[axis] = bounds.max[axis].max(self.max[axis]);
        }
    }

    fn width(self) -> usize {
        self.max[0] - self.min[0] + 1
    }

    fn index(self, x: usize, z: usize) -> usize {
        (z - self.min[1]) * self.width() + (x - self.min[0])
    }
}

impl Graph {
    /// Checks every operation, including disconnected branches.
    ///
    /// # Errors
    /// Rejects unsupported versions, invalid sizes, missing outputs, forward
    /// or cyclic links and out-of-range parameters.
    pub fn validate(&self) -> io::Result<()> {
        self.shapes().map(|_| ())
    }

    fn shapes(&self) -> io::Result<Vec<[usize; 2]>> {
        let limit = match self.version {
            1 => 8,
            2 => 64,
            _ => return Err(invalid("unsupported terrain graph version")),
        };
        if self.nodes.len() > limit || self.output >= self.nodes.len() {
            return Err(invalid("invalid terrain graph version, size or output"));
        }
        let mut shapes: Vec<[usize; 2]> = Vec::with_capacity(self.nodes.len());
        for (i, &node) in self.nodes.iter().enumerate() {
            let shape = match node {
                Node::Noise { frequency: 1..=16 } | Node::Island { radius: 1..=64 } => [65, 65],
                Node::Mix {
                    a,
                    b,
                    percent: 0..=100,
                } if a < i && b < i && shapes[a] == shapes[b] => shapes[a],
                Node::Terrace {
                    input,
                    steps: 1..=32,
                } if input < i => shapes[input],
                Node::Join {
                    a,
                    b,
                    along_z,
                    blend: 1..=16,
                } if self.version == 2 && a < i && b < i => {
                    let axis = usize::from(along_z);
                    let mut size = shapes[a];
                    if size[1 - axis] != shapes[b][1 - axis] {
                        return Err(invalid("join edges must have equal lengths"));
                    }
                    size[axis] += shapes[b][axis] - 1;
                    if size[axis] > 257 {
                        return Err(invalid("terrain exceeds four fields per axis"));
                    }
                    size
                }
                _ => {
                    return Err(invalid(
                        "invalid terrain parameter, link or field dimensions",
                    ));
                }
            };
            shapes.push(shape);
        }
        Ok(shapes)
    }

    /// Decodes a standalone JSON recipe of at most 64 KiB.
    ///
    /// # Errors
    /// Rejects oversized, malformed or invalid graphs.
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > 65536 {
            return Err(invalid("terrain graph exceeds 64 KiB"));
        }
        let graph: Self = serde_json::from_slice(bytes)?;
        graph.validate()?;
        Ok(graph)
    }

    /// Serializes the recipe without generated samples.
    ///
    /// # Errors
    /// Reports validation and JSON encoding errors.
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        self.validate()?;
        Ok(serde_json::to_vec_pretty(self)?)
    }

    /// Evaluates the connected region with X varying fastest, up to 257×257 samples.
    ///
    /// # Errors
    /// Rejects invalid graphs and failed or nonfinite samples.
    pub fn generate(&self) -> io::Result<HeightMap> {
        let shapes = self.shapes()?;
        self.region(&shapes, [0, 0], shapes[self.output].map(|n| n - 1))
    }

    fn windows(&self, shapes: &[[usize; 2]], output: Window) -> Vec<Option<Window>> {
        let mut required = vec![None; self.output + 1];
        required[self.output] = Some(output);
        for i in (0..=self.output).rev() {
            if let Some(window) = required[i] {
                match self.nodes[i] {
                    Node::Join {
                        a,
                        b,
                        along_z,
                        blend,
                    } => {
                        let axis = usize::from(along_z);
                        let end = shapes[a][axis] - 1;
                        let blend = usize::from(blend);
                        // Inside the blend band both source edges contribute, even on a single side.
                        let mut left = window;
                        if left.min[axis] < end + blend {
                            left.min[axis] = left.min[axis].min(end);
                            left.max[axis] = if left.max[axis] > end - blend {
                                end
                            } else {
                                left.max[axis]
                            };
                            left.include(&mut required[a]);
                        }
                        let mut right = window;
                        if right.max[axis] > end - blend {
                            right.min[axis] = if right.min[axis] < end + blend {
                                0
                            } else {
                                right.min[axis] - end
                            };
                            right.max[axis] = right.max[axis].saturating_sub(end);
                            right.include(&mut required[b]);
                        }
                    }
                    Node::Mix { a, b, .. } => {
                        window.include(&mut required[a]);
                        window.include(&mut required[b]);
                    }
                    Node::Terrace { input, .. } => window.include(&mut required[input]),
                    Node::Island { .. } | Node::Noise { .. } => {}
                }
            }
        }
        required
    }

    fn region(
        &self,
        shapes: &[[usize; 2]],
        min: [usize; 2],
        max: [usize; 2],
    ) -> io::Result<HeightMap> {
        let output = Window { min, max };
        let required = self.windows(shapes, output);
        let mut fields: Vec<Vec<f32>> = Vec::with_capacity(self.output + 1);
        for (i, &node) in self.nodes.iter().enumerate().take(self.output + 1) {
            let Some(window) = required[i] else {
                fields.push(Vec::new());
                continue;
            };
            let read = |source: usize, x, z| {
                fields[source][required[source].expect("required input window").index(x, z)]
            };
            let mut heights =
                Vec::with_capacity(window.width() * (window.max[1] - window.min[1] + 1));
            for z in window.min[1]..=window.max[1] {
                for x in window.min[0]..=window.max[0] {
                    heights.push(match node {
                        Node::Noise { frequency } => {
                            let noise = Noise2::Perlin(self.seed.wrapping_add(i as u64));
                            let settings = Fractal {
                                octaves: 4,
                                frequency: f64::from(frequency) / 64.,
                                lacunarity: 2.,
                                persistence: 0.5,
                            };
                            noise
                                .fractal(x as f64, z as f64, settings)
                                .ok_or_else(|| invalid("invalid noise sample"))?
                                as f32
                        }
                        Node::Island { radius } => {
                            let (dx, dz) = (x as f32 - 32., z as f32 - 32.);
                            1. - (dx * dx + dz * dz).sqrt() / f32::from(radius)
                        }
                        Node::Mix { a, b, percent } => {
                            let t = f32::from(percent) / 100.;
                            read(a, x, z) * (1. - t) + read(b, x, z) * t
                        }
                        Node::Terrace { input, steps } => {
                            let n = f32::from(steps);
                            (read(input, x, z) * n).round() / n
                        }
                        Node::Join {
                            a,
                            b,
                            along_z,
                            blend,
                        } => {
                            let axis = usize::from(along_z);
                            let end = shapes[a][axis] - 1;
                            let p = [x, z][axis];
                            let sample = |source: usize, coord: usize| {
                                let (u, v) = if along_z { (x, coord) } else { (coord, z) };
                                read(source, u, v)
                            };
                            let local = if p <= end {
                                sample(a, p)
                            } else {
                                sample(b, p - end)
                            };
                            let distance = p.abs_diff(end);
                            if distance >= usize::from(blend) {
                                local
                            } else {
                                let seam = (sample(a, end) + sample(b, 0)) * 0.5;
                                let t = distance as f32 / f32::from(blend);
                                let weight = t * t * (3. - 2. * t);
                                seam * (1. - weight) + local * weight
                            }
                        }
                    });
                }
            }
            fields.push(heights);
        }
        let (w, h) = (output.width(), max[1] - min[1] + 1);
        HeightMap::new(w, h, fields.pop().ok_or_else(|| invalid("missing output"))?)
            .map_err(|_| invalid("invalid terrain heights"))
    }

    /// Extracts a zero-based 65×65 field, including the shared boundary samples.
    ///
    /// Evaluates the requested region and the input ranges needed for blending.
    ///
    /// # Errors
    /// Rejects coordinates outside the output and errors from [`Self::generate`].
    pub fn generate_field(&self, column: usize, row: usize) -> io::Result<HeightMap> {
        let shapes = self.shapes()?;
        let [w, h] = shapes[self.output];
        if column >= w / 64 || row >= h / 64 {
            return Err(invalid("field outside terrain"));
        }
        let min = [column * 64, row * 64];
        self.region(&shapes, min, min.map(|v| v + 64))
    }
}

#[cfg(feature = "streaming")]
pub(crate) struct TerrainSource {
    graph: Graph,
    shapes: Vec<[usize; 2]>,
}

#[cfg(feature = "streaming")]
impl TerrainSource {
    pub(crate) fn new(graph: Graph) -> io::Result<Self> {
        let shapes = graph.shapes()?;
        Ok(Self { graph, shapes })
    }

    pub(crate) fn dimensions(&self) -> [usize; 2] {
        self.shapes[self.graph.output]
    }

    pub(crate) fn heights(&self, min: [usize; 2], max: [usize; 2]) -> io::Result<HeightMap> {
        self.graph.region(&self.shapes, min, max)
    }
}
