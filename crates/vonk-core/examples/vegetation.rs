use std::{io, rc::Rc};
use vonk_core::{
    math::{Matrix4, Point3, Vector3 as V},
    render::{Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, LitVertex, PbrMaterial, PbrView},
    streaming::{TerrainStream, Tile},
    vegetation::{Instances, Planting},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn pine(detail: bool) -> Result<IndexedMesh> {
    let mut vertices = Vec::new();
    let mut cone = |y: f32, h: f32, r: f32, sides: i32, color| {
        let rim = |i: i32| {
            let (s, c) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            V::new(c * r, y, s * r)
        };
        for i in 0..sides {
            let [a, b, c] = [rim(i + 1), rim(i), V::Y * (y + h)];
            let normal = (b - a).cross(c - a).normalize().to_array();
            for p in [a, b, c] {
                vertices.push(LitVertex {
                    vertex: GpuVertex {
                        position: p.to_array(),
                        color,
                    },
                    normal,
                    uv: [0.; 2],
                });
            }
        }
    };
    cone(-0.2, 2.4, 0.22, 4, [0.36, 0.15, 0.055]);
    if detail {
        cone(0.65, 2.5, 1.32, 9, [0.018, 0.22, 0.14]);
        cone(1.7, 2.1, 1.06, 9, [0.028, 0.33, 0.16]);
        cone(2.6, 1.85, 0.78, 9, [0.095, 0.48, 0.21]);
    } else {
        cone(0.65, 3.8, 1.32, 5, [0.038, 0.31, 0.16]);
    }
    let indices = (0..u32::try_from(vertices.len())?).collect();
    Ok(IndexedMesh::lit(vertices, indices)?)
}

fn main() -> Result<()> {
    const W: usize = 512;
    const H: usize = 352;
    let gpu = Gpu3::new(W as u32, H as u32)?;
    let material = gpu.upload_material(&PbrMaterial::default())?;
    let meshes = [
        gpu.upload_mesh(&pine(true)?)?,
        gpu.upload_mesh(&pine(false)?)?,
    ];
    let mut stream = TerrainStream::new(72, 1, 3)?;
    let rules = Planting {
        height: [-1.6, 6.],
        min_up: 0.87,
        density: 0.78,
    };
    let mut frames = Vec::new();
    println!("{}", gpu.adapter_name());
    let mut released = None;
    for (x, z, altitude) in [
        (16., 16., 12.),
        (16., 16., 44.),
        (-144., 112., 12.),
        (16., 16., 12.),
    ] {
        stream.track(Point3::new(x, altitude, z))?;
        let mut uploads = 0;
        stream.settle(|tile: Tile| {
            let plants = tile.vegetation(929, rules)?;
            let mesh = tile.upload(&gpu).map_err(io::Error::other)?;
            uploads += 1;
            Ok((Rc::new(mesh), plants))
        })?;
        if frames.len() == 2 {
            assert_eq!(uploads, 0);
        } else {
            assert_eq!(uploads, 9);
        }
        if let Some(old) = released.take() {
            assert_eq!(std::rc::Weak::strong_count(&old), 0);
        }
        if frames.len() >= 2 {
            released = Some(Rc::downgrade(&stream.residents().next().unwrap().2.0));
        }
        let eye = Point3::new(x, altitude, z + 18.);
        let plants = stream.residents().flat_map(|(_, _, (_, plants))| plants);
        let total: usize = stream
            .residents()
            .map(|(_, _, (_, plants))| plants.len())
            .sum();
        let fade = Instances::smooth(plants, eye, 32., 68., 8.)?;
        let instances = &fade.instances;
        let (detail, proxy) = (instances.detail.len(), instances.proxy.len());
        assert!(proxy > 0 && fade.visible < total);
        if altitude > 32. {
            assert_eq!(detail, 0);
        } else {
            assert!(detail > 0);
        }
        let mut batches: Vec<_> = stream
            .residents()
            .map(|(_, _, (mesh, _))| GpuBatch {
                mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            })
            .collect();
        let mut transform = Matrix4::IDENTITY;
        transform.rows[0].x = 1. / 35.;
        transform.rows[0].w = -x / 35.;
        transform.rows[1].y = 0.048;
        transform.rows[1].z = -1. / 38.;
        transform.rows[1].w = z / 38. - 0.06;
        transform.rows[2].y = -0.018;
        transform.rows[2].z = -0.006;
        transform.rows[2].w = 0.55 + z * 0.006;
        let mut projection = Matrix4::IDENTITY;
        projection.rows[0].x = 1. / 48.;
        projection.rows[0].y = 1. / 48.;
        projection.rows[0].w = -x / 48.;
        projection.rows[1].y = -0.3125 / 48.;
        projection.rows[1].z = 1. / 48.;
        projection.rows[1].w = -z / 48.;
        projection.rows[2].y = -1. / 48.;
        projection.rows[2].z = 0.;
        projection.rows[2].w = 0.5;
        let view = PbrView {
            transform,
            eye: [x, altitude, z + 18.],
            light: Lighting {
                ambient: [0.36; 3],
                directional: [2.2; 3],
                to_light: [-0.8, 0.8, 0.25],
            },
            shadow: Some(vonk_core::render::DirectionalShadow {
                projection,
                bias: 0.004,
            }),
        };
        if frames.is_empty() {
            frames.push(gpu.render_scene(&batches, view)?);
        }
        let trees = instances.batches(&meshes, &material);
        let draws = trees.iter().filter(|b| !b.transforms.is_empty()).count();
        let mut masks: Vec<&[[u8; 2]]> = vec![&[]; batches.len()];
        masks.extend([fade.detail.as_slice(), fade.proxy.as_slice()]);
        batches.extend(trees);
        let pixels = gpu.render_faded(&batches, view, &masks)?;
        let unshadowed = gpu.render_faded(
            &batches,
            PbrView {
                shadow: None,
                ..view
            },
            &masks,
        )?;
        let changed = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .zip(unshadowed.as_chunks::<4>().0)
            .filter(|(a, b)| a != b)
            .count();
        assert!(changed > 0);
        println!("{changed} pixels changed with directional shadows");
        assert_eq!(pixels, gpu.render_faded(&batches, view, &masks)?);
        println!(
            "({x},{z}) {uploads} terrain uploads, {detail} detailed, {proxy} proxies, {} crossfading, {} culled, {draws} vegetation draws",
            detail + proxy - fade.visible,
            total - fade.visible
        );
        if frames.len() == 4 {
            assert_eq!(pixels, frames[1]);
        } else {
            assert_ne!(pixels, *frames.last().unwrap());
            frames.push(pixels);
        }
    }
    stream.clear()?;
    assert_eq!(stream.stats().resident, 0);
    assert_eq!(released.unwrap().strong_count(), 0);
    println!("return frame matched; released all terrain residents");
    if let Some(path) = std::env::args_os().nth(1) {
        let mut ppm = format!("P6\n{} {}\n255\n", W * 2, H * 2).into_bytes();
        for pair in frames.chunks(2) {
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
