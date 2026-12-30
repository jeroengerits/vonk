use vonk_core::{
    debug::Profile,
    math::Matrix4,
    render::{Gpu3, GpuBatch, Lighting, PbrView, import_skin},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os()
        .nth(1)
        .ok_or("expected output trace path")?;
    let mut profile = Profile::new(128);
    let bytes = include_bytes!("../../vonk-render/examples/robot.gltf");
    profile.memory("embedded glTF", bytes.len() as u64);
    let robot = profile.scope("decode", |_| import_skin(bytes))?;
    let gpu = Gpu3::new(640, 640)?;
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
    let reference = {
        let pose = robot.pose((0, 0.), (1, 0.), 0.5)?;
        let mesh = gpu.skin_mesh(&mut skin, &pose)?;
        gpu.render_scene(
            &[GpuBatch {
                mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            view,
        )?
    };
    let mut samples = 0;
    for frame in 0..12 {
        profile.scope("frame", |p| -> Result<(), Box<dyn std::error::Error>> {
            let t = frame as f32 / 12.;
            let pose = p.scope("pose", |_| robot.pose((0, t), (1, t), 0.5))?;
            p.memory(
                "joint palette",
                std::mem::size_of_val(pose.as_slice()) as u64,
            );
            let mesh = p.scope("skin", |_| gpu.skin_mesh(&mut skin, &pose))?;
            let batches = [GpuBatch {
                mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }];
            let (rgba, duration) = p.scope("render and readback", |_| {
                gpu.render_profiled(&batches, view)
            })?;
            if let Some(duration) = duration {
                p.gpu("color pass", duration);
                samples += 1;
            }
            p.memory("RGBA readback", rgba.len() as u64);
            if frame == 0 && rgba != reference {
                return Err("profiling changed pixels".into());
            }
            drop(rgba);
            p.memory("RGBA readback", 0);
            Ok(())
        })?;
    }
    std::fs::write(path, profile.trace_json())?;
    println!(
        "{}: 12 frames, {samples} GPU timestamp pairs, profiled pixels match",
        gpu.adapter_name()
    );
    Ok(())
}
