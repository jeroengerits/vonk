use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_ecs::World;
use vonk_prefab::Prefab;
fn benches(c: &mut Criterion) {
    #[cfg(feature = "document")]
    document::benches(c);
    c.bench_function("Prefab/with", |b| {
        b.iter_batched(Prefab::default, |p| p.with(1), BatchSize::SmallInput)
    });
    c.bench_function("Prefab/child", |b| {
        b.iter_batched(
            || (Prefab::default(), Prefab::default()),
            |(p, child)| p.child(child),
            BatchSize::SmallInput,
        )
    });
    let tree = Prefab::default().with(1).child(Prefab::default());
    c.bench_function("Prefab/spawn", |b| {
        b.iter_batched_ref(World::default, |w| tree.spawn(w), BatchSize::SmallInput)
    });
}
criterion_group!(group, benches);
criterion_main!(group);

#[cfg(feature = "document")]
mod document;
