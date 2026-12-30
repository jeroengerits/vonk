use std::io;
use vonk_core::{
    math::{Matrix4, Point3},
    render::{Gpu3, GpuBatch, Lighting, PbrMaterial, PbrView},
    streaming::TerrainStream,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let gpu = Gpu3::new(480, 320)?;
    let material = gpu.upload_material(&PbrMaterial::default())?;
    let mut world = TerrainStream::new(8301, 2, 4)?;
    let mut ppm = b"P6\n480 1280\n255\n".to_vec();
    let mut first = Vec::new();
    let mut uploaded = 0;
    for (x, z) in [(16., 16.), (-2., 16.), (152., -84.), (16., 16.)] {
        world.track(Point3::new(x, 60., z))?;
        let before = world.stats();
        let mut upload = |tile: vonk_core::streaming::Tile| {
            let mesh = tile.upload(&gpu).map_err(io::Error::other)?;
            uploaded += 1;
            Ok(mesh)
        };
        world.pump(&mut upload)?;
        world.settle(upload)?;
        let mut transform = Matrix4::IDENTITY;
        transform.rows[0].x = 1. / 64.;
        transform.rows[0].w = -x / 64.;
        transform.rows[1].y = 0.019;
        transform.rows[1].z = -1. / 48.;
        transform.rows[1].w = z / 48.;
        transform.rows[2].y = -0.018;
        transform.rows[2].z = -0.004;
        transform.rows[2].w = 0.5 + z * 0.004;
        let mut lod = [0; 3];
        let batches: Vec<_> = world
            .residents()
            .map(|(_, level, mesh)| {
                lod[usize::from(level)] += 1;
                GpuBatch {
                    mesh,
                    material: &material,
                    transforms: &[Matrix4::IDENTITY],
                }
            })
            .collect();
        assert_eq!(lod, [1, 8, 16]);
        let frame = gpu.render_scene(
            &batches,
            PbrView {
                transform,
                eye: [x, 60., z + 30.],
                light: Lighting {
                    ambient: [0.32; 3],
                    directional: [2.5; 3],
                    to_light: [-0.8, 0.65, -0.5],
                },
                shadow: None,
            },
        )?;
        assert!(frame.as_chunks::<4>().0.iter().any(|rgb| rgb[1] > rgb[0]));
        if first.is_empty() {
            first = frame.clone();
        } else if x == 16. {
            assert_eq!(frame, first);
        } else {
            assert_ne!(frame, first);
        }
        println!(
            "{} center {:?}: retained {}, LOD {:?}, uploads {uploaded}",
            gpu.adapter_name(),
            before.center,
            before.resident,
            lod
        );
        for pixel in frame.as_chunks::<4>().0 {
            ppm.extend_from_slice(&pixel[..3]);
        }
    }
    world.clear()?;
    println!("restored identical RGBA; after clear: {:?}", world.stats());
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, ppm)?;
    }
    Ok(())
}
