use super::{
    Body3, Collider3, Gpu3, GpuBatch, Lighting, Matrix4, PbrMaterial, PbrView, Point3, Result, V,
    mesh, model,
};
use vonk_core::{
    math::{Radians, Rotation3},
    physics::{Character3, CharacterConfig, CharacterInput},
};

fn course() -> [Body3; 6] {
    let slab = |x, y, w, h| Body3::new(Point3::new(x, y, 0.), Collider3::Box(V::new(w, h, 1.)), 0.);
    let mut ramp = slab(-2., 0.8, 1.25_f32.sqrt(), 0.15);
    ramp.orientation = Rotation3::from_rotation_z(Radians::new(0.5_f32.atan()));
    ramp.position = ramp.position - ramp.orientation * V::Y * 0.15;
    [
        slab(-5.5, -0.25, 1.5, 0.25),
        slab(-3.5, -0.1, 0.5, 0.4),
        ramp,
        slab(0., 0.9, 1., 0.4),
        slab(4., 0.9, 2., 0.4),
        slab(5.25, 2.55, 0.25, 1.25),
    ]
}

pub(super) fn run() -> Result<()> {
    let world = course();
    let config = CharacterConfig::default();
    let tape: Vec<_> = (0..180)
        .map(|tick| CharacterInput {
            velocity: V::X * 4.,
            jump: tick == 100,
        })
        .collect();
    let start = Character3 {
        feet: Point3::new(-6., 0., 0.),
        ..Default::default()
    };
    let mut player = start;
    let mut states = Vec::new();
    for &command in &tape {
        player.step(&world, config, command, 1. / 60.)?;
        states.push(player);
    }
    let mut replay = start;
    for (tick, (&command, state)) in tape.iter().zip(&states).enumerate() {
        replay.step(&world, config, command, 1. / 60.)?;
        if replay != *state {
            return Err(format!("replay mismatch at {tick}").into());
        }
    }
    let samples = [5, 35, 55, 117, 143, 179];
    for (tick, expected) in samples.into_iter().zip([0., 0.3, 0.817, 2.15, 1.3, 1.3]) {
        let c = states[tick];
        println!(
            "tick {tick}: x {:.3}, feet {:.3}, grounded {}",
            c.feet.x, c.feet.y, c.grounded
        );
        if (c.feet.y - expected).abs() > 0.025 || c.grounded != (tick != 117) {
            return Err("unexpected course pose".into());
        }
    }
    if (player.feet.x - 4.7).abs() > 0.002 {
        return Err("missed end wall".into());
    }
    let gpu = Gpu3::new(480, 240)?;
    let cube = gpu.upload_mesh(&mesh(false)?)?;
    let sphere = gpu.upload_mesh(&mesh(true)?)?;
    let paint = |factor| {
        let mut m = PbrMaterial {
            metallic: 0.,
            ..Default::default()
        };
        m.base.factor = factor;
        gpu.upload_material(&m)
    };
    let ground = paint([0.11, 0.36, 0.56])?;
    let suit = paint([1., 0.28, 0.035])?;
    let helmet = paint([0.15, 0.88, 1.])?;
    let mut transform = Matrix4::IDENTITY;
    transform.rows[0].x = 0.14;
    transform.rows[0].z = -0.035;
    transform.rows[0].w = 0.07;
    transform.rows[1].y = 0.28;
    transform.rows[1].z = -0.07;
    transform.rows[1].w = -0.52;
    transform.rows[2].z = -0.15;
    transform.rows[2].w = 0.5;
    let view = PbrView {
        transform,
        eye: [0., 4., 12.],
        shadow: None,
        light: Lighting {
            ambient: [0.36; 3],
            directional: [3.; 3],
            to_light: [-1., 2., 1.],
        },
    };
    let platforms = world.map(|b| model(&b));
    let mut frames = vec![];
    for tick in samples {
        let feet = states[tick].feet;
        let torso = model(&Body3::new(
            feet + V::Y * 0.6,
            Collider3::Box(V::new(0.3, 0.6, 0.3)),
            1.,
        ));
        let head = model(&Body3::new(feet + V::Y * 1.5, Collider3::Sphere(0.3), 1.));
        let frame = gpu.render_scene(
            &[
                GpuBatch {
                    mesh: &cube,
                    material: &ground,
                    transforms: &platforms,
                },
                GpuBatch {
                    mesh: &cube,
                    material: &suit,
                    transforms: &[torso],
                },
                GpuBatch {
                    mesh: &sphere,
                    material: &helmet,
                    transforms: &[head],
                },
            ],
            view,
        )?;
        if !frame
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[0] > 100 && p[2] < 50)
            || frames.last() == Some(&frame)
        {
            return Err("missing character motion".into());
        }
        frames.push(frame);
    }
    println!(
        "{}: 180 replay ticks matched, six GPU poses",
        gpu.adapter_name()
    );
    if let Some(path) = std::env::args_os().nth(2) {
        let mut ppm = b"P6\n960 720\n255\n".to_vec();
        for pair in frames.as_chunks::<2>().0 {
            for y in 0..240 {
                for frame in pair {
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
