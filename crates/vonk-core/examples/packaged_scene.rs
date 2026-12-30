use std::{error::Error, path::Path};
use vonk_core::{
    asset::Package,
    math::Matrix4,
    render::{Gpu3, GpuBatch, Lighting, PbrView, Skin},
    storage,
};

const LIMIT: usize = 8 * 1024 * 1024;

#[cfg(feature = "gltf")]
fn build(path: &Path, reference: Option<&Path>, duet: bool) -> Result<(), Box<dyn Error>> {
    use vonk_core::asset::{Source, pack};
    let (file, name) = if duet {
        ("duet.gltf", "duet.vskn")
    } else {
        ("robot.gltf", "robot.vskn")
    };
    let input = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../vonk-render/examples")
        .join(file);
    let source = vonk_core::render::import_skin(&std::fs::read(input)?)?;
    let cooked = source.cook()?;
    let sources = [
        Source {
            name: "stage",
            dependencies: &["wave"],
            bytes: b"0.35",
        },
        Source {
            name: "wave",
            dependencies: &[name],
            bytes: b"0.8",
        },
        Source {
            name,
            dependencies: &[],
            bytes: &cooked,
        },
    ];
    let bytes = pack("stage", &sources)?;
    Package::open(&bytes, LIMIT)?;
    if let Some(output) = reference {
        draw(&source, 0.8, 0.35, output)?;
    }
    std::fs::write(path, &bytes)?;
    println!(
        "{} bytes, CRC-32C {:08x}",
        bytes.len(),
        vonk_core::checksum::crc32c(0, &bytes[..bytes.len() - 4])
    );
    Ok(())
}

fn render(path: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let bytes = storage::read(path, LIMIT as u64)?.ok_or("missing package")?;
    let package = Package::open(&bytes, LIMIT)?;
    let [model, clip, scene] = package.entries() else {
        return Err("expected model, clip and stage".into());
    };
    if scene.name != "stage"
        || scene.dependencies != [clip.name]
        || clip.dependencies != [model.name]
    {
        return Err("invalid stage dependencies".into());
    }
    let time = std::str::from_utf8(clip.bytes)?.parse::<f32>()?;
    let ambient = std::str::from_utf8(scene.bytes)?.parse::<f32>()?;
    let rig = match model.name {
        "robot.vskn" | "duet.vskn" => Skin::from_cooked(model.bytes)?,
        #[cfg(feature = "gltf")]
        "robot.gltf" => vonk_core::render::import_skin(model.bytes)?,
        _ => return Err("expected a cooked skin; rebuild legacy packages with gltf".into()),
    };
    println!(
        "VPAK v{}: {} -> {} -> {}",
        package.version(),
        model.name,
        clip.name,
        scene.name
    );
    draw(&rig, time, ambient, output)
}

fn draw(rig: &Skin, time: f32, ambient: f32, output: &Path) -> Result<(), Box<dyn Error>> {
    let pose = rig.pose((0, time), (1, time), 0.5)?;
    let gpu = Gpu3::new(480, 480)?;
    let mut parts = Vec::new();
    for (i, surface) in rig.surfaces().enumerate() {
        parts.push((
            gpu.upload_skin_primitive(rig, i)?,
            gpu.upload_material(&surface.material)?,
        ));
    }
    let mut batches = Vec::new();
    for (skin, material) in &mut parts {
        batches.push(GpuBatch {
            mesh: gpu.skin_mesh(skin, &pose)?,
            material,
            transforms: &[Matrix4::IDENTITY],
        });
    }
    let palette: Vec<u8> = pose
        .iter()
        .flat_map(|m| m.rows)
        .flat_map(|row| row.to_array())
        .flat_map(f32::to_le_bytes)
        .collect();
    println!(
        "{} primitives, {} joints, palette CRC-32C {:08x}",
        batches.len(),
        pose.len(),
        vonk_core::checksum::crc32c(0, &palette)
    );
    let pixels = gpu.render_scene(
        &batches,
        PbrView {
            transform: Matrix4::IDENTITY,
            eye: [0., 0., -3.],
            light: Lighting {
                ambient: [ambient; 3],
                directional: [2.; 3],
                to_light: [-0.3, 0.5, -1.],
            },
            shadow: None,
        },
    )?;
    let mut ppm = b"P6\n480 480\n255\n".to_vec();
    let mut visible = 0;
    for pixel in pixels.as_chunks::<4>().0 {
        visible += usize::from(pixel[..3] != [0; 3]);
        ppm.extend(&pixel[..3]);
    }
    if visible == 0 {
        return Err("empty scene".into());
    }
    std::fs::write(output, ppm)?;
    println!(
        "{}: {visible} lit pixels, gltf={}",
        gpu.adapter_name(),
        cfg!(feature = "gltf")
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        #[cfg(feature = "gltf")]
        [cmd, path] if matches!(cmd.as_str(), "build" | "build-duet") => {
            build(Path::new(path), None, cmd == "build-duet")
        }
        #[cfg(feature = "gltf")]
        [cmd, path, out] if matches!(cmd.as_str(), "build" | "build-duet") => {
            build(Path::new(path), Some(Path::new(out)), cmd == "build-duet")
        }
        [cmd, path, out] if cmd == "render" => render(Path::new(path), Path::new(out)),
        _ => Err(
            "expected build|build-duet FILE [REFERENCE.ppm] with gltf or render FILE OUTPUT.ppm"
                .into(),
        ),
    }
}
