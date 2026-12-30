use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_core::{
    math::Point3,
    streaming::{TerrainStream, Tile},
};
fn benches(c: &mut Criterion) {
    #[cfg(feature = "replication")]
    {
        use vonk_core::{
            ecs::World,
            prefab::Registry,
            replication::{Authority, ReplicaWorld},
        };
        let mut registry = Registry::default();
        registry.register::<u32>("score").unwrap();
        let mut world = World::default();
        let actor = world.spawn().unwrap();
        world.insert(actor, 5u32).unwrap();
        let mut host = Authority::default();
        let id = host.track(&world, actor).unwrap();
        let image = host.encode(&world, &registry, 1).unwrap();
        let mut client = ReplicaWorld::default();
        client.apply(1, &image, &registry, 1).unwrap();
        c.bench_function("Authority/track", |b| {
            b.iter_batched_ref(
                Authority::default,
                |h| h.track(&world, actor).unwrap(),
                BatchSize::SmallInput,
            )
        });
        c.bench_function("Authority/encode", |b| {
            b.iter(|| host.encode(&world, &registry, 1).unwrap())
        });
        c.bench_function("Authority/encode_update", |b| {
            b.iter_batched_ref(
                || {
                    let mut h = Authority::default();
                    h.track(&world, actor).unwrap();
                    h.encode_update(1, &world, &registry, 1).unwrap();
                    h
                },
                |h| h.encode_update(2, &world, &registry, 1).unwrap(),
                BatchSize::SmallInput,
            )
        });
        c.bench_function("ReplicaWorld/apply", |b| {
            b.iter_batched_ref(
                ReplicaWorld::default,
                |r| r.apply(1, &image, &registry, 1).unwrap(),
                BatchSize::SmallInput,
            )
        });
        c.bench_function("ReplicaWorld/world", |b| {
            b.iter(|| std::hint::black_box(&client).world())
        });
        c.bench_function("ReplicaWorld/entity", |b| {
            b.iter(|| client.entity(std::hint::black_box(id)))
        });
        c.bench_function("ReplicaWorld/tick", |b| {
            b.iter(|| std::hint::black_box(&client).tick())
        });
    }
    #[cfg(feature = "procedural")]
    {
        let graph = vonk_core::procedural::Graph::default();
        let bytes = graph.encode().unwrap();
        c.bench_function("procedural::Graph/validate", |b| {
            b.iter(|| std::hint::black_box(&graph).validate().unwrap())
        });
        c.bench_function("procedural::Graph/generate", |b| {
            b.iter(|| graph.generate().unwrap())
        });
        let mut joined = graph.clone();
        joined.version = 2;
        joined.nodes.push(vonk_core::procedural::Node::Join {
            a: 3,
            b: 0,
            along_z: false,
            blend: 8,
        });
        joined.output = 4;
        c.bench_function("procedural::Graph/generate_field", |b| {
            b.iter(|| joined.generate_field(1, 0).unwrap())
        });
        c.bench_function("TerrainStream/from_graph", |b| {
            b.iter_batched(
                || joined.clone(),
                |recipe| TerrainStream::<Tile>::from_graph(recipe, 1, 2).unwrap(),
                BatchSize::PerIteration,
            )
        });
        c.bench_function("procedural::Graph/encode", |b| {
            b.iter(|| graph.encode().unwrap())
        });
        c.bench_function("procedural::Graph/decode", |b| {
            b.iter(|| vonk_core::procedural::Graph::decode(&bytes).unwrap())
        });
    }
    use vonk_core::{terrain::HeightMap, water::Water};
    let bed = HeightMap::new(64, 64, vec![-5.; 4096]).unwrap();
    let mut lake = Water::new(bed.clone(), 0.).unwrap();
    lake.disturb(32, 32, 5.).unwrap();
    lake.step();
    c.bench_function("Water/new", |b| {
        b.iter_batched(
            || bed.clone(),
            |map| Water::new(map, 0.).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Water/disturb", |b| {
        b.iter_batched_ref(
            || lake.clone(),
            |w| w.disturb(32, 32, 1.).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Water/step", |b| {
        b.iter_batched_ref(|| lake.clone(), Water::step, BatchSize::SmallInput)
    });
    c.bench_function("Water/volume", |b| b.iter(|| lake.volume()));
    c.bench_function("Water/step_coupled", |b| {
        let buoy = vonk_core::water::Buoy {
            center: [32, 32],
            bottom: -0.5,
            velocity: 0.,
            area: 2.,
            height: 1.,
            mass: 1000.,
        };
        b.iter_batched_ref(
            || (lake.clone(), [buoy]),
            |(w, bodies)| w.step_coupled(bodies, 1000.).unwrap(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Water/surface", |b| {
        b.iter(|| lake.surface(std::hint::black_box(32.5), 32.5))
    });
    c.bench_function("Water/buoyancy", |b| {
        b.iter(|| {
            lake.buoyancy(std::hint::black_box([32., -0.5, 32.]), 1., 1., 1000.)
                .unwrap()
        })
    });
    #[cfg(feature = "gpu3d")]
    c.bench_function("Water/mesh", |b| b.iter(|| lake.mesh().unwrap()));
    #[cfg(feature = "simulation")]
    {
        use vonk_core::environment::{Environment, Weather};
        let clock = || Environment::new(2400).unwrap();
        let sky = clock();
        c.bench_function("Environment/new", |b| {
            b.iter(|| Environment::new(std::hint::black_box(2400)))
        });
        c.bench_function("Environment/tick", |b| {
            b.iter(|| std::hint::black_box(&sky).tick())
        });
        c.bench_function("Environment/sample", |b| {
            b.iter(|| std::hint::black_box(&sky).sample())
        });
        c.bench_function("Environment/advance", |b| {
            b.iter_batched_ref(clock, |s| s.advance(120), BatchSize::SmallInput)
        });
        c.bench_function("Environment/transition", |b| {
            b.iter_batched_ref(
                clock,
                |s| s.transition(Weather::Storm, 60),
                BatchSize::SmallInput,
            )
        });
    }
    #[cfg(feature = "ability")]
    ability::benches(c);
    #[cfg(feature = "timeline")]
    timeline::benches(c);
    #[cfg(feature = "scripting")]
    script::benches(c);
    let new = || TerrainStream::<Tile>::new(2, 1, 2).unwrap();
    let queued = || {
        let mut s = new();
        s.track(Point3::ORIGIN).unwrap();
        s
    };
    let ready = || {
        let mut s = queued();
        s.settle(Ok).unwrap();
        s
    };
    let s = ready();
    let tile = s.residents().next().unwrap().2;
    let plants = tile.vegetation(7, Default::default()).unwrap();
    c.bench_function("Tile/vegetation", |b| {
        b.iter(|| {
            tile.vegetation(std::hint::black_box(7), Default::default())
                .unwrap()
        })
    });
    c.bench_function("Instances/select", |b| {
        b.iter(|| {
            vonk_core::vegetation::Instances::select(&plants, Point3::ORIGIN, 16., 48.).unwrap()
        })
    });
    c.bench_function("Instances/smooth", |b| {
        b.iter(|| {
            vonk_core::vegetation::Instances::smooth(&plants, Point3::ORIGIN, 16., 48., 8.).unwrap()
        })
    });
    c.bench_function("TerrainStream/new", |b| {
        b.iter_batched(|| (), |()| new(), BatchSize::PerIteration)
    });
    c.bench_function("TerrainStream/track", |b| {
        b.iter_batched_ref(new, |s| s.track(Point3::ORIGIN), BatchSize::PerIteration)
    });
    c.bench_function("TerrainStream/pump", |b| {
        b.iter_batched_ref(queued, |s| s.pump(Ok), BatchSize::PerIteration)
    });
    c.bench_function("TerrainStream/settle", |b| {
        b.iter_batched_ref(queued, |s| s.settle(Ok), BatchSize::PerIteration)
    });
    c.bench_function("TerrainStream/clear", |b| {
        b.iter_batched_ref(ready, |s| s.clear(), BatchSize::PerIteration)
    });
    c.bench_function("TerrainStream/residents", |b| {
        b.iter(|| s.residents().count())
    });
    c.bench_function("TerrainStream/stats", |b| b.iter(|| s.stats()));
    #[cfg(feature = "gpu3d")]
    if let Ok(gpu) = vonk_core::render::Gpu3::new(32, 32) {
        let instances =
            vonk_core::vegetation::Instances::select(&plants, Point3::ORIGIN, 16., 48.).unwrap();
        let meshes = std::array::from_fn(|_| tile.clone().upload(&gpu).unwrap());
        let material = gpu
            .upload_material(&vonk_core::render::PbrMaterial::default())
            .unwrap();
        c.bench_function("Instances/batches", |b| {
            b.iter(|| instances.batches(&meshes, &material))
        });
        c.bench_function("Tile/upload", |b| {
            b.iter_batched(|| tile.clone(), |t| t.upload(&gpu), BatchSize::PerIteration)
        });
    }
}
#[cfg(feature = "ability")]
mod ability;
#[cfg(feature = "scripting")]
mod script;
#[cfg(feature = "timeline")]
mod timeline;
criterion_group!(group, benches);
criterion_main!(group);
