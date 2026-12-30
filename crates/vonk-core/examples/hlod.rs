use vonk_core::{
    math::{Matrix4, Vector3 as V},
    render::{Gpu3, GpuVertex, Hlod, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn house(i: usize, detail: bool) -> Result<IndexedMesh> {
    let center = V::new((i % 8) as f32 * 2. - 7., 0., (i / 8) as f32 * 2. - 7.);
    let mut vertices = Vec::new();
    let mut face = |a: V, b: V, c: V, color| {
        let normal = (b - a).cross(c - a).normalize().to_array();
        for p in [a, b, c] {
            vertices.push(LitVertex {
                vertex: GpuVertex {
                    position: (center + p).to_array(),
                    color,
                },
                normal,
                uv: [0.; 2],
            });
        }
    };
    let roof = [
        [0.92, 0.27, 0.09],
        [0.06, 0.48, 0.49],
        [0.9, 0.53, 0.13],
        [0.24, 0.33, 0.62],
    ][(i * 7 + i / 5) % 4];
    let h = 0.8 + ((i * 13 + i / 3) % 5) as f32 * 0.24;
    for (out, right) in [(V::Z, V::X), (V::X, -V::Z), (-V::Z, -V::X), (-V::X, V::Z)] {
        let wall = |x, y| out * 0.68 + right * x + V::Y * y;
        let a = wall(-0.68, 0.);
        let b = wall(0.68, 0.);
        let c = wall(0.68, h);
        let d = wall(-0.68, h);
        face(a, b, c, [0.86, 0.76, 0.58]);
        face(a, c, d, [0.86, 0.76, 0.58]);
        face(d, c, V::Y * (h + 0.65), roof);
        if detail {
            for x in [-0.32_f32, 0.32] {
                let window = |dx, y| wall(x + dx, h * y) + out * 0.003;
                let [a, b, c, d] = [
                    window(-0.14, 0.25),
                    window(0.14, 0.25),
                    window(0.14, 0.76),
                    window(-0.14, 0.76),
                ];
                face(a, b, c, [0.045, 0.14, 0.24]);
                face(a, c, d, [0.045, 0.14, 0.24]);
            }
        }
    }
    let indices = (0..u32::try_from(vertices.len())?).collect();
    Ok(IndexedMesh::lit(vertices, indices)?)
}

fn courtyard(x: f32) -> Result<IndexedMesh> {
    let vertices =
        [[-0.8, -0.8], [0.8, -0.8], [0.8, 0.8], [-0.8, 0.8], [0., 0.]].map(|[dx, z]| LitVertex {
            vertex: GpuVertex {
                position: [x + dx, 0., z],
                color: if dx == 0. {
                    [0.2, 0.6, 0.3]
                } else {
                    [0.7, 0.55, 0.4]
                },
            },
            normal: [0., 1., 0.],
            uv: [0.; 2],
        });
    Ok(IndexedMesh::lit(
        vertices.to_vec(),
        vec![0, 4, 1, 1, 4, 2, 2, 4, 3, 3, 4, 0],
    )?)
}

fn main() -> Result<()> {
    const W: usize = 512;
    const H: usize = 384;
    let gpu = Gpu3::new(W as u32, H as u32)?;
    let material = gpu.upload_material(&PbrMaterial::default())?;
    let meshes = (0..64)
        .map(|i| Ok((house(i, true)?, house(i, false)?)))
        .collect::<Result<Vec<_>>>()?;
    let mut tree = Hlod::new(meshes, 25.)?;
    let mut transform = Matrix4::IDENTITY;
    transform.rows[0].x = 0.060;
    transform.rows[0].z = -0.060;
    transform.rows[1].x = -0.048;
    transform.rows[1].z = -0.048;
    transform.rows[1].y = 0.084;
    transform.rows[1].w = -0.095;
    transform.rows[2].x = -0.024;
    transform.rows[2].z = -0.024;
    transform.rows[2].y = -0.027;
    transform.rows[2].w = 0.55;
    let mut frames: Vec<Vec<u8>> = Vec::new();
    println!("{}", gpu.adapter_name());
    for d in [2., 14., 36., 120., 2.] {
        let view = PbrView {
            transform,
            eye: [d, d * 1.14, d],
            shadow: None,
            light: Lighting {
                ambient: [0.36; 3],
                directional: [2.3; 3],
                to_light: [0.25, 1., 0.84],
            },
        };
        let (frame, s) = tree.render(&gpu, &material, view)?;
        assert_eq!((s.draws, s.triangles), tree.cost(view.eye)?);
        let (again, reused) = tree.render(&gpu, &material, view)?;
        assert_eq!(reused.uploads, 0);
        assert_eq!(frame, again);
        let visible = frame
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[..3] != [0; 3])
            .count();
        assert!(visible > 20000);
        if let Some(first) = frames.first() {
            assert!(
                first
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(frame.as_chunks::<4>().0)
                    .all(|(a, b)| (a[..3] == [0; 3]) == (b[..3] == [0; 3]))
            );
        }
        println!(
            "eye {d}: {} draws, {} triangles, {} uploads, {} evictions, {visible} visible pixels",
            s.draws, s.triangles, s.uploads, s.evictions
        );
        match frames.len() {
            0 => assert_eq!((s.draws, s.triangles), (64, 1792)),
            2 => assert!(s.draws > 1 && s.draws < 64),
            3 => assert_eq!((s.draws, s.triangles), (1, 768)),
            4 => assert_eq!(frame, frames[0]),
            _ => {}
        }
        frames.push(frame);
    }
    assert_eq!(tree.clear(), 64);
    let mut squares = Hlod::generate(vec![courtyard(1.)?, courtyard(-1.)?], 25.)?;
    let view = PbrView {
        transform,
        eye: [0., 12., 0.],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 1., 0.],
        },
    };
    let far = PbrView {
        eye: [0., 50., 0.],
        ..view
    };
    let (_, near_stats) = squares.render(&gpu, &material, view)?;
    let (before, far_stats) = squares.render(&gpu, &material, far)?;
    assert_eq!((near_stats.triangles, far_stats.triangles), (8, 4));
    squares.replace(0, courtyard(-3.)?)?;
    assert_ne!(squares.render(&gpu, &material, far)?.0, before);
    squares.replace(0, courtyard(1.)?)?;
    assert_eq!(squares.render(&gpu, &material, far)?.0, before);
    println!(
        "Generated courtyards: {} to {} triangles; restored identical pixels",
        near_stats.triangles, far_stats.triangles
    );
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = format!("P6\n{} {}\n255\n", W * 2, H * 2).into_bytes();
        for pair in frames[..4].chunks(2) {
            for y in 0..H {
                for frame in pair {
                    for pixel in &frame.as_chunks::<4>().0[y * W..(y + 1) * W] {
                        ppm.extend_from_slice(&pixel[..3]);
                    }
                }
            }
        }
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
