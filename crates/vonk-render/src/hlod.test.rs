use vonk_math::Matrix4;
use vonk_render::{Gpu3, GpuVertex, Hlod, IndexedMesh, Lighting, PbrMaterial, PbrView};

fn quad(x: f32, detail: bool) -> IndexedMesh {
    let vertices =
        [[-0.2, -0.5], [0.2, -0.5], [0.2, 0.5], [-0.2, 0.5], [0., 0.]].map(|[dx, y]| GpuVertex {
            position: [x + dx, y, 0.5],
            color: if detail { [1., 0., 0.] } else { [0., 1., 0.] },
        });
    if detail {
        IndexedMesh::new(vertices.to_vec(), vec![0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4])
    } else {
        IndexedMesh::new(vertices[..4].to_vec(), vec![0, 1, 2, 2, 3, 0])
    }
    .unwrap()
}

fn scene(xs: &[f32]) -> Hlod {
    Hlod::new(
        xs.iter()
            .map(|&x| (quad(x, true), quad(x, false)))
            .collect(),
        10.,
    )
    .unwrap()
}

fn fan(x: f32, z: f32) -> IndexedMesh {
    let vertices =
        [[-0.2, -0.5], [0.2, -0.5], [0.2, 0.5], [-0.2, 0.5], [0., 0.]].map(|[dx, y]| GpuVertex {
            position: [x + dx, y, if dx == 0. { z } else { 0.5 }],
            color: if dx == 0. { [1., 0., 0.] } else { [0., 1., 0.] },
        });
    IndexedMesh::new(vertices.to_vec(), vec![2, 3, 4, 0, 1, 4, 3, 0, 4, 1, 2, 4]).unwrap()
}

#[test]
fn generated_proxies_follow_geometry_and_keep_nonplanar_fans() {
    let mut tree = Hlod::generate(vec![fan(0., 0.5)], 10.).unwrap();
    assert_eq!(tree.cost([0.; 3]).unwrap(), (1, 4));
    assert_eq!(tree.cost([100.; 3]).unwrap(), (1, 2));
    tree.replace(0, fan(20., 0.75)).unwrap();
    assert_eq!(tree.cost([100.; 3]).unwrap(), (1, 4));
    tree.replace(0, fan(20., 0.5)).unwrap();
    assert_eq!(tree.cost([0.; 3]).unwrap(), (1, 2));
    assert_eq!(tree.cost([20., 0., 0.5]).unwrap(), (1, 4));
    assert!(tree.replace(1, fan(0., 0.5)).is_err());
    assert_eq!(tree.cost([0.; 3]).unwrap(), (1, 2));
    assert!(Hlod::generate(vec![], 10.).is_err());
}

#[test]
#[ignore = "requires a graphics adapter"]
fn regenerated_proxy_fades_without_holes_and_matches_fresh_build() {
    let gpu = Gpu3::new(128, 96).unwrap();
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let build = |x| Hlod::generate(vec![fan(x, 0.5), fan(0., 0.5)], 10.).unwrap();
    let draw = |tree: &mut Hlod, d: f32| {
        tree.render(
            &gpu,
            &material,
            PbrView {
                transform: Matrix4::IDENTITY,
                eye: [0., 0., d + 0.5],
                shadow: None,
                light: Lighting {
                    ambient: [1.; 3],
                    directional: [0.; 3],
                    to_light: [0., 0., 1.],
                },
            },
        )
        .unwrap()
    };
    let mut tree = build(0.6);
    let original = draw(&mut tree, 10.).0;
    assert!(tree.replace(2, fan(0., 0.5)).is_err());
    assert_eq!(draw(&mut tree, 10.).1.uploads, 0);
    tree.replace(0, fan(-0.6, 0.5)).unwrap();
    let (near, s) = draw(&mut tree, 7.);
    assert_eq!((s.uploads, s.triangles), (2, 8));
    let (far, s) = draw(&mut tree, 13.);
    assert_eq!(s.triangles, 4);
    assert_ne!(near, far);
    let mut fresh = build(-0.6);
    let mut previous = 0;
    for step in 0..=16 {
        let d = 8. + step as f32 / 4.;
        let frame = draw(&mut tree, d).0;
        assert_eq!(frame, draw(&mut fresh, d).0);
        let mut coarse = 0;
        for ((a, b), p) in near
            .as_chunks::<4>()
            .0
            .iter()
            .zip(far.as_chunks::<4>().0)
            .zip(frame.as_chunks::<4>().0)
        {
            assert_eq!(a[..3] == [0; 3], b[..3] == [0; 3]);
            assert!(p == a || p == b);
            coarse += usize::from(a != b && p == b);
        }
        if step > 0 {
            assert!(coarse > previous);
        }
        previous = coarse;
    }
    assert_ne!(draw(&mut tree, 10.).0, original);
    tree.replace(0, fan(0.6, 0.5)).unwrap();
    assert_eq!(draw(&mut tree, 10.).0, original);
}

#[test]
fn open_inconsistent_and_textured_fans_keep_their_triangles() {
    let mesh = |indices, uv| {
        let vertices = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.], [0., 0.]].map(|[x, y]| {
            vonk_render::LitVertex {
                vertex: GpuVertex {
                    position: [x, y, 0.5],
                    color: [1.; 3],
                },
                normal: [0., 0., 1.],
                uv: if x == 0. { uv } else { [0.; 2] },
            }
        });
        IndexedMesh::lit(vertices.to_vec(), indices).unwrap()
    };
    for (indices, uv) in [
        (vec![0, 1, 4, 1, 2, 4, 2, 3, 4], [0.; 2]),
        (vec![0, 1, 4, 1, 2, 4, 2, 3, 4, 0, 3, 4], [0.; 2]),
        (vec![0, 1, 4, 1, 2, 4, 2, 3, 4, 3, 0, 4], [0.5; 2]),
    ] {
        let count = indices.len() as u64 / 3;
        let tree = Hlod::generate(vec![mesh(indices, uv)], 10.).unwrap();
        assert_eq!(tree.cost([100.; 3]).unwrap(), (1, count));
    }
}

#[test]
fn groups_spatial_neighbors_and_selects_mixed_levels() {
    for xs in [[-20., 20., -21., 21.], [21., -21., 20., -20.]] {
        let tree = scene(&xs);
        assert_eq!(tree.cost([-20., 0., 0.5]).unwrap(), (3, 12));
        assert_eq!(tree.cost([0., 0., 0.5]).unwrap(), (2, 8));
        assert_eq!(tree.cost([0., 0., 40.]).unwrap(), (1, 8));
        assert!(tree.cost([f32::NAN; 3]).is_err());
    }
    assert!(Hlod::new(vec![], 10.).is_err());
    assert!(Hlod::new(vec![(quad(0., true), quad(0., false))], 0.).is_err());
    assert_eq!(scene(&[0.]).cost([100.; 3]).unwrap(), (1, 4));
}

#[test]
#[ignore = "requires a graphics adapter"]
fn complementary_transition_keeps_coverage_and_releases_inactive_buffers() {
    let gpu = Gpu3::new(128, 96).unwrap();
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let mut tree = scene(&[-0.2, 0.2]);
    let render = |tree: &mut Hlod, d: f32| {
        tree.render(
            &gpu,
            &material,
            PbrView {
                transform: Matrix4::IDENTITY,
                eye: [0., 0., d + 0.5],
                light: Lighting {
                    ambient: [1.; 3],
                    directional: [0.; 3],
                    to_light: [0., 0., 1.],
                },
                shadow: None,
            },
        )
        .unwrap()
    };
    let (near, s) = render(&mut tree, 0.);
    assert_eq!((s.draws, s.triangles, s.uploads), (2, 8, 2));
    let (middle, s) = render(&mut tree, 10.);
    assert_eq!((s.draws, s.uploads, s.evictions), (3, 1, 0));
    assert_eq!(render(&mut tree, 10.).1.uploads, 0);
    let (far, s) = render(&mut tree, 20.);
    assert_eq!((s.draws, s.triangles, s.uploads, s.evictions), (1, 4, 0, 2));
    let mut green = 0;
    let mut red = 0;
    for ((a, b), c) in near
        .as_chunks::<4>()
        .0
        .iter()
        .zip(middle.as_chunks::<4>().0)
        .zip(far.as_chunks::<4>().0)
    {
        assert!(b == a || b == c);
        assert_eq!(a[0] > 0, c[1] > 0);
        green += usize::from(b[1] > 0);
        red += usize::from(b[0] > 0);
    }
    assert!(green > 1000 && red > 1000 && green.abs_diff(red) < 100);
    let mut previous = 0;
    for d in [8., 9., 10., 11., 12.] {
        let (rgba, _) = render(&mut tree, d);
        let count = rgba.as_chunks::<4>().0.iter().filter(|p| p[1] > 0).count();
        if d > 8. {
            assert!(count > previous);
        }
        previous = count;
        assert_eq!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[0] > 0 || p[1] > 0)
                .count(),
            red + green
        );
    }
    let invalid = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., 0.],
        light: Lighting {
            ambient: [-1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., 1.],
        },
        shadow: None,
    };
    assert!(tree.render(&gpu, &material, invalid).is_err());
    assert_eq!(render(&mut tree, 20.).1.uploads, 0);
    assert_eq!(tree.clear(), 1);
    assert_eq!(tree.clear(), 0);
    assert_eq!(render(&mut tree, 0.).0, near);
}
