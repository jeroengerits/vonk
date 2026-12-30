use std::{io::Write, path::PathBuf};
use vonk_core::{
    math::{Matrix4, Vector3 as V},
    render::{Gpu3, GpuBatch, Lighting, PbrView, TwoBoneIk, import_skin},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1).peekable();
    let reach = args.next_if(|arg| arg == "--ik").is_some();
    let output = args.next().map(PathBuf::from);
    if let Some(dir) = &output {
        std::fs::create_dir_all(dir)?;
    }
    let robot = import_skin(include_bytes!("../../vonk-render/examples/robot.gltf"))?;
    let gpu = Gpu3::new(320, 320)?;
    let mut skin = gpu.upload_skin(&robot)?;
    let material = gpu.upload_material(&robot.surface.material)?;
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -3.],
        light: Lighting {
            ambient: [0.35; 3],
            directional: [2.; 3],
            to_light: [-0.3, 0.5, -1.],
        },
        shadow: None,
    };
    let mut unique = std::collections::BTreeSet::new();
    let mut sheet = if reach {
        vec![0u8; 960 * 640 * 3]
    } else {
        Vec::new()
    };
    for frame in 0..if reach { 6 } else { 120 } {
        let time = (frame % 40) as f32 / 20.;
        let blend = match frame {
            0..40 => 0.,
            40..80 => 0.5,
            _ => 1.,
        };
        let pose = if reach {
            let ik = TwoBoneIk {
                joints: [1, 2],
                tip: V::X * 0.36,
                target: match frame {
                    4 => V::new(0.23, 0.4, 0.),
                    5 => V::new(0.85, 0.25, 0.),
                    _ => V::new(0.38, 0.08, 0.),
                },
                pole: if matches!(frame, 3 | 4) { -V::Y } else { V::Y },
                bend: [if frame == 5 { 1.2 } else { 0. }, 2.9],
                swing: std::f32::consts::PI,
                weight: (frame as f32 * 0.5).min(1.),
            };
            let pose = robot.pose_ik((0, 0.8), (1, 0.8), 0.35, ik)?;
            let hand = pose[2].transform_point3(V::X * 0.6);
            let error = (hand - ik.target).length();
            println!(
                "{} frame {frame}: weight {}, hand {hand:?}, target error {error:.6}",
                gpu.adapter_name(),
                ik.weight
            );
            if (2..=4).contains(&frame) && error > 0.00001 {
                return Err("missed reachable target".into());
            }
            if frame == 5 && error < 0.1 {
                return Err("missing reach limit".into());
            }
            pose
        } else {
            robot.pose((0, time), (1, time), blend)?
        };
        let mesh = gpu.skin_mesh(&mut skin, &pose)?;
        let pixels = gpu.render_scene(
            &[GpuBatch {
                mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            view,
        )?;
        if reach {
            if !unique.insert(pixels.clone()) {
                return Err("duplicate IK frames".into());
            }
            for (i, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
                let offset = ((frame / 3 * 320 + i / 320) * 960 + frame % 3 * 320 + i % 320) * 3;
                sheet[offset..offset + 3].copy_from_slice(&pixel[..3]);
            }
            continue;
        }
        if frame % 40 == 20 {
            println!(
                "{} frame {frame}: blend {blend}, hand {:?}",
                gpu.adapter_name(),
                pose[2].transform_point3(vonk_core::math::Vector3::new(0.6, 0., 0.5))
            );
            if !unique.insert(pixels.clone()) {
                return Err("duplicate key poses".into());
            }
        }
        if let Some(dir) = &output {
            let mut ppm = b"P6\n320 320\n255\n".to_vec();
            for rgba in pixels.as_chunks::<4>().0 {
                ppm.extend_from_slice(&rgba[..3]);
            }
            std::fs::File::create(dir.join(format!("robot-{frame:03}.ppm")))?.write_all(&ppm)?;
        }
    }
    if reach {
        if let Some(dir) = output {
            let mut file = std::fs::File::create(dir.join("ik.ppm"))?;
            file.write_all(b"P6\n960 640\n255\n")?;
            file.write_all(&sheet)?;
        }
        return Ok(());
    }
    println!(
        "120 frames at 20 fps, clip durations {:?} seconds",
        robot.durations()
    );
    Ok(())
}
