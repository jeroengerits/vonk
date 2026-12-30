use vonk_core::{
    math::Matrix4,
    render::{Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView},
    terrain::HeightMap,
    water::{Buoy, Water},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const W: usize = 65;
const H: usize = 49;
const FLOAT: [f64; 2] = [25., 24.];

fn basin() -> Result<(HeightMap, IndexedMesh)> {
    let mut heights = Vec::new();
    let mut indices = Vec::new();
    for z in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 - 32., z as f32 - 24.);
            let edge = (u / 30.).powi(2) + (v / 21.).powi(2);
            let island = 5. - ((u - 6.).powi(2) + (v + 1.).powi(2) * 0.46).sqrt() * 0.72;
            let noise = (u * 0.49).sin() * (v * 0.71).cos() + 0.3 * (u * 1.72 + v).sin();
            heights.push(((edge - 1.) * 7.).clamp(-8., 3.).max(island) + noise);
            if x + 1 < W && z + 1 < H {
                let i = (z * W + x) as u32;
                let j = i + W as u32;
                indices.extend([i, j, j + 1, i, j + 1, i + 1]);
            }
        }
    }
    let bed = HeightMap::new(W, H, heights)?;
    let mut vertices = Vec::new();
    for (i, &y) in bed.samples().iter().enumerate() {
        let (x, z) = ((i % W) as f32, (i / W) as f32);
        let (dx, dz) = bed
            .slope(f64::from(x), f64::from(z))
            .ok_or("missing slope")?;
        let color = if y < 1.1 {
            [0.93, 0.65, 0.31]
        } else if y < 3.6 {
            [0.24, 0.48, 0.12]
        } else {
            [0.48, 0.39, 0.32]
        };
        vertices.push(LitVertex {
            vertex: GpuVertex {
                position: [x, y, z],
                color,
            },
            normal: [-dx as f32, 1., -dz as f32],
            uv: [x, z],
        });
    }
    Ok((bed, IndexedMesh::lit(vertices, indices)?))
}

fn marker() -> Result<IndexedMesh> {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (i, y) in [0., 1.4, 1.5, 2., 2.1, 2.7].into_iter().enumerate() {
        let color = if i == 2 || i == 3 {
            [1.; 3]
        } else {
            [1., 0.17, 0.012]
        };
        for j in 0..12 {
            let (s, c) = (j as f32 * std::f32::consts::TAU / 12.).sin_cos();
            let radius = if i == 5 { 0.12 } else { 0.98 };
            vertices.push(LitVertex {
                vertex: GpuVertex {
                    position: [c * radius, y, s * radius],
                    color,
                },
                normal: [c, 0.45, s],
                uv: [0.; 2],
            });
            if i < 5 {
                let a = i as u32 * 12 + j;
                let b = i as u32 * 12 + (j + 1) % 12;
                indices.extend([a, a + 12, b, b, a + 12, b + 12]);
            }
        }
    }
    Ok(IndexedMesh::lit(vertices, indices)?)
}

#[derive(Clone, Debug, PartialEq)]
struct Lake {
    water: Water,
    y: f64,
    velocity: f64,
}

impl Lake {
    fn advance(&mut self, tick: usize) -> Result<()> {
        if tick == 1 || tick == 48 {
            let (x, z) = if tick == 1 { (18, 24) } else { (50, 27) };
            for dx in -3i32..=3 {
                for dz in -3i32..=3 {
                    let r = dx * dx + dz * dz;
                    if r <= 9 {
                        let impulse = if r <= 2 { 16. } else { -7.2 };
                        self.water.disturb(
                            (x + dx).unsigned_abs() as usize,
                            (z + dz).unsigned_abs() as usize,
                            impulse,
                        )?;
                    }
                }
            }
        }
        let mut buoy = Buoy {
            center: [25, 24],
            bottom: self.y,
            velocity: self.velocity,
            area: 3.,
            height: 2.7,
            mass: 3000.,
        };
        self.water
            .step_coupled(std::slice::from_mut(&mut buoy), 1000.)?;
        self.velocity = buoy.velocity;
        self.y = buoy.bottom;
        Ok(())
    }
}

fn main() -> Result<()> {
    let gpu = Gpu3::new(512, 352)?;
    let (bed, terrain) = basin()?;
    let land = gpu.upload_mesh(&terrain)?;
    let buoy = gpu.upload_mesh(&marker()?)?;
    let matte = gpu.upload_material(&PbrMaterial::default())?;
    let glossy = gpu.upload_material(&PbrMaterial {
        roughness: 0.31,
        ..Default::default()
    })?;
    let mut transform = Matrix4::IDENTITY;
    transform.rows[0].x = 1. / 32.;
    transform.rows[0].w = -1.;
    transform.rows[1].y = 0.044;
    transform.rows[1].z = -1. / 21.;
    transform.rows[1].w = 24. / 21. - 0.09;
    transform.rows[2].y = -0.022;
    transform.rows[2].z = -0.011;
    transform.rows[2].w = 0.77;
    let view = PbrView {
        transform,
        eye: [32., 40., 55.],
        light: Lighting {
            ambient: [0.31; 3],
            directional: [2.8; 3],
            to_light: [-0.42, 0.84, -0.5],
        },
        shadow: None,
    };
    let render = |lake: &Lake| -> Result<Vec<u8>> {
        let mesh = gpu.upload_mesh(&lake.water.mesh()?.ok_or("empty lake")?)?;
        let mut pose = Matrix4::IDENTITY;
        pose.rows[0].w = FLOAT[0] as f32;
        pose.rows[1].w = lake.y as f32;
        pose.rows[2].w = FLOAT[1] as f32;
        Ok(gpu.render_scene(
            &[
                GpuBatch {
                    mesh: &land,
                    material: &matte,
                    transforms: &[Matrix4::IDENTITY],
                },
                GpuBatch {
                    mesh: &mesh,
                    material: &glossy,
                    transforms: &[Matrix4::IDENTITY],
                },
                GpuBatch {
                    mesh: &buoy,
                    material: &matte,
                    transforms: &[pose],
                },
            ],
            view,
        )?)
    };
    let mut lake = Lake {
        water: Water::new(bed.clone(), 0.)?,
        y: -1.,
        velocity: 0.,
    };
    let mut frames = Vec::new();
    let mut history = vec![lake.clone()];
    let mut travel = 0f64;
    let captures = [0, 17, 43, 86];
    println!("{}", gpu.adapter_name());
    for tick in 0..=86 {
        if tick > 0 {
            lake.advance(tick)?;
            history.push(lake.clone());
        }
        travel = travel.max((lake.y + 1.).abs());
        if captures.contains(&tick) {
            let pixels = render(&lake)?;
            if let Some(last) = frames.last() {
                assert_ne!(last, &pixels);
            }
            println!(
                "tick {tick}: buoy bottom {:.5}, water at buoy {:.5}",
                lake.y,
                lake.water.surface(FLOAT[0], FLOAT[1]).unwrap()
            );
            frames.push(pixels);
        }
    }
    assert!(travel > 0.01);
    let volume = history[0].water.volume();
    let mut changed = 0;
    for state in &history {
        assert!((state.water.volume() - volume).abs() < 1e-7);
        for z in 0..H {
            for x in 0..W {
                let wet = |lake: &Lake| lake.water.surface(x as f64, z as f64).is_some();
                changed += usize::from(wet(state) != wet(&history[0]));
            }
        }
    }
    assert!(changed > 0);
    println!("{changed} wet/dry differences across replay; conserved {volume:.4} cubic metres");
    let mut replay = Lake {
        water: Water::new(bed, 0.)?,
        y: -1.,
        velocity: 0.,
    };
    for (tick, expected) in history.iter().enumerate() {
        if tick > 0 {
            replay.advance(tick)?;
        }
        assert_eq!(&replay, expected);
        if let Some(i) = captures.iter().position(|&n| n == tick) {
            assert_eq!(render(&replay)?, frames[i]);
        }
    }
    let mut resumed = history[37].clone();
    for (tick, expected) in history.iter().enumerate().skip(38) {
        resumed.advance(tick)?;
        assert_eq!(&resumed, expected);
    }
    assert_eq!(render(&resumed)?, frames[3]);
    println!(
        "86 ticks, four GPU frames and checkpoint replay matched; max buoy displacement {travel:.5} m"
    );
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n1024 704\n255\n".to_vec();
        for pair in frames.chunks(2) {
            for y in 0..352 {
                for frame in pair {
                    for pixel in &frame.as_chunks::<4>().0[y * 512..(y + 1) * 512] {
                        ppm.extend_from_slice(&pixel[..3]);
                    }
                }
            }
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
