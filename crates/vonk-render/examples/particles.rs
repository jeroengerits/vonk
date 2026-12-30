use vonk_math::Matrix4;
use vonk_render::{
    Emitter, Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, PbrMaterial, PbrView, WorldEmitter,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let output = args.next().ok_or("expected output.ppm")?;
    let mut emitter = Emitter {
        origin: [160, 210],
        velocity: [0, -4],
        spread: [3, 2],
        rate: 360,
        lifetime: 36,
        color: [[255, 244, 142, 255], [240, 38, 12, 0]],
        size: [8, 1],
        seed: 17,
    };
    let mut tick = 90;
    let mut world = false;
    for arg in args {
        let (key, value) = arg.split_once('=').ok_or("expected key=value")?;
        match key {
            "world" => world = value.parse()?,
            "tick" => tick = value.parse()?,
            "rate" => emitter.rate = value.parse()?,
            "life" => emitter.lifetime = value.parse()?,
            "vx" => emitter.velocity[0] = value.parse()?,
            "vy" => emitter.velocity[1] = value.parse()?,
            "seed" => emitter.seed = value.parse()?,
            "start" | "end" => {
                if value.len() != 8 {
                    return Err("expected RRGGBBAA".into());
                }
                emitter.color[usize::from(key == "end")] =
                    u32::from_str_radix(value, 16)?.to_be_bytes();
            }
            "size" | "final_size" => {
                emitter.size[usize::from(key == "final_size")] = value.parse()?
            }
            _ => return Err(format!("unknown emitter setting {key}").into()),
        }
    }
    let frame = emitter.frame(tick).ok_or("invalid emitter settings")?;
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0.; 3],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., 1.],
        },
    };
    let gpu = Gpu3::new(320, 240)?;
    let rgba = if world {
        let vertices =
            [[-0.48, -0.28, 0.5], [0.48, -0.28, 0.5], [0., 0.46, 0.5]].map(|position| GpuVertex {
                position,
                color: [0.12, 0.25, 0.4],
            });
        let mesh = gpu.upload_mesh(&IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2])?)?;
        let material = gpu.upload_material(&PbrMaterial::default())?;
        let sparks = WorldEmitter {
            origin: [0., -0.75, 0.5],
            velocity: [
                f32::from(emitter.velocity[0]) / 100.,
                -f32::from(emitter.velocity[1]) / 100.,
                0.,
            ],
            spread: [0.03, 0.02, 0.016],
            rate: emitter.rate,
            lifetime: emitter.lifetime,
            seed: emitter.seed,
            color: emitter.color,
            size: emitter.size.map(|side| f32::from(side) / 120.),
            ..Default::default()
        };
        gpu.render_world_particles(
            &[GpuBatch {
                mesh: &mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            view,
            &[sparks],
            tick,
        )?
    } else {
        gpu.render_particles(&[], view, &[emitter], tick)?
    };
    let mut ppm = b"P6\n320 240\n255\n".to_vec();
    for pixel in rgba.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }
    std::fs::write(output, ppm)?;
    println!(
        "{}: tick {tick}, {} live particles",
        gpu.adapter_name(),
        frame.count
    );
    Ok(())
}
