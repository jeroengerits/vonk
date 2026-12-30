use vonk_core::{
    math::Point3,
    streaming::{Sample, TerrainStream, Tile},
    vegetation::{Instances, Planting},
};

fn plane() -> Tile {
    Tile {
        vertices: [[0., 0., 0.], [0., 0., 32.], [32., 16., 32.], [32., 16., 0.]]
            .map(|position| Sample {
                position,
                normal: [0., 1., 0.],
            })
            .to_vec(),
        indices: vec![0, 1, 2, 0, 2, 3],
    }
}

#[test]
fn roots_follow_faces_and_filter_height_slope_and_density() {
    let mut tile = plane();
    let rules = Planting::default();
    let plants = tile.vegetation(7, rules).unwrap();
    assert_eq!(plants.len(), 64);
    assert_eq!(plants[0].position, [1., 0.5, 2.]);
    assert_eq!(plants[0].scale, 0.75 + 0.5 * 22834. / 65536.);
    assert_eq!(plants[0].yaw, std::f32::consts::TAU * (57828. / 65536.));
    for p in &plants {
        assert_eq!(p.position[1], p.position[0] * 0.5);
        assert!((0.75..=1.25).contains(&p.scale));
    }
    assert_ne!(plants, tile.vegetation(8, rules).unwrap());
    let band = tile
        .vegetation(
            7,
            Planting {
                height: [4., 8.],
                ..rules
            },
        )
        .unwrap();
    assert_eq!(band.len(), 16);
    assert!(
        tile.vegetation(
            7,
            Planting {
                min_up: 0.9,
                ..rules
            }
        )
        .unwrap()
        .is_empty()
    );
    assert!(
        tile.vegetation(
            7,
            Planting {
                density: 0.,
                ..rules
            }
        )
        .unwrap()
        .is_empty()
    );
    assert!(
        tile.vegetation(
            7,
            Planting {
                density: f32::NAN,
                ..rules
            }
        )
        .is_err()
    );
    tile.indices[0] = 99;
    assert!(tile.vegetation(7, rules).is_err());
}

#[test]
fn signed_cells_survive_lod_changes_eviction_and_reversed_traversal() {
    let mut stream = TerrainStream::new(72, 2, 2).unwrap();
    let mut visit = |x| {
        stream.track(Point3::new(x, 0., 0.)).unwrap();
        stream.settle(Ok).unwrap();
        stream
            .residents()
            .find(|(k, _, _)| *k == (-1, 0))
            .map(|(_, level, tile)| (level, tile.vegetation(19, Planting::default()).unwrap()))
    };
    let (level, original) = visit(-1.).unwrap();
    assert_eq!(level, 0);
    let (level, coarse) = visit(32.).unwrap();
    assert_eq!(level, 2);
    assert_eq!(original.len(), 64);
    assert_eq!(coarse.len(), 64);
    for (a, b) in original.iter().zip(coarse) {
        let [x, _, z] = a.position;
        assert!((-32. ..0.).contains(&x) && (0. ..32.).contains(&z));
        assert_eq!(
            [x, z, a.scale, a.yaw],
            [b.position[0], b.position[2], b.scale, b.yaw]
        );
    }
    assert!(visit(-200.).is_none());
    let restored = visit(-1.).unwrap().1;
    assert_eq!(restored, original);
    let select = |plants: &[_]| Instances::smooth(plants, Point3::ORIGIN, 20., 40., 8.).unwrap();
    assert_eq!(select(&restored), select(&original));
}

#[test]
fn distance_buckets_include_exact_thresholds_and_cull_beyond_far() {
    let mut p = plane().vegetation(2, Planting::default()).unwrap()[0];
    p.position = [3., 4., 0.];
    let select = |d| Instances::select([&p], Point3::ORIGIN, d, 10.).unwrap();
    assert_eq!(select(5.).detail.len(), 1);
    let instances = select(4.);
    assert_eq!(instances.proxy.len(), 1);
    assert_eq!(instances.proxy[0].rows[1].w, 4.);
    assert_eq!(
        Instances::select([&p], Point3::ORIGIN, 1., 5.)
            .unwrap()
            .proxy
            .len(),
        1
    );
    assert!(Instances::select([&p], Point3::ORIGIN, 5., 5.).is_err());
    let culled = Instances::select([&p], Point3::ORIGIN, 1., 4.).unwrap();
    assert!(culled.proxy.is_empty() && culled.detail.is_empty());
}

#[cfg(feature = "gpu3d")]
#[test]
#[ignore = "requires a graphics adapter"]
fn smooth_fades_preserve_coverage_reuse_meshes_and_replay() {
    use vonk_core::{
        math::Matrix4,
        render::{Gpu3, GpuVertex, IndexedMesh, Lighting, PbrMaterial, PbrView},
        vegetation::Plant,
    };
    let gpu = Gpu3::new(64, 64).unwrap();
    let mesh = |color| {
        let vertices = [
            [-1., -1., 0.5],
            [1., -1., 0.5],
            [1., 1., 0.5],
            [-1., 1., 0.5],
        ]
        .map(|position| GpuVertex { position, color });
        gpu.upload_mesh(&IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3]).unwrap())
            .unwrap()
    };
    let meshes = [mesh([1., 0., 0.]), mesh([0., 1., 0.])];
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        shadow: Some(vonk_core::render::DirectionalShadow {
            projection: Matrix4::IDENTITY,
            bias: 0.002,
        }),
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., -1.],
        },
    };
    let plant = Plant {
        position: [0.; 3],
        scale: 1.,
        yaw: 0.,
    };
    let draw = |d: f32| {
        let f = Instances::smooth([&plant], Point3::new(0., 0., -d), 10., 20., 4.).unwrap();
        let batches = f.instances.batches(&meshes, &material);
        for (i, batch) in batches.iter().enumerate() {
            assert!(std::ptr::eq(batch.mesh, &meshes[i]));
            assert!(std::ptr::eq(batch.material, &material));
        }
        gpu.render_faded(&batches, view, &[&f.detail, &f.proxy])
            .unwrap()
    };
    let mid = draw(10.);
    assert_eq!(draw(10.), mid);
    for step in 0..=16 {
        let detail = draw(8. + step as f32 / 4.);
        let distant = draw(16. + step as f32 / 4.);
        let count = |frame: &[u8], channel: usize| {
            frame
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[channel] > 0)
                .count()
        };
        assert_eq!(count(&detail, 0), 4096 - step * 256);
        assert_eq!(count(&detail, 1), step * 256);
        assert_eq!(count(&distant, 1), 4096 - step * 256);
        assert_eq!(count(&distant, 0), 0);
    }
    assert_eq!(draw(10.), mid);
    let mixed = Instances::smooth([&plant], Point3::new(0., 0., 10.), 10., 20., 4.).unwrap();
    let batches = mixed.instances.batches(&meshes, &material);
    assert!(
        gpu.render_faded(&batches, view, &[&[[0, 65]], &mixed.proxy])
            .is_err()
    );
    assert!(
        gpu.render_faded(&batches, view, &[&[[0, 32]; 2], &mixed.proxy])
            .is_err()
    );
}

#[test]
fn smooth_selection_regenerates_both_masks_and_transforms() {
    let build = || {
        let plants = plane().vegetation(7, Planting::default()).unwrap();
        Instances::smooth(&plants, Point3::ORIGIN, 20., 40., 8.).unwrap()
    };
    let a = build();
    assert_eq!(a, build());
    assert_eq!(a.instances.detail.len(), a.detail.len());
    assert_eq!(a.instances.proxy.len(), a.proxy.len());
    assert!(a.detail.iter().any(|m| m[0] > 0));
    assert!(a.proxy.iter().any(|m| m[1] < 64));
    for width in [0., -1., f32::NAN, 15.] {
        assert!(Instances::smooth([], Point3::ORIGIN, 10., 20., width).is_err());
    }
}

#[cfg(feature = "gpu3d")]
#[test]
#[ignore = "requires a graphics adapter"]
fn two_instanced_batches_match_individual_plant_draws() {
    use vonk_core::{
        math::Matrix4,
        render::{Gpu3, GpuBatch, GpuVertex, IndexedMesh, Lighting, PbrMaterial, PbrView},
    };
    let gpu = Gpu3::new(192, 192).unwrap();
    let mesh = |color| {
        let vertices = [[-0.8, 0., -0.8], [0.8, 0., -0.8], [0., 0., 0.8]]
            .map(|position| GpuVertex { position, color });
        gpu.upload_mesh(&IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2]).unwrap())
            .unwrap()
    };
    let meshes = [mesh([1., 0., 0.]), mesh([0., 1., 0.])];
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let plants = plane().vegetation(7, Planting::default()).unwrap();
    let instances = Instances::select(&plants, Point3::ORIGIN, 21., 64.).unwrap();
    let mut transform = Matrix4::IDENTITY;
    transform.rows.swap(1, 2);
    transform.rows[0].x = 1. / 16.;
    transform.rows[0].w = -1.;
    transform.rows[1].z = 1. / 16.;
    transform.rows[1].w = -1.;
    transform.rows[2].y = -0.02;
    transform.rows[2].w = 0.8;
    let view = PbrView {
        transform,
        eye: [0., 0., 0.],
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 1., 0.],
        },
        shadow: None,
    };
    let batches = instances.batches(&meshes, &material);
    let individual: Vec<_> = batches
        .iter()
        .flat_map(|b| {
            b.transforms.iter().map(|m| GpuBatch {
                mesh: b.mesh,
                material: b.material,
                transforms: std::slice::from_ref(m),
            })
        })
        .collect();
    assert_eq!(individual.len(), 64);
    let pixels = gpu.render_scene(&batches, view).unwrap();
    for channel in [0, 1] {
        assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[channel] > 0));
    }
    assert_eq!(pixels, gpu.render_scene(&individual, view).unwrap());
    let empty = Instances::default();
    assert_eq!(
        gpu.render_scene(&empty.batches(&meshes, &material), view)
            .unwrap(),
        gpu.render_scene(&[], view).unwrap()
    );
}
