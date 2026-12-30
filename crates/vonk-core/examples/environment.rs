use vonk_core::{
    environment::{Environment, Weather},
    math::{Matrix4, Vector3 as V},
    render::{
        Fog, Gpu3, GpuBatch, GpuVertex, Hdr, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView,
    },
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn landscape() -> Result<IndexedMesh> {
    let mut vertices = vec![];
    let mut face = |a: V, b: V, c: V, color| {
        let normal = (b - a).cross(c - a).normalize().to_array();
        for p in [a, b, c] {
            vertices.push(LitVertex {
                vertex: GpuVertex {
                    position: p.to_array(),
                    color,
                },
                normal,
                uv: [0.; 2],
            });
        }
    };
    let mut cone = |base: V, r: f32, h: f32, color: [f32; 3]| {
        let rim = |i: i32| {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 7.).sin_cos();
            base + V::new(r * c, 0., r * s)
        };
        for i in 0..7 {
            face(rim(i + 1), rim(i), base + V::Y * h, color);
        }
    };
    for (x, z, h) in [
        (-6., -18., 4.8),
        (-2.6, -19., 5.6),
        (1., -18., 3.8),
        (4.5, -17., 5.2),
        (7., -17., 4.),
    ] {
        cone(V::new(x, 0., z), 4., h, [0.25, 0.31, 0.4]);
        cone(
            V::new(x, h * 0.68, z),
            1.31,
            h * 0.32 + 0.03,
            [0.9, 0.94, 1.],
        );
    }
    for (x, z, r) in [(-4., -10., 5.), (5., -6., 4.), (-5., 0., 4.), (5., 2., 3.)] {
        cone(V::new(x, -0.05, z), r, 1.25, [0.14, 0.33, 0.12]);
        for i in 0..17 {
            let t = i as f32;
            let (s, c) = (t * 2.4).sin_cos();
            let d = r * (0.1 + 0.65 * t / 17.);
            let p = V::new(x + c * d, 1.25 * (1. - d / r) - 0.25, z + s * d);
            let h = 1. + 0.5 * (t * 7.).sin();
            for j in [0., 0.35, 0.65] {
                cone(
                    p + V::Y * (j * h),
                    0.38 * (1. - 0.5 * j),
                    h,
                    [0.025, 0.18 + 0.09 * j, 0.085],
                );
            }
        }
    }
    let lake = [0.035, 0.22, 0.33];
    let [a, b, c, d] = [
        V::new(-16., 0., 5.),
        V::new(16., 0., 5.),
        V::new(16., 0., -23.),
        V::new(-16., 0., -23.),
    ];
    face(a, b, c, lake);
    face(a, c, d, lake);
    let indices = (0..u32::try_from(vertices.len())?).collect();
    Ok(IndexedMesh::lit(vertices, indices)?)
}

fn main() -> Result<()> {
    let gpu = Gpu3::new(480, 320)?;
    let mesh = gpu.upload_mesh(&landscape()?)?;
    let material = gpu.upload_material(&PbrMaterial {
        metallic: 0.,
        roughness: 0.85,
        ..Default::default()
    })?;
    let batches = [GpuBatch {
        mesh: &mesh,
        material: &material,
        transforms: &[Matrix4::IDENTITY],
    }];
    let mut camera = Matrix4::IDENTITY;
    camera.rows[0].x = 1. / 8.;
    camera.rows[1].y = 0.185;
    camera.rows[1].z = -0.04;
    camera.rows[1].w = -0.77;
    camera.rows[2].z = -0.032;
    camera.rows[2].w = 0.2;
    let render = |clock: &Environment| {
        let a = clock.sample();
        let view = PbrView {
            transform: camera,
            eye: [0., 4., 6.],
            shadow: None,
            light: Lighting {
                to_light: a.to_light,
                directional: a.directional,
                ambient: a.ambient,
            },
        };
        gpu.render_fog(
            &batches,
            view,
            Hdr::default(),
            Fog {
                color: a.sky,
                density: a.density,
            },
        )
    };
    let mut clock = Environment::new(2400).ok_or("invalid day")?;
    let mut frames = vec![];
    for tick in [0, 650, 1200, 1200, 1200, 1200] {
        clock.advance(tick - clock.tick());
        match frames.len() {
            3 => clock.transition(Weather::Storm, 4800),
            5 => clock.transition(Weather::Mist, 2400),
            _ => {}
        }
        if frames.len() >= 3 {
            clock.advance(2400);
        }
        let a = clock.sample();
        let frame = render(&clock)?;
        let mean = frame
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| u64::from(p[1]))
            .sum::<u64>()
            / (480 * 320);
        println!(
            "tick {tick}: sun {:.3}, rain {:.2}, fog {:.3}, mean green {mean}",
            a.directional[0], a.rain, a.density
        );
        frames.push(frame);
    }
    let mut replay = Environment::new(2400).ok_or("invalid day")?;
    for i in 0..=8400 {
        if let Some(index) = [0, 650, 1200, 3600, 6000, 8400]
            .iter()
            .position(|&t| t == i)
            && render(&replay)? != frames[index]
        {
            return Err("replay diverged".into());
        }
        match i {
            1200 => replay.transition(Weather::Storm, 4800),
            6000 => replay.transition(Weather::Mist, 2400),
            _ => {}
        }
        replay.advance(1);
    }
    if frames.windows(2).any(|p| p[0] == p[1]) {
        return Err("environment comparison failed".into());
    }
    println!("{}: six views, replay matched", gpu.adapter_name());
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n1440 640\n255\n".to_vec();
        for row in frames.as_chunks::<3>().0 {
            for y in 0..320 {
                for frame in row {
                    for pixel in &frame.as_chunks::<4>().0[y * 480..(y + 1) * 480] {
                        ppm.extend_from_slice(&pixel[..3]);
                    }
                }
            }
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
