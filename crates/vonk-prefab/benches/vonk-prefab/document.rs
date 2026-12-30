use criterion::{BatchSize, Criterion};
use vonk_ecs::World;
use vonk_prefab::{Registry, SceneDocument};

pub fn benches(c: &mut Criterion) {
    let bytes = br#"{"version":1,"nodes":[{"depth":0,"components":{"hp":5}}]}"#;
    let scene = SceneDocument::decode(bytes).unwrap();
    let mut registry = Registry::default();
    registry.register::<u32>("hp").unwrap();
    let mut world = World::default();
    let root = registry.compile(&scene).unwrap().spawn(&mut world).unwrap();
    c.bench_function("Registry/register", |b| {
        b.iter_batched_ref(
            Registry::default,
            |r| r.register::<u32>("hp"),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Registry/compile", |b| b.iter(|| registry.compile(&scene)));
    c.bench_function("Registry/inspect", |b| {
        b.iter(|| registry.inspect(&world, root))
    });
    c.bench_function("Registry/capture", |b| {
        b.iter(|| registry.capture(&world, root))
    });
    c.bench_function("Registry/capture_entity", |b| {
        b.iter(|| registry.capture_entity(&world, root))
    });
    c.bench_function("SceneDocument/decode", |b| {
        b.iter(|| SceneDocument::decode(bytes))
    });
    c.bench_function("SceneDocument/encode", |b| b.iter(|| scene.encode()));
}
