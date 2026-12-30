use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_hierarchy::{children, parent, reparent, world_transform};

#[path = "../../tests/support/rig.rs"]
mod rig;

fn benches(c: &mut Criterion) {
    let rig = rig::rig();
    assert_eq!(parent(&rig.world, rig.lamp), Some(rig.arm));
    c.bench_function("Hierarchy/parent", |b| {
        b.iter(|| parent(&rig.world, rig.lamp))
    });
    c.bench_function("Hierarchy/children", |b| {
        b.iter(|| children(&rig.world, rig.root).count())
    });
    c.bench_function("Hierarchy/world_transform", |b| {
        b.iter(|| world_transform(&rig.world, rig.lamp))
    });
    c.bench_function("Hierarchy/reparent", |b| {
        b.iter_batched_ref(
            rig::rig,
            |r| reparent(&mut r.world, r.lamp, Some(r.mount)),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(group, benches);
criterion_main!(group);
