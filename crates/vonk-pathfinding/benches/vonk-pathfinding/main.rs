use criterion::{Criterion, criterion_group, criterion_main};
fn benches(c: &mut Criterion) {
    c.bench_function("Pathfinding/next_step_by", |b| {
        b.iter(|| {
            vonk_pathfinding::next_step_by(0u8, 63, |i| [i.wrapping_sub(1), i.wrapping_add(1)])
        })
    });
}
criterion_group!(group, benches);
criterion_main!(group);
