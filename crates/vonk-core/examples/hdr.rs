use vonk_core::{
    math::Matrix4,
    render::{
        Gpu3, GpuBatch, GpuVertex, Hdr, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu3::new(480, 320)?;
    let vertex = |position, normal| LitVertex {
        vertex: GpuVertex {
            position,
            color: [1.; 3],
        },
        normal,
        uv: [0.; 2],
    };
    let wall = gpu.upload_mesh(&IndexedMesh::lit(
        [[-2., -1.], [2., -1.], [2., 1.], [-2., 1.]]
            .map(|[x, y]| vertex([x, y, 0.65], [0., 0., -1.]))
            .to_vec(),
        vec![0, 1, 2, 0, 2, 3],
    )?)?;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for y in 0..=32 {
        let (r, h) = (y as f32 * std::f32::consts::PI / 32.).sin_cos();
        for x in 0..=64 {
            let (s, c) = (x as f32 * std::f32::consts::TAU / 64.).sin_cos();
            let n = [r * c, h, r * s];
            vertices.push(vertex(n, n));
            if x < 64 && y < 32 {
                let i = y * 65 + x;
                indices.extend([i, i + 1, i + 65, i + 1, i + 66, i + 65]);
            }
        }
    }
    let orb = gpu.upload_mesh(&IndexedMesh::lit(vertices, indices)?)?;
    let paint = |factor, metallic, emissive| {
        let mut m = PbrMaterial {
            metallic,
            roughness: 0.38,
            emissive,
            ..Default::default()
        };
        m.base.factor = factor;
        gpu.upload_material(&m)
    };
    let slate = paint([0.09, 0.14, 0.22], 0., [0.; 3])?;
    let blue = paint([0.04, 0.32, 0.65], 0.35, [0.; 3])?;
    let amber = paint([0.8, 0.23, 0.02], 0.1, [7., 1.25, 0.06])?;
    let ice = paint([0.1, 0.7, 1.], 0., [0.04, 2., 5.])?;
    let sphere = |x, y, r: f32| {
        let mut m = Matrix4::IDENTITY;
        m.rows[0].x = r;
        m.rows[1].y = r;
        m.rows[2].z = r;
        m.rows[0].w = x;
        m.rows[1].w = y;
        m.rows[2].w = 0.65 - r;
        m
    };
    let batches = [
        GpuBatch {
            mesh: &wall,
            material: &slate,
            transforms: &[Matrix4::IDENTITY],
        },
        GpuBatch {
            mesh: &orb,
            material: &blue,
            transforms: &[
                sphere(-0.15, 0., 0.46),
                sphere(0.66, -0.23, 0.29),
                sphere(-0.89, 0.38, 0.18),
            ],
        },
        GpuBatch {
            mesh: &orb,
            material: &amber,
            transforms: &[sphere(0.43, 0.33, 0.16), sphere(-0.84, -0.32, 0.1)],
        },
        GpuBatch {
            mesh: &orb,
            material: &ice,
            transforms: &[sphere(-0.5, -0.46, 0.08), sphere(1., 0.25, 0.11)],
        },
    ];
    let mut transform = Matrix4::IDENTITY;
    transform.rows[0].x = 2. / 3.;
    transform.rows[2].z = 0.25;
    transform.rows[2].w = 0.5;
    let view = PbrView {
        transform,
        eye: [0., 0., -4.],
        light: Lighting {
            ambient: [0.65; 3],
            directional: [2.5; 3],
            to_light: [-1., 2., -0.4],
        },
        shadow: None,
    };
    let plain = Hdr {
        bloom: 0.,
        occlusion: 0.,
        ..Default::default()
    };
    let base = gpu.render_hdr(&batches, view, plain)?;
    let glow = gpu.render_hdr(
        &batches,
        view,
        Hdr {
            occlusion: 0.,
            ..Default::default()
        },
    )?;
    let final_frame = gpu.render_hdr(&batches, view, Hdr::default())?;
    let count = |a: &[u8], b: &[u8]| {
        a.as_chunks::<4>()
            .0
            .iter()
            .zip(b.as_chunks::<4>().0)
            .filter(|(p, q)| p.iter().zip(*q).any(|(x, y)| x > y))
            .count()
    };
    let bright = count(&glow, &base);
    let dark = count(&glow, &final_frame);
    println!(
        "{}: bloom brightened {bright} pixels; ambient occlusion darkened {dark}",
        gpu.adapter_name()
    );
    if bright == 0 || dark == 0 || final_frame != gpu.render_hdr(&batches, view, Hdr::default())? {
        return Err("HDR comparison failed".into());
    }
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = b"P6\n960 640\n255\n".to_vec();
        let legacy = gpu.render_scene(&batches, view)?;
        for pair in [[legacy, base], [glow, final_frame]] {
            for y in 0..320 {
                for frame in &pair {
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
