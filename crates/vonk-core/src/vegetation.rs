//! Seeded planting on streamed terrain and distance-selected instance batches.
use crate::{
    math::{Matrix4, Point3},
    streaming::Tile,
};
use std::io;

/// Filters for an eight-by-eight grid of jittered planting sites per terrain tile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planting {
    /// Inclusive minimum and maximum ground elevation.
    pub height: [f32; 2],
    /// Minimum upward component of the unit face normal, from zero to one.
    pub min_up: f32,
    /// Fraction of candidate sites to retain before terrain filtering, from zero to one.
    pub density: f32,
}

impl Default for Planting {
    fn default() -> Self {
        Self {
            height: [f32::MIN, f32::MAX],
            min_up: 0.,
            density: 1.,
        }
    }
}

/// An upright plant rooted at a point on the terrain.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// World-space root in XYZ order.
    pub position: [f32; 3],
    /// Uniform size multiplier.
    pub scale: f32,
    /// Rotation in radians around positive Y.
    pub yaw: f32,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidInput.into()
}

fn site(seed: u64, x: i32, z: i32) -> u64 {
    let key = (u64::from(x.cast_unsigned()) << 32) | u64::from(z.cast_unsigned());
    let mut bits = (key ^ seed).wrapping_add(0x9e37_79b9_7f4a_7c15);
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    bits ^ (bits >> 31)
}

impl Tile {
    /// Plants one candidate inside each four-unit cell, in Z then X order.
    ///
    /// The seed and signed world cell fix horizontal position, size, yaw and
    /// density. Elevation and slope use the first covering rendered triangle,
    /// so changing terrain detail may change grounding and eligibility.
    ///
    /// # Errors
    /// Rejects invalid filters, nonfinite geometry, invalid indices, incomplete
    /// or degenerate faces and tiles outside the aligned 32-unit stream grid.
    pub fn vegetation(&self, seed: u64, rules: Planting) -> io::Result<Vec<Plant>> {
        let [low, high] = rules.height;
        if !low.is_finite()
            || !high.is_finite()
            || low > high
            || !(0. ..=1.).contains(&rules.min_up)
            || !(0. ..=1.).contains(&rules.density)
        {
            return Err(invalid());
        }
        let [ox, _, oz] = self.vertices.first().ok_or_else(invalid)?.position;
        if [ox, oz]
            .iter()
            .any(|v| v.abs() > 8_001_000. || v % 32. != 0.)
            || self.vertices.iter().any(|v| {
                let [x, y, z] = v.position;
                !y.is_finite() || !(ox..=ox + 32.).contains(&x) || !(oz..=oz + 32.).contains(&z)
            })
        {
            return Err(invalid());
        }
        let (faces, tail) = self.indices.as_chunks::<3>();
        if faces.is_empty() || !tail.is_empty() {
            return Err(invalid());
        }
        let mut sites = [None; 64];
        for (i, slot) in sites.iter_mut().enumerate() {
            let x = ox as i32 + 4 * (i as i32 % 8);
            let z = oz as i32 + 4 * (i as i32 / 8);
            let bits = site(seed, x, z);
            let fraction = |shift: u32| ((bits >> shift) & 0xffff) as f32 / 65536.;
            if fraction(48) < rules.density {
                *slot = Some(Plant {
                    position: [
                        x as f32 + 1. + (bits % 3) as f32,
                        0.,
                        z as f32 + 1. + ((bits >> 8) % 3) as f32,
                    ],
                    scale: 0.75 + 0.5 * fraction(16),
                    yaw: std::f32::consts::TAU * fraction(32),
                });
            }
        }
        let mut covered = [false; 64];
        for &[a, b, c] in faces {
            let vertex = |i: u32| {
                self.vertices
                    .get(i as usize)
                    .map(|v| v.position.map(f64::from))
                    .ok_or_else(invalid)
            };
            let [x, y, z] = vertex(a)?;
            let [bx, by, bz] = vertex(b)?;
            let [cx, cy, cz] = vertex(c)?;
            let (u, v) = (bx - x, bz - z);
            let (s, t) = (cx - x, cz - z);
            let det = v * s - u * t;
            if det <= 0. {
                return Err(invalid());
            }
            let nx = (by - y) * t - v * (cy - y);
            let nz = u * (cy - y) - (by - y) * s;
            let up = det / (nx * nx + det * det + nz * nz).sqrt();
            for (i, slot) in sites.iter_mut().enumerate() {
                if covered[i] {
                    continue;
                }
                let Some(plant) = slot else { continue };
                let dx = f64::from(plant.position[0]) - x;
                let dz = f64::from(plant.position[2]) - z;
                let b = dz * s - dx * t;
                let c = dx * v - dz * u;
                if b < 0. || c < 0. || b + c > det {
                    continue;
                }
                covered[i] = true;
                let h = (y + (b * (by - y) + c * (cy - y)) / det) as f32;
                if up < f64::from(rules.min_up) || !(low..=high).contains(&h) {
                    *slot = None;
                } else {
                    plant.position[1] = h;
                }
            }
        }
        Ok(sites
            .into_iter()
            .zip(covered)
            .filter_map(|(p, hit)| p.filter(|_| hit))
            .collect())
    }
}

/// Per-frame instance transforms shared across all visible tiles for one species.
#[derive(Default, Debug, PartialEq)]
pub struct Instances {
    /// Near plants in input order.
    pub detail: Vec<Matrix4>,
    /// Distant plants in input order.
    pub proxy: Vec<Matrix4>,
}

/// Two shared meshes with complementary per-plant coverage during transitions.
#[derive(Default, Debug, PartialEq)]
pub struct FadedInstances {
    /// Transforms in input order. A transitioning plant appears in both groups.
    pub instances: Instances,
    /// Half-open screen-door ranks aligned with the detailed transforms.
    pub detail: Vec<[u8; 2]>,
    /// Half-open screen-door ranks aligned with the proxy transforms.
    pub proxy: Vec<[u8; 2]>,
    /// Unique plants contributing at least one rank.
    pub visible: usize,
}

impl Instances {
    /// Selects detail through `near`, proxy through `far` and culls beyond `far`.
    ///
    /// # Errors
    /// Rejects nonfinite inputs, nonpositive scales and distances outside `0 <= near < far`.
    pub fn select<'a>(
        plants: impl IntoIterator<Item = &'a Plant>,
        eye: Point3,
        near: f32,
        far: f32,
    ) -> io::Result<Self> {
        let mut out = Self::default();
        Self::visit(plants, eye, near, far, |model, d2| {
            if d2 <= f64::from(near).powi(2) {
                out.detail.push(model);
            } else {
                out.proxy.push(model);
            }
        })?;
        Ok(out)
    }

    /// Crossfades detail to proxy around `near` and fades out before `far`.
    ///
    /// Both bands span `width` world units. Pass the resulting transforms
    /// through `Instances::batches` and the matching masks to `Gpu3::render_faded`.
    /// Each plant uses 64 screen-space ranks without relying on frame history.
    ///
    /// # Errors
    /// Rejects invalid [`Self::select`] inputs and nonpositive, nonfinite,
    /// overlapping or partially negative transition bands.
    pub fn smooth<'a>(
        plants: impl IntoIterator<Item = &'a Plant>,
        eye: Point3,
        near: f32,
        far: f32,
        width: f32,
    ) -> io::Result<FadedInstances> {
        let width = f64::from(width);
        let start = f64::from(near) - width * 0.5;
        let exit = f64::from(far) - width;
        if !width.is_finite() || width <= 0. || start < 0. || start + width > exit {
            return Err(invalid());
        }
        let mut out = FadedInstances::default();
        Self::visit(plants, eye, near, far, |model, d2| {
            let distance = d2.sqrt();
            let ranks = |from: f64| {
                ((((distance - from) / width).clamp(0., 1.) * 64.).round() as i8).unsigned_abs()
            };
            let split = ranks(start);
            let remaining = 64 - ranks(exit);
            if remaining == 0 {
                return;
            }
            out.visible += 1;
            if split < 64 {
                out.instances.detail.push(model);
                out.detail.push([split, 64]);
            }
            if split > 0 {
                out.instances.proxy.push(model);
                out.proxy.push([0, split.min(remaining)]);
            }
        })?;
        Ok(out)
    }

    fn visit<'a>(
        plants: impl IntoIterator<Item = &'a Plant>,
        eye: Point3,
        near: f32,
        far: f32,
        mut emit: impl FnMut(Matrix4, f64),
    ) -> io::Result<()> {
        if !eye.to_vector().is_finite()
            || !near.is_finite()
            || !far.is_finite()
            || near < 0.
            || far <= near
        {
            return Err(invalid());
        }
        for &Plant {
            position,
            scale,
            yaw,
        } in plants
        {
            if !scale.is_finite()
                || scale <= 0.
                || !yaw.is_finite()
                || !position.iter().all(|v| v.is_finite())
            {
                return Err(invalid());
            }
            let d2 = position
                .into_iter()
                .zip([eye.x, eye.y, eye.z])
                .map(|(a, b)| (f64::from(a) - f64::from(b)).powi(2))
                .sum::<f64>();
            if d2 > f64::from(far).powi(2) {
                continue;
            }
            let mut model = Matrix4::from_rotation_y(yaw);
            for (row, value) in model.rows.iter_mut().zip(position) {
                row.x *= scale;
                row.y *= scale;
                row.z *= scale;
                row.w = value;
            }
            emit(model, d2);
        }
        Ok(())
    }

    #[cfg(feature = "gpu3d")]
    /// Borrows shared detail and proxy meshes in that order. Empty batches skip drawing.
    pub fn batches<'a>(
        &'a self,
        meshes: &'a [crate::render::GpuMesh; 2],
        material: &'a crate::render::GpuMaterial,
    ) -> [crate::render::GpuBatch<'a>; 2] {
        let groups = [&self.detail, &self.proxy];
        std::array::from_fn(|i| crate::render::GpuBatch {
            mesh: &meshes[i],
            material,
            transforms: groups[i],
        })
    }
}
