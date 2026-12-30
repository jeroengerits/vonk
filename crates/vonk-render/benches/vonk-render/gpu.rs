use criterion::{BatchSize, Criterion};
use vonk_math::Matrix4;
use vonk_render::{Gpu3, GpuVertex, IndexedMesh, Lighting, LitVertex, Material};

fn film_benches(c: &mut Criterion) {
    use std::hint::black_box;
    use vonk_render::FilmRenderer;
    let source = [
        vonk_render::shader::FULLSCREEN,
        include_str!("../../tests/film.wgsl"),
    ]
    .join("\n");
    let shader = source.as_str();
    let triangles = shader.replace("fn vs_scene(", "fn indexed_scene(")
        + include_str!("../../tests/triangle-access.wgsl");
    c.bench_function("FilmRenderer/with_triangle_access", |b| {
        b.iter_batched(
            || (),
            |()| FilmRenderer::with_triangle_access(320, 240, black_box(&triangles)).unwrap(),
            BatchSize::PerIteration,
        )
    });
    let mut film = FilmRenderer::new(320, 240, shader).unwrap();
    let sky = vec![[1.; 4]; 128 * 64];
    let vertices = [[-1_f32, -1.], [1., -1.], [0., 1.]]
        .map(|[x, y]| [x.to_bits(), y.to_bits(), 0.25_f32.to_bits(), u32::MAX]);
    let uniforms = [[1.; 4]; 12];
    c.bench_function("FilmRenderer/new", |b| {
        b.iter_batched(
            || (),
            |()| FilmRenderer::new(320, 240, black_box(shader)).unwrap(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("FilmRenderer/adapter_name", |b| {
        b.iter(|| black_box(&film).adapter_name())
    });
    c.bench_function("FilmRenderer/reload", |b| {
        b.iter(|| film.reload(black_box(shader)).unwrap())
    });
    c.bench_function("FilmRenderer/set_environment", |b| {
        b.iter(|| film.set_environment(black_box(&sky)).unwrap())
    });
    film.set_environment(&sky).unwrap();
    film.render_packed(&vertices, &[0, 1, 2], &uniforms)
        .unwrap();
    c.bench_function("FilmRenderer/render_packed", |b| {
        b.iter(|| {
            film.render_packed(black_box(&vertices), &[0, 1, 2], &uniforms)
                .unwrap()
        })
    });
    c.bench_function("FilmRenderer/gpu_us", |b| {
        b.iter(|| black_box(&film).gpu_us())
    });
}

pub fn benches(c: &mut Criterion) {
    #[cfg(feature = "gltf")]
    c.bench_function("Surface/import_pbr", |b| {
        b.iter(|| vonk_render::import_pbr(include_bytes!("../../examples/metal.gltf")).unwrap())
    });
    let data = || {
        let vertices = [[-1., -1., 0.5], [1., -1., 0.5], [0., 1., 0.5]].map(|position| GpuVertex {
            position,
            color: [1.; 3],
        });
        (vertices.to_vec(), vec![0, 1, 2])
    };
    c.bench_function("IndexedMesh/new", |b| {
        b.iter_batched(data, |(v, i)| IndexedMesh::new(v, i), BatchSize::SmallInput)
    });
    c.bench_function("IndexedMesh/lit", |b| {
        b.iter_batched(
            || {
                let (vertices, indices) = data();
                (
                    vertices
                        .into_iter()
                        .map(|vertex| LitVertex {
                            vertex,
                            normal: [0., 0., 1.],
                            uv: [0.; 2],
                        })
                        .collect(),
                    indices,
                )
            },
            |(v, i)| IndexedMesh::lit(v, i),
            BatchSize::SmallInput,
        )
    });
    #[cfg(feature = "gltf")]
    c.bench_function("Surface/import_gltf", |b| {
        b.iter(|| vonk_render::import_gltf(include_bytes!("../../examples/canopy.gltf")).unwrap())
    });
    let (vertices, indices) = data();
    let mesh = IndexedMesh::new(vertices, indices).unwrap();
    let surface = vonk_render::Surface {
        mesh,
        material: vonk_render::PbrMaterial::default(),
    };
    let cooked = surface.cook().unwrap();
    c.bench_function("Surface/cook", |b| b.iter(|| surface.cook().unwrap()));
    c.bench_function("Surface/from_cooked", |b| {
        b.iter(|| vonk_render::Surface::from_cooked(&cooked).unwrap())
    });
    let mesh = surface.mesh;
    let pairs = || {
        (0..8)
            .map(|_| {
                let (v, i) = data();
                (
                    IndexedMesh::new(v.clone(), i.clone()).unwrap(),
                    IndexedMesh::new(v, i).unwrap(),
                )
            })
            .collect()
    };
    c.bench_function("Hlod/new", |b| {
        b.iter_batched(
            pairs,
            |objects| vonk_render::Hlod::new(objects, 10.).unwrap(),
            BatchSize::SmallInput,
        )
    });
    let mut hierarchy = vonk_render::Hlod::new(pairs(), 10.).unwrap();
    c.bench_function("Hlod/generate", |b| {
        b.iter_batched(
            || pairs().into_iter().map(|(detail, _)| detail).collect(),
            |objects| vonk_render::Hlod::generate(objects, 10.).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Hlod/replace", |b| {
        b.iter_batched(
            || {
                let (v, i) = data();
                (
                    vonk_render::Hlod::new(pairs(), 10.).unwrap(),
                    IndexedMesh::new(v, i).unwrap(),
                )
            },
            |(mut tree, mesh)| {
                tree.replace(0, mesh).unwrap();
                tree
            },
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Hlod/cost", |b| {
        b.iter(|| hierarchy.cost(std::hint::black_box([0., 0., 12.])).unwrap())
    });
    let Ok(gpu) = Gpu3::new(320, 240) else {
        return;
    };
    film_benches(c);
    let particles = [vonk_render::Emitter {
        origin: [160, 120],
        spread: [2, 2],
        ..Default::default()
    }];
    let camera = vonk_render::PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0.; 3],
        shadow: None,
        light: Lighting {
            ambient: [1.; 3],
            directional: [0.; 3],
            to_light: [0., 0., 1.],
        },
    };
    c.bench_function("Gpu3/render_particles", |b| {
        b.iter(|| gpu.render_particles(&[], camera, &particles, 60).unwrap())
    });
    let world = [vonk_render::WorldEmitter {
        origin: [0., 0., 0.5],
        ..Default::default()
    }];
    c.bench_function("Gpu3/render_world_particles", |b| {
        b.iter(|| gpu.render_world_particles(&[], camera, &world, 60).unwrap())
    });
    #[cfg(feature = "gltf")]
    {
        let bytes = include_bytes!("../../examples/robot.gltf");
        let rig = vonk_render::import_skin(bytes).unwrap();
        let duet = vonk_render::import_skin(include_bytes!("../../examples/duet.gltf")).unwrap();
        c.bench_function("Skin/surfaces", |b| {
            b.iter(|| {
                duet.surfaces()
                    .map(|s| std::hint::black_box(s.material.metallic))
                    .sum::<f32>()
            })
        });
        c.bench_function("Gpu3/upload_skin_primitive", |b| {
            b.iter(|| gpu.upload_skin_primitive(&duet, 1).unwrap())
        });
        let cooked = rig.cook().unwrap();
        c.bench_function("Skin/cook", |b| b.iter(|| rig.cook().unwrap()));
        c.bench_function("Skin/from_cooked", |b| {
            b.iter(|| vonk_render::Skin::from_cooked(&cooked).unwrap())
        });
        c.bench_function("Skin/import_skin", |b| {
            b.iter(|| vonk_render::import_skin(bytes).unwrap())
        });
        c.bench_function("Skin/durations", |b| b.iter(|| rig.durations()));
        c.bench_function("Skin/pose", |b| {
            b.iter(|| rig.pose((0, 0.2), (1, 0.7), 0.5).unwrap())
        });
        let controls = vonk_render::TwoBoneIk {
            joints: [1, 2],
            tip: vonk_math::Vector3::X * 0.36,
            target: vonk_math::Vector3::new(0.3, 0.2, 0.),
            pole: vonk_math::Vector3::Y,
            bend: [0., 2.8],
            swing: 2.,
            weight: 0.75,
        };
        c.bench_function("Skin/pose_ik", |b| {
            b.iter(|| rig.pose_ik((0, 0.2), (1, 0.7), 0.5, controls).unwrap())
        });
        c.bench_function("Gpu3/upload_skin", |b| {
            b.iter(|| gpu.upload_skin(&rig).unwrap())
        });
        let mut skin = gpu.upload_skin(&rig).unwrap();
        let pose = rig.pose((0, 0.2), (1, 0.7), 0.5).unwrap();
        c.bench_function("Gpu3/skin_mesh", |b| {
            b.iter(|| {
                std::hint::black_box(gpu.skin_mesh(&mut skin, &pose).unwrap());
            })
        });
    }
    c.bench_function("Gpu3/new", |b| {
        b.iter_batched(|| (), |()| Gpu3::new(320, 240), BatchSize::PerIteration)
    });
    c.bench_function("Gpu3/adapter_name", |b| b.iter(|| gpu.adapter_name()));
    c.bench_function("Gpu3/render", |b| {
        b.iter(|| gpu.render(&mesh, Matrix4::IDENTITY).unwrap())
    });
    let material = Material::default();
    let light = Lighting {
        ambient: [0.2; 3],
        directional: [0.8; 3],
        to_light: [0., 0., 1.],
    };
    c.bench_function("Gpu3/render_lit", |b| {
        b.iter(|| {
            gpu.render_lit(&mesh, Matrix4::IDENTITY, &material, light)
                .unwrap()
        })
    });
    let pbr = vonk_render::PbrMaterial::default();
    let view = vonk_render::PbrView {
        transform: Matrix4::IDENTITY,
        eye: [0., 0., 2.],
        light,
        shadow: Some(vonk_render::DirectionalShadow {
            projection: Matrix4::IDENTITY,
            bias: 0.001,
        }),
    };
    c.bench_function("Gpu3/render_pbr", |b| {
        b.iter(|| gpu.render_pbr(&mesh, &pbr, view).unwrap())
    });
    c.bench_function("Gpu3/upload_mesh", |b| {
        b.iter(|| gpu.upload_mesh(&mesh).unwrap())
    });
    c.bench_function("Gpu3/upload_material", |b| {
        b.iter(|| gpu.upload_material(&pbr).unwrap())
    });
    let resident = gpu.upload_mesh(&mesh).unwrap();
    let material = gpu.upload_material(&pbr).unwrap();
    let distant = vonk_render::PbrView {
        eye: [0., 0., 40.],
        shadow: None,
        ..view
    };
    hierarchy.render(&gpu, &material, distant).unwrap();
    c.bench_function("Hlod/render", |b| {
        b.iter(|| hierarchy.render(&gpu, &material, distant).unwrap())
    });
    c.bench_function("Hlod/clear", |b| {
        b.iter_batched_ref(
            || {
                let mut h = vonk_render::Hlod::new(pairs(), 10.).unwrap();
                h.render(&gpu, &material, distant).unwrap();
                h
            },
            vonk_render::Hlod::clear,
            BatchSize::PerIteration,
        )
    });
    let batches = [vonk_render::GpuBatch {
        mesh: &resident,
        material: &material,
        transforms: &[Matrix4::IDENTITY; 8],
    }];
    c.bench_function("Gpu3/render_scene", |b| {
        b.iter(|| gpu.render_scene(&batches, view).unwrap())
    });
    c.bench_function("Gpu3/render_faded", |b| {
        b.iter(|| {
            gpu.render_faded(&batches, camera, &[&[[0, 32]; 8]])
                .unwrap()
        })
    });
    c.bench_function("Gpu3/render_faded/shadow", |b| {
        b.iter(|| gpu.render_faded(&batches, view, &[&[[0, 32]; 8]]).unwrap())
    });
    c.bench_function("Gpu3/render_profiled", |b| {
        b.iter(|| gpu.render_profiled(&batches, view).unwrap())
    });
    c.bench_function("Gpu3/render_fog", |b| {
        b.iter(|| {
            gpu.render_fog(
                &batches,
                view,
                vonk_render::Hdr::default(),
                vonk_render::Fog {
                    color: [0.5; 3],
                    density: 0.1,
                },
            )
            .unwrap()
        })
    });
    let lens = vonk_render::Lens {
        edge_aa: true,
        focus_depth: Some(0.5),
    };
    let hdr = vonk_render::Hdr::default();
    let fog = vonk_render::Fog::default();
    c.bench_function("Gpu3/render_lens", |b| {
        b.iter(|| gpu.render_lens(&batches, view, hdr, fog, lens).unwrap())
    });
    c.bench_function("Gpu3/render_hdr", |b| {
        b.iter(|| {
            gpu.render_hdr(&batches, view, vonk_render::Hdr::default())
                .unwrap()
        })
    });
}
