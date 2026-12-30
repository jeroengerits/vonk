//! Fixed-step surface waves and vertical displacement forces over a static height map.
use crate::terrain::HeightMap;
use std::io;

const G: f64 = 9.81;
const MAX_SPEED: f64 = 30.;
const WET_DEPTH: f64 = 1e-8;

/// A vertical prism spread uniformly over a three-by-three sample footprint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Buoy {
    /// Fixed horizontal grid coordinates, at least one sample from the edge.
    pub center: [usize; 2],
    /// Base elevation in metres, clamped to the highest bed point on contact.
    pub bottom: f64,
    /// Upward velocity in metres per second.
    pub velocity: f64,
    /// Horizontal area in square metres, at most 4.5.
    pub area: f64,
    /// Prism height in metres.
    pub height: f64,
    /// Mass in kilograms.
    pub mass: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Flow {
    liquid: Vec<f64>,
    transfer: Vec<[f64; 2]>,
}

impl Buoy {
    fn cells(&self, width: usize) -> [usize; 9] {
        let [x, z] = self.center;
        std::array::from_fn(|k| (z - 1 + k / 3) * width + x - 1 + k % 3)
    }

    fn displacement(&self, line: f64) -> f64 {
        // The fluid occupies only the uncovered fraction of a submerged column.
        let fraction = self.area / 9.;
        fraction * ((line - self.bottom) / (1. - fraction)).clamp(0., self.height)
    }
}

/// A closed basin with one metre between samples.
///
/// Clone at a tick boundary to checkpoint the bed, displacement and velocity.
/// Apply disturbances in the same order before each step to reproduce the run.
#[derive(Clone, Debug, PartialEq)]
pub struct Water {
    bed: HeightMap,
    level: f64,
    offset: Vec<f64>,
    speed: Vec<f64>,
    flow: Option<Flow>,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidInput.into()
}

impl Water {
    /// Seconds advanced by one [`Self::step`].
    pub const DT: f64 = 1. / 30.;

    /// Fills the basin to the given resting elevation in metres.
    ///
    /// # Errors
    /// Rejects a nonfinite water level.
    pub fn new(bed: HeightMap, level: f32) -> io::Result<Self> {
        if !level.is_finite() {
            return Err(invalid());
        }
        let count = bed.samples().len();
        Ok(Self {
            bed,
            level: f64::from(level),
            offset: vec![0.; count],
            speed: vec![0.; count],
            flow: None,
        })
    }

    fn depth(&self, i: usize) -> f64 {
        if let Some(flow) = &self.flow {
            return if flow.liquid[i] > WET_DEPTH {
                flow.liquid[i]
            } else {
                0.
            };
        }
        (self.level - f64::from(self.bed.samples()[i])).max(0.)
    }

    /// Returns liquid volume in cubic metres, excluding immersed solids.
    #[must_use]
    pub fn volume(&self) -> f64 {
        if let Some(flow) = &self.flow {
            return flow.liquid.iter().sum();
        }
        self.bed
            .samples()
            .iter()
            .zip(&self.offset)
            .map(|(&bed, &offset)| (self.level + offset - f64::from(bed)).max(0.))
            .sum()
    }

    /// Advances a moving shoreline and all vertical bodies by one fixed tick.
    ///
    /// The first call converts the existing surface to liquid columns. Each
    /// subsequent call must include every present body. Omitting a body removes
    /// its displacement. Liquid flows between adjacent columns over the higher
    /// bed elevation. Each body feels lift from its actual submerged volume.
    ///
    /// # Errors
    /// Rejects overlapping or out-of-bounds footprints, nonpositive mass, area,
    /// height or fluid density (kg/m³), area above 4.5 m², and nonfinite or
    /// overflowing motion. Failure preserves the basin and all bodies.
    pub fn step_coupled(&mut self, bodies: &mut [Buoy], density: f64) -> io::Result<()> {
        if !density.is_finite() || density <= 0. {
            return Err(invalid());
        }
        let (w, h) = self.bed.dimensions();
        let bed = self.bed.samples();
        let mut occupied = vec![false; bed.len()];
        let mut next = bodies.to_vec();
        let mut surface = self.liquid_surface();
        for body in &mut next {
            let [x, z] = body.center;
            if !(1..w - 1).contains(&x)
                || !(1..h - 1).contains(&z)
                || ![body.mass, body.area, body.height]
                    .iter()
                    .all(|v| v.is_finite() && *v > 0.)
                || body.area > 4.5
                || !body.bottom.is_finite()
                || !body.velocity.is_finite()
            {
                return Err(invalid());
            }
            let cells = body.cells(w);
            let floor = cells
                .iter()
                .map(|&i| f64::from(bed[i]))
                .fold(f64::NEG_INFINITY, f64::max);
            body.bottom = body.bottom.max(floor);
            let fraction = body.area / 9.;
            let mut displaced = 0.;
            for i in cells {
                if std::mem::replace(&mut occupied[i], true) {
                    return Err(invalid());
                }
                let volume = body.displacement(surface[i]);
                displaced += volume;
                surface[i] += volume;
            }
            // Integrate water resistance implicitly so light bodies cannot cross
            // their entire draft in one tick under a large initial lift.
            let drag = if displaced > 0. {
                0.15 * G * density * body.area / (1. - fraction)
            } else {
                0.
            };
            let impulse = Self::DT * G * (density * displaced - body.mass);
            let inertia = body.mass * (1. + Self::DT * 1.6) + Self::DT * drag;
            if !inertia.is_finite() {
                return Err(invalid());
            }
            body.velocity = (body.mass * body.velocity + impulse) / inertia;
            body.bottom += Self::DT * body.velocity;
            if !body.bottom.is_finite() || !body.velocity.is_finite() {
                return Err(invalid());
            }
            if body.bottom < floor {
                body.bottom = floor;
                body.velocity = 0.;
            }
        }
        self.advance_flow(&surface, &next);
        bodies.copy_from_slice(&next);
        Ok(())
    }

    fn liquid_surface(&self) -> Vec<f64> {
        self.bed
            .samples()
            .iter()
            .enumerate()
            .map(|(i, &b)| {
                let floor = f64::from(b);
                match &self.flow {
                    Some(flow) => floor + flow.liquid[i],
                    None => (self.level + self.offset[i]).max(floor),
                }
            })
            .collect()
    }

    fn advance_flow(&mut self, surface: &[f64], bodies: &[Buoy]) {
        let (w, _) = self.bed.dimensions();
        let bed = self.bed.samples();
        let flow = self.flow.get_or_insert_with(|| Flow {
            liquid: bed
                .iter()
                .zip(&self.offset)
                .map(|(&b, &v)| (self.level + v - f64::from(b)).max(0.))
                .collect(),
            transfer: vec![[0.; 2]; bed.len()],
        });
        let mut liquid = flow.liquid.clone();
        for i in 0..bed.len() {
            for (axis, j) in [(0, i + 1), (1, i + w)] {
                if j >= bed.len() || (axis == 0 && j % w == 0) {
                    continue;
                }
                let sill = f64::from(bed[i].max(bed[j]));
                let a = (surface[i] - sill).max(0.);
                let b = (surface[j] - sill).max(0.);
                let depth = a.max(b).clamp(0.25, 16.);
                let kick = Self::DT * (self.speed[j] - self.speed[i]) / 4.;
                let proposed = 0.96 * flow.transfer[i][axis]
                    + G * Self::DT * Self::DT * depth * (a - b)
                    + kick;
                // Four outgoing faces must never spend more than the starting volume.
                let limit =
                    |k: usize, head: f64| if head > 0. { 0.25 * flow.liquid[k] } else { 0. };
                let amount = proposed.clamp(-limit(j, b), limit(i, a));
                flow.transfer[i][axis] = amount;
                liquid[i] -= amount;
                liquid[j] += amount;
            }
        }
        for d in &mut liquid {
            *d = d.max(0.);
        }
        for (i, &d) in liquid.iter().enumerate() {
            let b = f64::from(bed[i]);
            self.offset[i] = if d <= WET_DEPTH {
                (b - self.level).min(0.)
            } else {
                b + d - self.level
            };
        }
        for body in bodies {
            for i in body.cells(w) {
                if liquid[i] <= WET_DEPTH {
                    continue;
                }
                self.offset[i] += body.displacement(f64::from(bed[i]) + liquid[i]);
            }
        }
        flow.liquid = liquid;
        self.speed.fill(0.);
    }

    /// Adds vertical velocity in metres per second at a wet grid point.
    ///
    /// # Errors
    /// Rejects dry or missing points and nonfinite or excessive resulting speeds
    /// (absolute limit 30 m/s). Failure leaves the field unchanged.
    pub fn disturb(&mut self, x: usize, z: usize, delta: f64) -> io::Result<()> {
        let (w, h) = self.bed.dimensions();
        if x >= w || z >= h {
            return Err(invalid());
        }
        let i = z * w + x;
        let speed = self.speed[i] + delta;
        if self.depth(i) == 0. || !(-MAX_SPEED..=MAX_SPEED).contains(&speed) {
            return Err(invalid());
        }
        self.speed[i] = speed;
        Ok(())
    }

    /// Advances damped linear shallow-water waves by one fixed tick.
    ///
    /// Each shared edge exchanges equal and opposite velocity increments.
    /// Dry samples and basin edges reflect waves. The shallower adjacent
    /// depth, capped at 16 m for numerical stability, sets propagation speed.
    /// After [`Self::step_coupled`], advances the moving shoreline without bodies.
    pub fn step(&mut self) {
        if self.flow.is_some() {
            self.advance_flow(&self.liquid_surface(), &[]);
            return;
        }
        let (w, h) = self.bed.dimensions();
        for z in 0..h {
            for x in 0..w {
                let i = z * w + x;
                let depth = self.depth(i).min(16.);
                if depth == 0. {
                    continue;
                }
                for j in [
                    if x + 1 < w { i + 1 } else { i },
                    if z + 1 < h { i + w } else { i },
                ] {
                    let impulse =
                        G * Self::DT * depth.min(self.depth(j)) * (self.offset[j] - self.offset[i]);
                    self.speed[i] += impulse;
                    self.speed[j] -= impulse;
                }
            }
        }
        for i in 0..self.speed.len() {
            let floor = -self.depth(i);
            self.speed[i] = (self.speed[i] * 0.992).clamp(-MAX_SPEED, MAX_SPEED);
            self.offset[i] += self.speed[i] * Self::DT;
            if self.offset[i] < floor {
                self.offset[i] = floor;
                self.speed[i] = 0.;
            }
        }
    }

    /// Returns interpolated surface elevation, or `None` outside the wet region.
    pub fn surface(&self, x: f64, z: f64) -> Option<f64> {
        let bed = self.bed.elevation(x, z)?;
        if self.flow.is_none() && bed >= self.level {
            return None;
        }
        let (w, h) = self.bed.dimensions();
        let col = (x as isize).unsigned_abs().min(w - 2);
        let row = (z as isize).unsigned_abs().min(h - 2);
        let i = row * w + col;
        let (u, v) = (x - col as f64, z - row as f64);
        let line = |k: usize| self.offset[k] * (1. - u) + self.offset[k + 1] * u;
        let y = self.level + line(i) * (1. - v) + line(i + w) * v;
        let threshold = if self.flow.is_some() { WET_DEPTH } else { 0. };
        (y - bed > threshold).then_some(y)
    }

    /// Upward force in newtons for an upright prism sampled at its base center.
    ///
    /// `bottom` is XYZ in metres. Only volume between bed and waterline
    /// contributes. Supply area in m², height in m and fluid density in kg/m³.
    /// Dry or out-of-bounds samples return zero. Apply gravity separately.
    ///
    /// # Errors
    /// Rejects nonfinite inputs, nonpositive dimensions or density, and overflow.
    pub fn buoyancy(
        &self,
        bottom: [f64; 3],
        area: f64,
        height: f64,
        density: f64,
    ) -> io::Result<f64> {
        if !bottom.into_iter().all(f64::is_finite)
            || ![area, height, density]
                .into_iter()
                .all(|n| n.is_finite() && n > 0.)
        {
            return Err(invalid());
        }
        let [x, y, z] = bottom;
        let Some(top) = self.surface(x, z) else {
            return Ok(0.);
        };
        let bed = self.bed.elevation(x, z).ok_or_else(invalid)?;
        let submerged = ((y + height).min(top) - y.max(bed)).clamp(0., height);
        let force = submerged * area * density * G;
        if !force.is_finite() {
            return Err(invalid());
        }
        Ok(force)
    }

    #[cfg(feature = "gpu3d")]
    /// Builds a world-space water mesh with wave normals and depth tint.
    ///
    /// Render the matching opaque terrain in the same depth pass to mask
    /// partially wet shoreline triangles. Fully dry cells are omitted.
    ///
    /// # Errors
    /// Rejects grids outside the index range and invalid geometry.
    pub fn mesh(&self) -> io::Result<Option<crate::render::IndexedMesh>> {
        use crate::render::{GpuVertex, IndexedMesh, LitVertex};
        let (w, h) = self.bed.dimensions();
        u32::try_from(self.offset.len()).map_err(|_| invalid())?;
        let mut vertices = Vec::with_capacity(self.offset.len());
        let mut indices = Vec::new();
        for z in 0..h {
            for x in 0..w {
                let i = z * w + x;
                let dx = self.offset[z * w + x.saturating_sub(1)]
                    - self.offset[z * w + (x + 1).min(w - 1)];
                let dz = self.offset[z.saturating_sub(1) * w + x]
                    - self.offset[(z + 1).min(h - 1) * w + x];
                let shallow = (1. - self.depth(i) / 5.).clamp(0., 1.) as f32;
                let crest = self.offset[i].clamp(0., 1.) as f32;
                vertices.push(LitVertex {
                    vertex: GpuVertex {
                        position: [x as f32, (self.level + self.offset[i]) as f32, z as f32],
                        color: [
                            0.015 + 0.32 * crest,
                            0.22 + 0.52 * shallow + 0.2 * crest,
                            0.58 + 0.26 * shallow + 0.12 * crest,
                        ],
                    },
                    normal: [dx as f32, 2., dz as f32],
                    uv: [x as f32, z as f32],
                });
                if x + 1 < w
                    && z + 1 < h
                    && [i, i + 1, i + w, i + w + 1]
                        .iter()
                        .any(|&k| self.depth(k) > 0.)
                {
                    let a = i as u32;
                    let b = (i + w) as u32;
                    indices.extend([a, b, b + 1, a, b + 1, a + 1]);
                }
            }
        }
        if indices.is_empty() {
            return Ok(None);
        }
        IndexedMesh::lit(vertices, indices)
            .map(Some)
            .map_err(io::Error::other)
    }
}
