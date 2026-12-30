use super::{
    Body3, Collider3, Gpu3, GpuBatch, Lighting, Matrix4, PbrMaterial, PbrView, Point3, Result, V,
    mesh, model,
};
use vonk_core::{
    math::Rotation3,
    physics::{Joint3, JointKind, step3_with_joints},
};

pub(super) fn run() -> Result<()> {
    let gpu = Gpu3::new(480, 320)?;
    let cube = gpu.upload_mesh(&mesh(false)?)?;
    let ball = gpu.upload_mesh(&mesh(true)?)?;
    let paint = |factor| {
        let mut m = PbrMaterial::default();
        m.base.factor = factor;
        m.metallic = 0.;
        gpu.upload_material(&m)
    };
    let orange = paint([1., 0.24, 0.03])?;
    let cyan = paint([0.04, 0.7, 1.])?;
    let steel = paint([0.45, 0.52, 0.62])?;
    let point = |x, y, mass| Body3::new(Point3::new(x, y, 0.), Collider3::Sphere(0.26), mass);
    let mut bodies = [
        point(-2.5, 2., 0.),
        Body3::new(
            Point3::new(-2.5, 0.8, 0.),
            Collider3::Box(V::new(0.13, 1.2, 0.12)),
            2.,
        ),
        point(-2.5, -0.65, 1.),
        point(0.65, 2., 0.),
        point(0.65, -0.5, 1.),
        point(3.2, 2., 0.),
        point(3.2, -1.7, 1.),
    ];
    bodies[4].velocity = V::X * 2.;
    let joints = [
        Joint3 {
            bodies: [0, 1],
            anchors: [V::ZERO, V::Y * 1.2],
            kind: JointKind::Hinge {
                axis: V::Z,
                relative: Rotation3::IDENTITY,
                limits: Some([-0.65, 0.65]),
            },
        },
        Joint3 {
            bodies: [1, 2],
            anchors: [-V::Y * 1.45, V::ZERO],
            kind: JointKind::Fixed {
                relative: Rotation3::IDENTITY,
            },
        },
        Joint3 {
            bodies: [3, 4],
            anchors: [V::ZERO; 2],
            kind: JointKind::Distance { length: 2.5 },
        },
        Joint3 {
            bodies: [5, 6],
            anchors: [V::ZERO; 2],
            kind: JointKind::Spring {
                length: 2.,
                stiffness: 40.,
                damping: 4.,
            },
        },
    ];
    let mut transform = Matrix4::IDENTITY;
    transform.rows[0].x = 0.21;
    transform.rows[1].y = 0.315;
    transform.rows[2].z = -0.1;
    transform.rows[2].w = 0.5;
    let view = PbrView {
        transform,
        eye: [0., 0., 12.],
        light: Lighting {
            ambient: [0.3; 3],
            directional: [2.5; 3],
            to_light: [-1., 2., 2.],
        },
        shadow: None,
    };
    let mut strip = Vec::new();
    let mut range = [0_f32; 2];
    let mut drift = 0_f32;
    for tick in 0..=720 {
        if tick > 0 {
            bodies[1].torque = V::Z
                * if tick <= 180 {
                    55.
                } else if tick <= 360 {
                    -55.
                } else {
                    0.
                };
            step3_with_joints(&mut bodies, -V::Y * 10., 1. / 120., &joints)?;
        }
        let arm = bodies[1].orientation * V::Y;
        let angle = (-arm.x).atan2(arm.y);
        range = [range[0].min(angle), range[1].max(angle)];
        drift = drift
            .max((bodies[1].position + arm * 1.2 - bodies[0].position).length())
            .max((bodies[1].position - arm * 1.45 - bodies[2].position).length())
            .max(((bodies[4].position - bodies[3].position).length() - 2.5).abs());
        if ![0, 90, 240, 360, 720].contains(&tick) {
            continue;
        }
        let shapes = bodies.map(|body| model(&body));
        let mut rods = vec![shapes[1]];
        for i in [3, 5] {
            let d = bodies[i].position - bodies[i + 1].position;
            let mut rod = Matrix4::IDENTITY;
            rod.rows[0].x = 0.045;
            rod.rows[0].y = d.x * 0.5;
            rod.rows[1].y = d.y * 0.5;
            rod.rows[2].z = 0.045;
            rod.rows[0].w = bodies[i].position.x - d.x * 0.5;
            rod.rows[1].w = bodies[i].position.y - d.y * 0.5;
            rods.push(rod);
        }
        let pixels = gpu.render_scene(
            &[
                GpuBatch {
                    mesh: &cube,
                    material: &steel,
                    transforms: &rods,
                },
                GpuBatch {
                    mesh: &ball,
                    material: &orange,
                    transforms: &[shapes[2], shapes[4], shapes[6]],
                },
                GpuBatch {
                    mesh: &ball,
                    material: &cyan,
                    transforms: &[shapes[0], shapes[3], shapes[5]],
                },
            ],
            view,
        )?;
        let colors = pixels.as_chunks::<4>().0;
        if !colors.iter().any(|p| p[0] > 100 && p[2] < 60)
            || !colors.iter().any(|p| p[2] > 100 && p[0] < 60)
        {
            return Err("joint markers missing".into());
        }
        for p in colors {
            strip.extend_from_slice(&p[..3]);
        }
        println!(
            "{} tick {tick}: hinge {angle:.4}, rod x {:.3}, spring y {:.3}",
            gpu.adapter_name(),
            bodies[4].position.x,
            bodies[6].position.y
        );
    }
    println!("hinge range {range:?}, maximum anchor/rod error {drift:.6}");
    if (range[0] + 0.65).abs() > 0.002
        || (range[1] - 0.65).abs() > 0.002
        || drift > 0.005
        || (bodies[6].position.y + 0.25).abs() > 0.02
    {
        return Err("joint stability check failed".into());
    }
    if let Some(path) = std::env::args_os().nth(2) {
        use std::io::Write;
        let mut file = std::fs::File::create(path)?;
        file.write_all(b"P6\n480 1600\n255\n")?;
        file.write_all(&strip)?;
    }
    Ok(())
}
