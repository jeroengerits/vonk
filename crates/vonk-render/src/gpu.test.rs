#[test]
#[ignore = "requires a graphics adapter"]
fn probe_lights_reflects_and_transmits_beyond_the_view_volume() {
    use vonk_math::Matrix4;
    use vonk_render::{GpuBatch, LightProbe, Lighting, LitVertex, PbrMaterial, PbrView};
    let gpu = Gpu3::new(65, 65).unwrap();
    let vertices = face(0.5, [1.; 3]).map(|vertex| LitVertex {
        vertex,
        normal: [0., 0., -1.],
        uv: [0.; 2],
    });
    let mesh = gpu
        .upload_mesh(&IndexedMesh::lit(vertices.to_vec(), vec![0, 1, 2]).unwrap())
        .unwrap();
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        shadow: None,
        light: Lighting {
            ambient: [0.; 3],
            directional: [0.; 3],
            to_light: [0., 0., -1.],
        },
    };
    let sample = |probe, metallic, roughness| {
        let mut material = gpu
            .upload_material(&PbrMaterial {
                metallic,
                roughness,
                ..Default::default()
            })
            .unwrap();
        material.probe = probe;
        gpu.render_scene(
            &[GpuBatch {
                mesh: &mesh,
                material: &material,
                transforms: &[Matrix4::IDENTITY],
            }],
            view,
        )
        .map(|rgba| {
            let center = 4 * (32 * 65 + 32);
            rgba[center..center + 3].to_vec()
        })
    };
    let mut probe = LightProbe {
        sky: [0., 0.4, 0.],
        ground: [0., 0.1, 0.],
        ..Default::default()
    };
    assert_eq!(sample(None, 0., 0.1).unwrap(), [0; 3]);
    assert!(sample(Some(probe), 0., 0.1).unwrap()[1] > 50);
    probe.center = [0., 0., -4.];
    probe.radius = 0.6;
    probe.radiance = [0.8, 0., 0.];
    let sharp = sample(Some(probe), 1., 0.1).unwrap();
    let rough = sample(Some(probe), 1., 0.9).unwrap();
    assert!(sharp[0] > 150 && rough[0] < 20);
    probe.center[2] = 4.;
    assert_eq!(sample(Some(probe), 0., 0.1).unwrap()[0], 0);
    probe.transmission = 1.;
    assert!(sample(Some(probe), 0., 0.1).unwrap()[0] > 150);
    probe.transmission = f32::NAN;
    assert!(sample(Some(probe), 0., 0.1).is_err());
}

#[test]
#[ignore = "requires a graphics adapter"]
fn world_particles_obey_scene_depth_camera_and_replay() {
    use vonk_math::Matrix4;
    use vonk_render::{GpuBatch, Lighting, PbrMaterial, PbrView, WorldEmitter};
    let gpu = Gpu3::new(64, 64).unwrap();
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., -1.],
        },
    };
    let mesh = gpu
        .upload_mesh(&IndexedMesh::new(face(0.5, [1.; 3]).to_vec(), vec![0, 1, 2]).unwrap())
        .unwrap();
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let scene = [GpuBatch {
        mesh: &mesh,
        material: &material,
        transforms: &[Matrix4::IDENTITY],
    }];
    let e = WorldEmitter {
        origin: [0., 0., 0.25],
        size: [0.25; 2],
        lifetime: 1,
        rate: 60,
        color: [[255, 0, 0, 255]; 2],
        ..Default::default()
    };
    let red = |pixels: &[u8]| {
        pixels
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, p)| (p == &[255, 0, 0, 255]).then_some((i % 64, i / 64)))
            .collect::<Vec<_>>()
    };
    let draw = |camera, emitter, t| {
        gpu.render_world_particles(&scene, camera, &[emitter], t)
            .unwrap()
    };
    let base = gpu.render_scene(&scene, view).unwrap();
    assert_eq!(
        gpu.render_world_particles(&scene, view, &[], 0).unwrap(),
        base
    );
    for z in [0.5, 0.75, -0.1, 1.1] {
        assert_eq!(
            draw(
                view,
                WorldEmitter {
                    origin: [0., 0., z],
                    ..e
                },
                0
            ),
            base
        );
    }
    let front = draw(view, e, 0);
    let mask = red(&front);
    assert_eq!(mask.len(), 64);
    assert_eq!(mask[0], (28, 28));
    let crossing = WorldEmitter {
        rate: 30,
        lifetime: 2,
        velocity: [0., 0., 0.4],
        ..e
    };
    assert_eq!(draw(view, crossing, 1), front);
    assert_eq!(draw(view, crossing, 2), base);
    let blue = WorldEmitter {
        origin: [0., 0., 0.4],
        color: [[0, 0, 255, 128]; 2],
        ..e
    };
    let blend = gpu
        .render_world_particles(&scene, view, &[e, blue], 0)
        .unwrap();
    let center = 4 * (32 * 64 + 32);
    assert_eq!(&blend[center..center + 4], &[127, 0, 128, 255]);
    assert_eq!(
        red(&draw(view, WorldEmitter { max_pixels: 4, ..e }, 0)).len(),
        16
    );
    let partial = WorldEmitter {
        origin: [0.4, 0., 0.75],
        ..e
    };
    let edge = red(&draw(view, partial, 0));
    assert!(!edge.is_empty() && edge.len() < 64);
    let mut moved = view;
    moved.transform.rows[0].w = -0.25;
    moved.eye[0] += 0.25;
    assert_eq!(
        red(&draw(moved, e, 0)),
        mask.iter().map(|&(x, y)| (x - 8, y)).collect::<Vec<_>>()
    );
    assert_eq!(
        red(&draw(moved, partial, 0)),
        edge.iter().map(|&(x, y)| (x - 8, y)).collect::<Vec<_>>()
    );
    let mut perspective = view;
    perspective.transform.rows[3].z = 1.;
    perspective.transform.rows[3].w = 0.;
    perspective.transform.rows[2].z = 0.5;
    let projected = |z| {
        red(&gpu
            .render_world_particles(
                &[],
                perspective,
                &[WorldEmitter {
                    origin: [0., 0., z],
                    ..e
                }],
                0,
            )
            .unwrap())
        .len()
    };
    assert_eq!((projected(1.), projected(2.), projected(-1.)), (64, 16, 0));
    let cloud = WorldEmitter {
        rate: 120,
        lifetime: 16,
        velocity: [0.02, 0.01, 0.02],
        spread: [0.025; 3],
        seed: 42,
        size: [0.1, 0.04],
        ..e
    };
    let replay = draw(view, cloud, 12);
    assert_ne!(draw(view, cloud, 13), replay);
    assert_ne!(draw(view, WorldEmitter { seed: 43, ..cloud }, 12), replay);
    let far = draw(view, cloud, u64::MAX);
    assert_eq!(draw(view, cloud, 12), replay);
    assert_eq!(draw(view, cloud, u64::MAX), far);
    assert_eq!(draw(view, e, 0), front);
    assert!(
        gpu.render_world_particles(
            &[],
            view,
            &[WorldEmitter {
                rate: 6000,
                max_pixels: 1024,
                ..e
            }],
            0
        )
        .is_err()
    );
}

#[test]
#[ignore = "requires a graphics adapter"]
fn emitter_pixels_match_reference_after_edits_and_rewind() {
    use vonk_render::{Emitter, Lighting, PbrView};
    let gpu = Gpu3::new(32, 32).unwrap();
    let view = PbrView {
        transform: vonk_math::Matrix4::IDENTITY,
        eye: [0.; 3],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., 1.],
        },
    };
    let mut e = Emitter {
        origin: [4, 12],
        velocity: [3, -1],
        rate: 30,
        lifetime: 4,
        size: [4, 2],
        color: [[240, 0, 0, 255], [0, 200, 0, 255]],
        ..Emitter::default()
    };
    let background = gpu.render_scene(&[], view).unwrap();
    let check = |e: Emitter, t| {
        let mut expected = background.clone();
        for i in 0..e.frame(t).unwrap().count {
            let p = e.sample(t, i).unwrap();
            let [x, y] = p.position;
            for row in y..y + i32::from(p.size) {
                for col in x..x + i32::from(p.size) {
                    if (0..32).contains(&row) && (0..32).contains(&col) {
                        let offset = (row * 32 + col).unsigned_abs() as usize * 4;
                        expected[offset..offset + 4].copy_from_slice(&p.color);
                    }
                }
            }
        }
        let pixels = gpu.render_particles(&[], view, &[e], t).unwrap();
        assert_eq!(pixels, expected);
        pixels
    };
    assert_eq!(check(e, 0), background);
    let initial = check(e, 3);
    assert_ne!(initial, background);
    assert_eq!(check(e, 5), initial);
    let original = e;
    e.rate = 135;
    e.lifetime = 9;
    e.spread = [3, 2];
    e.velocity = [-1, 2];
    e.color = [[0, 0, 240, 255], [200, 0, 0, 255]];
    e.size = [2, 6];
    assert_ne!(check(e, u64::MAX), initial);
    assert_eq!(check(original, 3), initial);
    e.lifetime = 0;
    assert!(gpu.render_particles(&[], view, &[e], 3).is_err());
    let red = Emitter {
        color: [[255, 0, 0, 255]; 2],
        ..original
    };
    let blue = Emitter {
        color: [[0, 0, 255, 128]; 2],
        ..original
    };
    let offset = (12 * 32 + 4) * 4;
    let blend = gpu.render_particles(&[], view, &[red, blue], 1).unwrap();
    assert_eq!(&blend[offset..offset + 4], &[127, 0, 128, 255]);
    let reversed = gpu.render_particles(&[], view, &[blue, red], 1).unwrap();
    assert_eq!(&reversed[offset..offset + 4], &[255, 0, 0, 255]);
    let large = Emitter {
        size: [1024; 2],
        rate: 6000,
        ..original
    };
    assert!(gpu.render_particles(&[], view, &[large], 0).is_err());
    assert!(gpu.render_particles(&[], view, &[red; 257], 0).is_err());
    assert_eq!(gpu.render_particles(&[], view, &[], 1).unwrap(), background);
}

#[test]
#[ignore = "requires a graphics adapter"]
fn hdr_retains_highlights_blooms_across_edges_and_occludes_only_ambient() {
    use vonk_math::Matrix4;
    use vonk_render::{GpuBatch, Hdr, Lighting, LitVertex, PbrMaterial, PbrView};
    let gpu = Gpu3::new(64, 64).unwrap();
    let quad = |s: f32, z| {
        let vertices = [[-s, -s], [s, -s], [s, s], [-s, s]].map(|[x, y]| LitVertex {
            vertex: GpuVertex {
                position: [x, y, z],
                color: [1.; 3],
            },
            normal: [0., 0., -1.],
            uv: [0.; 2],
        });
        gpu.upload_mesh(&IndexedMesh::lit(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3]).unwrap())
            .unwrap()
    };
    let back = quad(1., 0.55);
    let front = quad(0.25, 0.5);
    let wall = gpu
        .upload_material(&PbrMaterial {
            metallic: 0.,
            ..Default::default()
        })
        .unwrap();
    let lamp = gpu
        .upload_material(&PbrMaterial {
            emissive: [8., 2., 0.],
            metallic: 1.,
            ..Default::default()
        })
        .unwrap();
    let batches = [
        GpuBatch {
            mesh: &back,
            material: &wall,
            transforms: &[Matrix4::IDENTITY],
        },
        GpuBatch {
            mesh: &front,
            material: &lamp,
            transforms: &[Matrix4::IDENTITY],
        },
    ];
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        light: Lighting {
            ambient: [0.25; 3],
            directional: [0.; 3],
            to_light: [0., 0., -1.],
        },
        shadow: None,
    };
    let plain = Hdr {
        bloom: 0.,
        occlusion: 0.,
        ..Default::default()
    };
    let draw = |settings| gpu.render_hdr(&batches, view, settings).unwrap();
    let base = draw(plain);
    let lens = |edge_aa, focus_depth| {
        gpu.render_lens(
            &batches,
            view,
            plain,
            vonk_render::Fog::default(),
            vonk_render::Lens {
                edge_aa,
                focus_depth,
            },
        )
    };
    assert_eq!(lens(false, None).unwrap(), base);
    let aa = lens(true, None).unwrap();
    let focused = lens(false, Some(0.5)).unwrap();
    let edge = (32 * 64 + 24) * 4;
    assert!(aa[edge] < base[edge] && aa[edge - 4] > base[edge - 4]);
    assert_eq!(aa[0], base[0]);
    assert_eq!(focused[edge], base[edge]);
    assert!(focused[edge - 4] > base[edge - 4]);
    assert!(lens(false, Some(0.55)).unwrap()[edge] < base[edge]);
    assert!(lens(false, Some(f32::NAN)).is_err());
    let fog = vonk_render::Fog {
        color: [0., 0., 1.],
        density: 0.4,
    };
    let mist = gpu.render_fog(&batches, view, plain, fog).unwrap();
    assert!(mist[2] > base[2] && mist[0] < base[0]);
    let mut distant = view;
    distant.eye[2] = -10.;
    let far = gpu.render_fog(&batches, distant, plain, fog).unwrap();
    assert!(far[2] > mist[2] && far[0] < mist[0]);
    assert_eq!(
        gpu.render_fog(
            &batches,
            view,
            plain,
            vonk_render::Fog { density: 0., ..fog }
        )
        .unwrap(),
        base
    );
    assert!(
        gpu.render_fog(
            &batches,
            view,
            plain,
            vonk_render::Fog {
                density: f32::NAN,
                ..fog
            }
        )
        .is_err()
    );
    let center = 4 * (32 * 64 + 32);
    let edge = center + 8 * 4;
    assert!(base[center] > base[center + 1] && base[center] < 255);
    assert!(
        draw(Hdr {
            exposure: 0.25,
            ..plain
        })[center]
            < base[center]
    );
    let glow = draw(Hdr { bloom: 1., ..plain });
    assert!(glow[edge] > base[edge]);
    assert_eq!(glow[0], base[0]);
    let ao = draw(Hdr {
        occlusion: 1.,
        ..plain
    });
    assert!(ao[edge] < base[edge]);
    assert_eq!(ao[0], base[0]);
    assert_eq!(ao[center], base[center]);
    assert_eq!(base, draw(plain));
    for bad in [
        Hdr {
            exposure: f32::NAN,
            ..plain
        },
        Hdr {
            bloom: -1.,
            ..plain
        },
        Hdr {
            occlusion: 1.1,
            ..plain
        },
    ] {
        assert!(gpu.render_hdr(&batches, view, bad).is_err());
    }
}

#[test]
#[ignore = "requires a graphics adapter"]
fn shared_shadows_follow_instances_across_frames() {
    use vonk_math::Matrix4;
    use vonk_render::{DirectionalShadow, GpuBatch, Lighting, LitVertex, PbrMaterial, PbrView};
    let gpu = Gpu3::new(128, 128).unwrap();
    let quad = |size: f32| {
        let vertices =
            [[-size, -size], [size, -size], [size, size], [-size, size]].map(|[x, y]| LitVertex {
                vertex: GpuVertex {
                    position: [x, y, 0.],
                    color: [1.; 3],
                },
                normal: [0., 0., -1.],
                uv: [0.; 2],
            });
        gpu.upload_mesh(&IndexedMesh::lit(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3]).unwrap())
            .unwrap()
    };
    let ground = quad(0.95);
    let tile = quad(0.12);
    let white = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let mut paint = PbrMaterial::default();
    paint.base.factor = [1., 0., 0.];
    let red = gpu.upload_material(&paint).unwrap();
    let place = |x, y, z| {
        let mut m = Matrix4::IDENTITY;
        m.rows[0].w = x;
        m.rows[1].w = y;
        m.rows[2].w = z;
        m
    };
    let mut projection = place(0.5, 0., 0.);
    projection.rows[0].z = -1.;
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        light: Lighting {
            ambient: [0.1; 3],
            directional: [2.; 3],
            to_light: [-1., 0., -1.],
        },
        shadow: Some(DirectionalShadow {
            projection,
            bias: 0.002,
        }),
    };
    let draw = |transforms: &[Matrix4]| {
        gpu.render_scene(
            &[
                GpuBatch {
                    mesh: &tile,
                    material: &red,
                    transforms,
                },
                GpuBatch {
                    mesh: &ground,
                    material: &white,
                    transforms: &[place(0., 0., 0.8)],
                },
            ],
            view,
        )
    };
    let first = draw(&[place(-0.5, 0.25, 0.3), place(-0.5, -0.25, 0.3)]).unwrap();
    let moved = draw(&[place(-0.25, 0.25, 0.3), place(-0.25, -0.25, 0.3)]).unwrap();
    let empty = draw(&[]).unwrap();
    let models = [place(-0.5, 0.25, 0.3), place(-0.5, -0.25, 0.3)];
    let mut coated = gpu.upload_material(&paint).unwrap();
    assert!(!coated.clear_coat);
    let render_tile = |material: &vonk_render::GpuMaterial| {
        gpu.render_scene(
            &[GpuBatch {
                mesh: &tile,
                material,
                transforms: &models,
            }],
            view,
        )
        .unwrap()
    };
    let base = render_tile(&coated);
    coated.clear_coat = true;
    assert!(render_tile(&coated) != base);
    coated.clear_coat = false;
    assert!(render_tile(&coated) == base);
    let proxy = quad(0.12);
    let batches = [
        GpuBatch {
            mesh: &tile,
            material: &red,
            transforms: &models,
        },
        GpuBatch {
            mesh: &proxy,
            material: &red,
            transforms: &models,
        },
        GpuBatch {
            mesh: &ground,
            material: &white,
            transforms: &[place(0., 0., 0.8)],
        },
    ];
    for split in (0..=64).step_by(4) {
        let detail = [[split, 64], [0, 0]];
        let distant = [[0, split], [0, 64 - split]];
        let pixels = gpu
            .render_faded(&batches, view, &[&detail, &distant, &[]])
            .unwrap();
        let complement = gpu
            .render_faded(
                &batches,
                view,
                &[&detail, &[distant[0], [64 - split, 64]], &[]],
            )
            .unwrap();
        let mut shaded = 0;
        for y in 44..52 {
            for x in 60..68 {
                let upper = 4 * (128 * y + x);
                let lower = upper + 4 * 128 * 32;
                assert!(first[upper] < empty[upper]);
                assert_eq!(pixels[upper], first[upper]);
                assert!([first[lower], empty[lower]].contains(&pixels[lower]));
                assert_eq!(
                    complement[lower],
                    if pixels[lower] == first[lower] {
                        empty[lower]
                    } else {
                        first[lower]
                    }
                );
                shaded += u8::from(pixels[lower] < empty[lower]);
            }
        }
        assert_eq!(shaded, 64 - split);
    }
    assert_eq!(draw(&models).unwrap(), first);
    for y in [48, 80] {
        let at = |x: usize| 4 * (128 * y + x);
        assert!(first[at(32)] > first[at(32) + 1]);
        assert!(first[at(64)] < empty[at(64)]);
        assert_eq!(moved[at(64)], empty[at(64)]);
        assert!(moved[at(80)] < empty[at(80)]);
    }
    assert_eq!(first[4 * (128 * 64 + 64)], empty[4 * (128 * 64 + 64)]);
    assert!(draw(&[Matrix4::default()]).is_err());
    let mut shear = place(0., 0., 0.4);
    shear.rows[2].x = 1.;
    let tilted = draw(&[shear]).unwrap();
    let center = 4 * (64 * 128 + 64);
    assert!(tilted[center].abs_diff(26) <= 1);
    assert_eq!(tilted[center + 1], 0);
    let mut projective = Matrix4::IDENTITY;
    projective.rows[3].x = 0.25;
    assert!(draw(&[projective]).is_err());
    let blank = gpu.render_scene(&[], view).unwrap();
    let instances = [place(0., 0., 0.4)];
    let batches = [GpuBatch {
        mesh: &tile,
        material: &red,
        transforms: &instances,
    }];
    let expected = gpu.render_scene(&batches, view).unwrap();
    assert_ne!(expected, blank);
    for _ in 0..2 {
        let (actual, time) = gpu.render_profiled(&batches, view).unwrap();
        assert_eq!(actual, expected);
        eprintln!("{} main pass: {time:?}", gpu.adapter_name());
    }
    assert!(
        blank
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [0, 0, 0, 255])
    );
    assert_eq!(empty, draw(&[]).unwrap());
    let other = Gpu3::new(16, 16).unwrap();
    assert!(
        other
            .render_scene(
                &[GpuBatch {
                    mesh: &tile,
                    material: &red,
                    transforms: &[Matrix4::IDENTITY]
                }],
                view
            )
            .is_err()
    );
}

use vonk_render::{Gpu3, GpuVertex, IndexedMesh};

#[test]
fn cooked_surface_round_trips_all_maps_and_rejects_bad_geometry() {
    use vonk_render::{PbrMaterial, Surface, Texture};
    let map = || Texture::new(1, 1, vec![12, 30, 40, 255]);
    let mut material = PbrMaterial::default();
    material.base.texture = map();
    material.normal = map();
    material.emissive_texture = map();
    material.metallic_roughness = map();
    material.metallic = 0.25;
    material.normal_scale = 0.4;
    material.emissive = [0.1, 0.2, 0.3];
    let surface = Surface {
        mesh: IndexedMesh::new(face(0.5, [1.; 3]).to_vec(), vec![0, 1, 2]).unwrap(),
        material,
    };
    let bytes = surface.cook().unwrap();
    let decoded = Surface::from_cooked(&bytes).unwrap();
    assert_eq!(decoded.cook().unwrap(), bytes);
    assert_eq!(decoded.material.metallic, 0.25);
    assert_eq!(
        decoded.material.normal.unwrap().rgba(),
        (1, 1, &[12, 30, 40, 255][..])
    );
    for i in 0..bytes.len() {
        assert!(Surface::from_cooked(&bytes[..i]).is_err());
    }
    for offset in [
        0,
        4,
        8,
        12,
        16,
        16 + 3 * 44,
        16 + 3 * 44 + 12,
        16 + 3 * 44 + 12 + 36,
    ] {
        let mut bad = bytes.clone();
        bad[offset..offset + 4].fill(255);
        assert!(Surface::from_cooked(&bad).is_err(), "offset {offset}");
    }
    let mut extra = bytes;
    extra.push(0);
    assert!(Surface::from_cooked(&extra).is_err());
}

fn face(z: f32, color: [f32; 3]) -> [GpuVertex; 3] {
    [[-0.8, -0.8, z], [0.8, -0.8, z], [0.0, 0.8, z]].map(|position| GpuVertex { position, color })
}

#[test]
#[ignore = "requires a native graphics adapter"]
fn instance_masks_vary_within_one_draw_and_leave_reused_mesh_unchanged() {
    use vonk_math::Matrix4;
    use vonk_render::{GpuBatch, Lighting, PbrMaterial, PbrView};
    let gpu = Gpu3::new(64, 32).unwrap();
    let vertices = [
        [-0.5, -1., 0.5],
        [0.5, -1., 0.5],
        [0.5, 1., 0.5],
        [-0.5, 1., 0.5],
    ]
    .map(|position| GpuVertex {
        position,
        color: [1.; 3],
    });
    let mesh = gpu
        .upload_mesh(&IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2, 0, 2, 3]).unwrap())
        .unwrap();
    let material = gpu.upload_material(&PbrMaterial::default()).unwrap();
    let models = [-0.5, 0.5].map(|x| {
        let mut m = Matrix4::IDENTITY;
        m.rows[0].w = x;
        m
    });
    let batches = [GpuBatch {
        mesh: &mesh,
        material: &material,
        transforms: &models,
    }];
    let view = PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., -2.],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., -1.],
        },
    };
    let full = gpu.render_scene(&batches, view).unwrap();
    for (masks, expected) in [
        ([[0, 16], [0, 48]], [256, 768]),
        ([[32, 64], [0, 0]], [512, 0]),
    ] {
        let pixels = gpu.render_faded(&batches, view, &[&masks]).unwrap();
        let mut counts = [0usize; 2];
        for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
            counts[(i % 64) / 32] += usize::from(p[0] > 0);
        }
        assert_eq!(counts, expected);
    }
    assert_eq!(gpu.render_faded(&batches, view, &[&[]]).unwrap(), full);
    assert_eq!(gpu.render_scene(&batches, view).unwrap(), full);
    assert!(gpu.render_faded(&batches, view, &[]).is_err());
    assert!(gpu.render_faded(&batches, view, &[&[[48, 16]; 2]]).is_err());
}

#[test]
#[ignore = "requires a native graphics adapter"]
fn white_indexed_face_has_tightly_packed_readback() {
    let vertices = [[-1., -1., 0.5], [1., -1., 0.5], [0., 1., 0.5]].map(|position| GpuVertex {
        position,
        color: [1.; 3],
    });
    let mesh = IndexedMesh::new(vertices.to_vec(), vec![0, 1, 2]).unwrap();
    let gpu = Gpu3::new(320, 240).unwrap();
    assert!(!gpu.adapter_name().trim().is_empty());
    let bytes = gpu.render(&mesh, vonk_math::Matrix4::IDENTITY).unwrap();
    assert_eq!(bytes.len(), 320 * 240 * 4);
    let pixel = |x: usize, y: usize| {
        let start = 4 * (320 * y + x);
        &bytes[start..start + 4]
    };
    assert_eq!(pixel(160, 120), [255; 4]);
    assert_eq!(pixel(40, 20), [0, 0, 0, 255]);
    assert_eq!(pixel(40, 220), [255; 4]);
}

#[test]
fn malformed_meshes_fail_before_device_creation() {
    use vonk_render::LitVertex;
    for (normal, uv) in [([0.; 3], [0.; 2]), ([0., 0., 1.], [f32::NAN, 0.])] {
        let lit = face(0.5, [1.; 3]).map(|vertex| LitVertex { vertex, normal, uv });
        assert!(IndexedMesh::lit(lit.to_vec(), vec![0, 1, 2]).is_err());
    }
    let vertices = face(0.5, [1., 0., 0.]);
    for indices in [vec![], vec![0, 1], vec![0, 1, 3]] {
        assert!(IndexedMesh::new(vertices.to_vec(), indices).is_err());
    }
    assert!(IndexedMesh::new(face(f32::NAN, [1.; 3]).to_vec(), vec![0, 1, 2]).is_err());
    assert!(Gpu3::new(0, 32).is_err());
}

#[test]
#[ignore = "requires a native graphics adapter; run explicitly on GPU hosts"]
fn indexed_depth_and_readback() {
    let gpu = Gpu3::new(65, 49).unwrap();
    let adapter = gpu.adapter_name().to_owned();
    assert!(!adapter.trim().is_empty());
    let red = face(0.2, [1., 0., 0.]);
    let blue = face(0.8, [0., 0., 1.]);
    let vertices = [red, blue].concat();
    let center = (24 * 65 + 32) * 4;
    let equal = [red, face(0.2, [0., 1., 0.])].concat();
    let tie = IndexedMesh::new(equal, vec![3, 4, 5, 0, 1, 2]).unwrap();
    let pixels = gpu.render(&tie, vonk_math::Matrix4::IDENTITY).unwrap();
    assert_eq!(gpu.adapter_name(), adapter);
    assert_eq!(pixels[center..center + 4], [0, 255, 0, 255]);
    let mut translated = vonk_math::Matrix4::IDENTITY;
    translated.rows[0].w = 2.;
    let clipped = gpu.render(&tie, translated).unwrap();
    assert!(
        clipped
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| *pixel == [0, 0, 0, 255])
    );
    translated.rows[0].w = f32::NAN;
    assert!(gpu.render(&tie, translated).is_err());
    for indices in [
        vec![0, 1, 2, 3, 4, 5],
        vec![3, 4, 5, 0, 1, 2],
        vec![3, 4, 5],
    ] {
        let expected = if indices.len() == 3 {
            [0, 0, 255, 255]
        } else {
            [255, 0, 0, 255]
        };
        let mesh = IndexedMesh::new(vertices.clone(), indices).unwrap();
        let pixels = gpu.render(&mesh, vonk_math::Matrix4::IDENTITY).unwrap();
        assert_eq!(pixels.len(), 65 * 49 * 4);
        assert_eq!(pixels[..4], [0, 0, 0, 255]);
        assert_eq!(pixels[center..center + 4], expected);
    }
}
