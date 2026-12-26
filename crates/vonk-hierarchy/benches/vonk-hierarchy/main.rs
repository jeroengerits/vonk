use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_ecs::World;
use vonk_hierarchy::{children, parent, reparent, world_transform};
fn benches(c: &mut Criterion) {
    let setup = || {
        let mut w = World::default();
        let a = w.spawn().unwrap();
        let b = w.spawn().unwrap();
        assert!(reparent(&mut w, b, Some(a)));
        (w, a, b)
    };
    let (w, a, child) = setup();
    c.bench_function("Hierarchy/parent", |b| b.iter(|| parent(&w, child)));
    c.bench_function("Hierarchy/children", |b| b.iter(|| children(&w, a).count()));
    c.bench_function("Hierarchy/world_transform", |b| {
        b.iter(|| world_transform(&w, child))
    });
    c.bench_function("Hierarchy/reparent", |b| {
        b.iter_batched_ref(
            setup,
            |(w, _, child)| reparent(w, *child, None),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
