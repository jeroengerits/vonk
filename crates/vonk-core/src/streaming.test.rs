use std::{io, rc::Rc};
use vonk_core::{
    math::Point3,
    streaming::{TerrainStream, Tile},
};

#[cfg(feature = "procedural")]
fn islands() -> vonk_core::procedural::Graph {
    use vonk_core::procedural::{Graph, Node};
    let mut g = Graph {
        version: 2,
        ..Graph::default()
    };
    g.nodes.extend([
        Node::Join {
            a: 0,
            b: 3,
            along_z: false,
            blend: 16,
        },
        Node::Join {
            a: 2,
            b: 1,
            along_z: false,
            blend: 1,
        },
        Node::Join {
            a: 4,
            b: 5,
            along_z: true,
            blend: 6,
        },
        Node::Terrace {
            input: 6,
            steps: 24,
        },
        Node::Mix {
            a: 6,
            b: 7,
            percent: 37,
        },
    ]);
    g.output = 8;
    g
}

#[cfg(feature = "procedural")]
#[test]
fn graph_chunks_match_full_map_across_joins_and_recover_after_stale_jobs() {
    let g = islands();
    let full = g.generate().unwrap();
    let mut stream = TerrainStream::from_graph(g, 1, 2).unwrap();
    let eye = Point3::new(33., 2., 33.);
    stream.track(eye).unwrap();
    stream.settle(Ok).unwrap();
    assert_eq!(stream.stats().resident, 9);
    let mut shared = std::collections::BTreeMap::new();
    let mut repeats = 0;
    for (_, _, tile) in stream.residents() {
        for sample in &tile.vertices {
            let [x, y, z] = sample.position;
            assert_eq!(
                full.elevation(f64::from(x), f64::from(z)),
                Some(f64::from(y))
            );
            if (x == 64. || z == 64.)
                && let Some(old) = shared.insert((x.to_bits(), z.to_bits()), *sample)
            {
                assert_eq!(*sample, old);
                repeats += 1;
            }
        }
    }
    assert!(repeats >= 192);
    let original = stream
        .residents()
        .map(|(k, l, t)| (k, l, t.clone()))
        .collect::<Vec<_>>();
    stream.track(Point3::new(120., 0., 120.)).unwrap();
    stream.track(Point3::new(-200., 0., -200.)).unwrap();
    stream.settle(|_| panic!("stale graph upload")).unwrap();
    assert_eq!(stream.stats().resident, 0);
    stream.track(eye).unwrap();
    stream.settle(Ok).unwrap();
    assert_eq!(
        original,
        stream
            .residents()
            .map(|(k, l, t)| (k, l, t.clone()))
            .collect::<Vec<_>>()
    );
    stream.track(Point3::ORIGIN).unwrap();
    stream.settle(Ok).unwrap();
    assert_eq!(stream.stats().resident, 4);
    let mut invalid = islands();
    invalid.output = 99;
    assert!(TerrainStream::<Tile>::from_graph(invalid, 1, 1).is_err());
}

#[cfg(all(feature = "procedural", feature = "gpu3d"))]
#[test]
#[ignore = "requires a graphics adapter"]
fn graph_stream_reuses_gpu_chunks_and_restores_pixels_after_eviction() {
    use vonk_core::{
        math::Matrix4,
        render::{Gpu3, GpuBatch, GpuMesh, Lighting, PbrMaterial, PbrView},
    };
    let gpu = Gpu3::new(128, 128).unwrap();
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let mut stream = TerrainStream::from_graph(islands(), 1, 3).unwrap();
    let upload = |tile: Tile| Ok(Rc::new(tile.upload(&gpu).unwrap()));
    let draw = |stream: &TerrainStream<Rc<GpuMesh>>| {
        let batches = stream
            .residents()
            .map(|(_, _, mesh)| GpuBatch {
                mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            })
            .collect::<Vec<_>>();
        let mut transform = Matrix4::IDENTITY;
        transform.rows.swap(1, 2);
        transform.rows[0].x = 1. / 32.;
        transform.rows[0].w = -2.;
        transform.rows[1].z = 1. / 32.;
        transform.rows[1].w = -2.;
        transform.rows[2].y = -0.05;
        transform.rows[2].w = 0.5;
        gpu.render_scene(
            &batches,
            PbrView {
                transform,
                eye: [64., 50., 64.],
                shadow: None,
                light: Lighting {
                    ambient: [1.; 3],
                    directional: [0.; 3],
                    to_light: [0., 1., 0.],
                },
            },
        )
        .unwrap()
    };
    let eye = Point3::new(40., 0., 40.);
    stream.track(eye).unwrap();
    stream.settle(upload).unwrap();
    let first = draw(&stream);
    assert!(first.as_chunks::<4>().0.iter().all(|p| p[1] > 0));
    let weak = Rc::downgrade(stream.residents().find(|r| r.0 == (1, 2)).unwrap().2);
    stream.track(eye).unwrap();
    stream.settle(|_| panic!("redundant GPU upload")).unwrap();
    assert_eq!(draw(&stream), first);
    stream.track(Point3::new(70., 0., 40.)).unwrap();
    let mut uploads = 0;
    stream
        .settle(|t| {
            uploads += 1;
            upload(t)
        })
        .unwrap();
    assert_eq!(uploads, 5);
    assert!(Rc::ptr_eq(
        &weak.upgrade().unwrap(),
        stream.residents().find(|r| r.0 == (1, 2)).unwrap().2
    ));
    stream.track(Point3::new(500., 0., 500.)).unwrap();
    assert!(weak.upgrade().is_none());
    stream.track(eye).unwrap();
    stream.settle(upload).unwrap();
    assert_eq!(draw(&stream), first);
}

#[test]
fn signed_camera_boundaries_and_stale_results_are_bounded() {
    let mut world = TerrainStream::new(73, 1, 2).unwrap();
    for (x, key) in [
        (-32.1, -2),
        (-32., -1),
        (-0.1, -1),
        (0., 0),
        (31.99, 0),
        (32., 1),
        (3000., 93),
    ] {
        world.track(Point3::new(x, 0., -0.1)).unwrap();
        assert_eq!(world.stats().center, Some((key, -1)));
        assert!(world.stats().pending <= 2);
    }
    let mut uploaded = 0;
    world
        .settle(|tile| {
            uploaded += 1;
            Ok(tile)
        })
        .unwrap();
    assert_eq!(uploaded, 9);
    assert_eq!(world.stats().pending, 0);
    assert_eq!(world.stats().resident, 9);
    assert!(
        world
            .residents()
            .all(|(key, _, _)| (92..=94).contains(&key.0))
    );
    let before = world.stats();
    assert!(world.track(Point3::new(f32::NAN, 0., 0.)).is_err());
    assert_eq!(world.stats(), before);
    assert!(TerrainStream::<Tile>::new(0, 5, 1).is_err());
    assert!(TerrainStream::<Tile>::new(0, 1, 0).is_err());
}

#[test]
fn mixed_detail_edges_share_exact_positions_and_normals() {
    let mut world = TerrainStream::new(42, 2, 3).unwrap();
    world.track(Point3::ORIGIN).unwrap();
    world.settle(Ok).unwrap();
    let at = |x| world.residents().find(|r| r.0 == (x, 0)).unwrap().2;
    for x in 0..2 {
        let (a, b) = (at(x), at(x + 1));
        assert!(a.indices.len() > b.indices.len());
        assert!(a.vertices.len() > b.vertices.len());
        let boundary = |tile: &Tile| {
            let mut seam: Vec<_> = tile
                .vertices
                .iter()
                .filter(|v| v.position[0] == ((x + 1) * 32) as f32)
                .copied()
                .collect();
            seam.sort_by(|a, b| a.position[2].total_cmp(&b.position[2]));
            seam
        };
        assert_eq!(boundary(a).len(), 33);
        assert_eq!(boundary(a), boundary(b));
    }
    for (_, _, tile) in world.residents() {
        let mut area = 0.;
        for tri in tile.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Point3::from_array(tile.vertices[i as usize].position));
            let up = (b - a).cross(c - a).y;
            assert!(up > 0.);
            area += up * 0.5;
        }
        assert_eq!(area, 1024.);
    }
}

#[test]
fn eviction_drops_payloads_and_return_regenerates_identical_mesh() {
    let mut world = TerrainStream::new(7, 1, 2).unwrap();
    world.track(Point3::ORIGIN).unwrap();
    world.settle(|tile| Ok(Rc::new(tile))).unwrap();
    let (weak, original) = {
        let (_, _, t) = world.residents().find(|v| v.0 == (0, 0)).unwrap();
        (Rc::downgrade(t), t.as_ref().clone())
    };
    world.track(Point3::new(-200., 0., 300.)).unwrap();
    assert!(weak.upgrade().is_none());
    world.settle(|tile| Ok(Rc::new(tile))).unwrap();
    world.track(Point3::ORIGIN).unwrap();
    world.settle(|tile| Ok(Rc::new(tile))).unwrap();
    assert_eq!(
        world
            .residents()
            .find(|v| v.0 == (0, 0))
            .unwrap()
            .2
            .as_ref(),
        &original
    );
    world.track(Point3::new(40., 0., 0.)).unwrap();
    world.clear().unwrap();
    assert_eq!(world.stats().resident, 0);
    assert_eq!(world.stats().pending, 0);
}

#[test]
fn failed_upload_can_retry_without_losing_other_tiles() {
    let mut world = TerrainStream::new(19, 1, 1).unwrap();
    world.track(Point3::ORIGIN).unwrap();
    let mut calls = 0;
    assert!(
        world
            .settle(|tile| {
                calls += 1;
                if calls == 2 {
                    return Err(io::Error::other("upload"));
                }
                Ok(tile)
            })
            .is_err()
    );
    assert_eq!(world.stats().resident, 1);
    world.settle(Ok).unwrap();
    assert_eq!(world.stats().resident, 9);
    world.pump(|_| panic!("unnecessary upload")).unwrap();
}
