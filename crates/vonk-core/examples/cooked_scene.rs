use std::{error::Error, path::Path};
use vonk_core::{
    asset::{Package, expand_package},
    math::Matrix4,
    render::{Gpu3, Lighting, PbrMaterial, PbrView, Surface},
    storage,
};

const LIMIT: usize = 16 * 1024 * 1024;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn read(path: &str) -> Result<Vec<u8>> {
    storage::read(Path::new(path), LIMIT as u64)?.ok_or_else(|| "missing input".into())
}

#[cfg(feature = "gltf")]
fn cook(path: &str) -> Result<Vec<Surface<PbrMaterial>>> {
    use vonk_core::{
        asset::{Source, compress_package, pack},
        render::import_pbr,
    };
    let mut surfaces = Vec::new();
    for file in ["canopy.gltf", "metal.gltf"] {
        let source = read(&format!(
            "{}/../vonk-render/examples/{file}",
            env!("CARGO_MANIFEST_DIR")
        ))?;
        let mut model = import_pbr(&source)?;
        if model.len() != 1 {
            return Err("expected one primitive per fixture".into());
        }
        surfaces.append(&mut model);
    }
    let canopy = surfaces[0].cook()?;
    let metal = surfaces[1].cook()?;
    let entries = [
        Source {
            name: "canopy.vsur",
            dependencies: &[],
            bytes: &canopy,
        },
        Source {
            name: "metal.vsur",
            dependencies: &[],
            bytes: &metal,
        },
        Source {
            name: "gallery",
            dependencies: &["canopy.vsur", "metal.vsur"],
            bytes: b"gallery-v1",
        },
    ];
    let raw = pack("gallery", &entries)?;
    let compressed = compress_package(&raw)?;
    if expand_package(&compressed, LIMIT)? != raw {
        return Err("archive mismatch".into());
    }
    std::fs::write(path, &compressed)?;
    println!(
        "{} cooked VPAK bytes -> {} VPKZ bytes",
        raw.len(),
        compressed.len()
    );
    Ok(surfaces)
}

fn load(path: &str) -> Result<Vec<Surface<PbrMaterial>>> {
    let raw = expand_package(&read(path)?, LIMIT)?;
    let archive = Package::open(&raw, LIMIT)?;
    let [a, b, root] = archive.entries() else {
        return Err("unexpected gallery size".into());
    };
    if root.name != "gallery"
        || root.bytes != b"gallery-v1"
        || root.dependencies != ["canopy.vsur", "metal.vsur"]
        || [a.name, b.name] != ["canopy.vsur", "metal.vsur"]
        || !a.dependencies.is_empty()
        || !b.dependencies.is_empty()
    {
        return Err("invalid gallery".into());
    }
    Ok(vec![
        Surface::from_cooked(a.bytes)?,
        Surface::from_cooked(b.bytes)?,
    ])
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [command, path, output] = args.as_slice() else {
        return Err("expected cook|load ARCHIVE OUTPUT.rgba".into());
    };
    let surfaces = match command.as_str() {
        #[cfg(feature = "gltf")]
        "cook" => cook(path)?,
        "load" => load(path)?,
        _ => return Err("use load, or enable gltf for cook".into()),
    };
    let gpu = Gpu3::new(320, 240)?;
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        light: Lighting {
            ambient: [0.3; 3],
            directional: [2.; 3],
            to_light: [-1., 0., -1.],
        },
        shadow: None,
    };
    let mut rgba = Vec::new();
    for surface in surfaces {
        let pixels = gpu.render_pbr(&surface.mesh, &surface.material, view)?;
        if pixels.as_chunks::<4>().0.iter().all(|p| p[..3] == [0; 3]) {
            return Err("empty panel".into());
        }
        rgba.extend(pixels);
    }
    println!(
        "{}: gltf={}, {} RGBA bytes, CRC-32C {:08x}",
        gpu.adapter_name(),
        cfg!(feature = "gltf"),
        rgba.len(),
        vonk_core::checksum::crc32c(0, &rgba)
    );
    std::fs::write(output, &rgba)?;
    let mut ppm = b"P6\n320 480\n255\n".to_vec();
    for pixel in rgba.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }
    std::fs::write(format!("{output}.ppm"), ppm)?;
    Ok(())
}
