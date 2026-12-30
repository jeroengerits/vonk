use vonk_core::{
    math::{Matrix4, Point3, Transform3, Vector3 as V},
    physics::{Body3, Collider3, step3},
    render::{Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[path = "physics3d/character.rs"]
mod character;
#[path = "physics3d/joints.rs"]
mod joints;

fn mesh(round: bool) -> Result<IndexedMesh> {
    let segments = if round { 12_u32 } else { 1 };
    let stride = segments + 1;
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for (n, u, v) in [(V::X, V::Y, V::Z), (V::Y, V::Z, V::X), (V::Z, V::X, V::Y)] {
        for side in [-1., 1.] {
            for y in 0..=segments {
                for x in 0..=segments {
                    let coord = |i: u32| 2. * i as f32 / segments as f32 - 1.;
                    let p = n * side + u * coord(x) + v * coord(y);
                    let position = if round { p.normalize() } else { p };
                    let normal = if round { position } else { n * side };
                    let k = u32::try_from(vertices.len())?;
                    vertices.push(LitVertex {
                        vertex: GpuVertex {
                            position: position.to_array(),
                            color: [1.; 3],
                        },
                        normal: normal.to_array(),
                        uv: [0.; 2],
                    });
                    if x < segments && y < segments {
                        indices.extend([k, k + 1, k + stride, k + stride, k + 1, k + stride + 1]);
                    }
                }
            }
        }
    }
    Ok(IndexedMesh::lit(vertices, indices)?)
}

fn model(body: &Body3) -> Matrix4 {
    let scale = match body.collider {
        Collider3::Box(h) => h,
        Collider3::Sphere(r) => V::ONE * r,
    };
    Transform3 {
        translation: body.position.to_vector(),
        rotation: body.orientation,
        scale,
    }
    .to_affine()
    .to_matrix4()
}

fn main() -> Result<()> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--character")
    {
        return character::run();
    }
    if std::env::args_os().nth(1).is_some_and(|s| s == "--joints") {
        return joints::run();
    }
    let cube = |x, y| Body3::new(Point3::new(x, y, 0.), Collider3::Box(V::ONE * 0.5), 1.);
    let mut bodies = [
        Body3::new(
            Point3::new(0., -0.25, 0.),
            Collider3::Box(V::new(5., 0.25, 2.)),
            0.,
        ),
        cube(-2., 0.5),
        cube(-2., 1.5),
        cube(-2., 2.5),
        cube(0., 4.5),
        Body3::new(Point3::new(2., 3., 0.), Collider3::Sphere(0.5), 1.),
    ];
    bodies[4].angular_velocity = V::new(2., 3., 4.);
    bodies[5].restitution = 0.8;
    let gpu = Gpu3::new(480, 320)?;
    let block = gpu.upload_mesh(&mesh(false)?)?;
    let sphere = gpu.upload_mesh(&mesh(true)?)?;
    let paint = |factor| {
        let mut m = PbrMaterial::default();
        m.base.factor = factor;
        m.metallic = 0.;
        gpu.upload_material(&m)
    };
    let ground = paint([0.3, 0.34, 0.41])?;
    let blue = paint([0.05, 0.5, 0.9])?;
    let cyan = paint([0.12, 0.92, 1.])?;
    let orange = paint([1., 0.32, 0.04])?;
    let mut camera = Matrix4::IDENTITY;
    camera.rows[0].x = 0.2;
    camera.rows[1].y = 0.3;
    camera.rows[1].z = -0.06;
    camera.rows[1].w = -0.7;
    camera.rows[2].z = -0.1;
    camera.rows[2].w = 0.5;
    let view = PbrView {
        transform: camera,
        eye: [0., 5., 12.],
        light: Lighting {
            ambient: [0.18; 3],
            directional: [2.4; 3],
            to_light: [-1., 2., 1.],
        },
        shadow: None,
    };
    let mut strip = Vec::new();
    let mut bounced = false;
    for tick in 0..=144 {
        if tick > 0 {
            let incoming = bodies[5].velocity.y;
            step3(&mut bodies, V::new(0., -10., 0.), 1. / 120.)?;
            if incoming < 0. && bodies[5].velocity.y > 0. {
                bounced = true;
                println!(
                    "tick {tick}: sphere velocity {incoming:.3} -> {:.3}",
                    bodies[5].velocity.y
                );
            }
        }
        if ![0, 60, 84, 108, 144].contains(&tick) {
            continue;
        }
        let models = bodies.each_ref().map(model);
        let pixels = gpu.render_scene(
            &[
                GpuBatch {
                    mesh: &block,
                    material: &ground,
                    transforms: &models[..1],
                },
                GpuBatch {
                    mesh: &block,
                    material: &blue,
                    transforms: &[models[1], models[3]],
                },
                GpuBatch {
                    mesh: &block,
                    material: &cyan,
                    transforms: &models[2..3],
                },
                GpuBatch {
                    mesh: &block,
                    material: &orange,
                    transforms: &models[4..5],
                },
                GpuBatch {
                    mesh: &sphere,
                    material: &orange,
                    transforms: &models[5..],
                },
            ],
            view,
        )?;
        let colors = pixels.as_chunks::<4>().0;
        if !colors.iter().any(|p| p[0] > 100 && p[2] < 60)
            || !colors.iter().any(|p| p[2] > 100 && p[0] < 60)
        {
            return Err("missing orange or blue bodies".into());
        }
        for p in colors {
            strip.extend_from_slice(&p[..3]);
        }
        println!(
            "{} tick {tick}: stack top {:.3}, box rotation w {:.3}, sphere y {:.3}",
            gpu.adapter_name(),
            bodies[3].position.y,
            bodies[4].orientation.to_quaternion().to_array()[3],
            bodies[5].position.y
        );
    }
    if !bounced || (bodies[3].position.y - 2.5).abs() > 0.025 {
        return Err("bounce or stack check failed".into());
    }
    if let Some(path) = std::env::args_os().nth(1) {
        use std::io::Write;
        let mut file = std::fs::File::create(path)?;
        file.write_all(b"P6\n480 1600\n255\n")?;
        file.write_all(&strip)?;
    }
    Ok(())
}
